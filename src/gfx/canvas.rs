//! Pixels made of text. Everything draws on a grid of 2×4 dots a cell; the
//! terminal gets the sharpest block characters its font can show.

use super::cell_bg;
use crate::color::Rgb;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::symbols::pixel::{OCTANTS, QUADRANTS, SEXTANTS};

/// Which characters carry the pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pixels {
    Octant,
    Sextant,
    Quadrant,
    Half,
    Braille,
}

impl Pixels {
    /// `auto` looks at who the terminal says it is. The ones named here draw
    /// these characters themselves, so the font doesn't matter.
    pub fn pick(setting: &str, version: Option<&str>) -> Self {
        match setting {
            "octant" => return Self::Octant,
            "sextant" => return Self::Sextant,
            "quadrant" => return Self::Quadrant,
            "half" => return Self::Half,
            "braille" => return Self::Braille,
            _ => {}
        }
        let var = |k| std::env::var(k).unwrap_or_default().to_lowercase();
        let who = version.map(str::to_lowercase).unwrap_or_default();
        let (term, prog) = (var("TERM"), var("TERM_PROGRAM"));
        let number = || {
            let digits: String = who
                .chars()
                .skip_while(|c| !c.is_ascii_digit())
                .take_while(|c| c.is_ascii_digit() || *c == '.')
                .collect();
            let mut parts = digits.split('.').map(|p| p.parse::<u32>().unwrap_or(0));
            (parts.next().unwrap_or(0), parts.next().unwrap_or(0))
        };
        if (who.starts_with("foot") && number() >= (1, 20))
            || (who.starts_with("kitty") && number() >= (0, 40))
            || (who.starts_with("ghostty") && number() >= (1, 2))
        {
            Self::Octant
        } else if ["foot", "kitty", "ghostty", "wezterm", "iterm", "vte"]
            .iter()
            .any(|n| who.starts_with(n) || term.contains(n) || prog.contains(n))
            || term.contains("alacritty")
        {
            Self::Sextant
        } else {
            Self::Quadrant
        }
    }
}

