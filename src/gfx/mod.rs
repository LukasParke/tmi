//! Drawing: text and light on a ratatui buffer, everything in full colour
//! until the last step.

pub mod art;
pub mod canvas;
pub mod font;

use crate::color::{Depth, Gradient, Rgb};
use crate::theme::Theme;
use canvas::Pixels;
use ratatui::buffer::{Buffer, Cell};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier};
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

pub fn cell_bg(cell: &Cell, base: Rgb) -> Rgb {
    match cell.bg {
        Color::Rgb(r, g, b) => Rgb::from_u8([r, g, b]),
        _ => base,
    }
}

/// How a piece of text looks.
#[derive(Clone, Copy, Debug)]
pub struct Ink {
    pub c: Rgb,
    pub m: Modifier,
}

pub fn ink(c: Rgb) -> Ink {
    Ink { c, m: Modifier::empty() }
}

impl Ink {
    pub fn bold(self) -> Self {
        Ink { m: self.m | Modifier::BOLD, ..self }
    }
    pub fn italic(self) -> Self {
        Ink { m: self.m | Modifier::ITALIC, ..self }
    }
    pub fn bold_if(self, on: bool) -> Self {
        if on { self.bold() } else { self }
    }
}

/// A buffer with a theme, a fade and a clip.
pub struct Paint<'a, H> {
    pub buf: &'a mut Buffer,
    pub th: &'a Theme,
    pub pixels: Pixels,
    /// Everything drawn fades towards what is behind it.
    pub alpha: f32,
    pub clip: Rect,
    /// Where the mouse can act, topmost last.
    pub hits: Vec<(Rect, H)>,
    /// Cells that belong to real images and must stay as they are.
    pub sealed: Vec<Rect>,
    /// Type set as pictures.
    pub letters: Vec<(Rect, art::Letters)>,
    pub mouse: Option<(u16, u16)>,
    /// How much taller than wide a cell is. Around 2, but fonts differ.
    pub ratio: f32,
}

impl<'a, H> Paint<'a, H> {
    pub fn new(buf: &'a mut Buffer, th: &'a Theme, pixels: Pixels) -> Self {
        let clip = buf.area;
        Self {
            buf,
            th,
            pixels,
            alpha: 1.0,
            clip,
            hits: vec![],
            sealed: vec![],
            letters: vec![],
            mouse: None,
            ratio: 2.0,
        }
    }

    /// How many columns make a square with this many rows, and the other way round.
    pub fn cols(&self, rows: u16) -> u16 {
        (rows as f32 * self.ratio).round() as u16
    }
    pub fn rows(&self, cols: u16) -> u16 {
        (cols as f32 / self.ratio).round() as u16
    }

    pub fn area(&self) -> Rect {
        self.buf.area
    }

    pub fn hit(&mut self, r: Rect, h: H) {
        let r = r.intersection(self.clip);
        if !r.is_empty() {
            self.hits.push((r, h));
        }
    }

    pub fn hovers(&self, r: Rect) -> bool {
        self.mouse.is_some_and(|(x, y)| r.contains((x, y).into()))
    }

    /// Run with a smaller clip and restore it.
    pub fn within<T>(&mut self, r: Rect, f: impl FnOnce(&mut Self) -> T) -> T {
        let old = self.clip;
        self.clip = old.intersection(r);
        let out = f(self);
        self.clip = old;
        out
    }

    pub fn faded<T>(&mut self, alpha: f32, f: impl FnOnce(&mut Self) -> T) -> T {
        let old = self.alpha;
        self.alpha = old * alpha.clamp(0.0, 1.0);
        let out = f(self);
        self.alpha = old;
        out
    }

    /// Write text, cut with an ellipsis at `w` columns. Returns the columns used.
    pub fn text(&mut self, x: i32, y: i32, w: u16, s: &str, k: Ink) -> u16 {
        self.write(x, y, w, s, k.m, |_| k.c)
    }

