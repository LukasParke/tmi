use super::{Opts, Scene, Visual};
use crate::color::Rgb;
use crate::gfx::art::Picture;
use crate::gfx::canvas::Canvas;
use std::f32::consts::{PI, TAU};

/// A round piece of the cover, turned by `turn`.
fn cover_disc(cv: &mut Canvas, pic: &Picture, cx: f32, cy: f32, r: f32, turn: f32, alpha: f32) {
    let (sin, cos) = turn.sin_cos();
    let (iw, ih) = pic.img.dimensions();
    let side = iw.min(ih) as f32;
    // One look per dot aliases badly on large covers, so average a small patch.
    let patch = ((side / (r * 2.0)) * 0.5).max(1.0);
    let tall = cv.tall;
    for y in (cy - r / tall - 1.0) as i32..=(cy + r / tall + 1.0) as i32 {
        for x in (cx - r - 1.0) as i32..=(cx + r + 1.0) as i32 {
            let (dx, dy) = (x as f32 + 0.5 - cx, (y as f32 + 0.5 - cy) * tall);
            let k = (r + 0.5 - dx.hypot(dy)).clamp(0.0, 1.0);
            if k <= 0.0 {
                continue;
            }
            let (u, v) = ((dx * cos + dy * sin) / r, (dy * cos - dx * sin) / r);
            let mut sum = Rgb::BLACK;
            for (ox, oy) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
                let px = (iw as f32 * 0.5 + u * side * 0.5 + ox * patch).clamp(0.0, iw as f32 - 1.0);
                let py = (ih as f32 * 0.5 + v * side * 0.5 + oy * patch).clamp(0.0, ih as f32 - 1.0);
                sum = sum.add(Rgb::from_u8(pic.img.get_pixel(px as u32, py as u32).0));
            }
            cv.put(x, y, sum.scale(0.25), k * alpha);
        }
    }
}

#[derive(Default)]
pub struct Halo {
    turn: f32,
    pulse: f32,
}

impl Visual for Halo {
    fn draw(&mut self, cv: &mut Canvas, s: &Scene, o: &Opts) {
        let (cx, cy) = (cv.w as f32 * 0.5, cv.h as f32 * 0.5);
        let tall = cv.tall;
        let reach = cx.min(cy * tall);
        self.turn += s.dt * o.f("spin") * (0.25 + s.an.loud);
        self.pulse += (s.an.bass * 0.6 + s.an.beat * 0.4 - self.pulse) * (s.dt * 14.0).min(1.0);
        let r = reach * o.f("size") * (0.9 + self.pulse * 0.16);
        let long = (reach * 1.25 - r).max(reach * 0.2) * o.f("length");
        let n = (o.f("rays") as usize).min((TAU * r / 2.0) as usize).max(12);
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU;
            // Down one side and up the other, so the ends meet.
            let t = 1.0 - (a / PI - 1.0).abs();
            let side = if a < PI { &s.an.left } else { &s.an.right };
            let v = crate::audio::analysis::sample(side, t * 0.94 + 0.01);
            let (sin, cos) = (a + self.turn + PI * 0.5).sin_cos();
            let p = |d: f32| (cx + cos * d, cy + sin * d / tall);
            let wide = (TAU * r / n as f32 * 0.55).clamp(1.0, 4.0);
            cv.stroke(p(r + 1.5), p(r + 2.0 + v * long), wide, |k| {
                (s.hot(s.color(k * v * 1.2 + t * 0.15), v * 0.2), 1.0 - k * 0.35)
            });
            if o.on("inside") {
                cv.stroke(p(r - 2.0), p(r - 2.0 - v * long * 0.35), wide * 0.8, |k| {
                    (s.color(t * 0.5), 0.45 * (1.0 - k))
                });
            }
        }
        // The rim follows the wave.
        let m = ((r * 3.0) as usize).max(24);
        let sound = &s.an.sound[s.an.sound.len() - 1024..];
        let at = |i: usize| {
            let k = i % m;
            let smp = sound[k * 1000 / m];
            // Close the ring where the end of the wave meets its start.
            let seam = (PI * k as f32 / m as f32).sin();
            let d = r + (smp[0] + smp[1]) * 0.5 * reach * 0.12 * seam;
            let (sin, cos) = (k as f32 / m as f32 * TAU + self.turn).sin_cos();
            (cx + cos * d, cy + sin * d / tall)
        };
        if o.on("cover")
            && let Some(pic) = s.cover
        {
            cover_disc(cv, pic, cx, cy, r - 3.0 - long * 0.12, 0.0, 1.0);
        }
        for i in 0..m {
            cv.line(at(i), at(i + 1), 1.3, s.hot(s.color(0.6), 0.4), 0.9);
        }
    }
}

