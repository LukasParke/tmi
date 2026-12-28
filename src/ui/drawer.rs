//! Settings you can turn while you watch: for the visualizer and for the app.

use super::P;
use crate::color::{Gradient, Rgb};
use crate::config::Config;
use crate::gfx::ink;
use crate::theme::Theme;
use crate::viz::{self, Kind, PALETTES};
use ratatui::layout::Rect;
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Id {
    Visual,
    Colors,
    Custom(usize),
    More,
    Param(usize),
    Sensitivity,
    Smoothing,
    Drift,
    Glow,
    Strip,
    Reset,
    Theme,
    Accent,
    Ambient,
    Transparent,
    Artwork,
    Pixels,
    Fps,
    Mouse,
    Loudness,
    Quality,
    Report,
}

pub enum Val {
    Slide(f32, String),
    Pick(String),
    Toggle(bool),
    Colors(Gradient, String),
    Color(Rgb),
    Press,
}

pub struct Knob {
    pub id: Id,
    pub label: String,
    pub val: Val,
    pub help: &'static str,
}

fn k(id: Id, label: &str, val: Val, help: &'static str) -> Knob {
    Knob { id, label: label.into(), val, help }
}

fn slide(id: Id, label: &str, v: f32, lo: f32, hi: f32, help: &'static str) -> Knob {
    k(id, label, Val::Slide((v - lo) / (hi - lo), format!("{v:.1}")), help)
}

pub const QUALITIES: [&str; 5] = ["original", "320", "256", "192", "128"];
const ART: [&str; 5] = ["auto", "kitty", "sixel", "iterm2", "blocks"];
const DOTS: [&str; 6] = ["auto", "octant", "sextant", "quadrant", "half", "braille"];
const FPS: [u32; 5] = [30, 60, 90, 120, 144];

pub fn visual(c: &Config, th: &Theme, cover: Option<&[Rgb]>) -> Vec<Knob> {
    let v = &c.visualizer;
    let e = viz::entry(&v.kind);
    let g = viz::palette(&v.colors, &v.custom, th, cover);
    let mut out = vec![
        k(Id::Visual, "Visualizer", Val::Pick(e.title.into()), e.about),
        k(Id::Colors, "Colors", Val::Colors(g, v.colors.clone()), "“theme” follows your desktop, “cover” the album"),
    ];
    if v.colors == "custom" {
        for (i, h) in v.custom.iter().enumerate() {
            let c = Rgb::parse(h).unwrap_or(th.accent);
            out.push(k(
                Id::Custom(i),
                &format!("  {}", h),
                Val::Color(c),
                "← → turn the hue, type a hex value, d removes it",
            ));
        }
        if v.custom.len() < 6 {
            out.push(k(Id::More, "  Add a color", Val::Press, ""));
        }
    }
    let set = v.each.get(e.name);
    for (i, p) in e.params.iter().enumerate() {
        let now = set.and_then(|s| s.get(p.key));
        let val = match p.kind {
            Kind::Range(lo, hi, step, def) => {
                let x = now
                    .and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64)))
                    .map_or(def, |v| v as f32)
                    .clamp(lo, hi);
                Val::Slide(
                    (x - lo) / (hi - lo),
                    if step >= 1.0 {
                        format!("{x:.0}")
                    } else if step < 0.1 {
                        format!("{x:.2}")
                    } else {
                        format!("{x:.1}")
                    },
                )
            }
            Kind::Choice(all) => {
                Val::Pick(all.iter().find(|a| now.and_then(|v| v.as_str()) == Some(a)).unwrap_or(&all[0]).to_string())
            }
            Kind::Toggle(def) => Val::Toggle(now.and_then(|v| v.as_bool()).unwrap_or(def)),
        };
        out.push(k(Id::Param(i), p.label, val, ""));
    }
    out.extend([
        slide(Id::Sensitivity, "Sensitivity", v.sensitivity, 0.3, 2.5, "How strongly it reacts"),
        slide(Id::Smoothing, "Smoothness", v.smoothing, 0.0, 1.0, "Nervous on the left, syrup on the right"),
        slide(Id::Glow, "Glow", v.glow, 0.0, 1.0, "Light that spills over the edges"),
        slide(Id::Drift, "Color drift", v.drift, 0.0, 1.0, "Colors wander through the palette"),
        k(Id::Strip, "Above the player", Val::Toggle(v.strip), "Show it on every page"),
        k(Id::Reset, "Back to the defaults", Val::Press, ""),
    ]);
    out
}