impl Pixels {
    /// Rows of dots in a cell that can differ.
    pub fn per_cell(self) -> usize {
        match self {
            Self::Octant | Self::Braille => 4,
            Self::Sextant => 3,
            Self::Quadrant | Self::Half => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Px {
    /// Colour times coverage, so layers add up in any order.
    pub c: Rgb,
    pub a: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Canvas {
    pub cols: u16,
    pub rows: u16,
    /// In dots: two a column, four a row.
    pub w: usize,
    pub h: usize,
    pub px: Vec<Px>,
    /// How much taller than wide a dot is, so that circles come out round.
    pub tall: f32,
}

impl Canvas {
    pub fn new(cols: u16, rows: u16) -> Self {
        let (w, h) = (cols as usize * 2, rows as usize * 4);
        Self { cols, rows, w, h, px: vec![Px::default(); w * h], tall: 1.0 }
    }

    /// Clean and the right size, reusing the memory.
    pub fn reset(&mut self, cols: u16, rows: u16) {
        if (self.cols, self.rows) == (cols, rows) {
            self.px.fill(Px::default());
        } else {
            *self = Self { tall: self.tall, ..Self::new(cols, rows) };
        }
    }

    /// Let what is there fade, for trails.
    pub fn decay(&mut self, k: f32) {
        for p in &mut self.px {
            p.c = p.c.scale(k);
            p.a *= k;
        }
    }

    /// Add light.
    #[inline]
    pub fn add(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            let p = &mut self.px[y as usize * self.w + x as usize];
            p.c = p.c.add(c.scale(a));
            p.a += a;
        }
    }

    /// Cover what is there.
    #[inline]
    pub fn put(&mut self, x: i32, y: i32, c: Rgb, a: f32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            let p = &mut self.px[y as usize * self.w + x as usize];
            let keep = 1.0 - a;
            p.c = p.c.scale(keep).add(c.scale(a));
            p.a = p.a * keep + a;
        }
    }

    /// Wipe a dot back to nothing.
    #[inline]
    pub fn clear(&mut self, x: i32, y: i32, a: f32) {
        if x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h {
            let p = &mut self.px[y as usize * self.w + x as usize];
            p.c = p.c.scale(1.0 - a);
            p.a *= 1.0 - a;
        }
    }

    /// Light that falls between dots is shared by its neighbours.
    pub fn splat(&mut self, x: f32, y: f32, c: Rgb, a: f32) {
        let (x, y) = (x - 0.5, y - 0.5);
        let (ix, iy) = (x.floor(), y.floor());
        let (fx, fy) = (x - ix, y - iy);
        let (ix, iy) = (ix as i32, iy as i32);
        self.add(ix, iy, c, a * (1.0 - fx) * (1.0 - fy));
        self.add(ix + 1, iy, c, a * fx * (1.0 - fy));
        self.add(ix, iy + 1, c, a * (1.0 - fx) * fy);
        self.add(ix + 1, iy + 1, c, a * fx * fy);
    }

    /// A soft-edged disc.
    pub fn disc(&mut self, x: f32, y: f32, r: f32, c: Rgb, a: f32) {
        let reach = r + 1.0;
        for iy in (y - reach).floor() as i32..=(y + reach).ceil() as i32 {
            for ix in (x - reach).floor() as i32..=(x + reach).ceil() as i32 {
                let d = (ix as f32 + 0.5 - x).hypot(iy as f32 + 0.5 - y);
                let k = (r + 0.5 - d).clamp(0.0, 1.0);
                if k > 0.0 {
                    self.add(ix, iy, c, a * k);
                }
            }
        }
    }

    /// An antialiased line of any width.
    pub fn line(&mut self, a: (f32, f32), b: (f32, f32), width: f32, c: Rgb, alpha: f32) {
        self.stroke(a, b, width, |_| (c, alpha));
    }

    /// A line whose colour and strength change along the way.
    pub fn stroke(&mut self, a: (f32, f32), b: (f32, f32), width: f32, ink: impl Fn(f32) -> (Rgb, f32)) {
        let half = width * 0.5;
        let reach = half + 1.0;
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let len2 = (dx * dx + dy * dy).max(1e-6);
        let y0 = (a.1.min(b.1) - reach).floor().max(0.0) as i32;
        let y1 = (a.1.max(b.1) + reach).ceil().min(self.h as f32) as i32;
        let x0 = (a.0.min(b.0) - reach).floor().max(0.0) as i32;
        let x1 = (a.0.max(b.0) + reach).ceil().min(self.w as f32) as i32;
        for y in y0..y1 {
            for x in x0..x1 {
                let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                let t = (((px - a.0) * dx + (py - a.1) * dy) / len2).clamp(0.0, 1.0);
                let d = (px - a.0 - dx * t).hypot(py - a.1 - dy * t);
                let k = (half + 0.5 - d).clamp(0.0, 1.0);
                if k > 0.0 {
                    let (c, alpha) = ink(t);
                    // Joined lines meet at a point: take the stronger one, don't add both.
                    let p = &mut self.px[y as usize * self.w + x as usize];
                    let want = alpha * k;
                    if want > p.a {
                        p.c = c.scale(want);
                        p.a = want;
                    }
                }
            }
        }
    }

    /// Fill a column of dots between two heights, soft at both ends.
    pub fn column(&mut self, x: i32, top: f32, bottom: f32, ink: impl Fn(f32) -> (Rgb, f32)) {
        for y in top.floor().max(0.0) as i32..bottom.ceil().min(self.h as f32) as i32 {
            let k = ((y + 1) as f32 - top).min(1.0) * (bottom - y as f32).min(1.0);
            if k > 0.0 {
                let (c, a) = ink(y as f32 + 0.5);
                self.put(x, y, c, a * k);
            }
        }
    }

    /// Let bright parts spill into their surroundings.
    pub fn bloom(&mut self, strength: f32, radius: usize) {
        if strength <= 0.01 || self.w < 4 || self.h < 4 {
            return;
        }
        // Blurring a quarter-size copy looks the same and costs a sixteenth.
        const S: usize = 4;
        let (sw, sh) = (self.w.div_ceil(S), self.h.div_ceil(S));
        let mut small = vec![Px::default(); sw * sh];
        for y in 0..self.h {
            for x in 0..self.w {
                let p = self.px[y * self.w + x];
                let s = &mut small[y / S * sw + x / S];
                s.c = s.c.add(p.c.scale(1.0 / (S * S) as f32));
                s.a += p.a / (S * S) as f32;
            }
        }
        for _ in 0..2 {
            blur(&mut small, sw, sh, radius, true);
            blur(&mut small, sw, sh, radius, false);
        }
        let at = |x: usize, y: usize| small[y.min(sh - 1) * sw + x.min(sw - 1)];
        for y in 0..self.h {
            let fy = (y as f32 + 0.5) / S as f32 - 0.5;
            let (iy, ty) = (fy.max(0.0) as usize, fy.max(0.0).fract());
            for x in 0..self.w {
                let fx = (x as f32 + 0.5) / S as f32 - 0.5;
                let (ix, tx) = (fx.max(0.0) as usize, fx.max(0.0).fract());
                let (a, b, c, d) = (at(ix, iy), at(ix + 1, iy), at(ix, iy + 1), at(ix + 1, iy + 1));
                let p = &mut self.px[y * self.w + x];
                // Light fills the dark; it doesn't wash out what is already lit.
                let room = strength * (1.0 - p.a.min(1.0) * 0.85);
                let k = [(1.0 - tx) * (1.0 - ty), tx * (1.0 - ty), (1.0 - tx) * ty, tx * ty];
                for (s, k) in [a, b, c, d].iter().zip(k) {
                    p.c = p.c.add(s.c.scale(k * room));
                    p.a += s.a * k * room;
                }
            }
        }
    }

    /// Turn the dots into characters on top of what `buf` holds.
    pub fn draw(&self, buf: &mut Buffer, area: Rect, kind: Pixels, base: Rgb, alpha: f32) {
        let clip = area.intersection(buf.area);
        for row in 0..clip.height.min(self.rows) {
            for col in 0..clip.width.min(self.cols) {
                let (x0, y0) = (col as usize * 2, row as usize * 4);
                let mut any = 0.0f32;
                let cell = &mut buf[(clip.x + col, clip.y + row)];
                let bg = cell_bg(cell, base);
                let dots: [Rgb; 8] = std::array::from_fn(|i| {
                    let p = self.px[(y0 + i / 2) * self.w + x0 + i % 2];
                    any = any.max(p.a);
                    if p.a <= 0.0 {
                        return bg;
                    }
                    let c = p.c.scale(1.0 / p.a);
                    // Past full strength the core turns white-hot.
                    let c = if p.a > 1.0 && bg.luma() < 0.5 {
                        c.mix(Rgb::WHITE, ((p.a - 1.0) * 0.28).min(0.55))
                    } else {
                        c
                    };
                    bg.mix(c, p.a.min(1.0) * alpha)
                });
                if any > 0.012 {
                    paint_cell(cell, &dots, bg, kind);
                }
            }
        }
    }
}

fn blur(px: &mut [Px], w: usize, h: usize, r: usize, across: bool) {
    let (n, lines) = if across { (w, h) } else { (h, w) };
    let mut line = vec![Px::default(); n];
    let k = 1.0 / (2 * r + 1) as f32;
    for l in 0..lines {
        let at = |i: usize| if across { l * w + i } else { i * w + l };
        let (mut c, mut a) = (Rgb::BLACK, 0.0);
        for i in 0..=r.min(n - 1) {
            c = c.add(px[at(i)].c);
            a += px[at(i)].a;
        }
        for (i, out) in line.iter_mut().enumerate() {
            *out = Px { c: c.scale(k), a: a * k };
            if i + r + 1 < n {
                c = c.add(px[at(i + r + 1)].c);
                a += px[at(i + r + 1)].a;
            }
            if i >= r {
                c = c.add(px[at(i - r)].c.scale(-1.0));
                a -= px[at(i - r)].a;
            }
        }
        for (i, p) in line.iter().enumerate() {
            px[at(i)] = *p;
        }
    }
}

/// The two colours and the character that come closest to eight dots.
pub fn paint_cell(cell: &mut ratatui::buffer::Cell, dots: &[Rgb; 8], bg: Rgb, kind: Pixels) {
    let set = |cell: &mut ratatui::buffer::Cell, ch: char, fg: Rgb, back: Rgb| {
        cell.set_char(ch);
        cell.fg = fg.into();
        // The untouched background stays the terminal's own.
        if back.dist(bg) > 0.000_02 {
            cell.bg = back.into();
        } else {
            cell.bg = bg.into();
        }
        cell.modifier = ratatui::style::Modifier::empty();
    };
    if kind == Pixels::Braille {
        // Dots only: the brightest ones, in their own colour.
        const BITS: [u32; 8] = [0x01, 0x08, 0x02, 0x10, 0x04, 0x20, 0x40, 0x80];
        let far = dots.iter().map(|d| d.dist(bg)).fold(0.0, f32::max);
        let (mut bits, mut sum, mut n) = (0, Rgb::BLACK, 0.0);
        for (d, b) in dots.iter().zip(BITS) {
            if d.dist(bg) > (far * 0.3).max(0.004) {
                bits |= b;
                sum = sum.add(*d);
                n += 1.0;
            }
        }
        if n > 0.0 {
            set(cell, char::from_u32(0x2800 + bits).unwrap_or(' '), sum.scale(1.0 / n), bg);
        }
        return;
    }
    // Merge the dots into the parts this kind of character has.
    let mut parts = [Rgb::BLACK; 8];
    let n = match kind {
        Pixels::Octant => {
            parts = *dots;
            8
        }
        Pixels::Sextant => {
            for s in 0..2 {
                // Uneven, but what is drawn for three rows a cell comes out exactly.
                parts[s] = dots[s];
                parts[2 + s] = dots[2 + s].mix(dots[4 + s], 0.5);
                parts[4 + s] = dots[6 + s];
            }
            6
        }
        Pixels::Quadrant => {
            for (i, p) in parts.iter_mut().take(4).enumerate() {
                *p = dots[i / 2 * 4 + i % 2].mix(dots[i / 2 * 4 + 2 + i % 2], 0.5);
            }
            4
        }
        _ => {
            for (i, p) in parts.iter_mut().take(2).enumerate() {
                let d = &dots[i * 4..i * 4 + 4];
                *p = d[0].add(d[1]).add(d[2]).add(d[3]).scale(0.25);
            }
            2
        }
    };
    let parts = &parts[..n];
    // Start from the two that differ most, then let every dot pick a side.
    let mean = parts.iter().fold(Rgb::BLACK, |s, p| s.add(*p)).scale(1.0 / n as f32);
    let far = |from: Rgb| *parts.iter().max_by(|a, b| a.dist(from).total_cmp(&b.dist(from))).unwrap_or(&mean);
    let mut a = far(mean);
    let mut b = far(a);
    if a.dist(b) < 0.000_12 {
        set(cell, ' ', mean, mean);
        return;
    }
    let mut mask = 0usize;
    for _ in 0..2 {
        mask = 0;
        let (mut sa, mut sb, mut na, mut nb) = (Rgb::BLACK, Rgb::BLACK, 0.0f32, 0.0f32);
        for (i, p) in parts.iter().enumerate() {
            if p.dist(a) < p.dist(b) {
                mask |= 1 << i;
                sa = sa.add(*p);
                na += 1.0;
            } else {
                sb = sb.add(*p);
                nb += 1.0;
            }
        }
        if na > 0.0 {
            a = sa.scale(1.0 / na);
        }
        if nb > 0.0 {
            b = sb.scale(1.0 / nb);
        }
    }
    // Keep the side closest to the background as the background.
    let full = (1usize << n) - 1;
    if a.dist(bg) < b.dist(bg) {
        std::mem::swap(&mut a, &mut b);
        mask = !mask & full;
    }
    let ch = match kind {
        Pixels::Octant => OCTANTS[mask],
        Pixels::Sextant => SEXTANTS[mask],
        Pixels::Quadrant => QUADRANTS[mask],
        _ => [' ', '▀', '▄', '█'][mask],
    };
    let ch = if mask == 0 { ' ' } else { ch };
    // A few octants live elsewhere in Unicode, where terminals leave them to the
    // font and they end up a pixel off. Their opposites are fine, so paint those.
    if kind == Pixels::Octant
        && !matches!(ch, ' ' | '\u{2580}'..='\u{259f}' | '\u{1fb00}'..='\u{1fb9f}' | '\u{1cd00}'..='\u{1cde5}')
    {
        cell.set_char(OCTANTS[!mask & full]);
        (cell.fg, cell.bg, cell.modifier) = (b.into(), a.into(), ratatui::style::Modifier::empty());
        return;
    }
    if mask == full { set(cell, ' ', a, a) } else { set(cell, ch, a, b) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell_of(dots: [Rgb; 8], kind: Pixels) -> ratatui::buffer::Cell {
        let mut c = ratatui::buffer::Cell::default();
        paint_cell(&mut c, &dots, Rgb::BLACK, kind);
        c
    }

    #[test]
    fn halves_become_half_blocks() {
        let (r, k) = (Rgb::hex(0xff0000), Rgb::BLACK);
        let top = [r, r, r, r, k, k, k, k];
        for kind in [Pixels::Octant, Pixels::Quadrant, Pixels::Half] {
            let c = cell_of(top, kind);
            assert_eq!(c.symbol(), "▀", "{kind:?}");
            assert_eq!(c.fg, r.into());
        }
        let left = [r, k, r, k, r, k, r, k];
        for kind in [Pixels::Octant, Pixels::Sextant, Pixels::Quadrant] {
            assert_eq!(cell_of(left, kind).symbol(), "▌", "{kind:?}");
        }
        assert_eq!(cell_of(left, Pixels::Braille).symbol(), "⡇");
    }

    #[test]
    fn an_empty_canvas_leaves_the_text_alone() {
        let area = Rect::new(0, 0, 4, 1);
        let mut buf = Buffer::with_lines(["abcd"]);
        Canvas::new(4, 1).draw(&mut buf, area, Pixels::Octant, Rgb::BLACK, 1.0);
        assert_eq!(buf, Buffer::with_lines(["abcd"]));
    }

    #[test]
    fn terminals_get_what_they_can_draw() {
        assert_eq!(Pixels::pick("auto", Some("foot(1.28.0)")), Pixels::Octant);
        assert_eq!(Pixels::pick("auto", Some("kitty(0.35.2)")), Pixels::Sextant);
        assert_eq!(Pixels::pick("auto", Some("iTerm2 3.5.14")), Pixels::Sextant);
        assert_eq!(Pixels::pick("auto", Some("ghostty 1.2.0")), Pixels::Octant);
        assert_eq!(Pixels::pick("half", Some("foot(1.28.0)")), Pixels::Half);
    }
}
