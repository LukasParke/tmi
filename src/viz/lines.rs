use super::{Opts, Scene, Visual};
use crate::audio::analysis::{POINTS, sample};
use crate::gfx::canvas::Canvas;
use std::collections::VecDeque;

/// An oscilloscope that waits for the same point of the wave each time.
pub struct Wave {
    past: VecDeque<Vec<[f32; 2]>>,
    last: [f32; PROBE],
    gain: f32,
    since: f32,
}

const PROBE: usize = 60;

impl Default for Wave {
    fn default() -> Self {
        Self { past: VecDeque::new(), last: [0.0; PROBE], gain: 0.0, since: 0.0 }
    }
}

impl Visual for Wave {
    fn draw(&mut self, cv: &mut Canvas, s: &Scene, o: &Opts) {
        const LONG: usize = 1500;
        let (w, h) = (cv.w, cv.h as f32);
        let sound = &s.an.sound;
        let mono = |i: usize| sound[i][0] + sound[i][1];
        // Slide along until it looks most like the last frame, so it stands still.
        let from = sound.len() - LONG - 2200;
        let look = |at: usize, k: usize| mono(at + k * (LONG / PROBE));
        let mut start = from;
        let mut best = f32::MIN;
        for at in (from..from + 2100).step_by(6) {
            let (mut dot, mut energy) = (0.0, 1e-6);
            for (k, old) in self.last.iter().enumerate() {
                let v = look(at, k);
                dot += v * old;
                energy += v * v;
            }
            let score = dot / energy.sqrt();
            if score > best {
                (best, start) = (score, at);
            }
        }
        for (k, v) in self.last.iter_mut().enumerate() {
            // Leaning on a rising start keeps it from wandering off.
            let ideal = (std::f32::consts::TAU * k as f32 / PROBE as f32).sin() * 0.03;
            *v = *v * 0.6 + look(start, k) * 0.4 + ideal;
        }
        let loudest = sound[start..start + LONG].iter().map(|s| s[0].abs().max(s[1].abs())).fold(0.02, f32::max);
        let want = (0.9 / loudest).min(6.0) * (s.an.loud * 3.0).min(1.0);
        self.gain += (want - self.gain) * (s.dt * if want < self.gain { 12.0 } else { 2.0 }).min(1.0);
        // Average what falls into one dot and soften it, so noise doesn't become fur.
        let n = (w / 2 + 1).max(2);
        let step = LONG as f32 / n as f32;
        let line: Vec<[f32; 2]> = (0..n)
            .map(|i| {
                let (a, b) = (start + (i as f32 * step) as usize, start + ((i + 1) as f32 * step * 1.0) as usize + 3);
                let part = &sound[a..b.min(sound.len())];
                let edge = (std::f32::consts::PI * (i as f32 / (n - 1) as f32)).sin().powf(0.45);
                std::array::from_fn(|c| part.iter().map(|s| s[c]).sum::<f32>() / part.len() as f32 * self.gain * edge)
            })
            .collect();
        self.since += s.dt;
        let echoes = o.f("echoes") as usize;
        if self.since > 0.045 {
            self.since = 0.0;
            self.past.push_front(line.clone());
        }
        self.past.truncate(echoes);
        let (stereo, style, thick) = (o.on("stereo"), o.pick("style"), o.f("thickness"));
        let lanes: &[(usize, f32)] = if stereo { &[(0, 0.27), (1, 0.73)] } else { &[(2, 0.5)] };
        let tall = h * 0.5 * o.f("height") * if stereo { 0.5 } else { 1.0 };
        let y = |v: &[f32; 2], ch: usize, mid: f32| {
            let v = if ch == 2 { (v[0] + v[1]) * 0.5 } else { v[ch] };
            // Loud peaks bend instead of being cut off.
            h * mid - (v * 1.1).tanh() * tall
        };
        let dx = (w as f32 - 1.0) / (n - 1) as f32;
        for &(ch, mid) in lanes {
            if style == "fill" {
                for x in 0..w {
                    let v = sample(
                        &line.iter().map(|v| y(v, ch, mid)).collect::<Vec<_>>(),
                        x as f32 / (w - 1).max(1) as f32,
                    );
                    let (a, b) = if v < h * mid { (v, h * mid) } else { (h * mid, v) };
                    cv.column(x as i32, a, b + 0.5, |yy| {
                        let d = ((yy - h * mid).abs() / tall).min(1.0);
                        (s.color(d), 0.15 + 0.75 * ((yy - h * mid).abs() / (v - h * mid).abs().max(1.0)).min(1.0))
                    });
                }
            }
            for (k, old) in self.past.iter().enumerate().rev() {
                if style == "line" && k > 3 {
                    continue;
                }
                let age = (k + 1) as f32 / (echoes + 1) as f32;
                let a = (1.0 - age).powf(1.6) * 0.42;
                for i in 1..old.len().min(n) {
                    let p = |j: usize| {
                        (j as f32 * dx + 0.5, h * mid + (y(&old[j], ch, mid) - h * mid) * (1.0 - age * 0.35))
                    };
                    cv.line(p(i - 1), p(i), thick * 0.8, s.color((1.0 - age) * 0.8), a);
                }
            }
            for i in 1..n {
                let p = |j: usize| (j as f32 * dx + 0.5, y(&line[j], ch, mid));
                let up = ((p(i).1 - h * mid).abs() / tall).min(1.0);
                let c = s.color(if style == "ribbon" { i as f32 / n as f32 } else { 0.35 + up * 0.65 });
                cv.line(p(i - 1), p(i), thick, s.hot(c, 0.15 + up * 0.35), 1.0);
            }
        }
    }
}

