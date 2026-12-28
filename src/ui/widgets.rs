//! Lists, grids and shelves that glide.

use super::act::Act;
use super::{Cx, Hit, P};
use crate::anim::{Glide, smooth};
use crate::color::{Gradient, Rgb};
use crate::gfx::art::{Art, Cover};
use crate::gfx::canvas::{Pixels, paint_cell};
use crate::gfx::{cell_bg, ink};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};

/// Selected things light up fast and cool down slowly, which leaves a short trail.
#[derive(Default)]
pub struct Heat(Vec<(usize, f32)>);

impl Heat {
    fn tick(&mut self, sel: usize, dt: f32) -> bool {
        let mut moving = false;
        if !self.0.iter().any(|h| h.0 == sel) {
            self.0.push((sel, 0.0));
        }
        for (i, h) in &mut self.0 {
            let to = if *i == sel { 1.0 } else { 0.0 };
            let speed = if *i == sel { 22.0 } else { 9.0 };
            let next = *h + (to - *h) * (1.0 - (-dt * speed).exp());
            *h = if (next - to).abs() < 0.01 { to } else { next };
            moving |= *h != to;
        }
        self.0.retain(|(i, h)| *i == sel || *h > 0.0);
        moving
    }

    fn at(&self, i: usize) -> f32 {
        self.0.iter().find(|h| h.0 == i).map_or(0.0, |h| h.1)
    }
}

pub struct Rows {
    pub sel: usize,
    top: Glide,
    heat: Heat,
    view: usize,
    /// Scrollbar light, on while scrolling.
    glow: f32,
    seen_top: f32,
    /// The view follows the selection until somebody turns the wheel.
    follow: bool,
}

impl Default for Rows {
    fn default() -> Self {
        Self {
            sel: 0,
            top: Glide::new(0.0, 0.16),
            heat: Heat::default(),
            view: 10,
            glow: 0.0,
            seen_top: 0.0,
            follow: true,
        }
    }
}

impl Rows {
    pub fn go(&mut self, to: usize) {
        self.sel = to;
        self.follow = true;
    }

    /// Start with this row in the middle, without gliding there.
    pub fn place(&mut self, to: usize) {
        self.go(to);
        self.top.jump(to.saturating_sub(self.view / 2) as f32);
    }

    pub fn act(&mut self, a: Act, len: usize) -> bool {
        if len == 0 {
            return false;
        }
        let page = (self.view / 2).max(1);
        let to = match a {
            Act::Up if self.sel > 0 => self.sel - 1,
            Act::Down if self.sel + 1 < len => self.sel + 1,
            Act::PageUp => self.sel.saturating_sub(page),
            Act::PageDown => (self.sel + page).min(len - 1),
            Act::Top => 0,
            Act::Bottom => len - 1,
            _ => return false,
        };
        self.go(to);
        true
    }

    pub fn wheel(&mut self, by: i32, len: usize) {
        self.follow = false;
        let last = len.saturating_sub(self.view) as f32;
        self.top.set((self.top.to + by as f32 * 3.0).clamp(0.0, last));
        let (a, b) = (self.top.to as usize, self.top.to as usize + self.view.saturating_sub(1));
        self.sel = self.sel.clamp(a, b.max(a)).min(len.saturating_sub(1));
    }

