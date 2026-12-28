//! Playback. One thread decodes into a ring buffer; the sound card's callback
//! empties it, fades at every start and stop, and leaves a copy for the visualizers.

use super::decode::Decoder;
use super::stream::Stream;
use anyhow::{Context, Result, anyhow};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use crossbeam_channel::{Receiver, Sender, unbounded};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU32, AtomicU64, Ordering::*};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Opens the audio of a track from a time on, for sources that can't seek by byte.
pub type Reopen = Box<dyn Fn(f64) -> Arc<Stream> + Send>;

pub struct Load {
    /// Tells apart two plays of the same track.
    pub uid: u64,
    pub stream: Arc<Stream>,
    pub ext: String,
    /// Loudness correction as a factor.
    pub gain: f32,
    pub start: f64,
    pub reopen: Option<Reopen>,
}

enum Cmd {
    Play(Box<Load>),
    Next(Option<Box<Load>>),
    Seek(f64),
    Resume,
    Stop,
    Quit,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    /// This track is now the one you hear.
    Started(u64),
    /// The last track ran out and nothing follows.
    Ended,
    Failed(u64, String),
    /// There is no way to make sound, and why.
    NoDevice(String),
}

const TAP: usize = 1 << 15;

/// Shared between the callback, the engine and the interface, without locks in the callback.
struct Shared {
    playing: AtomicBool,
    flush: AtomicBool,
    volume: AtomicU32,
    /// Frames heard since the start.
    heard: AtomicU64,
    starving: AtomicBool,
    broken: AtomicBool,
    rate: AtomicU32,
    /// The newest sound handed to the system, silence included, in a ring.
    tap: Vec<AtomicU32>,
    /// How many frames that has been in all.
    tap_at: AtomicU64,
    epoch: Instant,
    /// When frame 0 of the tap would have left the speakers, in microseconds
    /// after `epoch`. This is the clock for everything that has to match what you hear.
    zero: AtomicI64,
    marks: Mutex<VecDeque<Mark>>,
}

impl Shared {
    /// Frames handed over that haven't been heard yet.
    fn behind(&self) -> u64 {
        let rate = self.rate.load(Relaxed) as i64;
        let played = (self.epoch.elapsed().as_micros() as i64 - self.zero.load(Relaxed)) * rate / 1_000_000;
        (self.tap_at.load(Acquire) as i64 - played).clamp(0, rate) as u64
    }
}

/// From this frame on, the sound belongs to this track at this time.
#[derive(Clone, Copy, Debug)]
struct Mark {
    frame: u64,
    uid: u64,
    secs: f64,
}

pub struct Player {
    cmd: Sender<Cmd>,
    shared: Arc<Shared>,
    current: Mutex<Option<Arc<Stream>>>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl Player {
    pub fn start(volume: f32, device: &str) -> (Self, Receiver<Event>) {
        let (cmd, commands) = unbounded();
        let (events, inbox) = unbounded();
        let shared = Arc::new(Shared {
            playing: AtomicBool::new(false),
            flush: AtomicBool::new(false),
            volume: AtomicU32::new(volume.to_bits()),
            heard: AtomicU64::new(0),
            starving: AtomicBool::new(false),
            broken: AtomicBool::new(false),
            rate: AtomicU32::new(48_000),
            tap: (0..TAP * 2).map(|_| AtomicU32::new(0)).collect(),
            tap_at: AtomicU64::new(0),
            epoch: Instant::now(),
            zero: AtomicI64::new(0),
            marks: Mutex::default(),
        });
        let (sh, device) = (shared.clone(), device.to_lowercase());
        let thread = std::thread::Builder::new()
            .name("audio".into())
            .spawn(move || Engine::new(sh, events, device).run(&commands))
            .ok();
        (Self { cmd, shared, current: Mutex::new(None), thread }, inbox)
    }

    fn send(&self, c: Cmd) {
        // The engine may be waiting for bytes that no longer matter.
        if let Some(s) = self.current.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
            s.interrupt();
        }
        let _ = self.cmd.send(c);
    }

    pub fn play(&self, load: Load, paused: bool) {
        let new = load.stream.clone();
        self.shared.playing.store(!paused, Release);
        self.send(Cmd::Play(Box::new(load)));
        *self.current.lock().unwrap_or_else(|e| e.into_inner()) = Some(new);
    }