#[derive(Default)]
pub struct Vinyl {
    turn: f32,
    speed: f32,
}

impl Visual for Vinyl {
    fn draw(&mut self, cv: &mut Canvas, s: &Scene, o: &Opts) {
        let (cx, cy) = (cv.w as f32 * 0.5, cv.h as f32 * 0.5);
        let tall = cv.tall;
        let room = cx.min(cy * tall);
        // The motor takes a moment to start and to stop.
        let want = if s.an.still() { 0.0 } else { o.f("rpm") / 60.0 * TAU };
        self.speed += (want - self.speed) * (s.dt * 1.6).min(1.0);
        self.turn = (self.turn + self.speed * s.dt) % TAU;
        let ring = o.on("ring");
        let r = room * o.f("size") * if ring { 0.86 } else { 1.0 } - 1.0;
        let label = r * o.f("label");
        let (black, shine) =
            if s.th.dark { (Rgb::hex(0x0b0b0e), Rgb::hex(0xdfe6f5)) } else { (Rgb::hex(0x17171b), Rgb::hex(0xffffff)) };
        for y in (cy - r / tall - 1.0) as i32..=(cy + r / tall + 1.0) as i32 {
            for x in (cx - r - 1.0) as i32..=(cx + r + 1.0) as i32 {
                let (dx, dy) = (x as f32 + 0.5 - cx, (y as f32 + 0.5 - cy) * tall);
                let d = dx.hypot(dy);
                let k = (r + 0.5 - d).clamp(0.0, 1.0);
                if k <= 0.0 || d < label - 1.0 {
                    continue;
                }
                let u = (d - label) / (r - label);
                let a = dy.atan2(dx);
                // Light catches the grooves in two opposite fans.
                let fan = ((a - 0.9) * 2.0).cos().max(0.0).powi(10) + 0.45 * ((a + 0.55) * 2.0).cos().max(0.0).powi(22);
                let groove = 0.5 + 0.5 * (d * 2.2).sin();
                // Songs are darker bands between brighter gaps, and the pressing wobbles a little.
                let gap = if (u * 5.0).fract() < 0.05 { 0.10 } else { 0.0 };
                let wobble = 0.03 * (a + self.turn).cos();
                let light = 0.035 + groove * 0.05 + gap + fan * (0.20 + groove * 0.24) + wobble;
                let tone = shine.mix(s.color(u), 0.45);
                cv.put(x, y, black.mix(tone, light.clamp(0.0, 0.8)), k);
            }
        }
        if let Some(pic) = s.cover {
            cover_disc(cv, pic, cx, cy, label, self.turn, 1.0);
        } else {
            for y in (cy - label / tall) as i32..=(cy + label / tall) as i32 {
                for x in (cx - label) as i32..=(cx + label) as i32 {
                    let (dx, dy) = (x as f32 + 0.5 - cx, (y as f32 + 0.5 - cy) * tall);
                    let k = (label + 0.5 - dx.hypot(dy)).clamp(0.0, 1.0);
                    let a = (dy.atan2(dx) - self.turn).rem_euclid(TAU) / TAU;
                    cv.put(x, y, s.pal.cycle(a), k);
                }
            }
        }
        // Spindle hole.
        for y in -3..=3 {
            for x in -3..=3 {
                let k = (r * 0.018 + 1.0 - (x as f32).hypot(y as f32)).clamp(0.0, 1.0);
                cv.put(cx as i32 + x, cy as i32 + y, black, k);
            }
        }
        if ring {
            let n = ((TAU * r / 3.0) as usize).max(24);
            for i in 0..n {
                let a = i as f32 / n as f32 * TAU;
                let t = 1.0 - (a / PI - 1.0).abs();
                let v = s.an.at(t * 0.95);
                let (sin, cos) = (a + PI * 0.5).sin_cos();
                let (r0, r1) = (r + 2.0, r + 2.5 + v * room * 0.28);
                cv.stroke((cx + cos * r0, cy + sin * r0 / tall), (cx + cos * r1, cy + sin * r1 / tall), 1.5, |k| {
                    (s.color(0.2 + k * v), 1.0 - k * 0.4)
                });
            }
        }
    }

