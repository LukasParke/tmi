//! The player at the bottom, and the waveform you seek on.

use super::act::Act;
use super::widgets::{clock, stars};
use super::{Cx, Hit, P};
use crate::anim::Glide;
use crate::color::{Gradient, Rgb};
use crate::deck::Repeat;
use crate::gfx::art::Cover;
use crate::gfx::canvas::Canvas;
use crate::gfx::{ink, marquee};
use ratatui::layout::Rect;
use unicode_width::UnicodeWidthStr;

/// The outline of a track, growing out of a flat line once it is known.
pub struct Shape {
    pub track: u64,
    pub points: Vec<f32>,
    pub grown: Glide,
}

impl Shape {
    pub fn new(track: u64, points: Vec<f32>) -> Self {
        let mut grown = Glide::new(0.0, 0.45);
        grown.set(1.0);
        Self { track, points, grown }
    }
}

fn point(v: &[f32], from: f32, to: f32) -> f32 {
    let n = v.len() as f32;
    let (a, b) = ((from * n) as usize, ((to * n).ceil() as usize).min(v.len()));
    v.get(a..b.max(a + 1)).map_or(0.0, |s| s.iter().copied().fold(0.0, f32::max))
}

/// Played in colour, the rest waiting in grey.
pub fn waveform(p: &mut P, cx: &mut Cx, r: Rect) {
    if r.width < 4 || r.height == 0 {
        return;
    }
    let th = p.th;
    let d = cx.l.deck;
    let total = d.duration().max(0.001);
    let at = (d.position() / total).clamp(0.0, 1.0) as f32;
    let have = d.buffered();
    let shape = cx.shape.filter(|s| d.track().is_some_and(|t| t.id == s.track));
    let grown = shape.map_or(0.0, |s| s.grown.now);
    let mut cv = Canvas::new(r.width, r.height);
    let (w, h) = (cv.w as f32, cv.h as f32);
    let head = at * w;
    let g = Gradient::new(&[th.accent, th.partner(), th.accent]);
    let hover = p.mouse.filter(|m| r.contains((*m).into())).map(|m| (m.0 - r.x) as f32 * 2.0 + 1.0);
    let live = if d.playing() { cx.an.loud * 0.55 + cx.an.beat * 0.2 } else { 0.0 };
    for x in 0..cv.w {
        // Bars of one dot with a gap, like a printed waveform.
        let bar = x / 2 * 2;
        let v = shape.map_or(0.0, |s| point(&s.points, bar as f32 / w, (bar + 2) as f32 / w));
        // The part you hear breathes.
        let near = (-((x as f32 - head) / 9.0).powi(2)).exp() * live;
        let tall = ((v.powf(0.85) * grown * 0.92 + 0.02 + near * 0.5 * grown.max(0.4)).min(1.0) * h * 0.5).max(0.55);
        let gap = x % 2 == 1 && tall > 1.0;
        let t = x as f32 / w;
        let done = (head - x as f32 + 0.5).clamp(0.0, 1.0);
        let wait = if t <= have || have == 0.0 { th.dim.mix(th.bg, 0.45) } else { th.faint };
        let mut c = wait.mix(g.at(t / at.max(0.02)), done);
        if let Some(hx) = hover {
            let between = (x as f32 >= head.min(hx)) && (x as f32) <= head.max(hx);
            if between {
                c = c.mix(th.bright, 0.45);
            }
        }
        let c = c.mix(th.bright, (near * 1.2).min(0.6));
        let a = if gap { 0.42 } else { 1.0 };
        cv.column(x as i32, h * 0.5 - tall, h * 0.5 + tall, |_| (c, a));
    }
    // The playhead.
    if d.track().is_some() {
        let c = th.bright;
        cv.column(head as i32, 0.0, h, |_| (c, 0.95));
    }
    cv.draw(p.buf, r, p.pixels, th.bg, p.alpha);
    p.hit(r, Hit::Seek(r));
    if let (Some(hx), true) = (hover, r.y > 0) {
        let s = format!(" {} ", clock(hx as f64 / w as f64 * total));
        let n = s.width() as u16;
        let x = (r.x + (hx as u16 / 2)).saturating_sub(n / 2).clamp(r.x, r.right().saturating_sub(n));
        let tip = Rect::new(x, r.y - 1, n, 1);
        p.wipe(tip, th.accent);
        p.text(x as i32, r.y as i32 - 1, n, &s, ink(readable(th.accent)).bold());
    }
}

/// Black or white, whichever shows on this colour.
pub fn readable(c: Rgb) -> Rgb {
    if c.oklab()[0] > 0.62 { Rgb::hex(0x101014) } else { Rgb::WHITE }
}

pub fn volume_bar(p: &mut P, cx: &Cx, x: u16, y: u16) {
    let th = p.th;
    let v = if cx.muted { 0.0 } else { cx.volume };
    let g = th.sweep();
    for (i, s) in ["▁", "▂", "▃", "▄", "▅", "▆"].iter().enumerate() {
        let on = (v * 6.0 - i as f32).clamp(0.0, 1.0);
        p.text((x + i as u16) as i32, y as i32, 1, s, ink(th.faint.mix(g.at(i as f32 / 5.0), on)));
    }
    let r = Rect::new(x, y, 6, 1);
    p.hit(r, Hit::Volume(r));
}