    /// Queue the track that follows without a gap.
    pub fn next(&self, load: Option<Load>) {
        let _ = self.cmd.send(Cmd::Next(load.map(Box::new)));
    }

    /// The engine moved on to a preloaded track by itself.
    pub fn adopt(&self, stream: Arc<Stream>) {
        *self.current.lock().unwrap_or_else(|e| e.into_inner()) = Some(stream);
    }

    pub fn seek(&self, secs: f64) {
        self.send(Cmd::Seek(secs));
    }

    pub fn stop(&self) {
        self.shared.playing.store(false, Release);
        self.send(Cmd::Stop);
    }

    pub fn pause(&self) {
        self.shared.playing.store(false, Release);
    }

    pub fn resume(&self) {
        self.shared.playing.store(true, Release);
        let _ = self.cmd.send(Cmd::Resume);
    }

    pub fn playing(&self) -> bool {
        self.shared.playing.load(Acquire)
    }

    pub fn starving(&self) -> bool {
        self.playing() && self.shared.starving.load(Relaxed)
    }

    pub fn set_volume(&self, v: f32) {
        self.shared.volume.store(v.clamp(0.0, 1.0).to_bits(), Relaxed);
    }

    /// The track you hear and where it is, in seconds.
    pub fn position(&self) -> Option<(u64, f64)> {
        let behind = if self.playing() { self.shared.behind() } else { 0 };
        let heard = self.shared.heard.load(Acquire).saturating_sub(behind);
        let marks = self.shared.marks.lock().unwrap_or_else(|e| e.into_inner());
        let m = marks.iter().rev().find(|m| m.frame <= heard).or(marks.front())?;
        let rate = self.shared.rate.load(Relaxed) as f64;
        Some((m.uid, m.secs + heard.saturating_sub(m.frame) as f64 / rate))
    }

    pub fn rate(&self) -> f32 {
        self.shared.rate.load(Relaxed) as f32
    }

    /// Copy the sound that is in the air right now, oldest first.
    pub fn recent(&self, out: &mut [[f32; 2]]) {
        // A little ahead of the ear: a spectrum looks back over its window, and a frame takes a moment to appear.
        let lead = self.shared.rate.load(Relaxed) as u64 * 3 / 100;
        let n = out.len().min(TAP / 2);
        // Half the ring is all that is safe to look back over while the other half is being written.
        let back = self.shared.behind().saturating_sub(lead).min((TAP / 2 - n / 2) as u64);
        let at = self.shared.tap_at.load(Acquire).saturating_sub(back) as usize;
        for (i, o) in out.iter_mut().enumerate() {
            let k = (at + TAP * 2 - n + i) % TAP;
            *o = [0, 1].map(|c| f32::from_bits(self.shared.tap[k * 2 + c].load(Relaxed)));
        }
    }
}

