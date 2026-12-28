//! The visualizers, their settings and their colours.

mod bars;
mod fields;
mod flame;
mod lines;
mod particles;
mod round;
mod terrain;

use crate::audio::analysis::Analyzer;
use crate::color::{Gradient, Rgb};
use crate::config;
use crate::gfx::art::Picture;
use crate::gfx::canvas::Canvas;
use crate::theme::Theme;
use std::collections::BTreeMap;
use std::sync::Arc;

pub enum Kind {
    /// lowest, highest, step, default
    Range(f32, f32, f32, f32),
    Choice(&'static [&'static str]),
    Toggle(bool),
}

pub struct Param {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: Kind,
}

const fn range(key: &'static str, label: &'static str, lo: f32, hi: f32, step: f32, def: f32) -> Param {
    Param { key, label, kind: Kind::Range(lo, hi, step, def) }
}
const fn choice(key: &'static str, label: &'static str, all: &'static [&'static str]) -> Param {
    Param { key, label, kind: Kind::Choice(all) }
}
const fn toggle(key: &'static str, label: &'static str, def: bool) -> Param {
    Param { key, label, kind: Kind::Toggle(def) }
}

/// One visualizer's settings, with defaults for what isn't set.
pub struct Opts<'a> {
    params: &'static [Param],
    set: Option<&'a BTreeMap<String, toml::Value>>,
}

impl Opts<'_> {
    fn find(&self, key: &str) -> &'static Param {
        self.params.iter().find(|p| p.key == key).unwrap_or(&self.params[0])
    }

    pub fn f(&self, key: &str) -> f32 {
        let Kind::Range(lo, hi, _, def) = self.find(key).kind else { return 0.0 };
        let v = self.set.and_then(|s| s.get(key)).and_then(|v| v.as_float().or(v.as_integer().map(|i| i as f64)));
        v.map_or(def, |v| (v as f32).clamp(lo, hi))
    }

    pub fn on(&self, key: &str) -> bool {
        let Kind::Toggle(def) = self.find(key).kind else { return false };
        self.set.and_then(|s| s.get(key)).and_then(|v| v.as_bool()).unwrap_or(def)
    }

    pub fn pick(&self, key: &str) -> &'static str {
        let Kind::Choice(all) = self.find(key).kind else { return "" };
        let v = self.set.and_then(|s| s.get(key)).and_then(|v| v.as_str());
        all.iter().find(|a| Some(**a) == v).unwrap_or(&all[0])
    }
}

/// What a visualizer sees in one frame.
pub struct Scene<'a> {
    pub an: &'a Analyzer,
    pub pal: &'a Gradient,
    pub th: &'a Theme,
    pub cover: Option<&'a Picture>,
    pub dt: f32,
    pub drift: f32,
}

impl Scene<'_> {
    /// A colour of the palette, moving through it when the user wants drift.
    #[inline]
    pub fn color(&self, t: f32) -> Rgb {
        if self.drift > 0.0 { self.pal.cycle(t * 0.5 + self.drift * self.an.time * 0.12) } else { self.pal.at(t) }
    }

    /// The colour of highlights: towards white on dark, towards black on light.
    pub fn hot(&self, c: Rgb, k: f32) -> Rgb {
        c.mix(if self.th.dark { Rgb::WHITE } else { Rgb::BLACK }, k)
    }
}

pub trait Visual: Send {
    fn draw(&mut self, cv: &mut Canvas, s: &Scene, o: &Opts);
    /// Still moving although the sound has stopped.
    fn restless(&self) -> bool {
        false
    }
}

pub struct Entry {
    pub name: &'static str,
    pub title: &'static str,
    pub about: &'static str,
    /// Reads well in a strip a few rows tall.
    pub wide: bool,
    /// Trails and full-field pictures bring their own light.
    bloom: f32,
    pub params: &'static [Param],
    make: fn() -> Box<dyn Visual>,
}

