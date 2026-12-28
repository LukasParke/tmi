use super::{Opts, Scene, Visual};
use crate::gfx::canvas::Canvas;

pub struct Bars;

impl Visual for Bars {
    fn draw(&mut self, cv: &mut Canvas, s: &Scene, o: &Opts) {
        let (w, h) = (cv.w as i32, cv.h as f32);
        let (bw, gap) = (o.f("width") as i32, o.f("gap") as i32);
        let n = ((w + gap) / (bw + gap)).max(1) as usize;
        let left = (w - (n as i32 * (bw + gap) - gap)) / 2;
        let fold = |l: Vec<f32>, r: Vec<f32>| -> Vec<f32> { l.into_iter().rev().chain(r).collect() };
        let (vals, peaks) = if o.on("stereo") && n > 3 {
            let half = |v: &[f32], k: usize| {
                (0..k).map(|i| crate::audio::analysis::sample(v, (i as f32 + 0.5) / k as f32)).collect()
            };
            let (a, b) = (n / 2, n - n / 2);
            (fold(half(&s.an.left, a), half(&s.an.right, b)), fold(half(&s.an.peaks, a), half(&s.an.peaks, b)))
        } else {
            (s.an.bars(n), s.an.peak_bars(n))
        };
        let (layout, shape, by_pitch) = (o.pick("layout"), o.pick("shape"), o.pick("paint") == "pitch");
        // A mirror under the bars only where there is room for one.
        let floor = if layout == "rise" && o.on("reflection") && h >= 24.0 { (h * 0.80).floor() } else { h };
        let (base, room) = match layout {
            "mirror" => (h * 0.5, h * 0.5),
            "split" => (0.0, h * 0.5),
            "hang" => (0.0, h),
            _ => (floor, floor),
        };
        let color = |i: usize, t: f32| {
            if by_pitch { s.hot(s.color(i as f32 / n as f32), t * t * 0.25) } else { s.color(t) }
        };
        if shape == "line" {
            // One curve instead of bars, with light under it.
            let ys: Vec<f32> = (0..w).map(|x| s.an.at(x as f32 / (w - 1).max(1) as f32)).collect();
            for (x, v) in ys.iter().enumerate() {
                let (x, tall) = (x as i32, v * (room - 1.0));
                let i = x as usize * n / w as usize;
                let mut span = |a: f32, b: f32, up: bool| {
                    cv.column(x, a, b, |y| {
                        let d = if up { base - y } else { y - base } / room;
                        (color(i, d), 0.10 + 0.5 * (d * room / tall.max(1.0)).clamp(0.0, 1.0).powi(2))
                    })
                };
                match layout {
                    "hang" => span(0.0, tall, false),
                    "mirror" => {
                        span(base - tall, base, true);
                        span(base, base + tall, false);
                    }
                    "split" => {
                        span(0.0, tall, false);
                        cv.column(x, h - tall, h, |y| {
                            (color(i, (h - y) / room), 0.10 + 0.5 * ((h - y) / tall.max(1.0)).powi(2))
                        });
                    }
                    _ => span(base - tall, base, true),
                }
            }
            for x in 1..w {
                let (a, b) = (ys[x as usize - 1] * (room - 1.0), ys[x as usize] * (room - 1.0));
                let i = x as usize * n / w as usize;
                let c = s.hot(color(i, ys[x as usize]), 0.25);
                let mut edge =
                    |f: &dyn Fn(f32) -> f32| cv.line((x as f32 - 0.5, f(a)), (x as f32 + 0.5, f(b)), 1.3, c, 1.0);
                match layout {
                    "hang" => edge(&|v| v),
                    "split" => {
                        edge(&|v| v);
                        edge(&|v| h - v);
                    }
                    "mirror" => {
                        edge(&|v| base - v);
                        edge(&|v| base + v);
                    }
                    _ => edge(&|v| base - v),
                }
            }
            return;
        }
        for i in 0..n {
            // A thin line stays when it is quiet, so the bars have a home.
            let v = vals[i] * (room - 1.0) + 1.0;
            for k in 0..bw {
                let x = left + i as i32 * (bw + gap) + k;
                let trim = if shape == "round" && bw >= 4 {
                    let d = ((k as f32 + 0.5) / bw as f32 * 2.0 - 1.0).abs();
                    (1.0 - (1.0 - d * d * 0.9).sqrt()) * bw as f32 * 0.6
                } else {
                    0.0
                };
                // On whole dots: a cell has two colours, so a soft edge would come out ragged.
                let tall = (v - trim).round().max(1.0);
                let blocks = shape == "blocks";
                let ink = |d: f32| {
                    let t = d / room;
                    let lit = if blocks && (d as i32) % 4 == 3 { 0.0 } else { 1.0 };
                    (color(i, t), lit * (0.72 + 0.28 * (d / v).clamp(0.0, 1.0)))
                };
                match layout {
                    "hang" => cv.column(x, 0.0, tall, ink),
                    "split" => {
                        cv.column(x, 0.0, tall, ink);
                        cv.column(x, h - tall, h, |y| ink(h - y));
                    }
                    "mirror" => {
                        cv.column(x, base - tall, base, |y| ink(base - y));
                        cv.column(x, base, base + tall, |y| ink(y - base));
                    }
                    _ => {
                        cv.column(x, base - tall, base, |y| ink(base - y));
                        if floor < h {
                            // Water: shorter, dimmer, fading out.
                            let deep = h - floor;
                            cv.column(x, base + 1.0, (base + 1.0 + tall * 0.45).min(h), |y| {
                                let d = (y - base) / deep;
                                let (c, a) = ink((y - base) / 0.45);
                                (c, a * 0.34 * (1.0 - d).max(0.0))
                            });
                        }
                    }
                }
                if o.on("peaks") {
                    let p = (peaks[i] * (room - 1.0) + 1.0).round();
                    if p > v + 0.8 {
                        let c = s.hot(color(i, peaks[i]), 0.35);
                        let mut cap = |y: f32| cv.column(x, y, y + 1.0, |_| (c, 0.9));
                        match layout {
                            "hang" => cap(p),
                            "split" => {
                                cap(p);
                                cap(h - p - 1.0);
                            }
                            "mirror" => {
                                cap(base - p - 1.0);
                                cap(base + p);
                            }
                            _ => cap(base - p - 1.0),
                        }
                    }
                }
            }
        }
    }
}