impl Drop for Player {
    fn drop(&mut self) {
        self.shared.playing.store(false, Release);
        self.send(Cmd::Quit);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

struct Output {
    stream: cpal::Stream,
    ring: rtrb::Producer<[f32; 2]>,
    size: usize,
}

struct Current {
    uid: u64,
    decoder: Decoder,
    stream: Arc<Stream>,
    ext: String,
    gain: f32,
    reopen: Option<Reopen>,
    ended: bool,
}

struct Engine {
    shared: Arc<Shared>,
    /// Part of the name of the output to use; empty for the system's choice.
    wanted: String,
    events: Sender<Event>,
    out: Option<Output>,
    asleep: bool,
    current: Option<Current>,
    next: Option<Box<Load>>,
    /// The follower, opened ahead of time.
    ready: Option<Current>,
    pending: Vec<[f32; 2]>,
    sent: usize,
    pushed: u64,
    announced: u64,
    idle_since: Instant,
}

impl Engine {
    fn new(shared: Arc<Shared>, events: Sender<Event>, wanted: String) -> Self {
        Self {
            shared,
            wanted,
            events,
            out: None,
            asleep: false,
            current: None,
            next: None,
            ready: None,
            pending: vec![],
            sent: 0,
            pushed: 0,
            announced: 0,
            idle_since: Instant::now(),
        }
    }

    fn run(mut self, commands: &Receiver<Cmd>) {
        loop {
            // Sleep as long as there is nothing to do: half a buffer when playing.
            let wait = if self.current.is_none() {
                Duration::from_secs(3600)
            } else if self.full() || self.finished_decoding() {
                Duration::from_millis(if self.asleep { 1000 } else { 15 })
            } else {
                Duration::ZERO
            };
            match commands.recv_timeout(wait) {
                Ok(Cmd::Quit) | Err(crossbeam_channel::RecvTimeoutError::Disconnected) => {
                    self.fade_out();
                    self.drop_all();
                    return;
                }
                Ok(c) => self.handle(c),
                Err(crossbeam_channel::RecvTimeoutError::Timeout) => {}
            }
            self.announce();
            if self.shared.broken.swap(false, AcqRel) {
                self.revive();
            }
            self.rest();
            if self.current.is_some() {
                self.fill();
            }
        }
    }

    fn handle(&mut self, c: Cmd) {
        match c {
            Cmd::Play(load) => {
                self.fade_out();
                self.drop_all();
                self.set_mark(load.uid, load.start, true);
                self.announced = 0;
                let uid = load.uid;
                match self.open(*load) {
                    Ok(cur) => {
                        self.current = Some(cur);
                        self.wake();
                    }
                    Err(e) => self.fail(uid, &e),
                }
            }
            Cmd::Next(load) => {
                for old in
                    [self.next.take().map(|l| l.stream), self.ready.take().map(|c| c.stream)].into_iter().flatten()
                {
                    old.close();
                }
                self.next = load;
            }
            Cmd::Seek(to) => {
                self.fade_out();
                self.seek(to);
                self.wake();
            }
            Cmd::Resume => self.wake(),
            Cmd::Stop => {
                self.fade_out();
                self.drop_all();
                self.shared.marks.lock().unwrap_or_else(|e| e.into_inner()).clear();
            }
            Cmd::Quit => {}
        }
    }

    fn drop_all(&mut self) {
        if let Some(c) = self.current.take() {
            c.stream.close();
        }
        if let Some(c) = self.ready.take() {
            c.stream.close();
        }
        if let Some(n) = self.next.take() {
            n.stream.close();
        }
        self.pending.clear();
        self.sent = 0;
    }

    fn fail(&mut self, uid: u64, e: &anyhow::Error) {
        let _ = self.events.send(Event::Failed(uid, format!("{e:#}")));
    }

    fn open(&mut self, load: Load) -> Result<Current> {
        self.device()?;
        let rate = self.shared.rate.load(Relaxed);
        load.stream.clear_interrupt();
        let decoder =
            Decoder::open(&load.stream, &load.ext, Some(rate), false).map_err(|e| match load.stream.error() {
                Some(net) => anyhow!(net),
                None => e,
            })?;
        let mut cur = Current {
            uid: load.uid,
            decoder,
            stream: load.stream,
            ext: load.ext,
            gain: load.gain,
            reopen: load.reopen,
            ended: false,
        };
        if load.start > 0.05 && cur.reopen.is_none() {
            cur.decoder.seek(load.start)?;
        }
        Ok(cur)
    }

    fn seek(&mut self, to: f64) {
        self.pending.clear();
        self.sent = 0;
        let rate = self.shared.rate.load(Relaxed);
        let Some(cur) = &mut self.current else { return };
        cur.stream.clear_interrupt();
        cur.ended = false;
        let mut at = to;
        let done: Result<()> = (|| {
            if let Some(reopen) = &cur.reopen {
                // Plex starts converting at whole seconds.
                at = to.floor();
                cur.stream.close();
                cur.stream = reopen(at);
                cur.decoder = Decoder::open(&cur.stream, &cur.ext, Some(rate), false)?;
            } else if cur.decoder.seek(to).is_err() {
                // An interrupted read can leave a reader confused; the bytes are still here.
                cur.decoder = Decoder::open(&cur.stream, &cur.ext, Some(rate), false)?;
                cur.decoder.seek(to)?;
            }
            Ok(())
        })();
        let uid = cur.uid;
        if let Err(e) = done {
            cur.ended = true;
            // Past the end is the end, not a failure.
            if cur.stream.error().is_some() {
                self.fail(uid, &e);
            }
        }
        self.set_mark(uid, at, true);
    }

    /// Note which track the frames pushed from here on belong to.
    fn set_mark(&mut self, uid: u64, secs: f64, reset: bool) {
        let mut marks = self.shared.marks.lock().unwrap_or_else(|e| e.into_inner());
        if reset {
            marks.clear();
            self.pushed = self.shared.heard.load(Acquire);
        }
        while marks.len() > 4 {
            marks.pop_front();
        }
        marks.push_back(Mark { frame: self.pushed, uid, secs });
    }

    fn announce(&mut self) {
        if self.current.is_none() && self.announced == 0 {
            return;
        }
        let heard = self.shared.heard.load(Acquire);
        let uid = {
            let marks = self.shared.marks.lock().unwrap_or_else(|e| e.into_inner());
            marks.iter().rev().find(|m| m.frame <= heard).map(|m| m.uid)
        };
        if let Some(uid) = uid
            && uid != self.announced
            && (heard > 0 || self.current.is_some())
        {
            self.announced = uid;
            let _ = self.events.send(Event::Started(uid));
        }
        // All decoded and all heard.
        if self.current.as_ref().is_some_and(|c| c.ended)
            && self.ready.is_none()
            && self.next.is_none()
            && self.sent >= self.pending.len()
            && self.out.as_ref().is_none_or(|o| o.ring.slots() >= o.size)
        {
            self.drop_all();
            self.shared.playing.store(false, Release);
            let _ = self.events.send(Event::Ended);
        }
    }

    fn full(&self) -> bool {
        self.sent < self.pending.len() && self.out.as_ref().is_some_and(|o| o.ring.slots() < 512)
    }

    fn finished_decoding(&self) -> bool {
        self.current.as_ref().is_some_and(|c| c.ended)
            && self.ready.is_none()
            && self.next.is_none()
            && self.sent >= self.pending.len()
    }

    /// Decode a little and hand it over.
    fn fill(&mut self) {
        if self.sent >= self.pending.len() {
            self.pending.clear();
            self.sent = 0;
            self.decode();
        }
        let Some(out) = &mut self.out else { return };
        let n = out.ring.slots().min(self.pending.len() - self.sent);
        if n > 0
            && let Ok(chunk) = out.ring.write_chunk_uninit(n)
        {
            chunk.fill_from_iter(self.pending[self.sent..self.sent + n].iter().copied());
            self.sent += n;
            self.pushed += n as u64;
        }
        // Open the follower while this one still plays.
        if self.ready.is_none()
            && self.current.as_ref().is_some_and(|c| c.stream.complete() || c.ended)
            && let Some(load) = self.next.take()
        {
            let uid = load.uid;
            match self.open(*load) {
                Ok(c) => self.ready = Some(c),
                Err(e) => self.fail(uid, &e),
            }
        }
    }

    fn decode(&mut self) {
        let Some(cur) = &mut self.current else { return };
        if cur.ended {
            if let Some(next) = self.ready.take() {
                let uid = next.uid;
                self.current = Some(next);
                self.set_mark(uid, 0.0, false);
            }
            return;
        }
        match cur.decoder.next(&mut self.pending) {
            Ok(more) => {
                cur.ended = !more;
                if cur.gain != 1.0 {
                    let g = cur.gain;
                    self.pending.iter_mut().for_each(|f| *f = f.map(|s| s * g));
                }
            }
            // Woken up on purpose: a command is waiting.
            Err(_) if cur.stream.clear_interrupt() => {}
            Err(_) if cur.stream.is_closed() => {}
            Err(e) => {
                let e = cur.stream.error().map_or(e, |net| anyhow!(net));
                let uid = cur.uid;
                cur.ended = true;
                self.fail(uid, &e);
            }
        }
    }

    /// Let the callback fade to silence and empty the ring, so nothing clicks.
    fn fade_out(&mut self) {
        if self.out.is_none() || self.asleep {
            return self.sleep_flush();
        }
        self.shared.flush.store(true, Release);
        let start = Instant::now();
        while self.shared.flush.load(Acquire) {
            if start.elapsed() > Duration::from_millis(300) {
                self.shared.broken.store(true, Release);
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// The callback isn't running, so ask it to drop the old sound when it wakes.
    fn sleep_flush(&mut self) {
        if self.out.is_some() {
            self.wake_stream();
            self.asleep = false;
            self.fade_out();
        }
    }

    fn wake_stream(&mut self) {
        if let Some(o) = &self.out {
            let _ = o.stream.play();
        }
    }

    fn wake(&mut self) {
        self.idle_since = Instant::now();
        if self.asleep {
            self.wake_stream();
            self.asleep = false;
        }
    }

    /// Paused for a while: let the sound card go, and the battery with it.
    fn rest(&mut self) {
        if self.shared.playing.load(Acquire) {
            self.idle_since = Instant::now();
        } else if !self.asleep
            && self.idle_since.elapsed() > Duration::from_secs(4)
            && let Some(o) = &self.out
            && o.stream.pause().is_ok()
        {
            self.asleep = true;
        }
    }

    /// The device went away or changed. Open the new one and carry on from here.
    fn revive(&mut self) {
        let at = {
            let heard = self.shared.heard.load(Acquire);
            let marks = self.shared.marks.lock().unwrap_or_else(|e| e.into_inner());
            let rate = self.shared.rate.load(Relaxed) as f64;
            marks.iter().rev().find(|m| m.frame <= heard).map(|m| m.secs + (heard - m.frame) as f64 / rate)
        };
        self.out = None;
        self.asleep = false;
        self.shared.flush.store(false, Release);
        for _ in 0..20 {
            if self.device().is_ok() {
                if let Some(at) = at {
                    self.seek(at);
                }
                return;
            }
            std::thread::sleep(Duration::from_millis(250));
        }
    }

    fn device(&mut self) -> Result<()> {
        if self.out.is_some() {
            return Ok(());
        }
        match open_output(&self.shared, &self.wanted) {
            Ok(o) => {
                self.out = Some(o);
                Ok(())
            }
            Err(e) => {
                let _ = self.events.send(Event::NoDevice(format!("{e:#}")));
                Err(e)
            }
        }
    }
}

/// The sound servers first: they name the stream in mixers and move it between devices.
fn hosts() -> Vec<cpal::Host> {
    #[allow(unused_mut)]
    #[cfg(target_os = "linux")]
    let first = cpal::host_from_id(cpal::HostId::PulseAudio).ok();
    #[cfg(not(target_os = "linux"))]
    let first = None;
    first.into_iter().chain([cpal::default_host()]).collect()
}

/// Which output would play, for `tmi doctor`.
pub fn describe(wanted: &str) -> String {
    let wanted = wanted.to_lowercase();
    for host in hosts() {
        let named = |d: &cpal::Device| d.description().is_ok_and(|n| n.to_string().to_lowercase().contains(&wanted));
        let chosen = if wanted.is_empty() { None } else { host.output_devices().ok().and_then(|mut d| d.find(named)) };
        if let Some(d) = chosen.or_else(|| host.default_output_device()) {
            let name = d.description().map_or_else(|_| "unnamed".into(), |n| n.to_string());
            let rate = d.default_output_config().map(|c| format!(", {} Hz", c.sample_rate())).unwrap_or_default();
            return format!("{name} through {}{rate}", host.id().name());
        }
    }
    "no output found".into()
}

fn open_output(shared: &Arc<Shared>, wanted: &str) -> Result<Output> {
    let mut last = anyhow!("no audio device was found");
    for host in hosts() {
        let named = |d: &cpal::Device| d.description().is_ok_and(|n| n.to_string().to_lowercase().contains(wanted));
        let chosen = if wanted.is_empty() { None } else { host.output_devices().ok().and_then(|mut d| d.find(named)) };
        let Some(device) = chosen.or_else(|| host.default_output_device()) else { continue };
        match open_device(&device, host.id().name() == "PulseAudio", shared) {
            Ok(o) => return Ok(o),
            Err(e) => last = e,
        }
    }
    Err(last)
}

fn open_device(device: &cpal::Device, pulse: bool, shared: &Arc<Shared>) -> Result<Output> {
    let supported = device.default_output_config().context("the audio device has no usable format")?;
    let mut config = supported.config();
    let (rate, channels) = (config.sample_rate, config.channels as usize);
    // PulseAudio would keep up to two seconds, and pausing or turning it down would take as long.
    if pulse {
        config.buffer_size = cpal::BufferSize::Fixed(rate / 25);
    }
    // Three quarters of a second rides out a busy moment and still seeks at once.
    let size = rate as usize * 3 / 4;
    let (ring, mut source) = rtrb::RingBuffer::<[f32; 2]>::new(size);
    let sh = shared.clone();
    let mut env = 0.0f32;
    let mut volume = 0.0f32;
    let fade = 1.0 / (rate as f32 * 0.025);
    let glide = 1.0 - (-1.0 / (rate as f32 * 0.02)).exp();

    let mut render = move |frames: usize, ahead: Duration, put: &mut dyn FnMut(usize, [f32; 2])| {
        let flush = sh.flush.load(Acquire);
        let on = sh.playing.load(Acquire) && !flush;
        let goal = f32::from_bits(sh.volume.load(Relaxed)).powf(2.0);
        let mut at = sh.tap_at.load(Relaxed) as usize;
        let zero = (sh.epoch.elapsed() + ahead).as_micros() as i64 - (at as f64 * 1e6 / rate as f64) as i64;
        let (old, off) = (sh.zero.load(Relaxed), zero - sh.zero.load(Relaxed));
        // Reports of the delay wobble; the sound itself doesn't.
        sh.zero.store(if off.abs() > 60_000 { zero } else { old + off / 8 }, Relaxed);
        let mut heard = 0;
        let mut starved = false;
        for i in 0..frames {
            env = if on { (env + fade).min(1.0) } else { (env - fade).max(0.0) };
            volume += (goal - volume) * glide;
            let frame = if env > 0.0 { source.pop().ok() } else { None };
            starved |= on && frame.is_none();
            let s = match frame {
                Some(f) => {
                    heard += 1;
                    f.map(|v| v * env)
                }
                None => {
                    env = if on { 0.0 } else { env };
                    [0.0; 2]
                }
            };
            for (c, v) in s.iter().enumerate() {
                sh.tap[(at % TAP) * 2 + c].store(v.to_bits(), Relaxed);
            }
            at += 1;
            put(i, s.map(|v| soft_clip(v * volume)));
        }
        sh.tap_at.store(at as u64, Release);
        sh.heard.fetch_add(heard, AcqRel);
        sh.starving.store(starved, Relaxed);
        if flush && env <= 0.0 {
            while source.pop().is_ok() {}
            sh.flush.store(false, Release);
        }
    };

    let sh = shared.clone();
    let on_error = move |e: cpal::Error| {
        use cpal::ErrorKind::*;
        if matches!(e.kind(), DeviceNotAvailable | StreamInvalidated | DeviceChanged) {
            sh.broken.store(true, Release);
        }
    };
    macro_rules! build {
        ($t:ty) => {
            device.build_output_stream::<$t, _, _>(
                config,
                move |data: &mut [$t], info| {
                    let t = info.timestamp();
                    data.fill(<$t as cpal::Sample>::EQUILIBRIUM);
                    let frames = data.len() / channels;
                    render(frames, t.playback.duration_since(t.callback), &mut |i, s| {
                        let slot = &mut data[i * channels..(i + 1) * channels];
                        if channels == 1 {
                            slot[0] = cpal::Sample::from_sample((s[0] + s[1]) * 0.5);
                        } else {
                            slot[0] = cpal::Sample::from_sample(s[0]);
                            slot[1] = cpal::Sample::from_sample(s[1]);
                        }
                    });
                },
                on_error,
                None,
            )
        };
    }
    let stream = match supported.sample_format() {
        cpal::SampleFormat::F32 => build!(f32),
        cpal::SampleFormat::I32 => build!(i32),
        cpal::SampleFormat::I16 => build!(i16),
        cpal::SampleFormat::U8 => build!(u8),
        cpal::SampleFormat::F64 => build!(f64),
        f => return Err(anyhow!("the audio device wants {f}, which isn't supported")),
    }
    .context("the audio device could not be opened")?;
    stream.play().context("the audio device did not start")?;
    shared.rate.store(rate, Relaxed);
    Ok(Output { stream, ring, size })
}

/// Clean up to -1 dB, then bend instead of breaking: loudness correction can overshoot.
fn soft_clip(v: f32) -> f32 {
    const T: f32 = 0.891;
    let a = v.abs();
    if a <= T { v } else { v.signum() * (T + (1.0 - T) * ((a - T) / (1.0 - T)).tanh()) }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use std::io::Read;

    /// Plays clicks at uneven times and compares when the visualizers see them with when the sink does.
    /// `TMI_SINK=some-null-sink cargo test in_time -- --ignored --nocapture`
    #[test]
    #[ignore = "needs a silent PulseAudio sink and parec"]
    fn the_picture_is_in_time_with_the_sound() {
        let sink = std::env::var("TMI_SINK").expect("TMI_SINK names a sink");
        let clicks = [1.0, 1.37, 2.11, 2.9, 3.23, 4.4, 4.93, 6.02, 6.31, 7.5];
        let mut pcm = vec![0i16; 48_000 * 2 * 9];
        for c in clicks {
            for i in 0..480 {
                let k = ((c * 48_000.0) as usize + i) * 2;
                pcm[k] = if i % 40 < 20 { 24_000 } else { -24_000 };
                pcm[k + 1] = pcm[k];
            }
        }
        let data: Vec<u8> = pcm.iter().flat_map(|s| s.to_le_bytes()).collect();
        let mut wav = b"RIFF".to_vec();
        wav.extend((36 + data.len() as u32).to_le_bytes());
        wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x02\0");
        wav.extend(48_000u32.to_le_bytes());
        wav.extend(192_000u32.to_le_bytes());
        wav.extend(b"\x04\0\x10\0data");
        wav.extend((data.len() as u32).to_le_bytes());
        wav.extend(data);

        let mut ear = std::process::Command::new("parec")
            .args([
                "-d",
                &format!("{sink}.monitor"),
                "--format=s16le",
                "--rate=48000",
                "--channels=1",
                "--latency-msec=10",
            ])
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let mut out = ear.stdout.take().unwrap();
        let begin = Instant::now();
        let ear_thread = std::thread::spawn(move || {
            let (mut hits, mut buf, mut quiet) = (vec![], [0u8; 9600], 9999);
            while let Ok(n @ 1..) = out.read(&mut buf) {
                let now = begin.elapsed().as_secs_f64();
                for (i, s) in buf[..n].as_chunks::<2>().0.iter().enumerate() {
                    if i16::from_le_bytes(*s).unsigned_abs() > 5000 {
                        if quiet > 4800 {
                            hits.push(now - (n / 2 - i) as f64 / 48_000.0);
                        }
                        quiet = 0;
                    } else {
                        quiet += 1;
                    }
                }
            }
            hits
        });
        std::thread::sleep(Duration::from_millis(700));

        let (player, _events) = Player::start(1.0, &sink);
        let load =
            Load { uid: 1, stream: Stream::of_bytes(wav), ext: "wav".into(), gain: 1.0, start: 0.0, reopen: None };
        player.play(load, false);
        let (mut seen, mut at, mut quiet) = (vec![], vec![], Instant::now());
        let started = Instant::now();
        while started.elapsed() < Duration::from_millis(8800) {
            let mut sound = [[0f32; 2]; 96];
            player.recent(&mut sound);
            if sound.iter().any(|s| s[0].abs() > 0.2) {
                if quiet.elapsed() > Duration::from_millis(100) {
                    seen.push(begin.elapsed().as_secs_f64());
                    at.push(player.position().map_or(0.0, |p| p.1));
                }
                quiet = Instant::now();
            }
            std::thread::sleep(Duration::from_micros(500));
        }
        ear.kill().unwrap();
        let _ = ear.wait();
        let heard = ear_thread.join().unwrap();
        println!("seen {seen:.3?}\nheard {heard:.3?}\nposition {at:.3?}");
        assert_eq!((seen.len(), heard.len()), (clicks.len(), clicks.len()));
        for i in 0..clicks.len() {
            let (early, clock) = (heard[i] - seen[i], at[i] - clicks[i]);
            println!("click {i}: seen {:4.0} ms early, position off by {:4.0} ms", early * 1e3, clock * 1e3);
            assert!((0.0..0.07).contains(&early) && clock.abs() < 0.06, "click {i}");
        }
    }
}