    /// Text in a gradient.
    pub fn rich(&mut self, x: i32, y: i32, w: u16, s: &str, m: Modifier, g: &Gradient) -> u16 {
        let n = (s.width() as u16).clamp(1, w.max(1)) as f32;
        self.write(x, y, w, s, m, |i| g.at(i as f32 / n))
    }

    pub fn write(&mut self, x: i32, y: i32, w: u16, s: &str, m: Modifier, color: impl Fn(u16) -> Rgb) -> u16 {
        if w == 0 || y < self.clip.y as i32 || y >= self.clip.bottom() as i32 || self.alpha <= 0.01 {
            return (s.width() as u16).min(w);
        }
        let cut = s.width() > w as usize;
        let room = if cut { w - 1 } else { w };
        let mut used = 0u16;
        for g in s.graphemes(true) {
            let gw = g.width() as u16;
            if gw == 0 || g.starts_with(char::is_control) {
                continue;
            }
            if used + gw > room {
                break;
            }
            self.glyph(x + used as i32, y, g, gw, color(used), m);
            used += gw;
        }
        if cut {
            self.glyph(x + used as i32, y, "…", 1, color(used), m);
            used += 1;
        }
        used
    }

    fn glyph(&mut self, x: i32, y: i32, g: &str, gw: u16, c: Rgb, m: Modifier) {
        if x < self.clip.x as i32 || x + gw as i32 > self.clip.right() as i32 {
            return;
        }
        let base = self.th.bg;
        let cell = &mut self.buf[(x as u16, y as u16)];
        let bg = cell_bg(cell, base);
        // Nothing to see, so keep what is there: big letters may sit below a space.
        if g == " " && cell.symbol() == " " {
            return;
        }
        cell.set_symbol(g);
        cell.fg = bg.mix(c, self.alpha).into();
        cell.modifier = m;
        for i in 1..gw {
            let next = &mut self.buf[(x as u16 + i, y as u16)];
            next.set_symbol(" ");
        }
    }

    pub fn right(&mut self, right: i32, y: i32, w: u16, s: &str, k: Ink) -> u16 {
        let n = (s.width() as u16).min(w);
        self.text(right - n as i32, y, w, s, k);
        n
    }

    pub fn center(&mut self, r: Rect, y: i32, s: &str, k: Ink) {
        let n = (s.width() as u16).min(r.width);
        self.text(r.x as i32 + ((r.width - n) / 2) as i32, y, r.width, s, k);
    }

    /// Blend a colour into the background.
    pub fn tint(&mut self, r: Rect, c: Rgb, k: f32) {
        self.shade(r, |_, _| (c, k));
    }