    /// Draw the rows in view. `f` gets the row's number, place, and heat.
    pub fn draw(
        &mut self,
        p: &mut P,
        cx: &mut Cx,
        r: Rect,
        len: usize,
        row_h: u16,
        zone: u8,
        focused: bool,
        mut f: impl FnMut(&mut P, &mut Cx, usize, Rect, f32),
    ) {
        if r.height == 0 || r.width < 4 {
            return;
        }
        self.sel = self.sel.min(len.saturating_sub(1));
        self.view = (r.height / row_h).max(1) as usize;
        let last = len.saturating_sub(self.view) as f32;
        if self.follow {
            // Keep a few rows of context around the selection.
            let pad = (self.view / 5).min(4) as f32;
            let (sel, view) = (self.sel as f32, self.view as f32);
            let top = self.top.to.max(sel + pad + 1.0 - view).min(sel - pad);
            self.top.set(top.clamp(0.0, last));
        } else if self.top.to > last {
            self.top.set(last);
        }
        cx.moving |= self.top.tick(cx.dt);
        cx.moving |= self.heat.tick(self.sel, cx.dt);
        let moved = (self.top.now - self.seen_top).abs() > 0.01;
        self.seen_top = self.top.now;
        let glow = if moved { 1.0 } else { (self.glow - cx.dt * 1.4).max(0.0) };
        cx.moving |= glow != self.glow;
        self.glow = glow;

        let off = (self.top.now * row_h as f32).round() as i32;
        let wide = Rect { width: r.width - 1, ..r };
        p.within(r, |p| {
            for i in (off / row_h as i32).max(0) as usize..len {
                let y = r.y as i32 + i as i32 * row_h as i32 - off;
                if y >= r.bottom() as i32 {
                    break;
                }
                let top = y.max(r.y as i32);
                let bottom = (y + row_h as i32).min(r.bottom() as i32);
                if bottom <= top || y < r.y as i32 {
                    continue;
                }
                let row = Rect { y: top as u16, height: (bottom - top) as u16, ..wide };
                let mut heat = self.heat.at(i);
                if i != self.sel && p.hovers(row) {
                    heat = heat.max(0.35);
                }
                // Tall rows end in an empty line, which isn't part of what lights up.
                let lit = Rect { height: if row_h > 2 { row.height.min(row_h - 1) } else { row.height }, ..row };
                p.highlight(lit, heat, focused);
                p.hit(row, Hit::Spot(zone, i));
                f(p, cx, i, Rect { x: row.x + 2, width: row.width - 2, ..row }, heat);
            }
        });
        scrollbar(
            p,
            Rect { x: r.right() - 1, width: 1, ..r },
            self.top.now,
            self.view as f32,
            len as f32,
            0.25 + self.glow * 0.75,
        );
    }
}

/// A thin bar whose ends sit between cells.
pub fn scrollbar(p: &mut P, r: Rect, top: f32, view: f32, len: f32, light: f32) {
    if len <= view || r.height < 2 {
        return;
    }
    let h = r.height as f32 * 4.0;
    let tall = (view / len * h).max(4.0);
    let from = (top / (len - view)).clamp(0.0, 1.0) * (h - tall);
    let (c, base) = (p.th.accent, p.th.bg);
    for y in 0..r.height {
        let cell = &mut p.buf[(r.x, r.y + y)];
        let bg = cell_bg(cell, base);
        let dots: [Rgb; 8] = std::array::from_fn(|i| {
            if i % 2 == 0 {
                return bg;
            }
            let d = y as f32 * 4.0 + (i / 2) as f32;
            let k = (d + 1.0 - from).clamp(0.0, 1.0) * (from + tall - d).clamp(0.0, 1.0);
            bg.mix(c, k * light * 0.8)
        });
        let kind = if p.pixels == Pixels::Braille { Pixels::Quadrant } else { p.pixels };
        paint_cell(cell, &dots, bg, kind);
    }
}

/// What a cover shows.
pub struct Card<'a> {
    pub thumb: Option<&'a str>,
    pub title: &'a str,
    pub sub: String,
    /// This is what plays now.
    pub live: bool,
}