pub static ALL: &[Entry] = &[
    Entry {
        name: "bars",
        title: "Bars",
        about: "The spectrum, low to high",
        wide: true,
        bloom: 0.8,
        params: &[
            choice("layout", "Layout", &["rise", "mirror", "hang", "split"]),
            choice("shape", "Shape", &["round", "solid", "blocks", "line"]),
            choice("paint", "Color by", &["height", "pitch"]),
            range("width", "Width", 1.0, 10.0, 1.0, 3.0),
            range("gap", "Gap", 0.0, 5.0, 1.0, 1.0),
            toggle("peaks", "Peaks", true),
            toggle("reflection", "Reflection", true),
            toggle("stereo", "Stereo", false),
        ],
        make: || Box::new(bars::Bars),
    },
    Entry {
        name: "wave",
        title: "Wave",
        about: "The sound itself, held still",
        wide: true,
        bloom: 1.0,
        params: &[
            choice("style", "Style", &["ribbon", "line", "fill"]),
            range("echoes", "Echoes", 0.0, 12.0, 1.0, 6.0),
            range("thickness", "Thickness", 1.0, 5.0, 0.5, 1.5),
            range("height", "Height", 0.2, 1.5, 0.1, 0.9),
            toggle("stereo", "Stereo", false),
        ],
        make: || Box::<lines::Wave>::default(),
    },
    Entry {
        name: "ridges",
        title: "Ridges",
        about: "Mountains of sound, line behind line",
        wide: false,
        bloom: 0.5,
        params: &[
            range("lines", "Lines", 8.0, 48.0, 2.0, 24.0),
            range("height", "Height", 0.2, 2.0, 0.1, 1.0),
            range("speed", "Speed", 0.2, 3.0, 0.1, 1.0),
            toggle("center", "Centered", true),
            toggle("depth", "Fade with depth", true),
        ],
        make: || Box::<lines::Ridges>::default(),
    },
    Entry {
        name: "halo",
        title: "Halo",
        about: "The spectrum bent into a ring",
        wide: false,
        bloom: 1.1,
        params: &[
            range("size", "Size", 0.2, 0.9, 0.05, 0.5),
            range("rays", "Rays", 24.0, 240.0, 8.0, 120.0),
            range("length", "Length", 0.2, 1.5, 0.1, 0.8),
            range("spin", "Spin", -2.0, 2.0, 0.1, 0.3),
            toggle("inside", "Inner rays", true),
            toggle("cover", "Cover inside", true),
        ],
        make: || Box::<round::Halo>::default(),
    },
    Entry {
        name: "vinyl",
        title: "Vinyl",
        about: "The record, spinning",
        wide: false,
        bloom: 0.3,
        params: &[
            range("size", "Size", 0.4, 1.0, 0.05, 0.9),
            range("rpm", "Speed (rpm)", 0.0, 78.0, 3.0, 33.0),
            range("label", "Label size", 0.2, 0.9, 0.05, 0.45),
            toggle("ring", "Sound ring", true),
        ],
        make: || Box::<round::Vinyl>::default(),
    },
    Entry {
        name: "aurora",
        title: "Aurora",
        about: "Curtains of light over a night sky",
        wide: true,
        bloom: 0.0,
        params: &[
            range("curtains", "Curtains", 1.0, 5.0, 1.0, 3.0),
            range("speed", "Speed", 0.1, 3.0, 0.1, 1.0),
            range("height", "Height", 0.3, 1.5, 0.1, 0.9),
            toggle("stars", "Stars", true),
        ],
        make: || Box::new(fields::Aurora),
    },
    Entry {
        name: "terrain",
        title: "Terrain",
        about: "A drive into the sunset",
        wide: false,
        bloom: 0.6,
        params: &[
            range("height", "Hills", 0.0, 2.0, 0.1, 1.0),
            range("speed", "Speed", 0.2, 3.0, 0.1, 1.0),
            toggle("sun", "Sun", true),
            toggle("stars", "Stars", true),
        ],
        make: || Box::<terrain::Terrain>::default(),
    },
    Entry {
        name: "kaleido",
        title: "Kaleidoscope",
        about: "Folded light",
        wide: true,
        bloom: 0.0,
        params: &[
            range("folds", "Folds", 2.0, 16.0, 1.0, 6.0),
            range("zoom", "Zoom", 0.3, 3.0, 0.1, 1.0),
            range("speed", "Speed", 0.1, 3.0, 0.1, 1.0),
            range("contrast", "Contrast", 0.2, 2.0, 0.1, 1.0),
        ],
        make: || Box::new(fields::Kaleido),
    },
    Entry {
        name: "lava",
        title: "Lava",
        about: "Slow blobs that swell with the beat",
        wide: true,
        bloom: 0.6,
        params: &[
            range("blobs", "Blobs", 3.0, 14.0, 1.0, 8.0),
            range("size", "Size", 0.4, 2.0, 0.1, 1.0),
            range("speed", "Speed", 0.1, 3.0, 0.1, 0.8),
            toggle("outline", "Outline only", false),
        ],
        make: || Box::new(fields::Lava),
    },
    Entry {
        name: "warp",
        title: "Warp",
        about: "Stars that rush past with the music",
        wide: false,
        bloom: 0.8,
        params: &[
            range("stars", "Stars", 60.0, 800.0, 20.0, 320.0),
            range("speed", "Speed", 0.2, 3.0, 0.1, 1.0),
            range("twist", "Twist", -2.0, 2.0, 0.1, 0.4),
            range("trail", "Trails", 0.0, 2.0, 0.1, 1.0),
        ],
        make: || Box::<particles::Warp>::default(),
    },
    Entry {
        name: "rain",
        title: "Rain",
        about: "Every note is a drop",
        wide: true,
        bloom: 0.7,
        params: &[
            range("density", "Density", 0.2, 3.0, 0.1, 1.0),
            range("speed", "Speed", 0.2, 3.0, 0.1, 1.0),
            range("length", "Length", 0.2, 3.0, 0.1, 1.0),
            toggle("splash", "Splashes", true),
        ],
        make: || Box::<particles::Rain>::default(),
    },
    Entry {
        name: "flame",
        title: "Flame",
        about: "Fire, fed by the spectrum",
        wide: true,
        bloom: 0.35,
        params: &[
            range("height", "Height", 0.3, 2.0, 0.1, 1.0),
            range("wind", "Wind", -2.0, 2.0, 0.2, 0.0),
            toggle("sparks", "Sparks", true),
        ],
        make: || Box::<flame::Flame>::default(),
    },
    Entry {
        name: "spectrogram",
        title: "Spectrogram",
        about: "Everything you heard, as a map",
        wide: true,
        bloom: 0.0,
        params: &[
            range("speed", "Speed", 0.2, 4.0, 0.2, 1.0),
            range("contrast", "Contrast", 0.4, 2.5, 0.1, 1.2),
            toggle("mirror", "Mirror", false),
        ],
        make: || Box::new(lines::Spectrogram),
    },
    Entry {
        name: "scope",
        title: "Scope",
        about: "Left against right, on phosphor",
        wide: false,
        bloom: 0.9,
        params: &[
            range("persistence", "Afterglow", 0.0, 1.0, 0.05, 0.6),
            range("size", "Size", 0.3, 1.5, 0.1, 0.9),
            toggle("grid", "Grid", true),
        ],
        make: || Box::<round::Scope>::default(),
    },
    Entry {
        name: "meters",
        title: "Meters",
        about: "Two needles, like the old deck",
        wide: true,
        bloom: 0.5,
        params: &[
            choice("style", "Style", &["needle", "led"]),
            range("inertia", "Inertia", 0.0, 1.0, 0.1, 0.5),
            toggle("peak", "Hold peaks", true),
        ],
        make: || Box::<round::Meters>::default(),
    },
];

