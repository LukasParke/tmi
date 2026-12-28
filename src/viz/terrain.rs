use super::{Opts, Scene, Visual, grain};
use crate::gfx::canvas::Canvas;
use std::collections::VecDeque;

const ACROSS: usize = 33;
const DEEP: usize = 26;

/// Hills made of what was just played, rolling towards you.
#[derive(Default)]
pub struct Terrain {
    rows: VecDeque<[f32; ACROSS]>,
    phase: f32,
    count: i32,
}

impl Visual for Terrain {
    fn draw(&mut self, cv: &mut Canvas, s: &Scene, o: &Opts) {
        let (w, h) = (cv.w as f32, cv.h as f32);
        self.phase += s.dt * (1.2 + s.an.loud * 5.0) * o.f("speed");
        while self.phase >= 1.0 || self.rows.len() < DEEP + 2 {
            self.phase = (self.phase - 1.0).max(0.0);
            self.count += 1;
            let n = self.count;
            self.rows.push_front(std::array::from_fn(|i| {
                let d = (i as f32 / (ACROSS - 1) as f32 * 2.0 - 1.0).abs();
                // A road in the middle, hills at the sides.
                let hill = ((d - 0.16) / 0.5).clamp(0.0, 1.0);
                (0.10 + s.an.at((d * 0.95).min(1.0)) * 1.1) * hill * (0.55 + grain(i as i32, n) * 0.65)
            }));
            self.rows.truncate(DEEP + 2);
        }
        let sky = h * 0.52;
        let dark = s.th.dark;
        if o.on("stars") && dark {
            for i in 0..(w * sky / 160.0) as i32 {
                let (x, y) = (grain(i, 1) * w, grain(i, 2).powf(1.3) * sky * 0.92);
                let blink = 0.35 + 0.65 * (0.5 + 0.5 * (s.an.time * (0.6 + grain(i, 3) * 2.0) + i as f32).sin());
                cv.add(x as i32, y as i32, s.th.bright, blink * 0.55);
            }
        }
        if o.on("sun") {
            let tall = cv.tall;
            let r = (h * tall * 0.34).min(w * 0.22) * (1.0 + s.an.bass * 0.07 + s.an.beat * 0.02);
            let (cx, cy) = (w * 0.5, sky - r / tall * 0.42);
            for y in (cy - r / tall) as i32..(sky as i32) {
                let t = (y as f32 - (cy - r / tall)) * tall / (2.0 * r);
                // Slits that grow towards the bottom and sink slowly.
                let bar = ((t * 11.0 - s.an.time * 0.25).rem_euclid(1.0) < (t - 0.38) * 0.95) as i32 as f32;
                for x in (cx - r) as i32..=(cx + r) as i32 {
                    let d = (x as f32 + 0.5 - cx).hypot((y as f32 + 0.5 - cy) * tall);
                    let k = (r + 0.5 - d).clamp(0.0, 1.0) * (1.0 - bar);
                    if k > 0.0 {
                        cv.put(x, y, s.color(1.0 - t * 1.1), k);
                    }
                }
            }
        }
        // The horizon glows.
        for y in 0..(h * 0.16) as i32 {
            let a = (1.0 - y as f32 / (h * 0.16)).powi(2) * (0.16 + s.an.loud * 0.3);
            for x in 0..cv.w as i32 {
                cv.add(x, sky as i32 - y, s.color(0.35), a);
            }
        }
        let tall = h * 0.30 * o.f("height");
        let place = |i: usize, z: f32, v: f32| {
            // Row 0 lies at the horizon; the last one is under your feet.
            let near = 1.0 / (0.13 + (DEEP as f32 - z).max(0.0) / DEEP as f32 * 2.4);
            let x = w * 0.5 + (i as f32 / (ACROSS - 1) as f32 - 0.5) * w * 0.95 * near * 0.5;
            let y = sky + (h - sky) * ((near - 0.395) / 3.3).clamp(0.0, 3.0);
            (x, y - v * tall * near * 0.30)
        };
        let mut last: Option<(Vec<(f32, f32)>, f32)> = None;
        for k in 0..self.rows.len() - 1 {
            let z = k as f32 + self.phase;
            let pts: Vec<(f32, f32)> = (0..ACROSS).map(|i| place(i, z, self.rows[k][i])).collect();
            let far = (z / DEEP as f32).clamp(0.0, 1.0);
            let light = (z / 9.0).min(1.0).powf(1.5) * (0.28 + far * 0.72);
            if let Some((prev, _)) = &last {
                for i in 1..ACROSS {
                    let quad = [prev[i - 1], prev[i], pts[i], pts[i - 1]];
                    hide(cv, &quad);
                }
                for i in 0..ACROSS {
                    let v = self.rows[k][i];
                    let c = s.color((v * 0.9 + 0.12).min(1.0));
                    cv.stroke(prev[i], pts[i], 1.0, |_| (c, light * 0.55));
                }
            }
            for i in 1..ACROSS {
                let v = (self.rows[k][i] + self.rows[k][i - 1]) * 0.5;
                let c = s.hot(s.color((v * 1.1 + 0.15).min(1.0)), v * 0.25);
                cv.stroke(pts[i - 1], pts[i], 1.0 + far * 0.6, |_| (c, light));
            }
            last = Some((pts, z));
        }
    }
}

/// Wipe what lies behind a four-cornered piece of ground.
fn hide(cv: &mut Canvas, q: &[(f32, f32); 4]) {
    let (y0, y1) = q.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p.1), b.max(p.1)));
    for y in y0.floor().max(0.0) as i32..=(y1.ceil().min(cv.h as f32 - 1.0)) as i32 {
        let yy = y as f32 + 0.5;
        let (mut a, mut b) = (f32::MAX, f32::MIN);
        for i in 0..4 {
            let (p, n) = (q[i], q[(i + 1) % 4]);
            if (p.1 <= yy) != (n.1 <= yy) {
                let x = p.0 + (yy - p.1) / (n.1 - p.1) * (n.0 - p.0);
                (a, b) = (a.min(x), b.max(x));
            }
        }
        for x in a.max(0.0).floor() as i32..b.min(cv.w as f32).ceil() as i32 {
            cv.clear(x, y, 1.0);
        }
    }
}