/// A cover lights its surroundings when it is chosen. Goes on before the covers.
fn halo(p: &mut P, cx: &mut Cx, x: i32, y: i32, cols: u16, thumb: Option<&str>, heat: f32) {
    if heat < 0.02 {
        return;
    }
    let c = thumb
        .and_then(|t| cx.art.palette(t))
        .and_then(|p| p.into_iter().max_by(|a, b| a.chroma().total_cmp(&b.chroma())));
    let c = c.filter(|c| c.chroma() > 0.02).unwrap_or(p.th.accent).readable_on(p.th.bg, 0.30);
    let rows = p.rows(cols);
    let (l, t) = (x as f32 * 0.5, y as f32 * 0.25);
    let (w, h, far) = (cols as f32, rows as f32, 6.0);
    let (ratio, base, alpha) = (p.ratio, p.th.bg, p.alpha);
    let strong = if p.th.dark { 0.36 } else { 0.34 } * heat * alpha;
    // Light doesn't stop at the edge of a list, only at real images.
    let clip =
        Rect { x: 0, width: p.buf.area.width, y: p.clip.y.saturating_sub(4), height: p.clip.height + p.clip.y.min(4) };
    let sealed: Vec<Rect> = p.sealed.iter().copied().filter(|s| s.intersects(clip)).collect();
    let x0 = (l - far * ratio).max(clip.x as f32) as u16;
    let x1 = ((l + w + far * ratio) as u16).min(clip.right());
    let y0 = (t - far).max(clip.y as f32) as u16;
    let y1 = ((t + h + far) as u16).min(clip.bottom());
    // Distance to the cover in rows, so the light is as wide as it is high.
    let k = |cx: f32, cy: f32| {
        let dx = (l - cx).max(cx - l - w).max(0.0) / ratio;
        let dy = (t - cy).max(cy - t - h).max(0.0);
        let v = (1.0 - dx.hypot(dy) / far).max(0.0);
        v * v * strong
    };
    for cy in y0..y1 {
        for cx in x0..x1 {
            if sealed.iter().any(|s| s.contains((cx, cy).into())) {
                continue;
            }
            let cell = &mut p.buf[(cx, cy)];
            let bg = cell_bg(cell, base);
            // Two lights may meet: the upper half of a split cell is its foreground.
            let split = cell.symbol() == "▀";
            let top = if let (true, Color::Rgb(r, g, b)) = (split, cell.fg) { Rgb::from_u8([r, g, b]) } else { bg };
            let (a, b) = (k(cx as f32 + 0.5, cy as f32 + 0.25), k(cx as f32 + 0.5, cy as f32 + 0.75));
            if a.max(b) < 0.004 {
                continue;
            }
            // Two steps a row where no text is in the way.
            if split || cell.symbol() == " " && (a - b).abs() > 0.004 {
                cell.set_char('▀');
                cell.fg = top.mix(c, a).into();
                cell.bg = bg.mix(c, b).into();
            } else {
                cell.bg = bg.mix(c, (a + b) * 0.5).into();
            }
        }
    }
}

/// A cover with its glow and two lines of text, at any dot position.
fn card(p: &mut P, cx: &mut Cx, x: i32, y: i32, cols: u16, c: &Card, heat: f32, focused: bool) {
    let rows = p.rows(cols);
    let heat = if focused { heat } else { heat * 0.35 };
    cx.art.draw(p, &Cover { x, y, cols, rows, thumb: c.thumb, title: c.title, lift: heat * 0.6, large: false });
    let (tx, ty) = (x.div_euclid(2), y.div_euclid(4) + rows as i32);
    let th = p.th;
    let base = if c.live { th.accent } else { th.fg };
    // A card that is half out of view keeps its words in view.
    let cols = cols.min((p.clip.right() as i32 - tx).max(1) as u16);
    let name = if heat > 0.5 && focused { crate::gfx::marquee(c.title, cols, cx.idle) } else { c.title.to_string() };
    if heat > 0.5 && focused && name.len() < c.title.len() {
        cx.moving_soon();
    }
    p.text(tx, ty, cols, &name, ink(base.mix(th.bright, heat)).bold_if(heat > 0.5 || c.live));
    p.text(tx, ty + 1, cols, &c.sub, ink(th.dim.mix(th.accent, heat * 0.8)));
}

