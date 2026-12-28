//! Procedural cover art: every cover is a little shader.

use crate::synth::Rng;
use image::{Rgb, RgbImage};

type C = [f32; 3];
fn mix(a: C, b: C, t: f32) -> C {
    let t = t.clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
fn hex(h: u32) -> C {
    [(h >> 16 & 255) as f32 / 255.0, (h >> 8 & 255) as f32 / 255.0, (h & 255) as f32 / 255.0]
}
fn ramp(cs: &[C], t: f32) -> C {
    let t = t.clamp(0.0, 0.9999) * (cs.len() - 1) as f32;
    let i = t as usize;
    mix(cs[i], cs[i + 1], t.fract())
}
fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn hash(x: i32, y: i32, s: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374_761_393) ^ (y as u32).wrapping_mul(668_265_263) ^ s.wrapping_mul(2_246_822_519);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xFFFFFF) as f32 / 16_777_216.0
}
fn noise(x: f32, y: f32, s: u32) -> f32 {
    let (xi, yi) = (x.floor(), y.floor());
    let (u, v) = (smooth(0.0, 1.0, x - xi), smooth(0.0, 1.0, y - yi));
    let (i, j) = (xi as i32, yi as i32);
    let a = hash(i, j, s) * (1.0 - u) + hash(i + 1, j, s) * u;
    let b = hash(i, j + 1, s) * (1.0 - u) + hash(i + 1, j + 1, s) * u;
    a * (1.0 - v) + b * v
}
fn fbm(mut x: f32, mut y: f32, s: u32) -> f32 {
    let (mut a, mut v) = (0.5, 0.0);
    for k in 0..6 {
        v += a * noise(x, y, s + k);
        x = x * 2.03 + 11.3;
        y = y * 2.03 + 4.7;
        a *= 0.5;
    }
    v
}

pub fn palettes(name: &str) -> Vec<C> {
    let p: &[u32] = match name {
        "sunset" => &[0x1a0b2e, 0x5b1a6b, 0xd6336c, 0xff8a3d, 0xffd56b],
        "ocean" => &[0x04131f, 0x0b3c5d, 0x1d7a8c, 0x5cc8b8, 0xe8f7e4],
        "ember" => &[0x120505, 0x4a0f12, 0xb3261e, 0xf2762e, 0xffe08a],
        "forest" => &[0x07120c, 0x173b2a, 0x3b7a57, 0x9cc48a, 0xf1ecc9],
        "violet" => &[0x0d0a1f, 0x2c1f63, 0x6a4bd1, 0xc08cf0, 0xfbd7ff],
        "ice" => &[0x0a1022, 0x23406e, 0x5b8fd0, 0xaed8f2, 0xf6fbff],
        "sand" => &[0x221510, 0x6b3e2a, 0xc47d4c, 0xe9bf83, 0xfaf0d7],
        "acid" => &[0x0b0f0a, 0x1d4d2b, 0x5fbf2f, 0xd4f24b, 0xfaffd1],
        "rose" => &[0x1c0b14, 0x5e1f3c, 0xc04a72, 0xf39ab0, 0xffe9e4],
        _ => &[0x0c0c10, 0x2b2d3a, 0x6c7086, 0xbac2de, 0xf5f5fa],
    };
    p.iter().map(|h| hex(*h)).collect()
}