    fn restless(&self) -> bool {
        self.speed > 0.02
    }
}

/// Left and right against each other, on a screen that glows after.
#[derive(Default)]
pub struct Scope {
    trail: Canvas,
    gain: f32,
}

impl Visual for Scope {
    fn draw(&mut self, cv: &mut Canvas, s: &Scene, o: &Opts) {
        if (self.trail.cols, self.trail.rows) != (cv.cols, cv.rows) {
            self.trail = Canvas::new(cv.cols, cv.rows);
        }
        let keep = 0.02 + o.f("persistence") * 0.5;
        self.trail.decay((-s.dt / keep * 1.6).exp());
        let (cx, cy) = (cv.w as f32 * 0.5, cv.h as f32 * 0.5);
        let tall = cv.tall;
        let r = cx.min(cy * tall) * o.f("size");
        let n = ((s.dt * 48_000.0) as usize).clamp(200, 1800);
        let sound = &s.an.sound[s.an.sound.len() - n..];
        let loudest = sound.iter().map(|v| v[0].abs().max(v[1].abs())).fold(0.03, f32::max);
        let want = (0.8 / loudest).min(5.0);
        self.gain += (want - self.gain) * (s.dt * if want < self.gain { 15.0 } else { 1.5 }).min(1.0);
        let at = |v: &[f32; 2]| {
            let (l, rr) = (v[0] * self.gain, v[1] * self.gain);
            (cx + (rr - l) * r * 1.1, cy - (l + rr) * r * 0.5 / tall)
        };
        if s.an.loud > 0.003 {
            for p in sound.windows(2) {
                let (a, b) = (at(&p[0]), at(&p[1]));
                let far = (a.0 - b.0).hypot(a.1 - b.1);
                // The beam is dimmer where it moves faster.
                let steps = (far.ceil() as usize).clamp(1, 24);
                let light = 0.16 / (1.0 + far * 0.35);
                let c = s.color((far / 9.0).min(1.0));
                for i in 0..steps {
                    let t = i as f32 / steps as f32;
                    self.trail.splat(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t, c, light);
                }
            }
        }
        if o.on("grid") {
            let c = s.th.dim;
            let m = ((r * 5.0) as usize).max(16);
            for i in 0..m {
                let (sin, cos) = (i as f32 / m as f32 * TAU).sin_cos();
                cv.splat(cx + cos * r, cy + sin * r / tall, c, 0.16);
                cv.splat(cx + cos * r * 0.5, cy + sin * r * 0.5 / tall, c, 0.08);
            }
            let d = r * 0.707;
            let e = d / tall;
            cv.line((cx - d, cy - e), (cx + d, cy + e), 1.0, c, 0.10);
            cv.line((cx - d, cy + e), (cx + d, cy - e), 1.0, c, 0.10);
        }
        for (p, t) in cv.px.iter_mut().zip(&self.trail.px) {
            p.c = p.c.add(t.c);
            p.a += t.a;
        }
    }

    fn restless(&self) -> bool {
        self.trail.px.iter().any(|p| p.a > 0.02)
    }
}

