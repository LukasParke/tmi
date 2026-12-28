//! What plays now and what plays next.

use crate::audio::engine::{self, Load, Player};
use crate::audio::stream::Stream;
use crate::config::Config;
use crate::plex::model::Track;
use crate::plex::{Plex, Report, State};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Repeat {
    #[default]
    Off,
    All,
    One,
}

#[derive(Clone, Debug)]
pub struct Entry {
    /// Tells apart two places of the same track in the queue.
    pub id: u64,
    pub track: Arc<Track>,
}

/// A track on its way to the engine, or in it.
struct Cue {
    uid: u64,
    entry: u64,
    track: Arc<Track>,
    stream: Option<Arc<Stream>>,
    start: f64,
}

pub enum News {
    /// The full record of a track arrived; it can be loaded now.
    Record(u64, Box<Track>),
}

/// Remembered between runs.
#[derive(Default, Serialize, Deserialize)]
pub struct Saved {
    pub tracks: Vec<Arc<Track>>,
    pub at: usize,
    pub secs: f64,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub machine: String,
}

pub struct Deck {
    pub player: Player,
    pub events: crossbeam_channel::Receiver<engine::Event>,
    plex: Option<Plex>,
    rt: tokio::runtime::Handle,
    send: Arc<dyn Fn(News) + Send + Sync>,
    pub queue: Vec<Entry>,
    pub at: usize,
    /// The order before shuffling.
    straight: Vec<u64>,
    pub shuffle: bool,
    pub repeat: Repeat,
    current: Option<Cue>,
    coming: Option<Cue>,
    /// Restored from the last run: nothing is loaded until somebody presses play.
    resume_at: f64,
    counter: u64,
    session: String,
    reported: Instant,
    pub loudness: bool,
    pub quality: String,
    pub report: bool,
    failures: u32,
    /// Changes whenever the queue does.
    pub version: u64,
}

impl Deck {
    pub fn new(cfg: &Config, device: &str, rt: tokio::runtime::Handle, send: Arc<dyn Fn(News) + Send + Sync>) -> Self {
        let (player, events) = Player::start(cfg.volume, device);
        Self {
            player,
            events,
            plex: None,
            rt,
            send,
            queue: vec![],
            at: 0,
            straight: vec![],
            shuffle: false,
            repeat: Repeat::Off,
            current: None,
            coming: None,
            resume_at: 0.0,
            counter: 0,
            session: crate::config::new_id(),
            reported: Instant::now(),
            loudness: cfg.loudness,
            quality: cfg.quality.clone(),
            report: cfg.report,
            failures: 0,
            version: 0,
        }
    }

    pub fn connect(&mut self, plex: Option<Plex>) {
        self.plex = plex;
    }

    fn id(&mut self) -> u64 {
        self.counter += 1;
        self.counter
    }

    fn entries(&mut self, tracks: Vec<Arc<Track>>) -> Vec<Entry> {
        tracks.into_iter().map(|track| Entry { id: self.id(), track }).collect()
    }

    pub fn track(&self) -> Option<&Arc<Track>> {
        self.queue.get(self.at).map(|e| &e.track)
    }

    pub fn playing(&self) -> bool {
        self.current.is_some() && self.player.playing()
    }

    /// Loading, or waiting for the network.
    pub fn waiting(&self) -> bool {
        self.current.as_ref().is_some_and(|c| c.stream.is_none() || (self.player.playing() && self.player.starving()))
    }

    pub fn position(&self) -> f64 {
        match &self.current {
            Some(c) => match self.player.position() {
                Some((uid, secs)) if uid == c.uid => secs,
                _ => c.start,
            },
            None => self.resume_at,
        }
    }

    pub fn duration(&self) -> f64 {
        self.track().map_or(0.0, |t| t.ms as f64 / 1000.0)
    }

    /// How much of the track is here, 0 to 1.
    pub fn buffered(&self) -> f32 {
        self.current.as_ref().and_then(|c| c.stream.as_ref()).map_or(0.0, |s| s.progress())
    }

    /// The finished download of the current track, for drawing its shape.
    pub fn complete(&self) -> Option<(u64, String, Arc<Stream>)> {
        let c = self.current.as_ref()?;
        let s = c.stream.as_ref().filter(|s| s.complete())?;
        Some((c.track.id, self.ext(&c.track), s.clone()))
    }

    fn direct(&self, t: &Track) -> bool {
        t.audio.as_ref().is_some_and(|a| a.playable()) && self.quality == "original"
    }