pub fn app(c: &Config, th: &Theme) -> Vec<Knob> {
    let quality = if c.quality == "original" { "original file".into() } else { format!("{} kbps MP3", c.quality) };
    vec![
        k(
            Id::Theme,
            "Theme",
            Val::Pick(if c.theme == "auto" { format!("auto ({})", th.name) } else { c.theme.clone() }),
            "auto follows Omarchy, or else the terminal's own colors",
        ),
        k(Id::Accent, "Accent", Val::Pick(c.accent.clone()), "“cover” takes it from the album that plays"),
        k(Id::Ambient, "Ambient light", Val::Toggle(c.ambient), "The page glows in the colors of the cover"),
        k(Id::Transparent, "Terminal background", Val::Toggle(c.transparent), "Let its opacity and blur show through"),
        k(Id::Artwork, "Covers", Val::Pick(c.artwork.clone()), "Takes effect the next time tmi starts"),
        k(Id::Pixels, "Drawing with", Val::Pick(c.pixels.clone()), "Try another one if you see boxes or gaps"),
        k(Id::Fps, "Frames a second", Val::Pick(c.fps.to_string()), "At most. Nothing is drawn while nothing moves"),
        k(Id::Mouse, "Mouse", Val::Toggle(c.mouse), "Off lets the terminal select text"),
        k(Id::Quality, "Quality", Val::Pick(quality), "Anything but the original is converted by Plex"),
        k(Id::Loudness, "Even loudness", Val::Toggle(c.loudness), "Uses the loudness Plex measured"),
        k(Id::Report, "Tell Plex what plays", Val::Toggle(c.report), "Keeps play counts and history up to date"),
    ]
}

fn step<'a>(all: &[&'a str], now: &str, by: i32) -> &'a str {
    let i = all.iter().position(|a| *a == now).unwrap_or(0) as i32;
    all[(i + by).rem_euclid(all.len() as i32) as usize]
}

/// Turn a knob. `by` is -1 or 1.
pub fn turn(c: &mut Config, id: Id, by: i32) {
    let v = &mut c.visualizer;
    let nudge =
        |x: f32, by: i32, lo: f32, hi: f32, step: f32| (((x + by as f32 * step) / step).round() * step).clamp(lo, hi);
    match id {
        Id::Visual => {
            let names: Vec<&str> = viz::ALL.iter().map(|e| e.name).collect();
            v.kind = step(&names, &v.kind, by).into();
        }
        Id::Colors => v.colors = step(PALETTES, &v.colors, by).into(),
        Id::Custom(i) => {
            if let Some(h) = v.custom.get_mut(i) {
                let [l, a, b] = Rgb::parse(h).unwrap_or(Rgb::hex(0x7aa2f7)).oklab();
                // A grey has no hue to turn; give it some colour first.
                let (r, t) = (a.hypot(b).max(0.11), b.atan2(a) + by as f32 * 0.13);
                let [r, g, b] = Rgb::from_oklab([l.clamp(0.35, 0.9), r * t.cos(), r * t.sin()]).to_u8();
                *h = format!("#{r:02x}{g:02x}{b:02x}");
            }
        }
        Id::More => {
            let last = v.custom.last().cloned().unwrap_or("#7aa2f7".into());
            v.custom.push(last);
            let i = v.custom.len() - 1;
            for _ in 0..6 {
                turn(c, Id::Custom(i), 1);
            }
        }
        Id::Param(i) => {
            let e = viz::entry(&v.kind);
            let Some(p) = e.params.get(i) else { return };
            let set = v.each.entry(e.name.into()).or_default();
            let now = set.get(p.key);
            let new = match p.kind {
                Kind::Range(lo, hi, st, def) => {
                    let x =
                        now.and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64))).map_or(def, |v| v as f32);
                    let x = nudge(x, by, lo, hi, st) as f64;
                    toml::Value::Float((x * 1000.0).round() / 1000.0)
                }
                Kind::Choice(all) => {
                    toml::Value::String(step(all, now.and_then(|v| v.as_str()).unwrap_or(all[0]), by).into())
                }
                Kind::Toggle(def) => toml::Value::Boolean(!now.and_then(|v| v.as_bool()).unwrap_or(def)),
            };
            set.insert(p.key.into(), new);
        }
        Id::Sensitivity => v.sensitivity = nudge(v.sensitivity, by, 0.3, 2.5, 0.1),
        Id::Smoothing => v.smoothing = nudge(v.smoothing, by, 0.0, 1.0, 0.1),
        Id::Drift => v.drift = nudge(v.drift, by, 0.0, 1.0, 0.1),
        Id::Glow => v.glow = nudge(v.glow, by, 0.0, 1.0, 0.1),
        Id::Strip => v.strip = !v.strip,
        Id::Reset => {
            v.each.remove(viz::entry(&v.kind).name);
            let d = crate::config::Visualizer::default();
            (v.sensitivity, v.smoothing, v.drift, v.glow) = (d.sensitivity, d.smoothing, d.drift, d.glow);
        }
        Id::Theme => {
            let all = crate::theme::names();
            let all: Vec<&str> = all.iter().map(String::as_str).collect();
            c.theme = step(&all, &c.theme.clone(), by).into();
        }
        Id::Accent => c.accent = step(&["theme", "cover"], &c.accent, by).into(),
        Id::Ambient => c.ambient = !c.ambient,
        Id::Transparent => c.transparent = !c.transparent,
        Id::Artwork => c.artwork = step(&ART, &c.artwork, by).into(),
        Id::Pixels => c.pixels = step(&DOTS, &c.pixels, by).into(),
        Id::Fps => {
            let i = FPS.iter().position(|f| *f >= c.fps).unwrap_or(1) as i32;
            c.fps = FPS[(i + by).rem_euclid(FPS.len() as i32) as usize];
        }
        Id::Mouse => c.mouse = !c.mouse,
        Id::Quality => c.quality = step(&QUALITIES, &c.quality, by).into(),
        Id::Loudness => c.loudness = !c.loudness,
        Id::Report => c.report = !c.report,
    }
}

