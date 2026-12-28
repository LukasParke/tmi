//! From compressed bytes to stereo frames at the rate of the sound card.

use super::resample::Resampler;
use super::stream::Stream;
use anyhow::{Context, Result, anyhow};
use std::sync::Arc;
use symphonia::core::codecs::audio::{AudioDecoder, AudioDecoderOptions};
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, FormatReader, SeekMode, SeekTo, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::units::{Time, TimeBase, Timestamp};

pub struct Decoder {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track: u32,
    base: Option<TimeBase>,
    /// `None` keeps the rate of the file.
    out_rate: Option<u32>,
    in_rate: u32,
    resampler: Option<Resampler>,
    samples: Vec<f32>,
    frames: Vec<[f32; 2]>,
    /// Drop decoded frames before this time: seeks land a little early.
    skip_to: Option<f64>,
}

impl Decoder {
    pub fn open(stream: &Arc<Stream>, ext: &str, out_rate: Option<u32>, patient: bool) -> Result<Self> {
        let source = MediaSourceStream::new(Box::new(stream.reader(patient)), Default::default());
        let mut hint = Hint::new();
        hint.with_extension(ext);
        let format = symphonia::default::get_probe()
            .probe(&hint, source, FormatOptions::default(), MetadataOptions::default())
            .context("this audio format isn't recognised")?;
        let track = format.default_track(TrackType::Audio).ok_or_else(|| anyhow!("the file has no audio"))?;
        let params = track
            .codec_params
            .as_ref()
            .and_then(|p| p.audio())
            .ok_or_else(|| anyhow!("the audio format isn't described"))?;
        let decoder = symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .context("this codec can't be played")?;
        let (id, base) = (track.id, track.time_base);
        Ok(Self {
            format,
            decoder,
            track: id,
            base,
            out_rate,
            in_rate: 0,
            resampler: None,
            samples: vec![],
            frames: vec![],
            skip_to: None,
        })
    }

    fn secs(&self, ts: Timestamp) -> Option<f64> {
        let b = self.base?;
        Some(ts.get() as f64 * b.numer.get() as f64 / b.denom.get() as f64)
    }

    pub fn seek(&mut self, secs: f64) -> Result<()> {
        // MP3 and AAC frames lean on the ones before them. Decode a few more and drop them.
        let time = Time::try_from_secs_f64((secs - 0.12).max(0.0)).context("not a time")?;
        self.format.seek(SeekMode::Accurate, SeekTo::Time { time, track_id: Some(self.track) })?;
        self.decoder.reset();
        self.resampler = None;
        self.in_rate = 0;
        self.skip_to = Some(secs);
        Ok(())
    }

