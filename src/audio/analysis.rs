//! What the visualizers see: spectrum, loudness, beats and the wave itself.

use realfft::num_complex::Complex;
use realfft::{RealFftPlanner, RealToComplex};
use std::collections::VecDeque;
use std::sync::Arc;

/// Points on the frequency axis, evenly spaced to the ear.
pub const POINTS: usize = 240;
const LOW: f32 = 28.0;
const HIGH: f32 = 17_000.0;
const LONGEST: usize = 8192;
pub const PACE: f32 = 42.0;
/// Enough for the widest screen at the usual speed.
const MEMORY: usize = 900;

struct Window {
    size: usize,
    fft: Arc<dyn RealToComplex<f32>>,
    shape: Vec<f32>,
    input: Vec<f32>,
    output: Vec<Complex<f32>>,
}

pub struct Analyzer {
    /// Long windows tell low notes apart, short ones keep the highs quick.
    windows: Vec<Window>,
    pub sound: Vec<[f32; 2]>,
    raw: Vec<f32>,
    /// The spectrum, 0 to 1, low to high.
    pub spectrum: Vec<f32>,
    pub left: Vec<f32>,
    pub right: Vec<f32>,
    /// Loudest recent point, slowly falling.
    pub peaks: Vec<f32>,
    peak_speed: Vec<f32>,
    /// Spectra of the last while, newest first, at `PACE` a second.
    pub past: VecDeque<Box<[f32]>>,
    /// How many there have been.
    pub ticks: u64,
    tick: f32,
    ceiling: f32,
    pub level: [f32; 2],
    pub loud: f32,
    pub bass: f32,
    pub mid: f32,
    pub treble: f32,
    /// Jumps to 1 on a beat and decays.
    pub beat: f32,
    bass_slow: f32,
    since_beat: f32,
    /// Runs faster when the music is louder: a clock for things that flow.
    pub flow: f32,
    pub time: f32,
    pub sensitivity: f32,
    pub smoothing: f32,
}