pub fn cover(kind: &str, palette: &str, seed: u64, size: u32) -> RgbImage {
    let cs = palettes(palette);
    let mut rng = Rng::new(seed ^ 0xA57);
    let s = (rng.next() & 0xFFFF) as u32;
    let r: [f32; 24] = std::array::from_fn(|_| rng.f());
    let shade = |u: f32, v: f32| -> C {
        match kind {
            "sun" => {
                let horizon = 0.62;
                if v < horizon {
                    let mut c = ramp(&cs[..4], v / horizon);
                    let d = ((u - 0.5).powi(2) + (v - 0.42).powi(2)).sqrt();
                    let band = v > 0.40 && ((v - 0.40) * 26.0).fract() < (v - 0.38) * 2.6;
                    if d < 0.25 && !band {
                        c = mix(cs[4], cs[2], (v - 0.17) / 0.46);
                    }
                    c = mix(c, cs[3], (1.0 - (d - 0.25) * 5.0).clamp(0.0, 1.0) * 0.35);
                    let ridge = horizon - 0.10 * fbm(u * 5.0, 1.0, s) + 0.02;
                    if v > ridge { cs[0] } else { c }
                } else {
                    let z = 0.09 / (v - horizon + 0.012);
                    let gx = ((u - 0.5) * z * 9.0).fract().abs();
                    let gy = (z * 3.2).fract();
                    let w = 0.05 + 0.03 * z;
                    let line = (1.0 - (gx.min(1.0 - gx) / w)).max(1.0 - gy.min(1.0 - gy) / (w * 1.2)).clamp(0.0, 1.0);
                    mix(cs[0], cs[2], line * (1.0 - (z / 7.5)).clamp(0.0, 1.0))
                }
            }
            "peaks" => {
                let mut c = ramp(&[cs[4], cs[3], cs[2]], v * 1.3);
                let d = ((u - 0.3 - 0.4 * r[0]).powi(2) + (v - 0.27).powi(2)).sqrt();
                c = mix(c, cs[4], smooth(0.105, 0.10, d));
                for k in 0..6 {
                    let f = k as f32 / 5.0;
                    let h = 0.40 + f * 0.13 - 0.30 * (1.0 - f * 0.55) * (fbm(u * (2.0 + f * 3.0) + k as f32 * 9.1, k as f32, s) - 0.45);
                    if v > h {
                        c = mix(ramp(&cs, 0.62 - f * 0.60), cs[3], (0.22 - (v - h)).max(0.0) * (1.0 - f) * 1.2);
                    }
                }
                c
            }
            "rings" => {
                let (x, y) = (u - 0.5, v - 0.5);
                let a = y.atan2(x);
                let d = (x * x + y * y).sqrt() + 0.016 * (a * 5.0 + r[1] * 6.0).sin() + 0.05 * (fbm(u * 3.0, v * 3.0, s) - 0.5);
                let k = (d * 17.0).floor();
                let t = hash(k as i32, 3, s);
                let edge = smooth(0.0, 0.10, (d * 17.0).fract()) * smooth(1.0, 0.90, (d * 17.0).fract());
                let c = ramp(&cs, (t * 0.75 + 0.2) * (1.0 - d * 0.55));
                mix(cs[0], c, edge * smooth(0.72, 0.60, d))
            }
            "flow" => {
                let q = fbm(u * 2.4, v * 2.4, s);
                let w = fbm(u * 2.4 + q * 3.4, v * 2.4 + q * 2.1 + 5.0, s + 9);
                let t = (w * 1.7 - 0.25 + 0.12 * ((w * 46.0).sin())).clamp(0.0, 1.0);
                ramp(&cs, t)
            }
            "glass" => {
                let (gx, gy) = (u * 6.0, v * 6.0);
                let (mut a, mut b, mut id) = (9.0f32, 9.0f32, 0.0);
                for i in -1..=1 {
                    for j in -1..=1 {
                        let (cx, cy) = (gx.floor() as i32 + i, gy.floor() as i32 + j);
                        let (px, py) = (cx as f32 + hash(cx, cy, s), cy as f32 + hash(cx, cy, s + 1));
                        let d = ((px - gx).powi(2) + (py - gy).powi(2)).sqrt();
                        if d < a {
                            b = a;
                            a = d;
                            id = hash(cx, cy, s + 2);
                        } else if d < b {
                            b = d;
                        }
                    }
                }
                let c = ramp(&cs, 0.18 + id * 0.78);
                mix(cs[0], mix(c, cs[4], (0.5 - a).max(0.0) * 0.5), smooth(0.02, 0.09, b - a))
            }
            "bauhaus" => {
                let n = 4.0;
                let (cx, cy) = ((u * n).floor() as i32, (v * n).floor() as i32);
                let (x, y) = ((u * n).fract(), (v * n).fract());
                let bg = ramp(&cs, hash(cx, cy, s) * 0.95);
                let fg = ramp(&cs, (hash(cx, cy, s) + 0.33 + hash(cx, cy, s + 4) * 0.34).fract());
                let inside = match (hash(cx, cy, s + 7) * 6.0) as u32 {
                    0 => (x - 0.5).hypot(y - 0.5) < 0.40,
                    1 => x.hypot(y) < 0.98,
                    2 => (1.0 - x).hypot(1.0 - y) < 0.98,
                    3 => x > y,
                    4 => (x - 0.5).hypot(y) < 0.5 || (x - 0.5).hypot(1.0 - y) < 0.5,
                    _ => (y * 5.0).fract() < 0.5,
                };
                if inside { fg } else { bg }
            }
            "nebula" => {
                let q = fbm(u * 3.0, v * 3.0, s);
                let w = fbm(u * 3.0 + q * 2.6, v * 3.0 - q * 2.0, s + 5);
                let d = ((u - 0.5).powi(2) + (v - 0.5).powi(2)).sqrt();
                let mut c = ramp(&cs, ((w - 0.22) * 2.0 * (1.08 - d * 1.25)).clamp(0.0, 1.0));
                let (cx, cy) = ((u * 90.0) as i32, (v * 90.0) as i32);
                if hash(cx, cy, s + 77) > 0.975 {
                    let p = ((u * 90.0).fract() - 0.5).hypot((v * 90.0).fract() - 0.5);
                    c = mix(c, [1.0; 3], smooth(0.42, 0.05, p) * hash(cx, cy, s + 78));
                }
                c
            }
            "ridges" => {
                let mut c = mix(cs[0], cs[1], v * 0.4);
                for k in 0..34 {
                    let base = 0.16 + k as f32 * 0.021;
                    let e = (-((u - 0.5) * 4.1).powi(2)).exp();
                    let h = base - e * 0.20 * fbm(u * 11.0, k as f32 * 1.7, s).powf(1.7) * 1.5;
                    if v > h && (0.10..0.90).contains(&u) {
                        c = if v < h + 0.0042 { ramp(&cs[2..], k as f32 / 34.0) } else { mix(cs[0], cs[1], v * 0.4) };
                    }
                }
                c
            }
            "moon" => {
                let (mx, my) = (0.5, 0.34);
                let d = (u - mx).hypot(v - my);
                let mut c = ramp(&cs[..3], v * 1.1);
                c = mix(c, cs[3], (0.5 - d).max(0.0) * 0.9);
                if d < 0.17 {
                    c = mix(cs[4], cs[3], fbm(u * 9.0, v * 9.0, s) * 0.9);
                }
                if v > 0.64 {
                    let dy = v - 0.64;
                    let w = 0.03 + dy * 0.42;
                    let shimmer = noise(u * 26.0, v * 130.0 / (0.4 + dy * 3.0), s);
                    c = mix(cs[0], cs[1], dy * 1.8);
                    let g = smooth(w, 0.0, (u - mx).abs()) * smooth(0.42, 0.72, shimmer);
                    c = mix(c, cs[4], g);
                }
                c
            }
            _ => {
                let n = 34.0;
                let (x, y) = (u * n + (v * n).floor() % 2.0 * 0.5, v * n);
                let (cu, cv) = (x.floor() / n, y.floor() / n);
                let t = fbm(cu * 3.0, cv * 3.0, s);
                let d = (x.fract() - 0.5).hypot(y.fract() - 0.5);
                mix(cs[4], ramp(&cs[..4], (1.0 - cv) * 0.9 + t * 0.3 - 0.1), smooth(0.03, -0.03, d - t * 0.78))
            }
        }
    };
    // 2x2 supersampling keeps the hard edges clean.
    RgbImage::from_fn(size, size, |x, y| {
        let mut c = [0.0f32; 3];
        for (dx, dy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
            let p = shade((x as f32 + dx) / size as f32, (y as f32 + dy) / size as f32);
            for i in 0..3 {
                c[i] += p[i].clamp(0.0, 1.0) * 0.25;
            }
        }
        let g = (hash(x as i32, y as i32, 5) - 0.5) * 0.022;
        Rgb(std::array::from_fn(|i| ((c[i] + g).clamp(0.0, 1.0) * 255.0) as u8))
    })
}
