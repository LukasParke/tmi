use super::{Dice, Opts, Scene, Visual};
use crate::gfx::canvas::Canvas;

/// Heat rises, cools and wavers.
pub struct Flame {
    w: usize,
    h: usize,
    heat: Vec<f32>,
    due: f32,
    dice: Dice,
    sparks: Vec<[f32; 5]>,
}

impl Default for Flame {
    fn default() -> Self {
        Self { w: 0, h: 0, heat: vec![], due: 0.0, dice: Dice(0x1234_5678), sparks: vec![] }
    }
}

impl Visual for Flame {
    fn draw(&mut self, cv: &mut Canvas, s: &Scene, o: &Opts) {
        let (w, h) = (cv.w, cv.h + 2);
        if (self.w, self.h) != (w, h) {
            (self.w, self.h, self.heat) = (w, h, vec![0.0; w * h]);
        }
        let cool = 0.0105 * (90.0 / h as f32).max(0.35) / o.f("height");
        let wind = o.f("wind");
        self.due += s.dt * 60.0 * (h as f32 / 70.0).clamp(0.6, 2.2);
        while self.due >= 1.0 {
            self.due -= 1.0;
            for x in 0..w {
                let u = x as f32 / w as f32;
                // Lows burn in the middle and highs at the sides.
                let v = s.an.at((u - 0.5).abs() * 1.9);
                let tongue = super::noise(u * w as f32 / 9.0, s.an.time * 3.5) * 0.5 + 0.5;
                let fuel = (v * 1.25 + s.an.loud * 0.30 + s.an.beat * 0.15)
                    * (0.30 + tongue * 0.95)
                    * (0.8 + self.dice.roll() * 0.4);
                self.heat[(h - 1) * w + x] = fuel.min(1.15);
                self.heat[(h - 2) * w + x] = fuel.min(1.15);
            }
            for y in 0..h - 2 {
                for x in 0..w {
                    let sway = (self.dice.roll() * 3.0 - 1.0 - wind * 0.8).round() as i32;
                    let from = (x as i32 + sway).clamp(0, w as i32 - 1) as usize;
                    let (b, bb) = (self.heat[(y + 1) * w + from], self.heat[(y + 2) * w + x]);
                    let side = self.heat[(y + 1) * w + (from + 1).min(w - 1)];
                    self.heat[y * w + x] =
                        (b * 0.55 + bb * 0.25 + side * 0.20 - cool * self.dice.roll() * 2.0).max(0.0);
                }
            }
        }
        for y in 0..cv.h {
            for x in 0..w {
                let v = self.heat[y * w + x];
                if v > 0.02 {
                    cv.put(x as i32, y as i32, s.color(v), (v * 2.6).min(1.0));
                }
            }
        }
        if o.on("sparks") {
            let room = 60usize.saturating_sub(self.sparks.len());
            let births = (s.an.beat * 4.0 * self.dice.roll() + s.an.treble * 2.0 * self.dice.roll()) as usize;
            for _ in 0..births.min(room) {
                let x = self.dice.roll() * w as f32;
                let (vx, vy) = (self.dice.roll() * 16.0 - 8.0, -(0.35 + self.dice.roll() * 0.7) * cv.h as f32);
                self.sparks.push([x, cv.h as f32 * 0.85, vx, vy, 0.7 + self.dice.roll() * 0.8]);
            }
            for p in &mut self.sparks {
                p[0] += (p[2] + (p[1] * 0.2 + s.an.time * 5.0).sin() * 10.0 + wind * 20.0) * s.dt;
                p[1] += p[3] * s.dt;
                p[4] -= s.dt;
                cv.splat(p[0], p[1], s.hot(s.color(0.9), 0.3), p[4].clamp(0.0, 1.0) * 1.4);
            }
            self.sparks.retain(|p| p[4] > 0.0 && p[1] > 0.0);
        }
    }

    fn restless(&self) -> bool {
        self.heat.iter().any(|v| *v > 0.05) || !self.sparks.is_empty()
    }
}
