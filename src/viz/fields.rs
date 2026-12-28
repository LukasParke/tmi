use super::{Opts, Scene, Visual, grain, noise};
use crate::anim::smooth;
use crate::color::Rgb;
use crate::gfx::canvas::{Canvas, Px};
use std::f32::consts::{PI, TAU};

/// Colour every dot by where it is. Large screens get two-dot steps, and the
/// work is shared between a few threads.
fn shade(cv: &mut Canvas, f: impl Fn(f32, f32) -> (Rgb, f32) + Sync) {
    let (w, h) = (cv.w, cv.h);
    let step = if w * h > 260_000 { 2 } else { 1 };
    let workers = if w * h > 30_000 { 4 } else { 1 };
    let band = h.div_ceil(workers).next_multiple_of(step).max(step);
    std::thread::scope(|sc| {
        for (b, rows) in cv.px.chunks_mut(band * w).enumerate() {
            let f = &f;
            let mut work = move || {
                for (r, line) in rows.chunks_mut(w * step).enumerate() {
                    let y = (b * band + r * step) as f32 + step as f32 * 0.5;
                    for x in (0..w).step_by(step) {
                        let (c, a) = f(x as f32 + step as f32 * 0.5, y);
                        if a <= 0.004 {
                            continue;
                        }
                        let px = Px { c: c.scale(a), a };
                        for dy in 0..step {
                            for dx in 0..step {
                                if let Some(p) = line.get_mut(dy * w + x + dx) {
                                    *p = px;
                                }
                            }
                        }
                    }
                }
            };
            if workers == 1 {
                work();
            } else {
                sc.spawn(work);
            }
        }
    });
}

pub struct Aurora;

impl Visual for Aurora {
    fn draw(&mut self, cv: &mut Canvas, s: &Scene, o: &Opts) {
        let (w, h) = (cv.w as f32, cv.h as f32);
        let layers = o.f("curtains") as usize;
        let (flow, high) = (s.an.flow * 0.55 * o.f("speed"), o.f("height"));
        let ratio = (w / h).clamp(1.0, 8.0);
        // Everything that only depends on the column, once a column.
        struct Fold {
            foot: f32,
            tall: f32,
            light: f32,
            hue: f32,
        }
        let folds: Vec<Vec<Fold>> = (0..cv.w)
            .map(|x| {
                let u = x as f32 / w;
                (0..layers)
                    .map(|l| {
                        let k = l as f32;
                        let drift = flow * (0.18 + k * 0.07) * if l % 2 == 0 { 1.0 } else { -1.0 };
                        let wave = noise(u * ratio * 0.9 + drift + k * 17.3, flow * 0.10 + k * 5.1) * 0.6
                            + noise(u * ratio * 2.3 - drift * 1.4 + k * 3.7, flow * 0.16) * 0.25;
                        let ray = noise(u * ratio * 13.0 + drift * 4.0 + wave * 5.0, k * 9.0 + flow * 0.35) * 0.5 + 0.5;
                        let fine = noise(u * ratio * 38.0 + drift * 9.0 + wave * 9.0, k * 4.0 + flow * 0.8) * 0.5 + 0.5;
                        // Each curtain listens to its own part of the sound.
                        let band = (k + 0.15 + (noise(u * 2.5 + k, flow * 0.2) * 0.5 + 0.5) * 0.8) / layers as f32;
                        let sound = s.an.at(band * 0.85);
                        Fold {
                            foot: 0.86 - k * (0.40 / layers as f32) + wave * 0.17,
                            tall: high * (0.30 + sound * 0.55 + ray * 0.16),
                            light: (0.20 + sound * 1.15) * (0.45 + ray * 0.40 + fine * 0.30) + s.an.beat * 0.08,
                            hue: k / layers as f32 * 0.35 + wave * 0.12,
                        }
                    })
                    .collect()
            })
            .collect();
        let stars = o.on("stars") && s.th.dark;
        shade(cv, |x, y| {
            let v = y / h;
            let (mut c, mut a) = (Rgb::BLACK, 0.0);
            for f in &folds[x as usize] {
                let up = (f.foot - v) / f.tall.max(0.05);
                if !(-0.12..1.6).contains(&up) {
                    continue;
                }
                // Bright at the hem, a long veil above it.
                let hem = smooth(-0.12, 0.05, up);
                let veil = (-up.max(0.0) * 2.6).exp();
                let k = hem * veil * f.light;
                let tint = s.color((f.hue + up.max(0.0) * 0.85).min(1.0));
                c = c.add(tint.scale(k));
                a += k;
            }
            if stars {
                let g = grain(x as i32, y as i32);
                if g > 0.9965 {
                    let blink = 0.5 + 0.5 * (s.an.time * (1.0 + g * 700.0 % 2.0) + x).sin();
                    let k = 0.5 * blink * (1.0 - a).max(0.0) * (1.0 - v * 0.6);
                    c = c.add(s.th.bright.scale(k));
                    a += k;
                }
            }
            if a > 0.0 { (c.scale(1.0 / a), a) } else { (c, 0.0) }
        });
    }