pub struct Grid {
    pub sel: usize,
    scroll: Glide,
    heat: Heat,
    across: usize,
    view: f32,
    pitch: f32,
    follow: bool,
}

impl Default for Grid {
    fn default() -> Self {
        Self {
            sel: 0,
            scroll: Glide::dots(0.18),
            heat: Heat::default(),
            across: 1,
            view: 1.0,
            pitch: 1.0,
            follow: true,
        }
    }
}

impl Grid {
    pub fn go(&mut self, to: usize) {
        self.sel = to;
        self.follow = true;
    }

    /// False when the move leaves the grid.
    pub fn act(&mut self, a: Act, len: usize) -> bool {
        if len == 0 {
            return false;
        }
        let n = self.across;
        let page = n * ((self.view / self.pitch) as usize).max(1);
        let to = match a {
            Act::Left if !self.sel.is_multiple_of(n) => self.sel - 1,
            Act::Right if self.sel % n + 1 < n && self.sel + 1 < len => self.sel + 1,
            Act::Up if self.sel >= n => self.sel - n,
            Act::Down if self.sel / n < (len - 1) / n => (self.sel + n).min(len - 1),
            Act::PageUp => self.sel.saturating_sub(page),
            Act::PageDown => (self.sel + page).min(len - 1),
            Act::Top => 0,
            Act::Bottom => len - 1,
            _ => return false,
        };
        self.go(to);
        true
    }

    pub fn wheel(&mut self, by: i32, len: usize) {
        self.follow = false;
        let last = (len.div_ceil(self.across) as f32 * self.pitch - self.view).max(0.0);
        self.scroll.set(((self.scroll.to + by as f32 * 12.0) / 4.0).round().mul_add(4.0, 0.0).clamp(0.0, last));
    }

    pub fn draw<'a>(
        &mut self,
        p: &mut P,
        cx: &mut Cx,
        r: Rect,
        len: usize,
        zone: u8,
        focused: bool,
        f: impl Fn(usize) -> Card<'a>,
    ) {
        if r.width < 10 || r.height < 5 {
            return;
        }
        const GAP: u16 = 3;
        let least = if r.width < 60 {
            14
        } else if r.width < 130 {
            18
        } else {
            22
        };
        let n = ((r.width - 2 + GAP) / (least + GAP)).max(1);
        let cols = ((r.width - 2 - (n - 1) * GAP) / n).min(34) & !1;
        let rows = p.rows(cols);
        self.across = n as usize;
        self.sel = self.sel.min(len.saturating_sub(1));
        self.view = r.height as f32 * 4.0;
        self.pitch = (rows + 3) as f32 * 4.0;
        let last = (len.div_ceil(n as usize) as f32 * self.pitch - self.view).max(0.0);
        if self.follow {
            let row = (self.sel / n as usize) as f32 * self.pitch;
            // Show the whole row, and a glimpse of the ones around it.
            let to = self
                .scroll
                .to
                .clamp((row + self.pitch * 1.25 - self.view).min(row), (row - self.pitch * 0.25).max(0.0));
            self.scroll.set((to / 4.0).round() * 4.0);
        }
        let to = self.scroll.to.clamp(0.0, last);
        self.scroll.set(to);
        let sliding = self.scroll.tick(cx.dt);
        cx.moving |= sliding | self.heat.tick(self.sel, cx.dt);
        let old = cx.art.still;
        cx.art.still &= !sliding;
        let off = if sliding { self.scroll.now.round() as i32 } else { to as i32 };
        let left = r.x + 1;
        p.within(r, |p| {
            let first = (off as f32 / self.pitch) as usize * n as usize;
            for pass in 0..2 {
                for i in first..len {
                    let (cx_, cy) = (i % n as usize, i / n as usize);
                    let y = r.y as i32 * 4 + (cy as f32 * self.pitch) as i32 - off;
                    if y >= r.bottom() as i32 * 4 {
                        break;
                    }
                    let x = left + cx_ as u16 * (cols + GAP);
                    let area = Rect::new(x, (y / 4).max(r.y as i32) as u16, cols, rows + 2);
                    let mut heat = self.heat.at(i);
                    if i != self.sel && p.hovers(area) {
                        heat = heat.max(0.4);
                    }
                    if pass == 0 {
                        halo(p, cx, x as i32 * 2, y, cols, f(i).thumb, if focused { heat } else { heat * 0.35 });
                        continue;
                    }
                    card(p, cx, x as i32 * 2, y, cols, &f(i), heat, focused);
                    p.hit(area, Hit::Spot(zone, i));
                }
            }
        });
        cx.art.still = old;
        let total = len.div_ceil(n as usize) as f32 * self.pitch;
        scrollbar(
            p,
            Rect { x: r.right() - 1, width: 1, ..r },
            self.scroll.now,
            self.view,
            total,
            if sliding { 1.0 } else { 0.25 },
        );
    }
}