pub fn entry(name: &str) -> &'static Entry {
    ALL.iter().find(|e| e.name == name).unwrap_or(&ALL[0])
}

/// The names of the palettes, in the order they are offered.
pub const PALETTES: &[&str] = &[
    "theme", "cover", "sunset", "ocean", "fire", "borealis", "neon", "candy", "forest", "ice", "rainbow", "mono",
    "custom",
];

/// Colours from quiet to loud.
pub fn palette(name: &str, custom: &[String], th: &Theme, cover: Option<&[Rgb]>) -> Gradient {
    let hex = |v: &[u32]| v.iter().map(|h| Rgb::hex(*h)).collect::<Vec<_>>();
    let mut stops = match name {
        "cover" if cover.is_some_and(|c| c.len() > 1) => {
            // Cover colours can be murky. Keep their hue and give them light.
            let mut c: Vec<Rgb> = cover.unwrap_or_default().to_vec();
            c.sort_by(|a, b| b.chroma().total_cmp(&a.chroma()));
            c.truncate(4);
            c.sort_by(|a, b| a.oklab()[0].total_cmp(&b.oklab()[0]));
            c.iter()
                .enumerate()
                .map(|(i, c)| {
                    let [l, a, b] = c.oklab();
                    let want = 0.52 + i as f32 * 0.11;
                    Rgb::from_oklab([l.max(want).min(0.92), a * 1.15, b * 1.15])
                })
                .collect()
        }
        "sunset" => hex(&[0x5b2a86, 0xc2347a, 0xff6b5e, 0xffb35c, 0xffe9a8]),
        "ocean" => hex(&[0x14508c, 0x1b8dc4, 0x2fd0d6, 0xa8f5e2]),
        "fire" => hex(&[0x7a1206, 0xd93a0b, 0xff8b1f, 0xffd45e, 0xfff6d0]),
        "borealis" => hex(&[0x1f8f6d, 0x3be8a0, 0x4fc3e8, 0x9b6bf2, 0xe05fc4]),
        "neon" => hex(&[0x00e5ff, 0x4d6bff, 0xb14dff, 0xff2fd0]),
        "candy" => hex(&[0xff7eb6, 0xffb3a7, 0xffe29a, 0xa7f0ba, 0x8fd3ff]),
        "forest" => hex(&[0x2e6b3f, 0x5fae55, 0xb7d968, 0xf3f0a8]),
        "ice" => hex(&[0x5a7fb5, 0x8fc1e8, 0xcfeafa, 0xffffff]),
        "rainbow" => hex(&[0xff5d6c, 0xff9e4f, 0xffe066, 0x5fe38b, 0x4fc3ff, 0x8d7bff, 0xf07bdc]),
        "mono" => vec![th.dim, th.fg, th.bright],
        "custom" => {
            let c: Vec<Rgb> = custom.iter().filter_map(|c| Rgb::parse(c)).collect();
            if c.is_empty() { vec![th.accent] } else { c }
        }
        _ => {
            // From the accent around the wheel towards yellow: louder is hotter.
            let wheel = [th.blue, th.magenta, th.red, th.orange, th.yellow, th.green, th.cyan];
            let near =
                (0..7).min_by(|a, b| wheel[*a].dist(th.accent).total_cmp(&wheel[*b].dist(th.accent))).unwrap_or(0);
            let mut stops = vec![th.accent];
            match near {
                0 => stops.extend([th.magenta, th.red, th.orange]),
                1 => stops.extend([th.red, th.orange, th.yellow]),
                2 => stops.extend([th.orange, th.yellow]),
                3 | 4 => stops = vec![th.red, th.accent, th.yellow.mix(th.bright, 0.3)],
                5 => stops.extend([th.green.blend(th.yellow, 0.5), th.yellow]),
                _ => stops.extend([th.green, th.yellow]),
            }
            // A theme without colours still gets a range from dark to light.
            if stops.iter().all(|c| c.dist(th.accent) < 0.004) {
                stops = vec![th.accent.mix(th.bg, 0.45), th.accent, th.bright];
            }
            stops
        }
    };
    if !th.dark {
        for c in &mut stops {
            *c = c.readable_on(th.bg, 0.28);
        }
    }
    if stops.len() == 1 {
        let c = stops[0];
        stops = vec![c.mix(th.bg, 0.35), c, c.mix(th.bright, 0.4)];
    }
    Gradient::new(&stops)
}