    fn ext(&self, t: &Track) -> String {
        match &t.audio {
            Some(a) if self.direct(t) => a.container.clone(),
            _ => "mp3".into(),
        }
    }

    // --- choosing ---------------------------------------------------------

    pub fn play_all(&mut self, tracks: Vec<Arc<Track>>, start: usize) {
        if tracks.is_empty() {
            return;
        }
        self.queue = self.entries(tracks);
        self.straight = self.queue.iter().map(|e| e.id).collect();
        self.at = start.min(self.queue.len() - 1);
        if self.shuffle {
            self.mix();
        }
        self.begin(0.0, true);
    }

    pub fn play_shuffled(&mut self, tracks: Vec<Arc<Track>>) {
        if tracks.is_empty() {
            return;
        }
        self.shuffle = true;
        let start = (seed() % tracks.len() as u64) as usize;
        self.play_all(tracks, start);
    }

    pub fn enqueue(&mut self, tracks: Vec<Arc<Track>>, next: bool) {
        let idle = self.queue.is_empty();
        let new = self.entries(tracks);
        let ids: Vec<u64> = new.iter().map(|e| e.id).collect();
        let at = if next && !idle { self.at + 1 } else { self.queue.len() };
        let place = if next && !idle {
            let now = self.queue[self.at].id;
            self.straight.iter().position(|i| *i == now).map_or(self.straight.len(), |i| i + 1)
        } else {
            self.straight.len()
        };
        self.queue.splice(at..at, new);
        self.straight.splice(place..place, ids);
        self.version += 1;
        if idle && !self.queue.is_empty() {
            self.at = 0;
            self.begin(0.0, true);
        }
    }

    pub fn jump(&mut self, i: usize) {
        if i < self.queue.len() {
            self.at = i;
            self.begin(0.0, true);
        }
    }

    pub fn remove(&mut self, i: usize) {
        if i >= self.queue.len() {
            return;
        }
        let gone = self.queue.remove(i);
        self.straight.retain(|id| *id != gone.id);
        self.version += 1;
        if i < self.at {
            self.at -= 1;
        } else if i == self.at {
            if self.queue.is_empty() {
                self.stop();
            } else {
                self.at = self.at.min(self.queue.len() - 1);
                let on = self.playing();
                self.begin(0.0, on);
            }
        }
    }

    /// Move an entry up or down. Returns where it is now.
    pub fn shift(&mut self, i: usize, by: i32) -> usize {
        let to = i as i32 + by;
        if i >= self.queue.len() || to < 0 || to as usize >= self.queue.len() {
            return i;
        }
        let to = to as usize;
        self.queue.swap(i, to);
        if self.at == i {
            self.at = to;
        } else if self.at == to {
            self.at = i;
        }
        if !self.shuffle {
            self.straight = self.queue.iter().map(|e| e.id).collect();
        }
        self.version += 1;
        to
    }

    /// Drop everything after the current track.
    pub fn clear_rest(&mut self) {
        if self.queue.len() > self.at + 1 {
            self.queue.truncate(self.at + 1);
            let left: std::collections::HashSet<u64> = self.queue.iter().map(|e| e.id).collect();
            self.straight.retain(|i| left.contains(i));
            self.version += 1;
        }
    }

    pub fn set_shuffle(&mut self, on: bool) {
        if on == self.shuffle {
            return;
        }
        self.shuffle = on;
        if self.queue.is_empty() {
            return;
        }
        let now = self.queue[self.at].id;
        if on {
            self.mix();
        } else {
            let place: std::collections::HashMap<u64, usize> =
                self.straight.iter().enumerate().map(|(i, id)| (*id, i)).collect();
            self.queue.sort_by_key(|e| place.get(&e.id).copied().unwrap_or(usize::MAX));
            self.at = self.queue.iter().position(|e| e.id == now).unwrap_or(0);
        }
        self.version += 1;
    }

    /// The current track first, everything else in a new order.
    fn mix(&mut self) {
        let mut dice = seed();
        self.queue.swap(0, self.at);
        self.at = 0;
        for i in (2..self.queue.len()).rev() {
            dice ^= dice << 13;
            dice ^= dice >> 7;
            dice ^= dice << 17;
            let j = 1 + (dice % i as u64) as usize;
            self.queue.swap(i, j);
        }
        self.version += 1;
    }

    pub fn cycle_repeat(&mut self) {
        self.repeat = match self.repeat {
            Repeat::Off => Repeat::All,
            Repeat::All => Repeat::One,
            Repeat::One => Repeat::Off,
        };
        self.version += 1;
    }

    // --- moving -----------------------------------------------------------