    /// Blend a colour into the background, cell by cell.
    pub fn shade(&mut self, r: Rect, f: impl Fn(u16, u16) -> (Rgb, f32)) {
        let base = self.th.bg;
        let area = r.intersection(self.clip);
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                let (c, k) = f(x - r.x, y - r.y);
                if k > 0.002 {
                    let cell = &mut self.buf[(x, y)];
                    cell.bg = cell_bg(cell, base).mix(c, k * self.alpha).into();
                    // Two shades of light in one cell are background as well.
                    if cell.symbol() == "▀"
                        && let Color::Rgb(r, g, b) = cell.fg
                    {
                        cell.fg = Rgb::from_u8([r, g, b]).mix(c, k * self.alpha).into();
                    }
                }
            }
        }
    }

    /// Empty cells over whatever is there, for things that float.
    pub fn wipe(&mut self, r: Rect, c: Rgb) {
        let area = r.intersection(self.clip);
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                let cell = &mut self.buf[(x, y)];
                cell.reset();
                cell.bg = c.into();
            }
        }
    }

    /// Push everything in `r` towards the background.
    pub fn dim(&mut self, r: Rect, k: f32) {
        let base = self.th.bg;
        let area = r.intersection(self.buf.area);
        for y in area.top()..area.bottom() {
            for x in area.left()..area.right() {
                let cell = &mut self.buf[(x, y)];
                if let Color::Rgb(r, g, b) = cell.fg {
                    cell.fg = Rgb::from_u8([r, g, b]).mix(base, k).into();
                }
                cell.bg = cell_bg(cell, base).mix(base, k).into();
            }
        }
    }

    /// The bar behind a chosen row: strong at the left, gone at the right.
    pub fn highlight(&mut self, r: Rect, heat: f32, focused: bool) {
        if heat < 0.01 {
            return;
        }
        let (c, w) = (if focused { self.th.accent } else { self.th.dim }, r.width.max(1) as f32);
        let strong = if self.th.dark { 0.26 } else { 0.22 };
        self.shade(r, |x, _| {
            let t = x as f32 / w;
            (c, heat * strong * (1.0 - t * 0.82))
        });
        if r.x >= self.clip.x {
            for y in r.top()..r.bottom() {
                self.faded(heat, |p| p.text(r.x as i32, y as i32, 1, "▎", ink(c)));
            }
        }
    }

    /// A floating panel with a border that catches the light.
    pub fn panel(&mut self, r: Rect, title: &str) {
        if r.width < 4 || r.height < 3 {
            return;
        }
        let th = self.th;
        let back = th.bg.mix(th.fg, if th.dark { 0.045 } else { 0.03 });
        self.wipe(r, back);
        let g = Gradient::new(&[th.accent, th.faint, th.faint, th.partner().mix(th.faint, 0.35)]);
        let (w, h) = (r.width as f32, r.height as f32 * 2.0);
        let (x1, y1) = (r.right() as i32 - 1, r.bottom() as i32 - 1);
        let mut dot = |x: i32, y: i32, s: &str| {
            let t = ((x - r.x as i32) as f32 + (y - r.y as i32) as f32 * 2.0) / (w + h);
            self.text(x, y, 1, s, ink(g.at(t)));
        };
        for x in r.x as i32 + 1..x1 {
            dot(x, r.y as i32, "─");
            dot(x, y1, "─");
        }
        for y in r.y as i32 + 1..y1 {
            dot(r.x as i32, y, "│");
            dot(x1, y, "│");
        }
        for (x, y, s) in [(r.x as i32, r.y as i32, "╭"), (x1, r.y as i32, "╮"), (r.x as i32, y1, "╰"), (x1, y1, "╯")]
        {
            dot(x, y, s);
        }
        if !title.is_empty() {
            self.text(r.x as i32 + 2, r.y as i32, r.width - 4, &format!(" {title} "), ink(th.bright).bold());
        }
    }
}

/// The last step: hand the terminal its own background back and fit its colours.
pub fn finish(
    buf: &mut Buffer,
    th: &Theme,
    transparent: bool,
    depth: Depth,
    sealed: &[Rect],
    letters: &[(Rect, art::Letters)],
) {
    let own: Color = th.bg.into();
    let area = buf.area;
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if sealed.iter().any(|r| r.contains((x, y).into())) {
                continue;
            }
            let set = letters.iter().any(|(r, l)| matches!(l, art::Letters::Cells) && r.contains((x, y).into()));
            let cell = &mut buf[(x, y)];
            if transparent && (cell.bg == own || cell.bg == Color::Reset) {
                cell.bg = Color::Reset;
            } else {
                if cell.bg == Color::Reset {
                    cell.bg = own;
                }
                cell.bg = depth.convert(cell.bg);
            }
            if set {
                continue;
            }
            cell.fg = depth.convert(cell.fg);
            // A space looks the same in any colour. Don't make the terminal repaint it.
            if cell.symbol() == " " {
                cell.fg = Color::Reset;
                cell.modifier = Modifier::empty();
            }
        }
    }
    for (r, l) in letters {
        if let art::Letters::Sixel(s) = l {
            lay(buf, *r, s);
        }
    }
}