/// One knob on its row.
pub fn draw(p: &mut P, r: Rect, k: &Knob, heat: f32) {
    let th = p.th;
    let (x, y) = (r.x as i32, r.y as i32);
    let on = heat > 0.5;
    let label = ink(th.dim.mix(th.bright, heat.max(0.25))).bold_if(on);
    if matches!(k.val, Val::Press) {
        p.text(x, y, r.width, &k.label, ink(th.accent.mix(th.dim, 0.5 - heat * 0.5)).bold_if(on));
        return;
    }
    let vx = x + (r.width as i32 * 46 / 100).max(14);
    let room = (r.right() as i32 - vx - 1).max(4) as u16;
    p.text(x, y, (vx - x - 1) as u16, &k.label, label);
    let arrows = |p: &mut P, s: &str| {
        let n = p.text(vx + 2, y, room.saturating_sub(4), s, ink(th.fg.mix(th.bright, heat)).bold_if(on)) as i32;
        let c = ink(th.accent.mix(th.bg, 1.0 - heat * 0.9));
        p.text(vx, y, 1, "‹", c);
        p.text(vx + n + 3, y, 1, "›", c);
    };
    match &k.val {
        Val::Slide(t, s) => {
            let w = room.saturating_sub(6).max(4);
            let mut cv = crate::gfx::canvas::Canvas::new(w, 1);
            let g = th.sweep();
            let end = t * (cv.w as f32 - 3.0) + 1.5;
            cv.line((0.0, 2.0), (cv.w as f32, 2.0), 1.0, th.faint, 1.0);
            for i in 0..end as i32 {
                let c = g.at(i as f32 / cv.w as f32);
                cv.put(i, 1, c, 1.0);
                cv.put(i, 2, c, 1.0);
            }
            let knob = th.accent.mix(th.bright, 0.4 + heat * 0.6);
            for (dx, dy) in
                [(0, 0), (1, 0), (-1, 1), (0, 1), (1, 1), (2, 1), (-1, 2), (0, 2), (1, 2), (2, 2), (0, 3), (1, 3)]
            {
                cv.put(end as i32 + dx, dy, knob, 1.0);
            }
            cv.draw(p.buf, Rect::new(vx as u16, y as u16, w, 1), p.pixels, th.bg, p.alpha);
            p.right(r.right() as i32 - 1, y, 5, s, ink(th.dim.mix(th.bright, heat)));
        }
        Val::Pick(s) => arrows(p, s),
        Val::Toggle(b) => {
            let (c, s) = if *b { (th.accent, "●") } else { (th.faint, "●") };
            // A small switch: the dot sits left or right.
            p.shade(Rect::new(vx as u16, y as u16, 4, 1), |_, _| (c, if *b { 0.35 } else { 0.5 }));
            p.text(
                vx + if *b { 2 } else { 1 },
                y,
                1,
                s,
                ink(if *b { th.accent.mix(th.bright, heat * 0.5) } else { th.dim }),
            );
            p.text(vx + 6, y, 4, if *b { "on" } else { "off" }, ink(th.dim));
        }
        Val::Colors(g, name) => {
            let n = name.width() as u16 + 5;
            arrows(p, name);
            let w = room.saturating_sub(n + 1);
            if w >= 4 {
                p.shade(Rect::new((vx + n as i32) as u16 + 1, y as u16, w, 1), |i, _| {
                    (g.at(i as f32 / (w - 1).max(1) as f32), 1.0)
                });
            }
        }
        Val::Color(c) => p.shade(Rect::new(vx as u16, y as u16, room, 1), |_, _| (*c, 1.0)),
        Val::Press => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_knob_turns_both_ways_and_comes_back() {
        let th = Theme::default();
        let mut c = Config::default();
        c.visualizer.colors = "custom".into();
        for e in viz::ALL {
            c.visualizer.kind = e.name.into();
            for knob in visual(&c, &th, None).into_iter().chain(app(&c, &th)) {
                if matches!(knob.id, Id::Custom(_) | Id::More | Id::Reset | Id::Visual) {
                    continue;
                }
                let before = c.clone();
                turn(&mut c, knob.id, 1);
                assert_ne!(c, before, "{:?} of {} is stuck", knob.id, e.name);
                turn(&mut c, knob.id, -1);
                c = before;
            }
        }
        turn(&mut c, Id::More, 1);
        assert_eq!(c.visualizer.custom.len(), 4);
        turn(&mut c, Id::Custom(3), 1);
        assert!(Rgb::parse(&c.visualizer.custom[3]).is_some());
    }
}
