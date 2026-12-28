//! A tiny offline synthesiser: enough drums, bass, chords and melody to give
//! a spectrum analyser something honest to look at.

use std::f32::consts::{PI, TAU};

pub const RATE: u32 = 44_100;
const SR: f32 = RATE as f32;

#[derive(Clone)]
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    pub fn f(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    pub fn n(&mut self) -> f32 {
        self.f() * 2.0 - 1.0
    }
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[(self.next() >> 20) as usize % items.len()]
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Style {
    Synthwave,
    Ambient,
    House,
    Keys,
    Breaks,
    Lofi,
    Chip,
    Strings,
}

struct Low {
    z1: f32,
    z2: f32,
}
impl Low {
    fn new() -> Self {
        Self { z1: 0.0, z2: 0.0 }
    }
    /// Two cascaded one-pole low-passes: soft, stable and cheap.
    fn run(&mut self, x: f32, hz: f32) -> f32 {
        let a = 1.0 - (-TAU * hz / SR).exp();
        self.z1 += a * (x - self.z1);
        self.z2 += a * (self.z1 - self.z2);
        self.z2
    }
}

fn hz(midi: f32) -> f32 {
    440.0 * 2f32.powf((midi - 69.0) / 12.0)
}
fn saw(p: f32) -> f32 {
    2.0 * (p - p.floor()) - 1.0
}

struct Mix {
    l: Vec<f32>,
    r: Vec<f32>,
}
impl Mix {
    fn new(n: usize) -> Self {
        Self { l: vec![0.0; n], r: vec![0.0; n] }
    }
    fn add(&mut self, i: usize, v: f32, pan: f32) {
        if i < self.l.len() {
            let a = (pan + 1.0) * PI / 4.0;
            self.l[i] += v * a.cos();
            self.r[i] += v * a.sin();
        }
    }
}

fn kick(m: &mut Mix, at: usize, gain: f32) {
    let mut p = 0.0;
    for i in 0..(SR * 0.42) as usize {
        let t = i as f32 / SR;
        p += (46.0 + 150.0 * (-t * 34.0).exp()) / SR;
        let v = (p * TAU).sin() * (-t * 8.5).exp() + (1.0 - t * 400.0).max(0.0) * 0.4;
        m.add(at + i, v * gain, 0.0);
    }
}
fn snare(m: &mut Mix, at: usize, gain: f32, rng: &mut Rng) {
    let mut lp = Low::new();
    for i in 0..(SR * 0.26) as usize {
        let t = i as f32 / SR;
        let n = rng.n();
        let hp = n - lp.run(n, 1500.0);
        let v = hp * (-t * 17.0).exp() * 0.8 + (t * 188.0 * TAU).sin() * (-t * 26.0).exp() * 0.6;
        m.add(at + i, v * gain, 0.04);
    }
}
fn hat(m: &mut Mix, at: usize, gain: f32, open: bool, pan: f32, rng: &mut Rng) {
    let mut lp = Low::new();
    let (len, k) = if open { (0.26, 14.0) } else { (0.07, 70.0) };
    for i in 0..(SR * len) as usize {
        let t = i as f32 / SR;
        let n = rng.n();
        let v = (n - lp.run(n, 7500.0)) * (-t * k).exp();
        m.add(at + i, v * gain, pan);
    }
}

/// One note, from attack to release, with a filter that opens and closes.
#[allow(clippy::too_many_arguments)]
fn tone(m: &mut Mix, at: usize, dur: f32, note: f32, gain: f32, pan: f32, voice: Voice, rng: &mut Rng) {
    let f = hz(note);
    let (att, rel) = match voice {
        Voice::Pad => (0.7, 1.4),
        Voice::Strings => (0.35, 0.9),
        Voice::Bass => (0.004, 0.06),
        Voice::Lead => (0.02, 0.25),
        _ => (0.003, 0.35),
    };
    let n = ((dur + rel) * SR) as usize;
    let mut lp = [Low::new(), Low::new()];
    let mut ph: [f32; 5] = std::array::from_fn(|_| rng.f());
    let det = [0.0, 0.0061, -0.0057, 0.0113, -0.0121];
    for i in 0..n {
        let t = i as f32 / SR;
        let env = (t / att).min(1.0) * if t > dur { (1.0 - (t - dur) / rel).max(0.0).powi(2) } else { 1.0 };
        let (l, r) = match voice {
            Voice::Pad | Voice::Strings => {
                let (mut a, mut b) = (0.0, 0.0);
                for k in 0..5 {
                    ph[k] += f * (1.0 + det[k]) / SR;
                    let s = saw(ph[k]);
                    if k % 2 == 0 { a += s } else { b += s }
                }
                let cut = if voice == Voice::Pad { 700.0 + 650.0 * (t * 0.7 + note).sin() } else { 2300.0 };
                (lp[0].run(a * 0.4 + b * 0.12, cut), lp[1].run(b * 0.55 + a * 0.1, cut))
            }
            Voice::Bass => {
                ph[0] += f / SR;
                ph[1] += f * 0.5 / SR;
                let s = lp[0].run(saw(ph[0]), 180.0 + 1500.0 * (-t * 9.0).exp());
                let v = s * 0.9 + (ph[1] * TAU).sin() * 0.5;
                (v, v)
            }
            Voice::Pluck => {
                ph[0] += f / SR;
                ph[1] += f * 1.004 / SR;
                let s = saw(ph[0]) + saw(ph[1]);
                let v = lp[0].run(s * 0.5, 350.0 + 5200.0 * (-t * 11.0).exp()) * (-t * 5.0).exp();
                (v, v)
            }
            Voice::Keys => {
                ph[0] += f / SR;
                let md = (ph[0] * TAU * 2.0).sin() * 1.6 * (-t * 4.0).exp()
                    + (ph[0] * TAU * 7.0).sin() * 0.35 * (-t * 18.0).exp();
                let v = (ph[0] * TAU + md).sin() * (-t * 1.7).exp();
                (v, v)
            }
            Voice::Lead => {
                ph[0] += f * (1.0 + 0.006 * (t * 5.3 * TAU).sin() * (t * 2.0).min(1.0)) / SR;
                let v = lp[0].run((saw(ph[0]) + saw(ph[0] + 0.32 + 0.1 * (t * 3.0).sin())) * 0.5, 2600.0);
                (v, v)
            }
            Voice::Square => {
                ph[0] += f / SR;
                let v = if ph[0].fract() < 0.25 { 0.6 } else { -0.6 };
                let v = v * (-t * 3.0).exp();
                (v, v)
            }
        };
        let g = env * gain;
        let a = (pan + 1.0) * PI / 4.0;
        if at + i < m.l.len() {
            m.l[at + i] += l * g * a.cos() * 1.3;
            m.r[at + i] += r * g * a.sin() * 1.3;
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Voice {
    Pad,
    Strings,
    Bass,
    Pluck,
    Keys,
    Lead,
    Square,
}

fn echo(m: &mut Mix, secs: f32, fb: f32, wet: f32) {
    let d = (secs * SR) as usize;
    let (mut a, mut b) = (vec![0.0f32; d], vec![0.0f32; d]);
    for i in 0..m.l.len() {
        let k = i % d;
        let (x, y) = (a[k], b[k]);
        a[k] = m.l[i] + y * fb;
        b[k] = m.r[i] * 0.5 + x * fb;
        m.l[i] += x * wet;
        m.r[i] += y * wet;
    }
}
fn reverb(m: &mut Mix, wet: f32) {
    let combs = [1557usize, 1617, 1491, 1422, 1277, 1356];
    let mut lines: Vec<(Vec<f32>, f32)> = combs.iter().map(|c| (vec![0.0; *c], 0.0)).collect();
    let mut all = [vec![0.0f32; 556], vec![0.0f32; 441]];
    for i in 0..m.l.len() {
        let x = (m.l[i] + m.r[i]) * 0.12;
        let mut out = [0.0f32; 2];
        for (n, (line, lp)) in lines.iter_mut().enumerate() {
            let k = i % line.len();
            let y = line[k];
            *lp = y * 0.75 + *lp * 0.25;
            line[k] = x + *lp * 0.86;
            out[n % 2] += y;
        }
        for (n, buf) in all.iter_mut().enumerate() {
            let k = i % buf.len();
            let y = buf[k];
            buf[k] = out[n] + y * 0.5;
            out[n] = y - out[n] * 0.5;
        }
        m.l[i] += out[0] * wet;
        m.r[i] += out[1] * wet;
    }
}

/// Render a whole track to interleaved 16-bit stereo.
pub fn render(style: Style, seed: u64, secs: f32) -> Vec<i16> {
    let mut rng = Rng::new(seed);
    let bpm = match style {
        Style::Synthwave => 96.0 + rng.f() * 22.0,
        Style::Ambient => 62.0 + rng.f() * 12.0,
        Style::House => 120.0 + rng.f() * 6.0,
        Style::Keys => 74.0 + rng.f() * 20.0,
        Style::Breaks => 164.0 + rng.f() * 10.0,
        Style::Lofi => 74.0 + rng.f() * 12.0,
        Style::Chip => 132.0 + rng.f() * 24.0,
        Style::Strings => 66.0 + rng.f() * 14.0,
    };
    let minor = [0, 2, 3, 5, 7, 8, 10];
    let major = [0, 2, 4, 5, 7, 9, 11];
    let scale = if rng.f() < 0.68 { minor } else { major };
    let root = 45 + (rng.next() % 9) as i32;
    let prog = *rng.pick(&[[0, 5, 2, 6], [0, 3, 5, 4], [5, 3, 0, 4], [0, 4, 5, 3], [0, 2, 3, 5], [3, 4, 0, 0]]);
    let deg = |d: i32| (root + scale[d.rem_euclid(7) as usize] + 12 * d.div_euclid(7)) as f32;

    let step = 60.0 / bpm / 4.0;
    let total = (secs * SR) as usize;
    let steps = (secs / step) as usize;
    let bars = steps / 16;
    let mut drums = Mix::new(total);
    let mut music = Mix::new(total);
    let mut pads = Mix::new(total);
    let mut kicks = vec![];
    let pos = |s: usize| (s as f32 * step * SR) as usize;
    let motif: Vec<Option<i32>> = (0..16).map(|_| (rng.f() < 0.55).then(|| (rng.next() % 9) as i32)).collect();

    for bar in 0..bars {
        // Arrangement: intro, build, full, break, full, outro.
        let x = bar as f32 / bars as f32;
        let beat = x > 0.10 && !(0.52..0.62).contains(&x) && x < 0.93;
        let full = (0.24..0.52).contains(&x) || (0.62..0.90).contains(&x);
        let chord = prog[bar % 4];
        let s0 = bar * 16;
        let bar_len = step * 16.0;

        for (n, d) in [0, 2, 4, 6].iter().enumerate() {
            let note = deg(chord + d) + if n == 0 { 0.0 } else { 12.0 };
            let pan = (n as f32 - 1.5) * 0.4;
            match style {
                Style::Strings => tone(&mut pads, pos(s0), bar_len, note, 0.2, pan, Voice::Strings, &mut rng),
                Style::Keys | Style::Lofi => {
                    for (k, off) in [0usize, 6, 10].iter().enumerate() {
                        if k == 0 || rng.f() < 0.7 {
                            tone(&mut music, pos(s0 + off) + n * 380, 0.9, note + 12.0, 0.16, pan, Voice::Keys, &mut rng);
                        }
                    }
                }
                Style::Chip => {}
                Style::House => {
                    for off in [2usize, 5, 10, 13] {
                        if full || x > 0.6 {
                            tone(&mut pads, pos(s0 + off), 0.12, note + 12.0, 0.15, pan, Voice::Pluck, &mut rng);
                        }
                    }
                    tone(&mut pads, pos(s0), bar_len, note, 0.10, pan, Voice::Pad, &mut rng);
                }
                _ => tone(&mut pads, pos(s0), bar_len, note, 0.17, pan, Voice::Pad, &mut rng),
            }
        }

        for s in 0..16 {
            let at = pos(s0 + s);
            let swing = if matches!(style, Style::Lofi) && s % 2 == 1 { (step * 0.22 * SR) as usize } else { 0 };
            let at = at + swing;
            if beat {
                let (k, sn, h) = match style {
                    Style::House => (s % 4 == 0, s == 4 || s == 12, s % 4 == 2),
                    Style::Synthwave => (s % 8 == 0 || (s == 10 && full), s % 8 == 4, s % 2 == 0),
                    Style::Breaks => (s == 0 || s == 10, s == 4 || s == 12 || (s == 7 && full), true),
                    Style::Lofi => (s == 0 || s == 7 || s == 10, s == 4 || s == 12, s % 2 == 0),
                    Style::Chip => (s % 8 == 0, s % 8 == 4, s % 4 == 2),
                    _ => (false, false, false),
                };
                if k {
                    kick(&mut drums, at, 0.72);
                    kicks.push(at);
                }
                if sn {
                    snare(&mut drums, at, 0.36, &mut rng);
                }
                if h && (full || s % 4 == 2) {
                    let g = 0.10 + 0.05 * rng.f();
                    hat(&mut drums, at, g, style == Style::House || s == 14, 0.25, &mut rng);
                }
            }
            if x > 0.16 || matches!(style, Style::Ambient | Style::Strings) {
                let b = deg(chord) - 12.0;
                match style {
                    Style::Synthwave if s % 2 == 0 => {
                        tone(&mut music, at, step * 1.5, b + if s % 4 == 2 { 12.0 } else { 0.0 }, 0.34, 0.0, Voice::Bass, &mut rng)
                    }
                    Style::House if s % 4 != 0 && beat => tone(&mut music, at, step * 0.7, b, 0.36, 0.0, Voice::Bass, &mut rng),
                    Style::Breaks if s == 0 || s == 6 || s == 10 => {
                        tone(&mut music, at, step * 3.0, b, 0.42, 0.0, Voice::Bass, &mut rng)
                    }
                    Style::Lofi | Style::Keys if s == 0 || s == 8 => {
                        tone(&mut music, at, step * 5.0, b, 0.30, 0.0, Voice::Bass, &mut rng)
                    }
                    Style::Ambient | Style::Strings if s == 0 => {
                        tone(&mut music, at, step * 14.0, b, 0.22, 0.0, Voice::Bass, &mut rng)
                    }
                    Style::Chip if s % 2 == 0 => tone(&mut music, at, step, b + 12.0, 0.22, -0.2, Voice::Square, &mut rng),
                    _ => {}
                }
            }
            if full || (style == Style::Ambient && s % 4 == 0) || (style == Style::Chip && x > 0.05) {
                if let Some(d) = motif[(s + (bar % 2) * 5) % 16] {
                    let note = deg(chord + d) + 24.0;
                    let pan = if s % 2 == 0 { -0.5 } else { 0.5 };
                    let voice = match style {
                        Style::Chip => Voice::Square,
                        Style::Keys | Style::Lofi | Style::Ambient => Voice::Keys,
                        Style::Strings => Voice::Strings,
                        _ => Voice::Pluck,
                    };
                    let g = if style == Style::Strings { 0.05 } else { 0.15 };
                    tone(&mut music, at, step * 2.0, note, g, pan, voice, &mut rng);
                }
            }
        }
        if full && matches!(style, Style::Synthwave | Style::House | Style::Breaks | Style::Strings) {
            let mut s = 0;
            while s < 16 {
                let len = *rng.pick(&[2usize, 4, 4, 6, 8]);
                if rng.f() < 0.72 {
                    let d = chord + (rng.next() % 5) as i32;
                    tone(&mut music, pos(s0 + s), step * len as f32 * 0.9, deg(d) + 24.0, 0.10, 0.1, Voice::Lead, &mut rng);
                }
                s += len;
            }
        }
    }

    // The pads duck under the kick.
    let mut duck = vec![1.0f32; total];
    for k in kicks {
        for i in 0..(SR * 0.28) as usize {
            if k + i < total {
                duck[k + i] = duck[k + i].min(0.35 + 0.65 * (i as f32 / (SR * 0.28)));
            }
        }
    }
    for i in 0..total {
        music.l[i] += pads.l[i] * duck[i];
        music.r[i] += pads.r[i] * duck[i];
    }
    echo(&mut music, step * 3.0, 0.38, 0.30);
    reverb(&mut music, if matches!(style, Style::Ambient | Style::Strings) { 0.55 } else { 0.24 });

    let fade = SR * 3.0;
    let mut out = Vec::with_capacity(total * 2);
    let peak = (0..total)
        .map(|i| (music.l[i] + drums.l[i]).abs().max((music.r[i] + drums.r[i]).abs()))
        .fold(0.01f32, f32::max);
    let g = 1.9 / peak;
    for i in 0..total {
        let e = (i as f32 / (SR * 0.02)).min(1.0) * ((total - i) as f32 / fade).min(1.0);
        for (a, b) in [(music.l[i], drums.l[i]), (music.r[i], drums.r[i])] {
            out.push((((a + b) * g).tanh() * e * 0.92 * 32767.0) as i16);
        }
    }
    out
}