/// Put a sixel with a clear background on its cells: paint those first, then
/// the picture, all from the first cell, so that nothing comes between.
fn lay(buf: &mut Buffer, r: Rect, sixel: &str) {
    use ratatui::buffer::CellDiffOption;
    use std::fmt::Write;
    let sgr = |out: &mut String, c: Color| {
        let _ = match c {
            Color::Rgb(r, g, b) => write!(out, "\x1b[48;2;{r};{g};{b}m"),
            Color::Indexed(i) => write!(out, "\x1b[48;5;{i}m"),
            _ => write!(out, "\x1b[49m"),
        };
    };
    let mut out = String::with_capacity(sixel.len() + 4096);
    for y in r.top()..r.bottom() {
        let mut x = r.x;
        while x < r.right() {
            let c = buf[(x, y)].bg;
            let run = (x..r.right()).take_while(|x| buf[(*x, y)].bg == c).count() as u16;
            sgr(&mut out, c);
            let _ = write!(out, "\x1b[{run}X\x1b[{run}C");
            x += run;
        }
        // The last step right stops at the edge of the screen, so go back by address.
        let _ = write!(out, "\x1b[{};{}H", y + 2, r.x + 1);
    }
    let _ = write!(out, "\x1b[{};{}H", r.y + 1, r.x + 1);
    out.push_str(sixel);
    sgr(&mut out, buf[(r.x, r.y)].bg);
    for y in r.top()..r.bottom() {
        for x in r.left()..r.right() {
            buf[(x, y)].set_symbol(" ").set_diff_option(CellDiffOption::Skip);
        }
    }
    let one = std::num::NonZeroU16::MIN;
    buf[(r.x, r.y)].set_symbol(&out).set_diff_option(CellDiffOption::ForcedWidth(one));
}

/// A window of `w` columns that travels over text too long to fit.
pub fn marquee(s: &str, w: u16, secs: f32) -> String {
    let n = s.width();
    if n <= w as usize || w < 4 {
        return s.to_string();
    }
    const GAP: usize = 6;
    const REST: f32 = 2.5;
    let run = (n + GAP) as f32;
    let t = secs % (REST + run / 7.0);
    let skip = ((t - REST).max(0.0) * 7.0) as usize % (n + GAP);
    let long = format!("{s}{}{s}", " ".repeat(GAP));
    let (mut at, mut out, mut used) = (0, String::new(), 0);
    for g in long.graphemes(true) {
        let gw = g.width();
        if at >= skip {
            if used + gw > w as usize {
                break;
            }
            out.push_str(g);
            used += gw;
        }
        at += gw;
    }
    out
}

pub fn wrap(s: &str, w: usize) -> Vec<String> {
    let mut out = vec![];
    for para in s.split('\n') {
        let mut line = String::new();
        for word in para.split_whitespace() {
            if !line.is_empty() && line.width() + 1 + word.width() > w {
                out.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        if !line.is_empty() {
            out.push(line);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_cut_with_an_ellipsis_and_counts_wide_letters() {
        let th = Theme::default();
        let mut buf = Buffer::empty(Rect::new(0, 0, 10, 1));
        let mut p: Paint<()> = Paint::new(&mut buf, &th, Pixels::Octant);
        assert_eq!(p.text(0, 0, 6, "夜のサービス", ink(th.fg)), 5);
        assert_eq!(p.text(6, 0, 4, "abcdef", ink(th.fg)), 4);
        let line: String = buf.content.iter().map(|c| c.symbol()).collect();
        assert!(line.starts_with("夜 の … ") || line.starts_with("夜 の …"), "{line:?}");
        assert!(line.ends_with("abc…"), "{line:?}");
    }

    #[test]
    fn a_marquee_rests_then_travels() {
        assert_eq!(marquee("short", 10, 99.0), "short");
        assert_eq!(marquee("a rather long title", 8, 0.0), "a rather");
        assert_ne!(marquee("a rather long title", 8, 3.5), "a rather");
    }
}
