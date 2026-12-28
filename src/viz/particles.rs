use super::{Dice, Opts, Scene, Visual};
use crate::gfx::canvas::Canvas;

struct Star {
    x: f32,
    y: f32,
    z: f32,
    hue: f32,
}

pub struct Warp {
    stars: Vec<Star>,
    dice: Dice,
    speed: f32,
}

impl Default for Warp {
    fn default() -> Self {
        Self { stars: vec![], dice: Dice(0x9e37_79b9), speed: 0.1 }
    }
}

impl Visual for Warp {
    fn draw(&mut self, cv: &mut Canvas, s: &Scene, o: &Opts) {
        let n = o.f("stars") as usize;
        let d = &mut self.dice;
        while self.stars.len() < n {
            self.stars.push(Star { x: d.roll() * 2.0 - 1.0, y: d.roll() * 2.0 - 1.0, z: d.roll(), hue: d.roll() });
        }
        self.stars.truncate(n);
        let want = (0.06 + s.an.loud * 0.42 + s.an.bass * 0.4 + s.an.beat * 0.55) * o.f("speed");
        self.speed += (want - self.speed) * (s.dt * 7.0).min(1.0);
        let (cx, cy) = (cv.w as f32 * 0.5, cv.h as f32 * 0.5);
        let scale = cx.max(cy) * 0.55;
        let twist = o.f("twist") * self.speed * s.dt * 1.4;
        let (sin, cos) = twist.sin_cos();
        let trail = o.f("trail");
        for st in &mut self.stars {
            (st.x, st.y) = (st.x * cos - st.y * sin, st.x * sin + st.y * cos);
            st.z -= self.speed * s.dt;
            let tall = cv.tall;
            let p = |z: f32| (cx + st.x / z * scale, cy + st.y / z * scale / tall);
            let now = p(st.z.max(0.02));
            if st.z <= 0.03
                || now.0 < -30.0
                || now.1 < -30.0
                || now.0 > cv.w as f32 + 30.0
                || now.1 > cv.h as f32 + 30.0
            {
                *st = Star {
                    x: self.dice.roll() * 2.0 - 1.0,
                    y: self.dice.roll() * 2.0 - 1.0,
                    z: 0.9 + self.dice.roll() * 0.1,
                    hue: self.dice.roll(),
                };
                continue;
            }
            let near = (1.0 - st.z).clamp(0.0, 1.0);
            let light = near.powf(0.9) * (0.7 + s.an.at(st.hue * 0.8) * 1.1);
            let c = s.hot(s.color(st.hue), near * 0.35);
            let tail = p((st.z + self.speed * 0.11 * trail).min(1.2));
            if trail > 0.05 && (tail.0 - now.0).hypot(tail.1 - now.1) > 1.0 {
                cv.stroke(tail, now, 1.0 + near * near * 1.8, |t| (c, light * t));
                cv.disc(now.0, now.1, near * 1.1, s.hot(c, 0.5), light * 0.8);
            } else {
                cv.disc(now.0, now.1, near * 1.1, c, light);
            }
        }
    }
}

struct Drop {
    x: f32,
    y: f32,
    v: f32,
    long: f32,
    hue: f32,
    light: f32,
}

pub struct Rain {
    drops: Vec<Drop>,
    rings: Vec<(f32, f32, f32)>,
    dice: Dice,
}

impl Default for Rain {
    fn default() -> Self {
        Self { drops: vec![], rings: vec![], dice: Dice(0x0bad_cafe) }
    }
}

impl Visual for Rain {
    fn draw(&mut self, cv: &mut Canvas, s: &Scene, o: &Opts) {
        let (w, h) = (cv.w as f32, cv.h as f32);
        // Thirds of a dot-row: how many drops this frame may bring.
        let tries = (w * s.dt * 2.6 * o.f("density")).max(0.0);
        let tries = tries as usize + (self.dice.roll() < tries.fract()) as usize;
        for _ in 0..tries.min(400) {
            let u = self.dice.roll();
            let v = s.an.at(u);
            if self.dice.roll() < v * v * 2.6 && self.drops.len() < 3000 {
                self.drops.push(Drop {
                    x: (u * w).floor() + 0.5,
                    y: -2.0,
                    v: h.max(24.0) * (0.55 + v * 0.8 + self.dice.roll() * 0.25) * o.f("speed"),
                    long: (3.0 + v * h * 0.32) * o.f("length"),
                    hue: v,
                    light: 0.45 + v * 0.7,
                });
            }
        }
        let floor = h - if o.on("splash") { 1.5 } else { 0.0 };
        for d in &mut self.drops {
            d.y += d.v * s.dt;
            let c = s.color(d.hue);
            cv.column(d.x as i32, d.y - d.long, d.y.min(floor), |y| {
                let t = 1.0 - (d.y - y) / d.long;
                (s.hot(c, (t - 0.75).max(0.0) * 2.2), d.light * t * t)
            });
            if o.on("splash") && d.y >= floor && d.y - d.v * s.dt < floor && self.rings.len() < 400 {
                self.rings.push((d.x, d.hue, 0.0));
            }
        }
        self.drops.retain(|d| d.y - d.long < h);
        for r in &mut self.rings {
            r.2 += s.dt * 2.6;
            let a = (1.0 - r.2).max(0.0);
            let far = r.2 * (3.0 + r.1 * 7.0);
            let c = s.color(r.1);
            for side in [-1.0, 1.0] {
                cv.splat(r.0 + far * side, h - 1.0 - (r.2 * std::f32::consts::PI).sin() * (1.0 + r.1 * 4.0), c, a);
            }
        }
        self.rings.retain(|r| r.2 < 1.0);
    }

    fn restless(&self) -> bool {
        !self.drops.is_empty() || !self.rings.is_empty()
    }
}