impl Analyzer {
    pub fn new() -> Self {
        let mut planner = RealFftPlanner::new();
        let windows = [LONGEST, 4096, 1536]
            .map(|size| {
                let fft = planner.plan_fft_forward(size);
                let shape = (0..size)
                    .map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / (size - 1) as f32).cos())
                    .collect();
                let (input, output) = (fft.make_input_vec(), fft.make_output_vec());
                Window { size, fft, shape, input, output }
            })
            .into();
        Self {
            windows,
            sound: vec![[0.0; 2]; LONGEST],
            raw: vec![0.0; POINTS],
            spectrum: vec![0.0; POINTS],
            left: vec![0.0; POINTS],
            right: vec![0.0; POINTS],
            peaks: vec![0.0; POINTS],
            peak_speed: vec![0.0; POINTS],
            past: VecDeque::new(),
            ticks: 0,
            tick: 0.0,
            ceiling: -20.0,
            level: [0.0; 2],
            loud: 0.0,
            bass: 0.0,
            mid: 0.0,
            treble: 0.0,
            beat: 0.0,
            bass_slow: 0.0,
            since_beat: 1.0,
            flow: 0.0,
            time: 0.0,
            sensitivity: 1.0,
            smoothing: 0.5,
        }
    }

    pub fn hz(point: f32) -> f32 {
        LOW * (HIGH / LOW).powf(point / (POINTS - 1) as f32)
    }

    /// Look at the newest sound in `self.sound`.
    pub fn update(&mut self, rate: f32, dt: f32) {
        let dt = dt.clamp(0.001, 0.1);
        self.time += dt;
        let mut spectra = [vec![0.0; POINTS], vec![0.0; POINTS]];
        for (ch, out) in spectra.iter_mut().enumerate() {
            for w in &mut self.windows {
                let from = self.sound.len() - w.size;
                for ((i, s), k) in w.input.iter_mut().zip(&self.sound[from..]).zip(&w.shape) {
                    *i = s[ch] * k;
                }
                let _ = w.fft.process(&mut w.input, &mut w.output);
            }
            for (p, v) in out.iter_mut().enumerate() {
                let (a, b) = (Self::hz(p as f32 - 0.5), Self::hz(p as f32 + 0.5));
                let hz = (a * b).sqrt();
                // Blend the windows where they meet, so there is no seam.
                let t = [
                    1.0 - ramp(hz, 160.0, 420.0),
                    ramp(hz, 160.0, 420.0) * (1.0 - ramp(hz, 1400.0, 3200.0)),
                    ramp(hz, 1400.0, 3200.0),
                ];
                *v = self.windows.iter().zip(t).filter(|(_, t)| *t > 0.0).map(|(w, t)| t * band(w, a, b, rate)).sum();
            }
        }

        // Follow the loudest point, so quiet recordings fill the screen too.
        let db = |v: f32, p: usize| 20.0 * v.max(1e-7).log10() + 3.4 * (Self::hz(p as f32) / 1000.0).log2();
        let top = (0..POINTS).map(|p| db(spectra[0][p].max(spectra[1][p]), p)).fold(-90.0f32, f32::max);
        let speed = if top > self.ceiling { 6.0 } else { 0.22 };
        self.ceiling += (top.max(-46.0) - self.ceiling) * (1.0 - (-dt * speed).exp());

        let range = 46.0;
        let shape = |v: f32, p: usize| {
            let x = ((db(v, p) - self.ceiling) / range + 1.0).max(0.0);
            (x.powf(1.9) * 0.92 * self.sensitivity).min(1.0)
        };
        let fall = 2.2 + (1.0 - self.smoothing).powi(2) * 16.0;
        let rise = 1.0 - (-dt * (16.0 + (1.0 - self.smoothing) * 70.0)).exp();
        let mut moved = 0.0;
        for (p, (l, r)) in spectra[0].iter().zip(&spectra[1]).enumerate() {
            let (l, r) = (shape(*l, p), shape(*r, p));
            let m = l.max(r);
            moved += (m - self.raw[p]).max(0.0) * if p < POINTS / 3 { 2.0 } else { 0.6 };
            self.raw[p] = m;
            for (v, now) in [(&mut self.spectrum[p], m), (&mut self.left[p], l), (&mut self.right[p], r)] {
                *v = if now > *v {
                    *v + (now - *v) * rise
                } else {
                    (*v - (*v - now) * (1.0 - (-dt * fall).exp())).max(0.0)
                };
            }
            let s = self.spectrum[p];
            if s >= self.peaks[p] {
                self.peaks[p] = s;
                self.peak_speed[p] = -0.18;
            } else {
                self.peak_speed[p] += dt * 1.3;
                self.peaks[p] = (self.peaks[p] - self.peak_speed[p].max(0.0) * dt).max(s);
            }
        }

        self.tick += dt * PACE;
        while self.tick >= 1.0 {
            self.tick -= 1.0;
            self.ticks += 1;
            self.past.push_front(self.spectrum.as_slice().into());
            self.past.truncate(MEMORY);
        }

        let recent = &self.sound[self.sound.len() - 1600..];
        for c in 0..2 {
            let rms = (recent.iter().map(|s| s[c] * s[c]).sum::<f32>() / recent.len() as f32).sqrt();
            let v = (rms * 2.6 * self.sensitivity).min(1.0).powf(0.7);
            let k = if v > self.level[c] { 24.0 } else { 6.0 };
            self.level[c] += (v - self.level[c]) * (1.0 - (-dt * k).exp());
        }
        self.loud = (self.level[0] + self.level[1]) * 0.5;
        self.bass = self.range(28.0, 150.0);
        self.mid = self.range(250.0, 2000.0);
        self.treble = self.range(4000.0, 14_000.0);

        // A beat is a sudden rise in the lows, not a loud passage.
        let low = self.raw[..POINTS / 4].iter().sum::<f32>() / (POINTS / 4) as f32;
        self.since_beat += dt;
        self.beat *= (-dt * 5.0).exp();
        if low > self.bass_slow * 1.22 + 0.04 && moved > POINTS as f32 * 0.018 && self.since_beat > 0.18 {
            self.beat = 1.0;
            self.since_beat = 0.0;
        }
        self.bass_slow += (low - self.bass_slow) * (1.0 - (-dt * 4.0).exp());
        self.flow += dt * (0.25 + self.loud * 1.1 + self.bass * 0.9);
    }

    /// Gentle movement without any sound, for the sign-in screen.
    pub fn dream(&mut self, dt: f32) {
        self.time += dt;
        self.flow += dt * 0.7;
        let t = self.time;
        for p in 0..POINTS {
            let x = p as f32 / POINTS as f32;
            let v = 0.34 + 0.16 * (x * 9.0 + t * 0.7).sin() + 0.12 * (x * 23.0 - t * 1.1).sin();
            (self.spectrum[p], self.left[p], self.right[p], self.peaks[p]) = (v, v, v, v);
        }
        (self.loud, self.bass, self.mid, self.treble) = (0.4, 0.4, 0.35, 0.3);
    }

    fn range(&self, a: f32, b: f32) -> f32 {
        let at = |hz: f32| ((hz / LOW).ln() / (HIGH / LOW).ln() * (POINTS - 1) as f32) as usize;
        let part = &self.spectrum[at(a)..=at(b).min(POINTS - 1)];
        part.iter().sum::<f32>() / part.len() as f32
    }

    /// The spectrum in `n` bars.
    pub fn bars(&self, n: usize) -> Vec<f32> {
        resize(&self.spectrum, n)
    }
    pub fn peak_bars(&self, n: usize) -> Vec<f32> {
        resize(&self.peaks, n)
    }

    /// The spectrum at a point from 0 to 1, smoothly between points.
    pub fn at(&self, t: f32) -> f32 {
        sample(&self.spectrum, t)
    }

    /// Everything has come to rest, so nothing needs drawing.
    pub fn still(&self) -> bool {
        self.loud < 0.004 && self.peaks.iter().all(|p| *p < 0.012)
    }
}