/// Shuffle, repeat, volume and what the file is, from right to left.
/// Returns where they start.
pub fn status(p: &mut P, cx: &mut Cx, right: i32, y: i32, wide: bool) -> i32 {
    let th = p.th;
    let mut x = right;
    let percent = if cx.muted { "mute".into() } else { format!("{:.0}%", cx.volume * 100.0) };
    x -= p.right(x, y, 5, &percent, ink(th.dim)) as i32 + 1;
    if percent.len() < 4 {
        x -= 4 - percent.len() as i32;
    }
    x -= 6;
    volume_bar(p, cx, x.max(0) as u16, y as u16);
    x -= 3;
    let d = cx.l.deck;
    let icon = |p: &mut P, x: i32, s: &str, on: bool, a: Act| {
        p.text(x, y, 2, s, ink(if on { th.accent } else { th.faint.mix(th.dim, 0.5) }).bold_if(on));
        p.hit(Rect::new(x.max(1) as u16 - 1, y as u16, 3, 1), Hit::Act(a));
    };
    let rep = match d.repeat {
        Repeat::One => "↻¹",
        _ => "↻",
    };
    icon(p, x - 1, rep, d.repeat != Repeat::Off, Act::Repeat);
    icon(p, x - 4, "⇄", d.shuffle, Act::Shuffle);
    x -= 6;
    if wide && let Some(a) = d.track().and_then(|t| t.audio.as_ref()) {
        let s = a.label();
        let n = s.width() as i32;
        p.text(x - n - 1, y, n as u16, &s, ink(if a.lossless() { th.accent.mix(th.dim, 0.35) } else { th.dim }));
        x -= n + 3;
    }
    x
}

pub fn controls(p: &mut P, cx: &mut Cx, x: i32, y: i32) {
    let th = p.th;
    let on = cx.l.deck.playing();
    let wait = cx.l.deck.waiting();
    // Only characters that Menlo and most other fonts have.
    let b = |p: &mut P, x: i32, s: &str, c: Rgb, a: Act| {
        let r = Rect::new(x.max(1) as u16 - 1, y as u16, 4, 1);
        let c = if p.hovers(r) { th.bright } else { c };
        p.text(x, y, 2, s, ink(c));
        p.hit(r, Hit::Act(a));
    };
    b(p, x, "◀◀", th.dim, Act::Previous);
    let mid = if wait {
        cx.moving = true;
        ["⠋ ", "⠙ ", "⠸ ", "⠴ ", "⠦ ", "⠇ "][(cx.time * 11.0) as usize % 6]
    } else if on {
        "▌▌"
    } else {
        "▶ "
    };
    b(p, x + 5, mid, th.accent, Act::Toggle);
    b(p, x + 10, "▶▶", th.dim, Act::Next);
}

pub fn draw(p: &mut P, cx: &mut Cx, r: Rect) {
    let th = p.th;
    let d = cx.l.deck;
    // A shelf for the player: barely lighter than the page.
    let lift = if th.dark { 0.05 } else { 0.04 };
    p.shade(r, |_, _| (th.fg, lift));
    let Some(t) = d.track().cloned() else {
        let y = (r.y + r.height / 2) as i32;
        p.text(r.x as i32 + 3, y, r.width - 4, "Pick something to play", ink(th.dim));
        status(p, cx, r.right() as i32 - 2, y, false);
        return;
    };
    let small = r.height < 5;
    let pad = (!small) as u16;
    // Some terminals scroll when a picture touches the last row, so that one stays free.
    let rows = r.height - pad - (r.height > 2) as u16;
    let cols = if r.width < 50 || rows < 2 { 0 } else { p.cols(rows) };
    let y = (r.y + pad) as i32;
    if cols > 0 {
        cx.art.draw(
            p,
            &Cover {
                x: (r.x as i32 + 2) * 2,
                y: y * 4,
                cols,
                rows,
                thumb: t.thumb.as_deref(),
                title: &t.album,
                lift: 0.0,
                large: false,
            },
        );
        p.hit(Rect::new(r.x + 2, y as u16, cols, rows), Hit::Act(Act::Player));
    }
    let x = r.x as i32 + if cols > 0 { cols as i32 + 4 } else { 2 };
    let right = r.right() as i32 - 2;
    let mut end = status(p, cx, right, y, r.width >= 100);
    if t.stars > 0.0 && end - x > 60 {
        end -= 6;
        stars(p, end, y, t.stars);
        end -= 2;
    }
    if r.width >= 64 {
        end -= 13;
        controls(p, cx, end, y);
        end -= 2;
    }
    let w = (end - x).max(4) as u16;
    let name = marquee(&t.title, w, cx.song_time);
    if name.width() < t.title.width() {
        cx.moving_soon();
    }
    p.text(x, y, w, &name, ink(th.bright).bold());
    let line = if small { 0 } else { 1 };
    if !small {
        let n = p.text(x, y + 1, w, &t.artist, ink(th.accent));
        p.hit(Rect::new(x as u16, y as u16 + 1, n, 1), Hit::Act(Act::ToArtistPlaying));
        if n + 6 < w {
            p.text(x + n as i32, y + 1, w - n, &format!("  ·  {}", t.album), ink(th.dim));
            p.hit(Rect::new(x as u16 + n, y as u16 + 1, w - n, 1), Hit::Act(Act::ToPlaying));
        }
    }
    let wy = y as u16 + 1 + line;
    let wh = (y as u16 + rows).saturating_sub(wy).max(1);
    let secs = d.position();
    let (a, b) = (clock(secs), clock(d.duration()));
    let (an, bn) = (a.len().max(b.len()) as u16, b.len() as u16);
    let ty = (wy + wh / 2) as i32;
    p.right(x + an as i32, ty, an, &a, ink(th.fg));
    p.text(right - bn as i32, ty, bn, &b, ink(th.dim));
    let wx = x as u16 + an + 2;
    waveform(p, cx, Rect::new(wx, wy, (right as u16).saturating_sub(bn + 2 + wx), wh));
}