    pub fn toggle(&mut self) {
        if self.playing() {
            self.pause();
        } else {
            self.resume();
        }
    }

    pub fn pause(&mut self) {
        if self.playing() {
            self.player.pause();
            self.tell(State::Paused);
        }
    }

    pub fn resume(&mut self) {
        if self.current.is_some() {
            self.player.resume();
            self.tell(State::Playing);
        } else if !self.queue.is_empty() {
            let at = self.resume_at;
            self.begin(at, true);
        }
    }

    pub fn stop(&mut self) {
        self.tell(State::Stopped);
        self.resume_at = 0.0;
        self.player.stop();
        for c in [self.current.take(), self.coming.take()].into_iter().flatten() {
            if let Some(s) = c.stream {
                s.close();
            }
        }
        self.version += 1;
    }

    /// Skip forward. False at the end of the queue.
    pub fn next(&mut self) -> bool {
        let to = if self.at + 1 < self.queue.len() {
            self.at + 1
        } else if self.repeat != Repeat::Off && !self.queue.is_empty() {
            0
        } else {
            return false;
        };
        let on = self.playing() || self.current.is_none();
        self.at = to;
        self.begin(0.0, on);
        true
    }

    pub fn previous(&mut self) {
        if self.position() > 3.0 || self.at == 0 {
            self.seek(0.0);
        } else {
            let on = self.playing();
            self.at -= 1;
            self.begin(0.0, on);
        }
    }

    pub fn seek(&mut self, secs: f64) {
        let secs = secs.clamp(0.0, (self.duration() - 0.5).max(0.0));
        match &mut self.current {
            Some(c) if c.stream.is_some() => {
                c.start = secs;
                self.player.seek(secs);
                self.reported = Instant::now() - std::time::Duration::from_secs(9);
            }
            Some(c) => c.start = secs,
            None => self.resume_at = secs,
        }
    }

    // --- loading ----------------------------------------------------------

    fn begin(&mut self, start: f64, playing: bool) {
        self.version += 1;
        self.tell(State::Stopped);
        let Some(e) = self.queue.get(self.at).cloned() else { return };
        for c in [self.current.take(), self.coming.take()].into_iter().flatten() {
            if let Some(s) = c.stream {
                s.close();
            }
        }
        self.player.next(None);
        self.player.stop();
        if playing {
            self.player.resume();
        }
        self.resume_at = start;
        self.current = self.cue(&e, start);
    }

    /// Ask for the full record first: only that one knows loudness and lyrics.
    fn cue(&mut self, e: &Entry, start: f64) -> Option<Cue> {
        let plex = self.plex.clone()?;
        let (uid, send, track) = (self.id(), self.send.clone(), e.track.clone());
        let known = track.clone();
        self.rt.spawn(async move {
            let full = tokio::time::timeout(std::time::Duration::from_secs(4), plex.track(known.id)).await;
            let t = match full {
                Ok(Ok(t)) => t,
                // The list entry is enough to play it.
                _ => (*known).clone(),
            };
            send(News::Record(uid, Box::new(t)));
        });
        Some(Cue { uid, entry: e.id, track, stream: None, start })
    }

    pub fn news(&mut self, n: News) {
        let News::Record(uid, t) = n;
        let t = Arc::new(*t);
        let is_current = self.current.as_ref().is_some_and(|c| c.uid == uid);
        if !is_current && self.coming.as_ref().is_none_or(|c| c.uid != uid) {
            return;
        }
        let start = if is_current { self.current.as_ref().map_or(0.0, |c| c.start) } else { 0.0 };
        let Some(load) = self.load(uid, &t, start) else { return };
        let Some(c) = (if is_current { self.current.as_mut() } else { self.coming.as_mut() }) else { return };
        c.stream = Some(load.stream.clone());
        c.track = t.clone();
        for e in self.queue.iter_mut().filter(|e| e.id == c.entry) {
            e.track = t.clone();
        }
        if is_current {
            let paused = !self.player.playing();
            self.player.play(load, paused);
        } else {
            self.player.next(Some(load));
        }
    }

    fn load(&self, uid: u64, t: &Arc<Track>, start: f64) -> Option<Load> {
        let plex = self.plex.clone()?;
        let a = t.audio.clone()?;
        let gain = self.gain(t);
        let ext = self.ext(t);
        if self.direct(t) {
            let key = a.key.clone();
            let stream = Stream::open(&self.rt, Box::new(move |from| plex.original(&key, from)));
            return Some(Load { uid, stream, ext, gain, start, reopen: None });
        }
        let kbps = self.quality.parse::<u32>().unwrap_or(320).clamp(64, 320);
        let (rt, id, session) = (self.rt.clone(), t.id, format!("{}-{uid}", &self.session[..12]));
        let open = move |at: f64| {
            let (plex, session) = (plex.clone(), session.clone());
            Stream::open(&rt, Box::new(move |_| plex.converted(id, kbps, at as u32, &session)))
        };
        Some(Load { uid, stream: open(start), ext, gain, start, reopen: Some(Box::new(open)) })
    }