/// Lines behind lines, after a pulsar plotted in 1970.
#[derive(Default)]
pub struct Ridges {
    rows: VecDeque<Vec<f32>>,
    phase: f32,
}

impl Visual for Ridges {
    fn draw(&mut self, cv: &mut Canvas, s: &Scene, o: &Opts) {
        let (w, h) = (cv.w, cv.h as f32);
        let lines = (o.f("lines") as usize).min((h / 4.2) as usize).max(3);
        const N: usize = 96;
        self.phase += s.dt * 9.0 * o.f("speed");
        let centered = o.on("center");
        let now = || -> Vec<f32> {
            let raw: Vec<f32> = (0..N)
                .map(|i| {
                    let x = i as f32 / (N - 1) as f32;
                    if centered {
                        // Lows in the middle, quiet edges, and no two sides alike.
                        let d = (x - 0.5) * 2.0;
                        let v = sample(if d < 0.0 { &s.an.left } else { &s.an.right }, d.abs() * 0.92 + 0.02);
                        v * (-(d * 1.45).powi(2)).exp() * 1.35
                    } else {
                        s.an.at(x)
                    }
                })
                .collect();
            // Rounded hills instead of a comb.
            (0..N)
                .map(|i| {
                    let g = |d: i32| raw[(i as i32 + d).clamp(0, N as i32 - 1) as usize];
                    (g(-2) + g(2)) * 0.1 + (g(-1) + g(1)) * 0.2 + g(0) * 0.4
                })
                .collect()
        };
        while self.phase >= 1.0 {
            self.phase -= 1.0;
            self.rows.push_front(now());
        }
        self.rows.truncate(lines + 1);
        let top = h * 0.22;
        let gap = (h - top - 2.0) / lines as f32;
        let tall = (gap * 8.0).min(h * 0.34) * o.f("height");
        let margin = if centered { w as f32 * 0.14 } else { 0.0 };
        let live = now();
        // The oldest is the farthest, so it goes first.
        for k in (0..=self.rows.len().min(lines)).rev() {
            let row = if k == 0 { &live } else { &self.rows[k - 1] };
            let pos = if k == 0 { 0.0 } else { k as f32 - 1.0 + self.phase };
            let base = h - 2.0 - pos * gap;
            let depth = pos / lines as f32;
            let fade = if o.on("depth") { 1.0 - depth * 0.75 } else { 1.0 } * (lines as f32 - pos).clamp(0.0, 1.0);
            let pts: Vec<f32> = (0..w)
                .map(|x| {
                    let u = (x as f32 - margin) / (w as f32 - margin * 2.0);
                    if !(0.0..=1.0).contains(&u) {
                        return base;
                    }
                    base - sample(row, u) * tall * (1.0 - depth * 0.35)
                })
                .collect();
            for (x, y) in pts.iter().enumerate() {
                if (x as f32) < margin || x as f32 > w as f32 - margin {
                    continue;
                }
                for yy in y.ceil() as i32..(base + gap).ceil() as i32 {
                    cv.clear(x as i32, yy, 1.0);
                }
            }
            for x in 1..w {
                if (x as f32) < margin || x as f32 > w as f32 - margin {
                    continue;
                }
                let up = ((base - pts[x]) / tall).clamp(0.0, 1.0);
                let c = s.hot(s.color((up * 1.1 + (1.0 - depth) * 0.25).min(1.0)), up * 0.3);
                cv.line((x as f32 - 0.5, pts[x - 1]), (x as f32 + 0.5, pts[x]), 1.15, c, fade * (0.55 + up * 0.45));
            }
        }
    }
}

/// Time runs left, pitch runs up.
pub struct Spectrogram;

impl Visual for Spectrogram {
    fn draw(&mut self, cv: &mut Canvas, s: &Scene, o: &Opts) {
        let (w, h) = (cv.w, cv.h);
        // Every column keeps its moment while it travels, whatever the speed.
        let speed = o.f("speed").max(0.1) as f64;
        let edge = (s.an.ticks as f64 * speed) as i64;
        let moment = |age: usize| s.an.ticks as i64 - ((edge - age as i64) as f64 / speed) as i64;
        let (k, mirror) = (o.f("contrast"), o.on("mirror"));
        let tall = if mirror { h / 2 } else { h }.max(1);
        let rows: Vec<(usize, f32)> = (0..tall)
            .map(|y| {
                let p = (1.0 - (y as f32 + 0.5) / tall as f32) * (POINTS - 1) as f32;
                ((p as usize).min(POINTS - 2), p.fract())
            })
            .collect();
        for x in 0..w {
            let age = w - 1 - x;
            let Some(col) = usize::try_from(moment(age)).ok().and_then(|i| s.an.past.get(i)) else { continue };
            let fresh = 1.0 - (age as f32 / w as f32).powi(3) * 0.6;
            for (y, (i, f)) in rows.iter().enumerate() {
                let v = (col[*i] * (1.0 - f) + col[i + 1] * f).powf(k);
                if v > 0.02 {
                    let c = s.color(v);
                    cv.put(x as i32, y as i32, c, (v * 1.8).min(1.0) * fresh);
                    if mirror {
                        cv.put(x as i32, (h - 1 - y) as i32, c, (v * 1.8).min(1.0) * fresh);
                    }
                }
            }
        }
    }
}