/// Runs one visualizer and carries colour changes over smoothly.
pub struct Stage {
    current: &'static Entry,
    visual: Box<dyn Visual>,
    cv: Canvas,
    pal: Option<Gradient>,
    target: Option<Gradient>,
    /// Fades in after a change.
    entrance: f32,
    /// How bright it is: down when nothing plays.
    awake: f32,
    settled: bool,
}

impl Stage {
    pub fn new() -> Self {
        Self {
            current: &ALL[0],
            visual: (ALL[0].make)(),
            cv: Canvas::default(),
            pal: None,
            target: None,
            entrance: 1.0,
            awake: 0.0,
            settled: true,
        }
    }

    pub fn restless(&self) -> bool {
        self.entrance < 1.0 || !self.settled || self.visual.restless() || self.pal != self.target
    }

    pub fn frame(
        &mut self,
        size: (u16, u16),
        strip: bool,
        playing: bool,
        cfg: &config::Visualizer,
        an: &Analyzer,
        th: &Theme,
        cover: Option<&Arc<Picture>>,
        dt: f32,
        tall: f32,
    ) -> (&Canvas, f32) {
        let mut want = entry(&cfg.kind);
        if strip && !want.wide {
            want = entry("bars");
        }
        if want.name != self.current.name {
            self.current = want;
            self.visual = (want.make)();
            self.entrance = 0.0;
        }
        self.entrance = (self.entrance + dt * 2.5).min(1.0);
        let goal = palette(&cfg.colors, &cfg.custom, th, cover.map(|c| c.palette.as_slice()));
        let next = match &self.pal {
            Some(p) if *p != goal => {
                let mixed = p.lerp(&goal, (dt * 5.0).min(1.0));
                // Close enough: rounding would otherwise keep it moving for ever.
                if (0..8).all(|i| mixed.at(i as f32 / 7.0).dist(goal.at(i as f32 / 7.0)) < 0.000_1) {
                    goal.clone()
                } else {
                    mixed
                }
            }
            Some(p) => p.clone(),
            None => goal.clone(),
        };
        self.target = Some(goal);
        self.cv.reset(size.0, size.1);
        self.cv.tall = tall;
        let scene = Scene { an, pal: &next, th, cover: cover.map(|c| c.as_ref()), dt, drift: cfg.drift };
        let opts = Opts { params: want.params, set: cfg.each.get(want.name) };
        if size.0 > 0 && size.1 > 0 {
            self.visual.draw(&mut self.cv, &scene, &opts);
            let r = (self.cv.h / 40).clamp(1, 5);
            self.cv.bloom(cfg.glow * want.bloom * if th.dark { 1.3 } else { 0.7 }, r);
        }
        self.pal = Some(next);
        // Between songs the lights go down; along the page they go out.
        let to = if playing {
            1.0
        } else if strip {
            0.0
        } else {
            0.45
        };
        self.awake += (to - self.awake) * (1.0 - (-dt * if playing { 9.0 } else { 2.2 }).exp());
        if (to - self.awake).abs() < 0.01 {
            self.awake = to;
        }
        self.settled = self.awake == to;
        (&self.cv, self.entrance * self.awake)
    }
}