    /// Plex measured how loud everything is. An album in a row keeps its own dynamics.
    fn gain(&self, t: &Track) -> f32 {
        let Some(a) = t.audio.as_ref().filter(|_| self.loudness) else { return 1.0 };
        let near = |i: usize| self.queue.get(i).is_some_and(|e| e.track.album_id == t.album_id && e.track.id != t.id);
        let in_album = near(self.at + 1) || (self.at > 0 && near(self.at - 1));
        let db = if in_album { a.album_gain.or(a.gain) } else { a.gain.or(a.album_gain) };
        let k = 10f32.powf(db.unwrap_or(0.0).clamp(-24.0, 12.0) / 20.0);
        // Never louder than the loudest sample allows.
        a.peak.filter(|p| *p > 0.01).map_or(k.min(1.0), |p| k.min(1.0 / p))
    }

    fn after(&self) -> Option<&Entry> {
        match self.repeat {
            Repeat::One => self.queue.get(self.at),
            Repeat::All if self.at + 1 >= self.queue.len() => self.queue.first(),
            _ => self.queue.get(self.at + 1),
        }
    }

    /// Regular upkeep: prepare the next track in time, and tell Plex where we are.
    pub fn tick(&mut self) {
        let Some(c) = &self.current else { return };
        let near_end = self.duration() - self.position() < 25.0;
        let ready = c.stream.as_ref().is_some_and(|s| s.complete()) && self.position() > 1.0;
        let want = self.after().cloned();
        let have = self.coming.as_ref().map(|c| c.entry);
        if have.is_some() && have != want.as_ref().map(|e| e.id) {
            // The queue changed under the prepared track.
            if let Some(s) = self.coming.take().and_then(|c| c.stream) {
                s.close();
            }
            self.player.next(None);
        }
        if self.coming.is_none()
            && (ready || near_end)
            && let Some(e) = want
        {
            self.coming = self.cue(&e, 0.0);
        }
        if self.playing() && self.reported.elapsed().as_secs() >= 10 {
            self.tell(State::Playing);
        }
    }

    /// What the engine says. Returns a message for the user when something is wrong.
    pub fn event(&mut self, e: engine::Event) -> Option<String> {
        match e {
            engine::Event::Started(uid) => {
                self.failures = 0;
                if self.coming.as_ref().is_some_and(|c| c.uid == uid) {
                    // It moved on by itself, without a gap.
                    self.tell(State::Stopped);
                    let old = std::mem::replace(&mut self.current, self.coming.take());
                    drop(old);
                    if let Some(c) = &self.current {
                        if let Some(i) = self.queue.iter().position(|q| q.id == c.entry) {
                            self.at = i;
                        }
                        if let Some(s) = &c.stream {
                            self.player.adopt(s.clone());
                        }
                    }
                    self.version += 1;
                }
                self.tell(State::Playing);
                None
            }
            engine::Event::Ended => {
                // The next one may not have been ready in time.
                if self.repeat == Repeat::One {
                    self.begin(0.0, true);
                } else if !self.next() {
                    self.stop();
                    self.at = 0;
                }
                None
            }
            engine::Event::Failed(uid, why) => {
                let name = |c: &Cue| c.track.title.clone();
                if self.coming.as_ref().is_some_and(|c| c.uid == uid) {
                    // Try again when its turn comes.
                    self.coming = None;
                    return None;
                }
                let title = self.current.as_ref().filter(|c| c.uid == uid).map(name)?;
                self.failures += 1;
                if self.failures < 4 && self.after().is_some() && self.repeat != Repeat::One {
                    self.next();
                } else {
                    self.stop();
                }
                Some(format!("Can't play “{title}”: {why}"))
            }
            engine::Event::NoDevice(why) => {
                self.pause();
                Some(format!("No sound output: {why}"))
            }
        }
    }

    fn tell(&mut self, state: State) {
        self.reported = Instant::now();
        let (Some(c), Some(plex)) = (&self.current, self.plex.clone()) else { return };
        if !self.report || c.stream.is_none() {
            return;
        }
        let r = Report {
            track: c.track.id,
            state,
            at_ms: (self.position() * 1000.0) as u64,
            duration_ms: c.track.ms,
            continuing: state == State::Stopped && self.after().is_some(),
            session: self.session.clone(),
        };
        self.rt.spawn(async move {
            let _ = plex.report(&r).await;
        });
    }

