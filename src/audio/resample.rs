//! A windowed-sinc resampler for stereo, fed in pieces of any size.

const TAPS: usize = 48;
const PHASES: usize = 512;

pub struct Resampler {
    step: f64,
    /// Position of the next output sample, in input frames from `hist` on.
    pos: f64,
    table: Vec<f32>,
    hist: Vec<[f32; 2]>,
    pub passthrough: bool,
}

impl Resampler {
    pub fn new(from: u32, to: u32) -> Self {
        let step = from as f64 / to as f64;
        // Going down, the filter also removes what the lower rate can't hold.
        let cutoff = 0.965 * (1.0 / step).min(1.0);
        let half = TAPS as f64 / 2.0;
        let mut table = Vec::with_capacity((PHASES + 1) * TAPS);
        for p in 0..=PHASES {
            let frac = p as f64 / PHASES as f64;
            let row: Vec<f64> = (0..TAPS)
                .map(|i| {
                    let x = i as f64 - (half - 1.0) - frac;
                    let s = std::f64::consts::PI * x * cutoff;
                    let sinc = if s.abs() < 1e-9 { 1.0 } else { s.sin() / s };
                    sinc * kaiser(x / half, 9.0)
                })
                .collect();
            let sum: f64 = row.iter().sum();
            table.extend(row.iter().map(|v| (v / sum) as f32));
        }
        Self { step, pos: 0.0, table, hist: vec![[0.0; 2]; TAPS / 2 - 1], passthrough: from == to }
    }

    pub fn push(&mut self, input: &[[f32; 2]], out: &mut Vec<[f32; 2]>) {
        if self.passthrough {
            out.extend_from_slice(input);
            return;
        }
        self.hist.extend_from_slice(input);
        while self.pos as usize + TAPS <= self.hist.len() {
            let at = self.pos as usize;
            let ph = (self.pos - at as f64) * PHASES as f64;
            let (p, f) = (ph as usize, ph.fract() as f32);
            let a = &self.table[p * TAPS..(p + 1) * TAPS];
            let b = &self.table[(p + 1) * TAPS..(p + 2) * TAPS];
            let mut acc = [0.0f32; 2];
            for ((s, a), b) in self.hist[at..at + TAPS].iter().zip(a).zip(b) {
                let w = a + (b - a) * f;
                acc[0] += s[0] * w;
                acc[1] += s[1] * w;
            }
            out.push(acc);
            self.pos += self.step;
        }
        let used = (self.pos as usize).min(self.hist.len());
        self.hist.drain(..used);
        self.pos -= used as f64;
    }

    /// Push out what the filter still holds, so the last notes aren't cut.
    pub fn finish(&mut self, out: &mut Vec<[f32; 2]>) {
        if !self.passthrough {
            self.push(&[[0.0; 2]; TAPS / 2], out);
        }
    }
}

fn kaiser(x: f64, beta: f64) -> f64 {
    if x.abs() >= 1.0 { 0.0 } else { bessel(beta * (1.0 - x * x).sqrt()) / bessel(beta) }
}
fn bessel(x: f64) -> f64 {
    let (mut sum, mut term) = (1.0, 1.0);
    for k in 1..32 {
        term *= (x / (2.0 * k as f64)).powi(2);
        sum += term;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(rate: f64, hz: f64, n: usize) -> Vec<[f32; 2]> {
        (0..n).map(|i| (std::f64::consts::TAU * hz * i as f64 / rate).sin() as f32 * 0.5).map(|v| [v, -v]).collect()
    }

    #[test]
    fn a_tone_stays_a_tone_in_any_chunking() {
        for (from, to) in [(44_100u32, 48_000u32), (96_000, 48_000), (48_000, 44_100)] {
            let input = tone(from as f64, 1000.0, from as usize / 2);
            let mut r = Resampler::new(from, to);
            let mut out = vec![];
            for (i, c) in input.chunks(377).enumerate() {
                r.push(&c[..c.len() / (1 + i % 2)], &mut out);
                r.push(&c[c.len() / (1 + i % 2)..], &mut out);
            }
            r.finish(&mut out);
            let want = tone(to as f64, 1000.0, out.len());
            assert!((out.len() as i64 - to as i64 / 2).abs() < 4, "length {}", out.len());
            let err = out[200..out.len() - 200]
                .iter()
                .zip(&want[200..])
                .map(|(a, b)| (a[0] - b[0]).abs())
                .fold(0.0, f32::max);
            assert!(err < 0.002, "{from}->{to}: {err}");
        }
    }

    #[test]
    fn what_does_not_fit_is_removed() {
        let mut out = vec![];
        Resampler::new(96_000, 44_100).push(&tone(96_000.0, 30_000.0, 48_000), &mut out);
        let peak = out[500..].iter().map(|s| s[0].abs()).fold(0.0, f32::max);
        assert!(peak < 0.001, "{peak}");
    }
}