    fn restless(&self) -> bool {
        false
    }
}

pub struct Kaleido;

impl Visual for Kaleido {
    fn draw(&mut self, cv: &mut Canvas, s: &Scene, o: &Opts) {
        let (w, h) = (cv.w as f32, cv.h as f32);
        let (folds, zoom, contrast) = (o.f("folds"), o.f("zoom"), o.f("contrast"));
        let t = s.an.flow * 0.5 * o.f("speed");
        let tall = cv.tall;
        let size = (w.min(h * tall * 1.6) * 0.5).max(1.0);
        let (bass, mid, high) = (s.an.bass, s.an.mid, s.an.treble);
        let wedge = PI / folds;
        let turn = t * 0.22;
        let push = 1.0 / (zoom * (1.0 + s.an.beat * 0.07 + bass * 0.12));
        shade(cv, |x, y| {
            let (dx, dy) = ((x - w * 0.5) / size, (y - h * 0.5) * tall / size);
            let r = dx.hypot(dy);
            let a = ((dy.atan2(dx) + turn).rem_euclid(wedge * 2.0) - wedge).abs();
            let (u, v) = (a.cos() * r * push, a.sin() * r * push);
            let k1 = (u * 7.0 - t * 1.7 + (v * 5.0 + t).sin() * 1.4).sin();
            let k2 = (v * 9.0 + t * 1.1 + (u * 4.0 - t * 0.7).cos() * (1.2 + mid * 2.0)).sin();
            let k3 = ((u + v) * 12.0 - t * 2.3).sin() * (0.3 + high * 1.3);
            let sum = (k1 + k2 + k3) / 2.6;
            // Thin bright seams where the waves cross zero.
            let seam = (1.0 - sum.abs() * (3.4 - bass * 1.5)).max(0.0).powi(2);
            let body = smooth(-0.3, 1.0, sum) * 0.75;
            let ring = s.an.at((r * 0.55).min(1.0));
            let light = (seam * 0.95 + body) * (0.28 + ring * 0.9 + s.an.loud * 0.35) * contrast;
            let edge = 1.0 - smooth(0.8, 2.6, r);
            (s.hot(s.color((sum * 0.5 + 0.5 + r * 0.18).clamp(0.0, 1.0)), seam * 0.35), (light * edge).min(1.2))
        });
    }
}

pub struct Lava;

impl Visual for Lava {
    fn draw(&mut self, cv: &mut Canvas, s: &Scene, o: &Opts) {
        let (w, h) = (cv.w as f32, cv.h as f32);
        let n = o.f("blobs") as usize;
        let t = s.an.flow * 0.42 * o.f("speed");
        let tall = cv.tall;
        let unit = (h * tall).min(w);
        let blobs: Vec<(f32, f32, f32, f32)> = (0..n)
            .map(|i| {
                let k = i as f32;
                let g = |j: i32| grain(i as i32 * 7 + 3, j);
                let sound = s.an.at((k + 0.5) / n as f32 * 0.8);
                let x = 0.5 + 0.46 * (t * (0.23 + g(1) * 0.3) + g(2) * TAU).sin() * (0.7 + 0.3 * (t * 0.11 + k).cos());
                let y = 0.5 + 0.44 * (t * (0.35 + g(3) * 0.4) + g(4) * TAU).cos();
                let r = unit * (0.065 + g(5) * 0.06 + sound * 0.085 + s.an.beat * 0.010) * o.f("size");
                (x * w, y * h, r, k / n as f32)
            })
            .collect();
        let outline = o.on("outline");
        shade(cv, |x, y| {
            let (mut f, mut hue, mut gx, mut gy) = (0.0, 0.0, 0.0, 0.0);
            for (bx, by, r, k) in &blobs {
                let (dx, dy) = (x - bx, (y - by) * tall);
                let d2 = dx * dx + dy * dy + 1.0;
                let v = r * r / d2;
                f += v;
                hue += v * k;
                gx -= v * dx / d2;
                gy -= v * dy / d2;
            }
            if f < 0.3 {
                return (Rgb::BLACK, 0.0);
            }
            let hue = hue / f;
            let edge = smooth(0.92, 1.12, f);
            let rim = (1.0 - (f - 1.05).abs() * 3.2).max(0.0);
            if outline {
                return (s.hot(s.color(hue), rim * 0.3), rim + smooth(0.45, 1.0, f) * 0.10);
            }
            // Lit from above, so they look round.
            let len = gx.hypot(gy).max(1e-6);
            let lamp = ((-gy * 0.8 - gx * 0.4) / len * 0.5 + 0.5) * (1.0 / f).min(1.0);
            let c = s.color((hue * 0.75 + (f - 1.0).clamp(0.0, 1.4) * 0.22).min(1.0));
            (s.hot(c, lamp * 0.30 + rim * 0.12), edge * (0.70 + lamp * 0.3) + smooth(0.35, 1.0, f) * 0.16)
        });
    }
}