pub struct Shelf {
    pub sel: usize,
    /// How much of the light is on it.
    lit: f32,
    scroll: Glide,
    heat: Heat,
    view: usize,
}

impl Default for Shelf {
    fn default() -> Self {
        Self { sel: 0, lit: 0.0, scroll: Glide::dots(0.19), heat: Heat::default(), view: 5 }
    }
}

impl Shelf {
    pub fn act(&mut self, a: Act, len: usize) -> bool {
        self.sel = match a {
            Act::Left if self.sel > 0 => self.sel - 1,
            Act::Right if self.sel + 1 < len => self.sel + 1,
            Act::PageUp => self.sel.saturating_sub(self.view),
            Act::PageDown => (self.sel + self.view).min(len.saturating_sub(1)),
            Act::Top => 0,
            Act::Bottom => len.saturating_sub(1),
            _ => return false,
        };
        true
    }

    /// `y` is in dots, so shelves can slide vertically too.
    pub fn draw<'a>(
        &mut self,
        p: &mut P,
        cx: &mut Cx,
        r: Rect,
        y: i32,
        cols: u16,
        len: usize,
        zone: u8,
        focused: bool,
        f: impl Fn(usize) -> Card<'a>,
    ) {
        const GAP: u16 = 3;
        let pitch = (cols + GAP) as f32 * 2.0;
        let tall = p.rows(cols);
        self.sel = self.sel.min(len.saturating_sub(1));
        self.view = ((r.width / (cols + GAP)) as usize).max(1);
        let wide = r.width as f32 * 2.0 - 4.0;
        let x = self.sel as f32 * pitch;
        let last = (len as f32 * pitch - GAP as f32 * 2.0 - wide).max(0.0);
        let lead = pitch * 0.6;
        let to = self.scroll.to.clamp((x + pitch + lead - wide).min(x), (x - lead).max(0.0)).clamp(0.0, last);
        self.scroll.set((to / 2.0).round() * 2.0);
        let sliding = self.scroll.tick(cx.dt);
        cx.moving |= sliding | self.heat.tick(self.sel, cx.dt);
        let to = focused as u8 as f32;
        self.lit += (to - self.lit) * (1.0 - (-cx.dt * 11.0).exp());
        if (to - self.lit).abs() < 0.01 {
            self.lit = to
        } else {
            cx.moving = true
        }
        let lit = self.lit;
        let old = cx.art.still;
        cx.art.still &= !sliding;
        let off = if sliding { self.scroll.now.round() as i32 } else { self.scroll.to as i32 };
        let left = (r.x as i32 + 1) * 2;
        p.within(r, |p| {
            for pass in 0..2 {
                for i in (off as f32 / pitch) as usize..len {
                    let x = left + (i as f32 * pitch) as i32 - off;
                    if x >= r.right() as i32 * 2 {
                        break;
                    }
                    let area = Rect::new((x / 2).max(0) as u16, (y / 4).max(0) as u16, cols, tall + 2);
                    let mut heat = self.heat.at(i);
                    if i != self.sel && p.hovers(area.intersection(p.clip)) {
                        heat = heat.max(0.4);
                    }
                    if pass == 0 {
                        halo(p, cx, x, y, cols, f(i).thumb, heat * lit);
                        continue;
                    }
                    card(p, cx, x, y, cols, &f(i), heat, focused);
                    p.hit(area, Hit::Spot(zone, i));
                }
            }
        });
        cx.art.still = old;
        // Covers that go on past the edge fade into it.
        let fade = Rect::new(r.right().saturating_sub(3), (y / 4).max(0) as u16, 3, tall + 2)
            .intersection(r)
            .intersection(p.clip);
        if off as f32 + 1.0 < last && !fade.is_empty() && !p.sealed.iter().any(|s| s.intersects(fade)) {
            for fx in 0..fade.width {
                p.dim(Rect { x: fade.x + fx, width: 1, ..fade }, (fx + 1) as f32 * 0.25);
            }
        }
    }
}

