//! Motion. Everything eases by elapsed time, so it looks the same at any frame rate.

/// A value that glides to its target and settles without overshoot.
#[derive(Clone, Copy, Debug)]
pub struct Glide {
    pub now: f32,
    pub to: f32,
    vel: f32,
    /// Seconds to cover most of the distance.
    pub time: f32,
    /// Close enough to stop.
    near: f32,
}

impl Glide {
    pub fn new(v: f32, time: f32) -> Self {
        Self { now: v, to: v, vel: 0.0, time, near: 0.002 }
    }

    /// For distances in dots, where the last half of one can't be seen.
    pub fn dots(time: f32) -> Self {
        Self { near: 0.4, ..Self::new(0.0, time) }
    }

    pub fn set(&mut self, to: f32) {
        self.to = to;
    }

    pub fn jump(&mut self, v: f32) {
        *self = Self { near: self.near, ..Self::new(v, self.time) };
    }

    /// Critically damped spring. Returns whether it is still moving.
    pub fn tick(&mut self, dt: f32) -> bool {
        if self.settled() {
            self.now = self.to;
            self.vel = 0.0;
            return false;
        }
        let omega = 2.0 / self.time.max(0.001);
        let x = omega * dt;
        let exp = 1.0 / (1.0 + x + 0.48 * x * x + 0.235 * x * x * x);
        let change = self.now - self.to;
        let temp = (self.vel + omega * change) * dt;
        self.vel = (self.vel - omega * temp) * exp;
        self.now = self.to + (change + temp) * exp;
        true
    }

    pub fn settled(&self) -> bool {
        (self.now - self.to).abs() < self.near && self.vel.abs() < self.near * 10.0
    }
}

/// Counts from 0 to 1 once.
#[derive(Clone, Copy, Debug)]
pub struct Fade {
    t: f32,
    pub secs: f32,
}

impl Fade {
    pub fn new(secs: f32) -> Self {
        Self { t: 0.0, secs }
    }
    pub fn done(secs: f32) -> Self {
        Self { t: secs, secs }
    }
    pub fn restart(&mut self) {
        self.t = 0.0;
    }
    pub fn tick(&mut self, dt: f32) -> bool {
        let moving = self.t < self.secs;
        self.t = (self.t + dt).min(self.secs);
        moving
    }
    pub fn linear(&self) -> f32 {
        if self.secs <= 0.0 { 1.0 } else { self.t / self.secs }
    }
    pub fn eased(&self) -> f32 {
        ease_out(self.linear())
    }
    pub fn finished(&self) -> bool {
        self.t >= self.secs
    }
}

pub fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glide_arrives_without_overshoot() {
        let mut g = Glide::new(0.0, 0.2);
        g.set(10.0);
        for _ in 0..240 {
            g.tick(1.0 / 60.0);
            assert!(g.now <= 10.01);
        }
        assert!(g.settled());
        assert_eq!(g.now, 10.0);
    }

    #[test]
    fn glide_is_the_same_at_any_rate() {
        let run = |fps: usize| {
            let mut g = Glide::new(0.0, 0.3);
            g.set(1.0);
            for _ in 0..fps / 5 {
                g.tick(1.0 / fps as f32);
            }
            g.now
        };
        assert!((run(30) - run(120)).abs() < 0.03);
    }
}