#[derive(Default)]
pub struct Meters {
    needle: [f32; 2],
    speed: [f32; 2],
    peak: [f32; 2],
    moving: bool,
}

impl Visual for Meters {
    fn draw(&mut self, cv: &mut Canvas, s: &Scene, o: &Opts) {
        let (w, h) = (cv.w as f32, cv.h as f32);
        let mass = 0.06 + o.f("inertia") * 0.22;
        self.moving = false;
        for c in 0..2 {
            // A spring with some overshoot, like the real thing.
            let db = 20.0 * (s.an.level[c].powf(1.0 / 0.7) / 2.6).max(1e-5).log10();
            let to = ((db + 34.0) / 30.0).clamp(0.0, 1.05);
            let k = 1.0 / (mass * mass);
            let steps = 4;
            for _ in 0..steps {
                let dt = s.dt.min(0.05) / steps as f32;
                self.speed[c] += (k * (to - self.needle[c]) - 1.35 / mass * self.speed[c]) * dt;
                self.needle[c] += self.speed[c] * dt;
            }
            self.needle[c] = self.needle[c].clamp(-0.03, 1.08);
            self.peak[c] = (self.peak[c] - s.dt * 0.14).max(self.needle[c]);
            self.moving |= self.speed[c].abs() > 0.01 || self.peak[c] > 0.02;
        }
        if o.pick("style") == "led" || h < 28.0 {
            let tall = (h * 0.5 - 1.0).min(h * 0.32 + 2.0);
            for c in 0..2 {
                let top = if c == 0 { h * 0.5 - tall - 0.5 } else { h * 0.5 + 0.5 };
                let step = 4;
                for i in 0..cv.w as i32 / step {
                    let t = i as f32 * step as f32 / w;
                    let on = t < self.needle[c];
                    let hold = o.on("peak") && (t - self.peak[c]).abs() < step as f32 / w * 0.6;
                    let a = if on || hold { 1.0 } else { 0.10 };
                    for k in 0..step - 1 {
                        cv.column(i * step + k, top.round(), (top + tall).round(), |_| (s.color(t), a));
                    }
                }
            }
            return;
        }
        for c in 0..2 {
            let tall = cv.tall;
            let (pw, ph) = (w * 0.5, h * tall);
            let r = (pw * 0.56).min(ph * 0.86);
            let (cx, cy) = (pw * (c as f32 + 0.5), ((ph + r) * 0.5 + r * 0.02) / tall);
            let swing = 0.86;
            let ang = |t: f32| -PI * 0.5 + (t - 0.5) * 2.0 * swing;
            let p = |t: f32, d: f32| {
                let (sin, cos) = ang(t).sin_cos();
                (cx + cos * d, cy + sin * d / tall)
            };
            let m = (r * 1.8) as usize;
            for i in 0..m {
                let t = i as f32 / m as f32;
                let red = t > 0.78;
                let lit = t < self.needle[c];
                cv.line(
                    p(t, r),
                    p(t + 1.0 / m as f32, r),
                    if red { 3.0 } else { 1.6 },
                    s.color(t),
                    if lit { 1.0 } else { 0.30 },
                );
            }
            for i in 0..=20 {
                let t = i as f32 / 20.0;
                let long = if i % 5 == 0 { 0.10 } else { 0.05 };
                cv.line(p(t, r * (0.94 - long)), p(t, r * 0.94), 1.0, s.th.fg, if i % 5 == 0 { 0.8 } else { 0.4 });
            }
            if o.on("peak") {
                cv.line(p(self.peak[c], r * 0.95), p(self.peak[c], r * 1.05), 1.8, s.color(1.0), 0.9);
            }
            let tip = p(self.needle[c], r * 0.97);
            cv.stroke(p(self.needle[c], r * 0.12), tip, 1.7, |t| {
                (s.hot(s.color(self.needle[c]), 0.35), 0.35 + t * 0.65)
            });
            cv.disc(cx, cy, r * 0.07, s.th.fg, 0.9);
        }
    }

    fn restless(&self) -> bool {
        self.moving
    }
}