/// Light in the colours of what you look at, behind everything.
pub struct Ambient {
    now: [Rgb; 3],
    to: [Rgb; 3],
    level: Glide,
}

impl Ambient {
    pub fn new(bg: Rgb) -> Self {
        Self { now: [bg; 3], to: [bg; 3], level: Glide::new(0.0, 0.5) }
    }

    pub fn aim(&mut self, palette: Option<&[Rgb]>) {
        match palette {
            Some(p) if !p.is_empty() => {
                let mut c = p.to_vec();
                // The most colourful ones make the light.
                c.sort_by(|a, b| b.chroma().total_cmp(&a.chroma()));
                self.to = std::array::from_fn(|i| {
                    let [l, a, b] = c[i.min(c.len() - 1)].oklab();
                    Rgb::from_oklab([l.clamp(0.45, 0.75), a, b])
                });
                if self.level.to == 0.0 && self.level.now < 0.01 {
                    self.now = self.to;
                }
                self.level.set(1.0);
            }
            _ => self.level.set(0.0),
        }
    }

    pub fn draw(&mut self, p: &mut P, dt: f32) -> bool {
        let mut moving = self.level.tick(dt);
        for (n, t) in self.now.iter_mut().zip(self.to) {
            if n.dist(t) > 0.000_01 {
                *n = n.mix(t, 1.0 - (-dt * 4.5).exp());
                moving = true;
            } else {
                *n = t;
            }
        }
        let k = self.level.now * if p.th.dark { 0.30 } else { 0.22 };
        if k < 0.004 {
            return moving;
        }
        let area = p.area();
        let (w, h) = (area.width as f32, area.height as f32 * 2.0);
        let size = w.max(h);
        let spots = [
            (w * 0.16, h * 0.10, size * 0.62, 1.0),
            (w * 0.88, h * 0.02, size * 0.50, 0.72),
            (w * 0.62, h * 1.10, size * 0.55, 0.55),
        ];
        let now = self.now;
        p.shade(area, |x, y| {
            let (fx, fy) = (x as f32 + 0.5, (y as f32 + 0.5) * 2.0);
            let (mut c, mut a) = (Rgb::BLACK, 0.0);
            for ((sx, sy, r, s), col) in spots.iter().zip(now) {
                let d = ((fx - sx) / r).hypot((fy - sy) / r);
                let v = (1.0 - smooth(0.0, 1.0, d)) * s;
                c = c.add(col.scale(v));
                a += v;
            }
            if a < 0.004 {
                return (c, 0.0);
            }
            // A little noise hides the steps between neighbouring shades.
            let grain = (crate::viz::grain(x as i32, y as i32) - 0.5) * 0.012;
            (c.scale(1.0 / a), (a.min(1.0) * k + grain * k).max(0.0))
        });
        moving
    }
}