pub fn sample(v: &[f32], t: f32) -> f32 {
    let x = t.clamp(0.0, 1.0) * (v.len() - 1) as f32;
    let i = (x as usize).min(v.len() - 2);
    let f = x - i as f32;
    v[i] + (v[i + 1] - v[i]) * (f * f * (3.0 - 2.0 * f))
}

fn resize(v: &[f32], n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| {
            let (a, b) = (i as f32 / n as f32 * v.len() as f32, (i + 1) as f32 / n as f32 * v.len() as f32);
            if b - a < 1.5 {
                return sample(v, (i as f32 + 0.5) / n as f32);
            }
            let part = &v[a as usize..(b.ceil() as usize).min(v.len())];
            let mean = part.iter().sum::<f32>() / part.len() as f32;
            part.iter().copied().fold(0.0, f32::max) * 0.65 + mean * 0.35
        })
        .collect()
}

fn ramp(x: f32, a: f32, b: f32) -> f32 {
    ((x.ln() - a.ln()) / (b.ln() - a.ln())).clamp(0.0, 1.0)
}

/// The strongest level between two frequencies.
fn band(w: &Window, a: f32, b: f32, rate: f32) -> f32 {
    let per = rate / w.size as f32;
    let mag = |i: usize| w.output.get(i).map_or(0.0, |c| c.norm()) * 4.0 / w.size as f32;
    let (lo, hi) = (a / per, b / per);
    if hi - lo < 1.0 {
        let x = (lo + hi) * 0.5;
        let f = x.fract();
        let f = f * f * (3.0 - 2.0 * f);
        return mag(x as usize) * (1.0 - f) + mag(x as usize + 1) * f;
    }
    (lo as usize..=hi as usize).map(mag).fold(0.0, f32::max)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(a: &mut Analyzer, hz: f32, amp: f32, frames: usize) {
        for f in 0..frames {
            for (i, s) in a.sound.iter_mut().enumerate() {
                let t = (f * 800 + i) as f32 / 48_000.0;
                *s = [(std::f32::consts::TAU * hz * t).sin() * amp; 2];
            }
            a.update(48_000.0, 1.0 / 60.0);
        }
    }

    #[test]
    fn a_tone_peaks_where_it_sounds() {
        for hz in [55.0, 440.0, 1000.0, 6000.0] {
            let mut a = Analyzer::new();
            play(&mut a, hz, 0.4, 60);
            let top = (0..POINTS).max_by(|x, y| a.spectrum[*x].total_cmp(&a.spectrum[*y])).unwrap();
            let at = Analyzer::hz(top as f32);
            assert!((at / hz).log2().abs() < 0.12, "{hz} Hz showed up at {at} Hz");
            assert!(a.spectrum[top] > 0.7);
        }
    }

    #[test]
    fn quiet_music_fills_the_range_and_silence_settles() {
        let mut a = Analyzer::new();
        play(&mut a, 440.0, 0.02, 400);
        assert!(a.spectrum.iter().copied().fold(0.0, f32::max) > 0.6);
        a.sound.fill([0.0; 2]);
        for _ in 0..600 {
            a.update(48_000.0, 1.0 / 60.0);
        }
        assert!(a.still());
    }
}