/// Small, fast and good enough for sparks and stars.
pub(crate) struct Dice(pub u32);

impl Dice {
    pub fn roll(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// A fixed random number for a place.
pub(crate) fn grain(x: i32, y: i32) -> f32 {
    let n = (x.wrapping_mul(374_761_393)).wrapping_add(y.wrapping_mul(668_265_263)) as u32;
    let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) >> 8) as f32 / (1u32 << 24) as f32
}

/// Smooth noise around 0, for things that wander.
pub(crate) fn noise(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (sx, sy) = (s(fx), s(fy));
    let g = |dx: i32, dy: i32| grain(ix as i32 + dx, iy as i32 + dy);
    let a = g(0, 0) + (g(1, 0) - g(0, 0)) * sx;
    let b = g(0, 1) + (g(1, 1) - g(0, 1)) * sx;
    (a + (b - a) * sy) * 2.0 - 1.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every visualizer at sizes from nothing to large, with sound and silence.
    #[test]
    fn all_of_them_survive_any_size() {
        let mut an = Analyzer::new();
        for (i, s) in an.sound.iter_mut().enumerate() {
            let t = i as f32 / 48_000.0;
            *s = [(t * 440.0 * std::f32::consts::TAU).sin() * 0.5, (t * 90.0 * std::f32::consts::TAU).sin() * 0.7];
        }
        let th = Theme::default();
        for e in ALL {
            let mut cfg = config::Visualizer { kind: e.name.into(), ..Default::default() };
            let mut stage = Stage::new();
            for size in [(0, 0), (1, 1), (2, 1), (7, 3), (160, 5), (90, 40), (90, 40), (300, 90)] {
                for _ in 0..4 {
                    an.update(48_000.0, 0.03);
                    stage.frame(size, false, true, &cfg, &an, &th, None, 0.03, 1.2);
                }
            }
            assert!(stage.cv.px.iter().any(|p| p.a > 0.05), "{} drew nothing", e.name);
            assert!(stage.cv.px.iter().all(|p| p.a.is_finite() && p.a > -0.01), "{} made nonsense", e.name);
            // The ends of every setting.
            for hi in [false, true] {
                let set = cfg.each.entry(e.name.into()).or_default();
                for p in e.params {
                    set.insert(
                        p.key.into(),
                        match p.kind {
                            Kind::Range(a, b, ..) => toml::Value::Float(if hi { b } else { a } as f64),
                            Kind::Choice(all) => toml::Value::String(all[if hi { all.len() - 1 } else { 0 }].into()),
                            Kind::Toggle(_) => toml::Value::Boolean(hi),
                        },
                    );
                }
                stage.frame((60, 20), false, true, &cfg, &an, &th, None, 0.03, 1.2);
                stage.frame((60, 4), false, true, &cfg, &an, &th, None, 0.03, 1.2);
            }
        }
    }

    #[test]
    fn every_palette_is_a_gradient() {
        for th in crate::theme::builtin::names().filter_map(crate::theme::builtin::get) {
            for p in PALETTES {
                let g = palette(p, &["#ff0000".into()], &th, Some(&[th.red, th.blue, th.bg]));
                assert!(g.at(0.0).dist(g.at(1.0)) > 0.0005, "{p} is flat in {}", th.name);
            }
        }
    }
}