/// `S P A C E D` small capitals for headings.
pub fn heading(p: &mut P, x: i32, y: i32, w: u16, s: &str, focused: bool) -> u16 {
    let th = p.th;
    p.text(x, y, w, s, ink(if focused { th.bright } else { th.dim }).bold())
}

/// A number of stars out of five, in halves.
pub fn stars(p: &mut P, x: i32, y: i32, n: f32) {
    let th = p.th;
    for i in 0..5 {
        let v = n - i as f32;
        let (s, c) = if v >= 0.75 {
            ("★", th.yellow)
        } else if v >= 0.25 {
            ("½", th.yellow)
        } else {
            ("☆", th.faint)
        };
        p.text(x + i, y, 1, s, ink(c));
    }
}

/// Big letters if the typeface knows them, bold ones if not. Returns the rows used.
pub fn title(p: &mut P, art: &mut Art, x: u16, y: u16, w: u16, rows: u16, s: &str, g: &Gradient) -> u16 {
    use crate::gfx::{canvas::Canvas, font};
    if w == 0 || rows == 0 {
        return 0;
    }
    if rows < 3 || w < 24 || !font::covers(s) {
        p.rich(x as i32, y as i32, w, s, Modifier::BOLD, g);
        return 1;
    }
    let tall = p.ratio * 0.5;
    // Feet on a cell border, so the bottoms of the letters are crisp, and one row below for the tails.
    let feet = rows as f32 - 1.0;
    let full = s;
    let (s, size) = font::fit(s, w as f32 * 2.0 - 2.0, font::even((feet * 5.4).min(19.5)), 13.5, tall);
    let wide = font::width(&s, size, tall).max(1.0);
    let cols = ((wide * 0.5) as u16 + 2).min(w);
    let area = Rect::new(x, y, cols, rows);
    if art.letters(p, area, &s, size * 0.25, feet, g) {
        return rows;
    }
    // With two rows of dots a cell, an e has no room for its bar.
    if p.pixels.per_cell() < 3 {
        p.rich(x as i32, y as i32, w, full, Modifier::BOLD, g);
        return 1;
    }
    let mut cv = Canvas::new(cols, rows);
    cv.tall = tall;
    font::draw(&mut cv, &s, 0.0, feet * 4.0, size, p.pixels, |x| g.at(x / wide));
    let (kind, th, alpha) = (p.pixels, p.th, p.alpha);
    let area = area.intersection(p.clip);
    if area.y == y {
        cv.draw(p.buf, area, kind, th.bg, alpha);
    }
    rows
}

pub fn clock(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    if s >= 3600 {
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    } else {
        format!("{}:{:02}", s / 60, s % 60)
    }
}

pub fn long_time(ms: u64) -> String {
    let m = (ms + 30_000) / 60_000;
    if m >= 60 { format!("{} h {} min", m / 60, m % 60) } else { format!("{} min", m.max(1)) }
}

pub fn count(n: usize, one: &str, many: &str) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    format!("{out} {}", if n == 1 { one } else { many })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_read_well() {
        assert_eq!(clock(61.9), "1:01");
        assert_eq!(clock(3725.0), "1:02:05");
        assert_eq!(long_time(3_600_000), "1 h 0 min");
        assert_eq!(count(8627, "track", "tracks"), "8,627 tracks");
        assert_eq!(count(1, "album", "albums"), "1 album");
    }

    #[test]
    fn moving_in_a_grid_stays_inside() {
        let mut g = Grid { across: 4, ..Default::default() };
        assert!(!g.act(Act::Left, 10));
        assert!(!g.act(Act::Up, 10));
        assert!(g.act(Act::Down, 10) && g.act(Act::Down, 10));
        assert_eq!(g.sel, 8);
        assert!(!g.act(Act::Down, 10));
        g.go(6);
        assert!(g.act(Act::Down, 10));
        assert_eq!(g.sel, 9);
        assert!(!g.act(Act::Right, 10));
    }
}