    /// Append the next packet to `out`. Returns false at the end of the track.
    pub fn next(&mut self, out: &mut Vec<[f32; 2]>) -> Result<bool> {
        loop {
            let packet = match self.format.next_packet() {
                Ok(Some(p)) => p,
                Ok(None) => return Ok(self.end(out)),
                Err(Error::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => return Ok(self.end(out)),
                Err(Error::ResetRequired) => return Ok(self.end(out)),
                Err(e) => return Err(e.into()),
            };
            if packet.track_id != self.track {
                continue;
            }
            let at = self.secs(packet.pts);
            let audio = match self.decoder.decode(&packet) {
                Ok(a) => a,
                // One damaged packet is a click, not the end of the song.
                Err(Error::DecodeError(_)) => continue,
                Err(e) => return Err(e.into()),
            };
            let (rate, channels) = (audio.spec().rate(), audio.spec().channels().count());
            if channels == 0 || rate == 0 || audio.frames() == 0 {
                continue;
            }
            self.samples.resize(audio.samples_interleaved(), 0.0);
            audio.copy_to_slice_interleaved(&mut self.samples);
            self.frames.clear();
            self.frames.extend(self.samples.chunks_exact(channels).map(downmix));
            if let (Some(to), Some(at)) = (self.skip_to, at) {
                let drop = ((to - at) * rate as f64).round().max(0.0) as usize;
                if drop >= self.frames.len() {
                    continue;
                }
                self.frames.drain(..drop);
                self.skip_to = None;
            }
            if self.in_rate != rate {
                if let Some(r) = &mut self.resampler {
                    r.finish(out);
                }
                self.in_rate = rate;
                self.resampler = Some(Resampler::new(rate, self.out_rate.unwrap_or(rate)));
            }
            if let Some(r) = &mut self.resampler {
                r.push(&self.frames, out);
            }
            return Ok(true);
        }
    }

    fn end(&mut self, out: &mut Vec<[f32; 2]>) -> bool {
        if let Some(mut r) = self.resampler.take() {
            r.finish(out);
        }
        false
    }
}

/// Fold any channel layout into two. Order: L R C LFE, then pairs around the room.
fn downmix(f: &[f32]) -> [f32; 2] {
    const K: f32 = std::f32::consts::FRAC_1_SQRT_2;
    match f {
        [m] => [*m, *m],
        [l, r] => [*l, *r],
        [l, r, c] => [(l + c * K) * 0.7, (r + c * K) * 0.7],
        [l, r, a, b] => [(l + a * K) * 0.7, (r + b * K) * 0.7],
        [l, r, c, _lfe, rest @ ..] => {
            let mut o = [l + c * K, r + c * K];
            for (i, s) in rest.iter().enumerate() {
                o[i % 2] += s * K;
            }
            o.map(|v| v * 0.5)
        }
        [] => [0.0; 2],
    }
}

/// The outline of a whole track, 0 to 1, from the finished download.
pub fn outline(stream: &Arc<Stream>, ext: &str, points: usize) -> Option<Vec<f32>> {
    let mut d = Decoder::open(stream, ext, None, true).ok()?;
    let (mut frames, mut blocks) = (vec![], vec![]);
    let (mut sum, mut n) = (0.0f64, 0usize);
    loop {
        frames.clear();
        let more = d.next(&mut frames).ok()?;
        for f in &frames {
            sum += (f[0] * f[0] + f[1] * f[1]) as f64;
            n += 1;
            if n == 1024 {
                blocks.push((sum / n as f64 / 2.0).sqrt() as f32);
                (sum, n) = (0.0, 0);
            }
        }
        if !more {
            break;
        }
    }
    if blocks.len() < 8 {
        return None;
    }
    let peak = blocks.iter().copied().fold(1e-4, f32::max);
    // Loud masters are loud all the way. Measure from their quiet parts, so the outline has a shape.
    let mut sorted = blocks.clone();
    sorted.sort_by(f32::total_cmp);
    let quiet = (sorted[sorted.len() / 12] * 0.75).min(peak * 0.6);
    Some(
        (0..points)
            .map(|i| {
                let a = i * blocks.len() / points;
                let b = ((i + 1) * blocks.len() / points).clamp(a + 1, blocks.len());
                let part = &blocks[a..b];
                let mean = part.iter().sum::<f32>() / part.len() as f32;
                let top = part.iter().copied().fold(0.0, f32::max);
                (((mean * 0.6 + top * 0.4) - quiet) / (peak - quiet)).max(0.04).powf(0.8)
            })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One second of a quiet tone, and whether it decodes to one second.
    fn plays(data: Vec<u8>, ext: &str) {
        let mut d = Decoder::open(&Stream::of_bytes(data), ext, Some(48_000), true).unwrap();
        let mut out = vec![];
        while d.next(&mut out).unwrap() {}
        assert!((47_000..52_000).contains(&out.len()), "{ext}: {} samples", out.len());
        let loudest = out.iter().map(|s| s[0].abs()).fold(0.0, f32::max);
        assert!((0.15..0.35).contains(&loudest), "{ext}: {loudest}");
    }

    #[test]
    fn a_wave_file_plays() {
        let (rate, n) = (44_100u32, 44_100u32);
        let mut f = b"RIFF".to_vec();
        f.extend((36 + n * 4).to_le_bytes());
        f.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
        f.extend(rate.to_le_bytes());
        f.extend((rate * 4).to_le_bytes());
        f.extend(b"\x04\0\x10\0data");
        f.extend((n * 4).to_le_bytes());
        for i in 0..n {
            let v = (0.25 * 32767.0 * (i as f32 * 440.0 * std::f32::consts::TAU / rate as f32).sin()) as i16;
            f.extend(v.to_le_bytes());
            f.extend(v.to_le_bytes());
        }
        plays(f, "wav");
    }

    /// `TMI_FILES=folder cargo test formats -- --ignored`, with one second of a tone at a quarter of full scale in each file.
    #[test]
    #[ignore = "needs files"]
    fn all_formats_play() {
        for f in std::fs::read_dir(std::env::var("TMI_FILES").unwrap()).unwrap() {
            let path = f.unwrap().path();
            plays(std::fs::read(&path).unwrap(), path.extension().unwrap().to_str().unwrap());
        }
    }
}