    /// Say goodbye before the program ends.
    pub fn farewell(&mut self) {
        if let (Some(c), Some(plex), true) = (&self.current, self.plex.clone(), self.report) {
            let r = Report {
                track: c.track.id,
                state: State::Stopped,
                at_ms: (self.position() * 1000.0) as u64,
                duration_ms: c.track.ms,
                continuing: false,
                session: self.session.clone(),
            };
            let _ = self
                .rt
                .block_on(async { tokio::time::timeout(std::time::Duration::from_millis(700), plex.report(&r)).await });
            // Said once is enough.
            self.report = false;
        }
    }

    // --- between runs -----------------------------------------------------

    pub fn save(&self, machine: &str) -> Saved {
        // A shuffled thousand is a queue; a shuffled library is a mood.
        let from = self.at.saturating_sub(100);
        Saved {
            tracks: self.queue.iter().skip(from).take(1500).map(|e| e.track.clone()).collect(),
            at: self.at - from,
            secs: self.position(),
            shuffle: self.shuffle,
            repeat: self.repeat,
            machine: machine.into(),
        }
    }

    pub fn restore(&mut self, s: Saved) {
        if !self.queue.is_empty() || s.tracks.is_empty() {
            return;
        }
        self.queue = self.entries(s.tracks);
        self.straight = self.queue.iter().map(|e| e.id).collect();
        self.at = s.at.min(self.queue.len() - 1);
        (self.shuffle, self.repeat, self.resume_at) = (s.shuffle, s.repeat, s.secs);
        self.version += 1;
    }
}

fn seed() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    std::collections::hash_map::RandomState::new().build_hasher().finish() | 1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn deck(n: u64) -> (tokio::runtime::Runtime, Deck) {
        let rt = tokio::runtime::Runtime::new().unwrap();
        let mut d = Deck::new(&Config::default(), "no such device", rt.handle().clone(), Arc::new(|_| {}));
        d.play_all((0..n).map(|id| Arc::new(Track { id, ms: 60_000, ..Default::default() })).collect(), 2);
        (rt, d)
    }
    fn order(d: &Deck) -> Vec<u64> {
        d.queue.iter().map(|e| e.track.id).collect()
    }

    #[test]
    fn shuffling_keeps_the_current_track_and_can_be_undone() {
        let (_rt, mut d) = deck(30);
        d.set_shuffle(true);
        assert_eq!((d.at, d.track().unwrap().id), (0, 2));
        assert_ne!(order(&d)[1..], (0..30).filter(|i| *i != 2).collect::<Vec<_>>()[..]);
        d.next();
        let now = d.track().unwrap().id;
        d.set_shuffle(false);
        assert_eq!(order(&d), (0..30).collect::<Vec<_>>());
        assert_eq!(d.track().unwrap().id, now);
    }

    #[test]
    fn the_queue_can_be_edited_around_the_current_track() {
        let (_rt, mut d) = deck(5);
        d.enqueue(vec![Arc::new(Track { id: 90, ..Default::default() })], true);
        d.enqueue(vec![Arc::new(Track { id: 91, ..Default::default() })], false);
        assert_eq!(order(&d), [0, 1, 2, 90, 3, 4, 91]);
        d.remove(0);
        assert_eq!(d.track().unwrap().id, 2);
        assert_eq!(d.shift(2, 1), 3);
        assert_eq!(order(&d), [1, 2, 3, 90, 4, 91]);
        d.clear_rest();
        assert_eq!(order(&d), [1, 2]);
    }

    #[test]
    fn repeat_decides_what_follows() {
        let (_rt, mut d) = deck(3);
        assert!(d.after().is_none());
        assert!(!d.next());
        d.cycle_repeat();
        assert_eq!(d.after().unwrap().track.id, 0);
        assert!(d.next());
        assert_eq!(d.at, 0);
        d.cycle_repeat();
        assert_eq!(d.after().unwrap().track.id, 0);
    }

    #[test]
    fn a_saved_queue_comes_back() {
        let (_rt, mut d) = deck(4);
        d.seek(30.0);
        let s = d.save("m");
        let (_rt2, mut e) = deck(0);
        e.restore(s);
        assert_eq!((order(&e).len(), e.at, e.track().unwrap().id), (4, 2, 2));
        assert!(!e.playing());
        assert_eq!(e.position(), 30.0);
    }
}
