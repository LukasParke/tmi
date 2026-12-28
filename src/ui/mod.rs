//! The interface: one loop that gathers what happened, moves everything a
//! little, and draws only while there is something to see.

pub mod act;
mod dock;
mod drawer;
mod input;
mod login;
mod overlay;
pub mod pages;
mod widgets;

use crate::anim::{Fade, Glide};
use crate::audio::analysis::Analyzer;
use crate::audio::engine;
use crate::color::{Depth, Rgb};
use crate::config::{Config, Paths, Session};
use crate::deck::{self, Deck, Repeat};
use crate::gfx::art::{self, Art, Picture};
use crate::gfx::canvas::Pixels;
use crate::gfx::{Paint, finish, ink};
use crate::library::{Library, Lyrics};
use crate::media::Media;
use crate::plex::model::{Item, Section, Track};
use crate::plex::{Plex, Trouble, trouble};
use crate::theme::{self, Theme};
use crate::viz::{self, Stage};
use act::Act;
use anyhow::Result;
use crossbeam_channel::{Receiver, Sender, select_biased, unbounded};
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, MouseButton, MouseEvent, MouseEventKind};
use dock::Shape;
use login::Login;
use overlay::{Kind, Overlay, Run};
use pages::{Dest, Do, Page};
use ratatui::layout::Rect;
use souvlaki::{MediaControlEvent, SeekDirection};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub type P<'a> = Paint<'a, Hit>;

/// Where the mouse can act.
#[derive(Clone, Debug, PartialEq)]
pub enum Hit {
    Nothing,
    Outside,
    Act(Act),
    Tab(usize),
    Mode(usize),
    Letter(usize),
    /// A row or cover of the page, by the page's own numbering.
    Spot(u8, usize),
    Seek(Rect),
    Volume(Rect),
    Time(f64),
    Star(u8),
}

/// Changes to the queue that a page asks for.
pub enum Edit {
    Jump(usize),
    Remove(usize),
    Shift(usize, i32),
}

/// What pages may look at.
#[derive(Clone, Copy)]
pub struct Look<'a> {
    pub lib: &'a Library,
    pub lib_version: u64,
    pub deck: &'a Deck,
    pub lists: &'a HashMap<u64, Vec<Arc<Track>>>,
    pub edits: &'a RefCell<Vec<Edit>>,
}

pub enum Want {
    Playlist(u64),
}

/// Everything a page needs to draw itself.
pub struct Cx<'a> {
    pub l: Look<'a>,
    pub art: &'a mut Art,
    pub an: &'a Analyzer,
    pub cfg: &'a Config,
    stage: &'a mut Stage,
    cover: Option<Arc<Picture>>,
    pub shape: Option<&'a Shape>,
    pub lyrics: Option<&'a Lyrics>,
    pub volume: f32,
    pub muted: bool,
    pub dt: f32,
    pub time: f32,
    /// Seconds since the last key.
    pub idle: f32,
    pub song_time: f32,
    /// Something is on its way somewhere, so the next frame matters.
    pub moving: bool,
    soon: bool,
    /// The picture whose colours light the page.
    pub ambient: Option<String>,
    pub wants: Vec<Want>,
    stage_used: bool,
}

impl Cx<'_> {
    /// Slow things like a blinking cursor need a frame now and then.
    pub fn moving_soon(&mut self) {
        self.soon = true;
    }

    pub fn visual(&mut self, p: &mut P, r: Rect, strip: bool) {
        self.show(p, r, strip, self.l.deck.playing(), self.cfg.visualizer.clone(), 1.0);
    }

    pub fn visual_as(&mut self, p: &mut P, r: Rect, kind: &str, alpha: f32) {
        self.show(p, r, false, true, crate::config::Visualizer { kind: kind.into(), ..Default::default() }, alpha);
    }

    fn show(&mut self, p: &mut P, r: Rect, strip: bool, playing: bool, cfg: crate::config::Visualizer, alpha: f32) {
        // There is one stage, so only one thing can be on it.
        if self.stage_used || r.is_empty() {
            return;
        }
        self.stage_used = true;
        let (cv, t) = self.stage.frame(
            (r.width, r.height),
            strip,
            playing,
            &cfg,
            self.an,
            p.th,
            self.cover.as_ref(),
            self.dt,
            p.ratio * 0.5,
        );
        cv.draw(p.buf, r, p.pixels, p.th.bg, p.alpha * alpha * t);
        self.moving |= !self.an.still() || self.stage.restless();
    }
}

pub enum Msg {
    Term(Event),
    Art(art::Done),
    Deck(deck::News),
    Media(MediaControlEvent),
    Login(login::News),
    Online(Box<(Plex, String, Vec<Section>)>),
    Offline(String, Trouble),
    Progress(usize, usize),
    Library(u64, Box<Library>),
    LibraryFailed(String),
    List(u64, Result<Vec<Track>, String>),
    Lyrics(u64, Option<Lyrics>),
    Shape(u64, Vec<f32>),
    Similar(Result<Vec<Track>, String>),
    Say(String, bool),
    /// The window closed or somebody asked the program to end.
    Bye,
}

struct Toast {
    text: String,
    bad: bool,
    age: f32,
}

const TABS: [&str; 5] = ["Home", "Library", "Playlists", "Queue", "Playing"];
const SEARCH: usize = 5;

struct Pages {
    home: pages::home::Home,
    library: pages::library::LibraryPage,
    playlists: pages::playlists::Playlists,
    queue: pages::queue::Queue,
    playing: pages::playing::Playing,
    search: pages::search::Search,
    stack: Vec<Box<dyn Page>>,
    tab: usize,
    /// Where Back leads from the player and the search.
    before: usize,
}

impl Pages {
    fn current(&mut self) -> &mut dyn Page {
        if let Some(p) = self.stack.last_mut() {
            return p.as_mut();
        }
        match self.tab {
            0 => &mut self.home,
            1 => &mut self.library,
            2 => &mut self.playlists,
            3 => &mut self.queue,
            4 => &mut self.playing,
            _ => &mut self.search,
        }
    }
}

pub struct App {
    cfg: Config,
    saved_cfg: Config,
    /// Theme and visualizer as asked for on the command line and as in the file.
    /// What was only asked for isn't written down.
    given: [(String, String); 2],
    paths: Paths,
    session: Session,
    rt: tokio::runtime::Runtime,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
    /// Held while something else reads the terminal's answers.
    input_gate: (Arc<AtomicBool>, Arc<Mutex<()>>),
    source: theme::Source,
    from: Theme,
    to: Theme,
    th: Theme,
    theme_fade: Fade,
    accent: Option<Rgb>,
    depth: Depth,
    pixels: Pixels,
    version: Option<String>,
    plex: Option<Plex>,
    server: String,
    sections: Vec<Section>,
    section: u64,
    lib: Library,
    lib_version: u64,
    loading: Option<(usize, usize)>,
    offline: Option<Instant>,
    lists: HashMap<u64, Vec<Arc<Track>>>,
    asked: HashSet<u64>,
    /// Something to do with a playlist once its tracks are here.
    later: Option<(u64, Act)>,
    /// What is about to go into a playlist.
    for_playlist: Option<Item>,
    art: Art,
    deck: Deck,
    deck_version: u64,
    an: Analyzer,
    stage: Stage,
    shape: Option<Shape>,
    shape_asked: u64,
    lyrics: Option<(u64, Option<Lyrics>)>,
    pages: Pages,
    tab_x: Glide,
    tab_w: Glide,
    enter: Fade,
    overlay: Option<Overlay>,
    toasts: Vec<Toast>,
    login: Option<Login>,
    media: Option<Media>,
    ambient: widgets::Ambient,
    zen: bool,
    zen_info: f32,
    muted: bool,
    hits: Vec<(Rect, Hit)>,
    mouse: Option<(u16, u16)>,
    clicked: Option<(Instant, Hit)>,
    dragging: Option<Hit>,
    idle: f32,
    time: f32,
    song: u64,
    song_time: f32,
    moving: bool,
    soon: bool,
    quit: bool,
    title: String,
    polled: Instant,
    kept: Instant,
}

macro_rules! look {
    ($me:ident, $edits:expr) => {
        Look { lib: &$me.lib, lib_version: $me.lib_version, deck: &$me.deck, lists: &$me.lists, edits: $edits }
    };
}

impl App {
    /// The terminal has to be in raw mode already, with nobody else reading it.
    pub fn new(cfg: Config, given: [(String, String); 2], paths: Paths, device: Option<String>) -> Result<Self> {
        // The generated client parses deeply nested types on the stack.
        let rt = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .thread_stack_size(16 << 20)
            .enable_all()
            .build()?;
        let (tx, rx) = unbounded::<Msg>();
        let session = Session::load(&paths.session);
        let version = theme::terminal::ask().and_then(|r| r.version);
        let (source, th) = theme::Source::load(&cfg.theme);
        let mut art = {
            let tx = tx.clone();
            Art::new(
                rt.handle().clone(),
                paths.cache.join("art"),
                picker(&cfg.artwork),
                Arc::new(move |d| {
                    let _ = tx.send(Msg::Art(d));
                }),
            )
        };
        art.also_sixel = version.as_deref().is_some_and(|v| v.starts_with("WezTerm"));
        let deck = {
            let tx = tx.clone();
            let device = device.unwrap_or_else(|| cfg.output.clone());
            Deck::new(
                &cfg,
                &device,
                rt.handle().clone(),
                Arc::new(move |n| {
                    let _ = tx.send(Msg::Deck(n));
                }),
            )
        };
        let media = {
            let tx = tx.clone();
            Media::start(move |e| {
                let _ = tx.send(Msg::Media(e));
            })
        };
        let seed =
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86_400);
        let mut me = Self {
            pixels: Pixels::pick(&cfg.pixels, version.as_deref()),
            saved_cfg: cfg.clone(),
            given,
            depth: Depth::detect(),
            ambient: widgets::Ambient::new(th.bg),
            from: th.clone(),
            to: th.clone(),
            th,
            theme_fade: Fade::done(0.45),
            accent: None,
            source,
            version,
            paths,
            session,
            tx,
            rx,
            input_gate: Default::default(),
            plex: None,
            server: String::new(),
            sections: vec![],
            section: 0,
            lib: Library::default(),
            lib_version: 0,
            loading: None,
            offline: None,
            lists: HashMap::new(),
            asked: HashSet::new(),
            later: None,
            for_playlist: None,
            art,
            deck,
            deck_version: 0,
            an: Analyzer::new(),
            stage: Stage::new(),
            shape: None,
            shape_asked: 0,
            lyrics: None,
            pages: Pages {
                home: pages::home::Home::new(seed),
                library: Default::default(),
                playlists: Default::default(),
                queue: Default::default(),
                playing: Default::default(),
                search: Default::default(),
                stack: vec![],
                tab: 0,
                before: 0,
            },
            tab_x: Glide::new(0.0, 0.18),
            tab_w: Glide::new(0.0, 0.18),
            enter: Fade::new(0.4),
            overlay: None,
            toasts: vec![],
            login: None,
            media,
            zen: false,
            zen_info: 0.0,
            muted: false,
            hits: vec![],
            mouse: None,
            clicked: None,
            dragging: None,
            idle: 0.0,
            time: 0.0,
            song: 0,
            song_time: 0.0,
            moving: true,
            soon: false,
            quit: false,
            title: String::new(),
            polled: Instant::now(),
            kept: Instant::now(),
            rt,
            cfg,
        };
        me.measure();
        if me.session.server.is_empty() {
            me.sign_in();
        } else {
            // Yesterday's library is on screen before the server has answered.
            if let Some(l) = Library::load(&me.library_file()) {
                me.lib = l;
                me.lib_version += 1;
            }
            me.server = me.session.server_name.clone();
            me.connect();
        }
        if let Ok(b) = std::fs::read(me.paths.state.join("queue.json"))
            && let Ok(s) = serde_json::from_slice::<deck::Saved>(&b)
            && s.machine == me.session.server
        {
            me.deck.restore(s);
        }
        Ok(me)
    }

    fn library_file(&self) -> std::path::PathBuf {
        Library::file(&self.paths.cache, &format!("{}|{}", self.session.server, self.cfg.library), 0)
    }

    fn sender<T: 'static>(&self, wrap: impl Fn(T) -> Msg + Send + Sync + 'static) -> Arc<dyn Fn(T) + Send + Sync> {
        let tx = self.tx.clone();
        Arc::new(move |t| {
            let _ = tx.send(wrap(t));
        })
    }

    fn sign_in(&mut self) {
        let send = self.sender(Msg::Login);
        self.login =
            Some(Login::new(self.session.client_id.clone(), &self.session.server, self.rt.handle().clone(), send));
    }

    fn connect(&mut self) {
        let (s, tx) = (self.session.clone(), self.tx.clone());
        self.offline = None;
        self.rt.spawn(async move {
            let run = async {
                let (p, name) = Plex::connect(&s.server, &s.token, &s.client_id).await?;
                let sections = p.music_sections().await?;
                anyhow::Ok((p, name, sections))
            };
            let _ = tx.send(match run.await {
                Ok(r) => Msg::Online(Box::new(r)),
                Err(e) => Msg::Offline(format!("{e:#}"), trouble(&e)),
            });
        });
    }

    fn fetch(&mut self) {
        let Some(plex) = self.plex.clone() else { return };
        let (tx, section, file) = (self.tx.clone(), self.section, self.library_file());
        self.loading = Some((0, 0));
        self.rt.spawn(async move {
            let t = tx.clone();
            let got = Library::fetch(&plex, section, move |a, b| {
                let _ = t.send(Msg::Progress(a, b));
            });
            match got.await {
                Ok(l) => {
                    let _ = l.save(&file);
                    let _ = tx.send(Msg::Library(section, Box::new(l)));
                }
                Err(e) => {
                    let _ = tx.send(Msg::LibraryFailed(format!("{e:#}")));
                }
            }
        });
    }

    fn say(&mut self, text: impl Into<String>) {
        self.toast(text.into(), false);
    }

    fn toast(&mut self, text: String, bad: bool) {
        // News takes the place of older news. Trouble stays until it had its time.
        let n = self.toasts.len();
        self.toasts.retain(|t| t.text != text && (bad || t.bad));
        if self.toasts.len() > 2 {
            self.toasts.remove(0);
        }
        // Taking over a place, it doesn't have to slide in again.
        let age = if self.toasts.len() < n { 0.15 } else { 0.0 };
        self.toasts.push(Toast { text, bad, age });
        self.moving = true;
    }

    // --- the loop ---------------------------------------------------------

    pub fn run(mut self, term: &mut crate::Term) -> Result<()> {
        self.listen();
        #[cfg(unix)]
        self.heed();
        let mut last = Instant::now();
        let mut dirty = true;
        while !self.quit {
            let start = Instant::now();
            // After a rest, the first step is an ordinary one, not a leap.
            let budget = Duration::from_secs_f32(1.0 / self.cfg.fps.max(10) as f32);
            let dt = (start - last).as_secs_f32();
            let dt = if dt > 0.1 { budget.as_secs_f32() } else { dt };
            let real = (start - last).as_secs_f32();
            last = start;
            self.tick(dt, real);
            if dirty || self.moving || self.soon {
                // The terminal is gone: leave, but in good order.
                if self.draw(term, dt).is_err() {
                    break;
                }
            }
            let wait = if self.moving {
                budget.saturating_sub(start.elapsed())
            } else if self.soon {
                Duration::from_millis(66)
            } else if self.deck.playing() {
                Duration::from_millis(200)
            } else {
                Duration::from_secs(1)
            };
            dirty = !self.moving && self.deck.playing();
            let until = Instant::now() + wait;
            // In motion, news waits for the next frame. At rest, it is one.
            let paced = self.moving;
            loop {
                let left = until.saturating_duration_since(Instant::now());
                let events = self.deck.events.clone();
                let rx = self.rx.clone();
                select_biased! {
                    recv(events) -> e => {
                        if let Ok(e) = e {
                            self.sound(e);
                        }
                    }
                    recv(rx) -> m => {
                        if let Ok(m) = m {
                            self.handle(m);
                        }
                    }
                    default(left) => break,
                }
                dirty = true;
                if !paced && self.rx.is_empty() {
                    break;
                }
            }
        }
        self.keep(true);
        self.deck.farewell();
        self.deck.stop();
        // Let the sound fade instead of cutting it off.
        std::thread::sleep(Duration::from_millis(60));
        Ok(())
    }

    /// Read keys on their own thread, so a slow frame never loses one.
    fn listen(&self) {
        let (tx, (pause, gate)) = (self.tx.clone(), self.input_gate.clone());
        std::thread::spawn(move || {
            loop {
                if pause.load(Relaxed) {
                    std::thread::sleep(Duration::from_millis(5));
                    continue;
                }
                let _turn = gate.lock();
                match crossterm::event::poll(Duration::from_millis(80)) {
                    Ok(true) => match crossterm::event::read() {
                        Ok(e) => {
                            if tx.send(Msg::Term(e)).is_err() {
                                return;
                            }
                        }
                        Err(_) => break,
                    },
                    Ok(false) => {}
                    Err(_) => break,
                }
            }
            let _ = tx.send(Msg::Bye);
        });
    }

    /// Closing the window ends the program too, and Plex should hear about it.
    #[cfg(unix)]
    fn heed(&self) {
        use tokio::signal::unix::{SignalKind, signal};
        let tx = self.tx.clone();
        self.rt.spawn(async move {
            let (Ok(mut hup), Ok(mut term)) = (signal(SignalKind::hangup()), signal(SignalKind::terminate())) else {
                return;
            };
            tokio::select! {
                _ = hup.recv() => {}
                _ = term.recv() => {}
            }
            let _ = tx.send(Msg::Bye);
        });
    }

    fn sound(&mut self, e: engine::Event) {
        if let Some(bad) = self.deck.event(e) {
            self.toast(bad, true);
        }
    }

    fn tick(&mut self, dt: f32, real: f32) {
        self.time += dt;
        self.idle += real;
        self.song_time += real;
        self.deck.tick();
        let playing = self.deck.playing();
        if self.login.is_some() {
            self.an.dream(dt);
        } else if playing || !self.an.still() {
            (self.an.sensitivity, self.an.smoothing) = (self.cfg.visualizer.sensitivity, self.cfg.visualizer.smoothing);
            if playing {
                self.deck.player.recent(&mut self.an.sound);
            } else {
                self.an.sound.fill([0.0; 2]);
            }
            self.an.update(self.deck.player.rate(), dt);
        }
        if let Some(t) = self.deck.track().map(|t| t.id)
            && t != self.song
        {
            self.song = t;
            self.song_time = 0.0;
        }
        self.after_song_change();
        self.learn_shape();
        if self.polled.elapsed().as_millis() > 900 {
            self.polled = Instant::now();
            if let Some(t) = self.source.changed() {
                self.wear(t);
            }
            if self.offline.is_some_and(|t| t.elapsed().as_secs() > 8) {
                self.connect();
            }
            self.keep(false);
        }
        if let Some(m) = &mut self.media {
            m.pump();
            let t = self.deck.track().cloned();
            let cover = t.as_ref().and_then(|t| t.thumb.as_deref()).and_then(|t| self.art.path(t));
            m.tell(
                t.as_deref().filter(|_| playing || self.deck.position() > 0.0),
                playing,
                self.deck.position(),
                cover.as_deref(),
            );
            #[cfg(target_os = "linux")]
            m.volume(self.cfg.volume);
        }
    }

    /// Fade to another theme.
    fn wear(&mut self, t: Theme) {
        if t != self.to {
            self.from = self.th.clone();
            self.to = t;
            self.theme_fade.restart();
            self.moving = true;
        }
    }

    fn after_song_change(&mut self) {
        if self.deck_version == self.deck.version {
            return;
        }
        self.deck_version = self.deck.version;
        self.moving = true;
    }

    /// Ask for the words and the outline of what plays.
    fn learn_shape(&mut self) {
        let Some(t) = self.deck.track().cloned() else { return };
        // The full record says whether there are words; the short one doesn't.
        let stream =
            t.audio.as_ref().and_then(|a| a.lyrics.iter().max_by_key(|l| l.timed)).map(|l| (l.id, l.ext.clone()));
        if self.lyrics.as_ref().is_none_or(|l| l.0 != t.id) {
            self.lyrics = None;
            if let (Some((id, ext)), Some(plex)) = (stream, self.plex.clone()) {
                self.lyrics = Some((t.id, None));
                let (tx, track) = (self.tx.clone(), t.id);
                self.rt.spawn(async move {
                    let l = plex.lyrics(id, &ext).await.ok().and_then(|s| Lyrics::parse(&s));
                    let _ = tx.send(Msg::Lyrics(track, l));
                });
            }
        }
        if self.shape.as_ref().is_some_and(|s| s.track == t.id) || self.shape_asked == t.id {
            return;
        }
        self.shape = self.shape.take().filter(|s| s.track == t.id);
        let machine = self.plex.as_ref().map(|p| p.machine.clone()).unwrap_or_default();
        let file = self.paths.cache.join("outlines").join(format!("{:016x}", art::hash(&format!("{machine}{}", t.id))));
        if let Ok(b) = std::fs::read(&file)
            && b.len() > 100
        {
            self.shape = Some(Shape::new(t.id, b.iter().map(|v| *v as f32 / 255.0).collect()));
            return;
        }
        let Some((id, ext, stream)) = self.deck.complete().filter(|c| c.0 == t.id) else { return };
        self.shape_asked = id;
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            if let Some(points) = crate::audio::decode::outline(&stream, &ext, 800) {
                let bytes: Vec<u8> = points.iter().map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8).collect();
                let _ = std::fs::create_dir_all(file.parent().unwrap_or(std::path::Path::new(".")));
                let _ = std::fs::write(file, bytes);
                let _ = tx.send(Msg::Shape(id, points));
            }
        });
    }

    /// Settings and the queue go to disk when they changed, now and then.
    fn keep(&mut self, now: bool) {
        if !now && self.kept.elapsed().as_secs() < 3 {
            return;
        }
        self.kept = Instant::now();
        self.cfg.volume = self.deck_volume();
        if self.cfg != self.saved_cfg {
            let mut file = self.cfg.clone();
            for (now, (asked, own)) in [&mut file.theme, &mut file.visualizer.kind].into_iter().zip(&self.given) {
                if now == asked {
                    *now = own.clone();
                }
            }
            match file.save(&self.paths.config) {
                Ok(()) => self.saved_cfg = self.cfg.clone(),
                Err(e) => {
                    self.saved_cfg = self.cfg.clone();
                    self.toast(format!("{e:#}"), true);
                }
            }
        }
        if (now || self.deck.playing()) && !self.session.server.is_empty() && self.login.is_none() {
            let s = self.deck.save(&self.session.server);
            let _ = std::fs::create_dir_all(&self.paths.state);
            let tmp = self.paths.state.join("queue.tmp");
            if let Ok(b) = serde_json::to_vec(&s)
                && std::fs::write(&tmp, b).is_ok()
            {
                let _ = std::fs::rename(tmp, self.paths.state.join("queue.json"));
            }
        }
    }

    fn deck_volume(&self) -> f32 {
        (self.cfg.volume * 100.0).round() / 100.0
    }

    // --- messages ---------------------------------------------------------

    fn handle(&mut self, m: Msg) {
        match m {
            Msg::Bye => self.quit = true,
            Msg::Term(e) => self.term(e),
            Msg::Art(d) => {
                self.art.finish(d);
                self.moving = true;
            }
            Msg::Deck(n) => self.deck.news(n),
            Msg::Media(e) => self.remote(e),
            Msg::Login(login::News::Ready(p, name, token)) => {
                self.session.server = p.base.clone();
                (self.session.server_name, self.session.token) = (name, token);
                if let Err(e) = self.session.save(&self.paths.session) {
                    self.toast(format!("{e:#}"), true);
                }
                self.login = None;
                self.enter.restart();
                self.server = self.session.server_name.clone();
                self.connect();
            }
            Msg::Login(n) => {
                if let Some(l) = &mut self.login {
                    l.news(n);
                }
            }
            Msg::Online(b) => {
                let (plex, name, sections) = *b;
                self.server = name;
                self.offline = None;
                self.art.connect(Some(plex.clone()));
                self.deck.connect(Some(plex.clone()));
                self.plex = Some(plex);
                let want = sections.iter().find(|s| s.title == self.cfg.library).or(sections.first());
                match want {
                    Some(s) => {
                        self.section = s.id;
                        self.sections = sections;
                        self.fetch();
                    }
                    None => self.toast("This server has no music library".into(), true),
                }
            }
            Msg::Offline(e, t) => {
                self.offline = Some(Instant::now());
                if t == Trouble::SignIn {
                    self.toast("Plex wants you to sign in again".into(), true);
                    self.offline = None;
                    self.sign_in();
                } else if self.lib.is_empty() {
                    self.toast(e, true);
                }
            }
            Msg::Progress(a, b) => self.loading = Some((a, b)),
            Msg::Library(section, l) => {
                self.loading = None;
                if section == self.section {
                    if self.lib.is_empty() {
                        self.enter.restart();
                    }
                    self.lib = *l;
                    self.lib_version += 1;
                    self.lists.clear();
                    self.asked.clear();
                }
            }
            Msg::LibraryFailed(e) => {
                self.loading = None;
                self.toast(format!("Couldn't refresh the library: {e}"), true);
            }
            Msg::List(id, r) => match r {
                Ok(t) => {
                    // Share memory with the library where it knows the track.
                    let t: Vec<Arc<Track>> =
                        t.into_iter().map(|t| self.lib.track(t.id).cloned().unwrap_or_else(|| Arc::new(t))).collect();
                    self.lists.insert(id, t);
                    if let Some((want, a)) = self.later.take()
                        && want == id
                        && let Some(p) = self.lib.playlists.iter().find(|p| p.id == id).cloned()
                    {
                        self.do_with(Item::Playlist(p), a);
                    }
                }
                Err(e) => self.toast(e, true),
            },
            Msg::Lyrics(id, l) => {
                if self.lyrics.as_ref().is_some_and(|x| x.0 == id) {
                    self.lyrics = Some((id, l));
                }
            }
            Msg::Shape(id, points) => {
                if self.deck.track().is_some_and(|t| t.id == id) {
                    self.shape = Some(Shape::new(id, points));
                }
            }
            Msg::Similar(r) => match r {
                Ok(t) if t.len() > 1 => {
                    let n = t.len();
                    self.deck.play_all(t.into_iter().map(Arc::new).collect(), 0);
                    self.say(format!("{n} tracks that sound alike"));
                }
                Ok(_) => self.toast("Plex knows nothing similar. That needs its sonic analysis".into(), true),
                Err(_) => self.toast(
                    "This server can't find similar tracks. That needs Plex Pass and its sonic analysis".into(),
                    true,
                ),
            },
            Msg::Say(s, bad) => self.toast(s, bad),
        }
    }

    fn remote(&mut self, e: MediaControlEvent) {
        match e {
            MediaControlEvent::Play => self.deck.resume(),
            MediaControlEvent::Pause => self.deck.pause(),
            MediaControlEvent::Toggle => self.deck.toggle(),
            MediaControlEvent::Next => self.act(Act::Next),
            MediaControlEvent::Previous => self.act(Act::Previous),
            MediaControlEvent::Stop => self.deck.stop(),
            MediaControlEvent::Seek(d) => {
                self.act(if d == SeekDirection::Forward { Act::Forward } else { Act::Rewind })
            }
            MediaControlEvent::SeekBy(d, t) => {
                let by = t.as_secs_f64() * if d == SeekDirection::Forward { 1.0 } else { -1.0 };
                self.deck.seek(self.deck.position() + by);
            }
            MediaControlEvent::SetPosition(p) => self.deck.seek(p.0.as_secs_f64()),
            MediaControlEvent::SetVolume(v) => self.volume(v as f32),
            MediaControlEvent::SetShuffle(on) => self.deck.set_shuffle(on),
            MediaControlEvent::Quit => self.quit = true,
            _ => {}
        }
    }

    fn term(&mut self, e: Event) {
        match e {
            Event::Key(k) if k.kind != KeyEventKind::Release => {
                self.idle = 0.0;
                self.mouse = None;
                self.key(k);
            }
            Event::Resize(..) => self.measure(),
            Event::Mouse(m) => self.point(m),
            Event::Paste(s) => {
                if let Some(l) = &mut self.login {
                    l.paste(&s);
                } else if let Some(o) = &mut self.overlay {
                    o.input.insert(&s);
                    o.filter();
                } else if let Some(i) = self.pages.current().typing() {
                    i.insert(&s);
                    self.typed();
                }
            }
            Event::FocusGained if self.source.follows_terminal() => {
                // The palette may have changed while nobody looked.
                let (pause, gate) = self.input_gate.clone();
                pause.store(true, Relaxed);
                if let Ok(_turn) = gate.lock()
                    && let Some(t) = theme::terminal::query()
                {
                    self.wear(t);
                }
                pause.store(false, Relaxed);
            }
            _ => {}
        }
    }

    /// Fonts and zoom levels change how tall a cell is.
    fn measure(&mut self) {
        if let Ok(s) = crossterm::terminal::window_size()
            && s.columns > 0
            && s.rows > 0
        {
            self.art.set_cell(s.width / s.columns, s.height / s.rows);
        }
        self.moving = true;
    }

    fn typed(&mut self) {
        let edits = RefCell::default();
        let l = look!(self, &edits);
        self.pages.current().typed(&l);
    }

    fn key(&mut self, k: KeyEvent) {
        if let Some(l) = &mut self.login {
            if matches!(l.key(&k), login::Said::Quit) {
                self.quit = true;
            }
            return;
        }
        let name = act::name_of(&k);
        if name == "ctrl-c" {
            self.quit = true;
            return;
        }
        if self.overlay.as_ref().is_some_and(|o| !o.closing()) {
            return self.overlay_key(k, &name);
        }
        if let Some(i) = self.pages.current().typing()
            && !self.zen
        {
            match i.key(&k) {
                Some(true) => return self.typed(),
                Some(false) => return,
                None => {}
            }
        }
        if let Some(a) = act::find(&k, &self.cfg.keys) {
            self.act(a);
        }
    }

    // --- overlays ---------------------------------------------------------

    fn palette_of_song(&mut self) -> Option<Vec<Rgb>> {
        let t = self.deck.track()?.thumb.clone()?;
        self.art.palette(&t)
    }

    fn overlay_key(&mut self, k: KeyEvent, name: &str) {
        let cover = self.palette_of_song();
        let Some(o) = &mut self.overlay else { return };
        let drawer = o.is_drawer();
        if o.hex {
            match k.code {
                KeyCode::Esc => o.hex = false,
                KeyCode::Enter => {
                    let knobs = o.knobs(&self.cfg, &self.th, None);
                    if let (Some(c), Some(drawer::Id::Custom(i))) =
                        (Rgb::parse(&o.input.text), knobs.get(o.rows.sel).map(|k| k.id))
                    {
                        let [r, g, b] = c.to_u8();
                        self.cfg.visualizer.custom[i] = format!("#{r:02x}{g:02x}{b:02x}");
                    }
                    o.hex = false;
                }
                _ => {
                    o.input.key(&k);
                }
            }
            return;
        }
        let typing = matches!(o.kind, Kind::Palette { .. });
        if typing && !matches!(k.code, KeyCode::Left | KeyCode::Right) {
            match o.input.key(&k) {
                Some(true) => return o.filter(),
                Some(false) => return,
                None => {}
            }
        }
        let a = if typing {
            // Letters are text here, but the arrows and ctrl-n/p still move.
            match name {
                "down" | "ctrl-n" | "ctrl-j" | "tab" => Some(Act::Down),
                "up" | "ctrl-k" | "shift-tab" => Some(Act::Up),
                "enter" => Some(Act::Open),
                "esc" | "ctrl-p" => Some(Act::Back),
                "pageup" => Some(Act::PageUp),
                "pagedown" => Some(Act::PageDown),
                _ => None,
            }
        } else {
            act::find(&k, &self.cfg.keys)
        };
        let Some(a) = a else { return };
        let knobs = o.knobs(&self.cfg, &self.th, cover.as_deref());
        let n = o.len(knobs.len());
        match a {
            Act::Back | Act::Quit => return self.dismiss(),
            Act::Help if matches!(o.kind, Kind::Help) => return self.dismiss(),
            Act::Menu if matches!(o.kind, Kind::Menu { .. }) => return self.dismiss(),
            Act::VisualSettings if matches!(o.kind, Kind::Visual) => return self.dismiss(),
            Act::Settings if matches!(o.kind, Kind::Settings) => return self.dismiss(),
            _ => {}
        }
        if drawer {
            let id = knobs.get(o.rows.sel).map(|k| k.id);
            let by = match a {
                Act::Left => Some(-1),
                Act::Right | Act::Open => Some(1),
                Act::Remove => {
                    if let Some(drawer::Id::Custom(i)) = id
                        && self.cfg.visualizer.custom.len() > 1
                    {
                        self.cfg.visualizer.custom.remove(i);
                    }
                    return;
                }
                _ => None,
            };
            if let (Some(by), Some(id)) = (by, id) {
                if matches!(id, drawer::Id::Custom(_)) && a == Act::Open {
                    o.input.set("");
                    o.hex = true;
                    return;
                }
                return self.turn(id, by);
            }
        }
        if o.rows.act(a, n) {
            if let (Kind::Themes { .. }, Some(Run::Theme(t))) = (&o.kind, o.chosen().map(|c| c.run.clone())) {
                // Try it on right away.
                self.set_theme(&t);
            }
            return;
        }
        if a == Act::Open
            && let Some(run) = o.chosen().map(|c| c.run.clone())
        {
            return self.choose(run);
        }
        // Playback keys keep working under a menu.
        if !typing && !matches!(a, Act::Up | Act::Down | Act::Left | Act::Right | Act::Open) {
            if !drawer {
                self.dismiss();
            }
            self.act(a);
        }
    }

    fn dismiss(&mut self) {
        let Some(o) = &mut self.overlay else { return };
        o.close();
        self.moving = true;
        if let Kind::Themes { was, .. } = &o.kind {
            let was = was.clone();
            self.set_theme(&was);
        }
    }

    fn choose(&mut self, r: Run) {
        let item = match self.overlay.as_ref().map(|o| &o.kind) {
            Some(Kind::Menu { item, .. }) => Some((**item).clone()),
            _ => None,
        };
        if let Some(o) = &mut self.overlay {
            o.close();
        }
        self.moving = true;
        match r {
            Run::Act(a @ (Act::StarUp | Act::StarDown)) => {
                // Stay open: one step is rarely enough.
                if let Some(o) = &mut self.overlay {
                    o.open.set(1.0);
                }
                if let Some(i) = item {
                    self.do_with(i, a);
                }
            }
            Run::Act(Act::Open) => self.act(Act::Open),
            Run::Act(a) => match item {
                Some(i) => self.do_with(i, a),
                None => self.act(a),
            },
            Run::Visual(v) => {
                self.cfg.visualizer.kind = v.into();
                self.say(viz::entry(v).title);
            }
            Run::Colors(c) => self.cfg.visualizer.colors = c.into(),
            Run::Theme(t) => {
                if let Some(Overlay { kind: Kind::Themes { was, .. }, .. }) = &mut self.overlay {
                    *was = t.clone();
                }
                self.set_theme(&t);
            }
            Run::Section(id) => {
                if let Some(s) = self.sections.iter().find(|s| s.id == id).cloned()
                    && id != self.section
                {
                    self.cfg.library = s.title;
                    self.section = id;
                    self.lib = Library::load(&self.library_file()).unwrap_or_default();
                    self.lib_version += 1;
                    self.pages.stack.clear();
                    self.fetch();
                }
            }
            Run::Switch => self.sign_in(),
            Run::ToPlaylist(id) => {
                if let Some(i) = self.for_playlist.take() {
                    self.add_to(id, i);
                }
            }
        }
    }

    fn set_theme(&mut self, name: &str) {
        self.cfg.theme = name.to_string();
        let (pause, gate) = self.input_gate.clone();
        pause.store(true, Relaxed);
        if let Ok(_turn) = gate.lock() {
            let (source, t) = theme::Source::load(name);
            self.source = source;
            self.wear(t);
        }
        pause.store(false, Relaxed);
    }

    fn turn(&mut self, id: drawer::Id, by: i32) {
        drawer::turn(&mut self.cfg, id, by);
        match id {
            drawer::Id::Theme => {
                let t = self.cfg.theme.clone();
                self.set_theme(&t);
            }
            drawer::Id::Pixels => self.pixels = Pixels::pick(&self.cfg.pixels, self.version.as_deref()),
            drawer::Id::Mouse => crate::mouse(self.cfg.mouse),
            drawer::Id::Loudness => self.deck.loudness = self.cfg.loudness,
            drawer::Id::Report => self.deck.report = self.cfg.report,
            drawer::Id::Quality => self.deck.quality = self.cfg.quality.clone(),
            _ => {}
        }
        self.moving = true;
    }

    // --- doing things -----------------------------------------------------

    fn go(&mut self, d: Dest) {
        if self.pages.current().dest().as_ref() == Some(&d) {
            return;
        }
        let edits = RefCell::default();
        let l = look!(self, &edits);
        let page: Box<dyn Page> = match d {
            Dest::Album(id) => Box::new(pages::record::AlbumPage::new(id, &l)),
            Dest::Artist(id) => Box::new(pages::record::ArtistPage::new(id)),
            Dest::Playlist(id) => Box::new(pages::playlists::Playlists::one(id)),
        };
        self.pages.stack.push(page);
        self.enter.restart();
    }

    fn tab(&mut self, i: usize) {
        if self.pages.tab == i && self.pages.stack.is_empty() {
            return;
        }
        if self.pages.tab < 4 && i >= 4 {
            self.pages.before = self.pages.tab;
        }
        self.pages.stack.clear();
        self.pages.tab = i;
        self.enter.restart();
    }

    fn volume(&mut self, v: f32) {
        self.cfg.volume = v.clamp(0.0, 1.0);
        self.muted = false;
        self.deck.player.set_volume(self.cfg.volume);
    }

    fn act(&mut self, a: Act) {
        self.moving = true;
        if self.zen {
            match a {
                Act::Back | Act::Zen => {
                    self.zen = false;
                    self.enter.restart();
                    return;
                }
                Act::Left => return self.act(Act::Rewind),
                Act::Right => return self.act(Act::Forward),
                Act::Up => return self.act(Act::Louder),
                Act::Down => return self.act(Act::Quieter),
                Act::Tab(_) | Act::Player | Act::Search => self.zen = false,
                _ => {}
            }
            self.zen_info = 3.5;
        }
        match a {
            Act::Quit => self.quit = true,
            Act::Toggle => self.deck.toggle(),
            Act::Next => {
                if !self.deck.next() {
                    self.say("That was the last one");
                }
            }
            Act::Previous => self.deck.previous(),
            Act::Forward => self.deck.seek(self.deck.position() + 10.0),
            Act::Rewind => self.deck.seek(self.deck.position() - 10.0),
            Act::Louder => self.volume(self.cfg.volume + 0.05),
            Act::Quieter => self.volume(self.cfg.volume - 0.05),
            Act::Mute => {
                self.muted = !self.muted;
                self.deck.player.set_volume(if self.muted { 0.0 } else { self.cfg.volume });
            }
            Act::Shuffle => {
                let on = !self.deck.shuffle;
                self.deck.set_shuffle(on);
                self.say(if on { "Shuffle on" } else { "Shuffle off" });
            }
            Act::Repeat => {
                self.deck.cycle_repeat();
                self.say(match self.deck.repeat {
                    Repeat::Off => "Repeat off",
                    Repeat::All => "Repeat the queue",
                    Repeat::One => "Repeat this track",
                });
            }
            Act::Tab(i) => self.tab(i as usize),
            Act::Player => {
                if self.pages.tab == 4 && self.pages.stack.is_empty() {
                    let to = self.pages.before;
                    self.tab(to);
                } else {
                    self.tab(4);
                }
            }
            Act::Search => {
                self.tab(SEARCH);
                self.pages.search.focus();
            }
            Act::Palette => self.overlay = Some(Overlay::palette(theme::names())),
            Act::Help => self.overlay = Some(Overlay::help()),
            Act::VisualSettings => self.overlay = Some(Overlay::visual()),
            Act::Settings => self.overlay = Some(Overlay::settings()),
            Act::Themes => self.overlay = Some(Overlay::themes(theme::names(), self.cfg.theme.clone())),
            Act::NextVisual | Act::PrevVisual => {
                drawer::turn(&mut self.cfg, drawer::Id::Visual, if a == Act::NextVisual { 1 } else { -1 });
                let e = viz::entry(&self.cfg.visualizer.kind);
                self.say(e.title);
            }
            Act::NextColors => {
                drawer::turn(&mut self.cfg, drawer::Id::Colors, 1);
                self.say(format!("Colors: {}", self.cfg.visualizer.colors));
            }
            Act::Strip => self.cfg.visualizer.strip = !self.cfg.visualizer.strip,
            Act::Zen => {
                self.zen = true;
                self.zen_info = 3.5;
                self.enter.restart();
            }
            Act::Lyrics => {
                if self.pages.tab != 4 || !self.pages.stack.is_empty() {
                    self.tab(4);
                    self.pages.playing.lyrics = true;
                } else {
                    self.pages.playing.lyrics = !self.pages.playing.lyrics;
                }
                if self.pages.playing.lyrics && self.lyrics.as_ref().is_none_or(|l| l.1.is_none()) {
                    self.say("No lyrics for this one");
                }
            }
            Act::Refresh => {
                if self.plex.is_some() && self.loading.is_none() {
                    self.fetch();
                    self.say("Refreshing the library");
                }
            }
            Act::Library => {
                let mut all: Vec<(String, String, Run)> = self
                    .sections
                    .iter()
                    .map(|s| {
                        (
                            s.title.clone(),
                            if s.id == self.section { "open".into() } else { String::new() },
                            Run::Section(s.id),
                        )
                    })
                    .collect();
                all.push(("Another server…".into(), String::new(), Run::Switch));
                self.overlay = Some(Overlay::list(&self.server.clone(), all));
            }
            Act::SignOut => {
                self.deck.stop();
                self.deck.queue.clear();
                let id = self.session.client_id.clone();
                self.session = Session { client_id: id, ..Default::default() };
                let _ = self.session.save(&self.paths.session);
                let _ = std::fs::remove_file(self.paths.state.join("queue.json"));
                self.lib = Library::default();
                self.lib_version += 1;
                (self.plex, self.loading) = (None, None);
                self.art.connect(None);
                self.deck.connect(None);
                self.sign_in();
            }
            Act::ToPlaying | Act::ToArtistPlaying => {
                if let Some(t) = self.deck.track().cloned() {
                    self.zen = false;
                    self.go(if a == Act::ToPlaying { Dest::Album(t.album_id) } else { Dest::Artist(t.artist_id) });
                }
            }
            Act::ClearRest => {
                self.deck.clear_rest();
                self.say("Nothing comes next");
            }
            _ => self.page_act(a),
        }
    }

    fn page_act(&mut self, a: Act) {
        let edits = RefCell::default();
        let done = {
            let l = look!(self, &edits);
            self.pages.current().act(a, &l)
        };
        for e in edits.into_inner() {
            match e {
                Edit::Jump(i) => self.deck.jump(i),
                Edit::Remove(i) => self.deck.remove(i),
                Edit::Shift(i, by) => {
                    self.deck.shift(i, by);
                }
            }
        }
        match done {
            Do::Done => {}
            Do::Go(d) => self.go(d),
            Do::Play(t, i) => {
                // Picking a song means that song, even when shuffling.
                self.deck.play_all(t, i);
            }
            Do::Also(a) => self.act(a),
            Do::No => match a {
                Act::Back => {
                    if self.pages.stack.pop().is_some() {
                        self.enter.restart();
                    } else if self.pages.tab >= 4 {
                        let to = self.pages.before;
                        self.tab(to);
                    }
                }
                Act::NextMode if self.pages.stack.is_empty() => self.tab((self.pages.tab + 1) % TABS.len()),
                Act::PrevMode if self.pages.stack.is_empty() => {
                    self.tab((self.pages.tab + TABS.len() - 1) % TABS.len())
                }
                Act::Menu
                | Act::Enqueue
                | Act::PlayNext
                | Act::PlayShuffled
                | Act::PlayAll
                | Act::StarUp
                | Act::StarDown
                | Act::ToAlbum
                | Act::ToArtist
                | Act::Similar
                | Act::AddToPlaylist => {
                    if let Some(i) = self.subject() {
                        self.do_with(i, a);
                    }
                }
                _ => {}
            },
        }
    }

    fn subject(&mut self) -> Option<Item> {
        let edits = RefCell::default();
        let l = look!(self, &edits);
        self.pages.current().subject(&l)
    }

    /// The tracks of anything. `None` while a playlist is still on its way.
    fn tracks(&mut self, i: &Item) -> Option<Vec<Arc<Track>>> {
        Some(match i {
            Item::Artist(a) => self.lib.tracks_by(a.id),
            Item::Album(a) => self.lib.tracks_of(a.id),
            Item::Track(t) => vec![self.lib.track(t.id).cloned().unwrap_or_else(|| Arc::new(t.clone()))],
            Item::Playlist(p) => return self.lists.get(&p.id).cloned(),
        })
    }

    fn do_with(&mut self, i: Item, a: Act) {
        match a {
            Act::Menu => self.overlay = Some(Overlay::menu(i)),
            Act::ToAlbum => {
                if let Item::Track(t) = &i {
                    self.go(Dest::Album(t.album_id));
                }
            }
            Act::ToArtist => match &i {
                Item::Track(t) => self.go(Dest::Artist(t.artist_id)),
                Item::Album(a) => self.go(Dest::Artist(a.artist_id)),
                _ => {}
            },
            Act::StarUp | Act::StarDown => self.rate(&i, a == Act::StarUp),
            Act::Similar => {
                if let (Item::Track(t), Some(p)) = (&i, self.plex.clone()) {
                    let (tx, id) = (self.tx.clone(), t.id);
                    self.rt.spawn(async move {
                        let _ = tx.send(Msg::Similar(p.similar_tracks(id, 50).await.map_err(|e| format!("{e:#}"))));
                    });
                }
            }
            Act::AddToPlaylist => {
                let all: Vec<_> = self
                    .lib
                    .playlists
                    .iter()
                    .filter(|p| !p.smart)
                    .map(|p| {
                        (p.title.clone(), widgets::count(p.count as usize, "track", "tracks"), Run::ToPlaylist(p.id))
                    })
                    .collect();
                if all.is_empty() {
                    self.say("Make a playlist in Plex first");
                } else {
                    self.for_playlist = Some(i);
                    self.overlay = Some(Overlay::list("Add to a playlist", all));
                }
            }
            _ => {
                let Some(t) = self.tracks(&i) else {
                    if let Item::Playlist(p) = &i {
                        self.later = Some((p.id, a));
                        self.want(Want::Playlist(p.id));
                    }
                    return;
                };
                if t.is_empty() {
                    return;
                }
                let n = widgets::count(t.len(), "track", "tracks");
                match a {
                    Act::Enqueue => {
                        self.deck.enqueue(t, false);
                        self.say(format!("Added {n} to the queue"));
                    }
                    Act::PlayNext => {
                        self.deck.enqueue(t, true);
                        self.say(format!("{n} up next"));
                    }
                    Act::PlayAll => self.deck.play_all(t, 0),
                    Act::PlayShuffled => {
                        // Shuffling one song means shuffling what it belongs to.
                        let all = match &i {
                            Item::Track(x) => self.lib.tracks_by(x.artist_id),
                            _ => t,
                        };
                        self.deck.play_shuffled(all);
                    }
                    _ => {}
                }
            }
        }
    }

    fn rate(&mut self, i: &Item, up: bool) {
        let id = pages::home::id_of(i);
        let now = match i {
            Item::Track(t) => self.lib.track(id).map_or(t.stars, |t| t.stars),
            Item::Album(a) => self.lib.album(id).map_or(a.stars, |a| a.stars),
            Item::Artist(a) => self.lib.artist(id).map_or(a.stars, |a| a.stars),
            Item::Playlist(_) => return,
        };
        let to = if up { (now.floor() + 1.0).min(5.0) } else { (now.ceil() - 1.0).max(0.0) };
        self.set_stars(id, to);
    }

    fn set_stars(&mut self, id: u64, to: f32) {
        self.lib.set_stars(id, to);
        for e in self.deck.queue.iter_mut().filter(|e| e.track.id == id) {
            Arc::make_mut(&mut e.track).stars = to;
        }
        if let Some(p) = self.plex.clone() {
            let tx = self.tx.clone();
            self.rt.spawn(async move {
                if p.rate(id, to).await.is_err() {
                    let _ = tx.send(Msg::Say("Plex didn't take the rating".into(), true));
                }
            });
        }
    }

    fn add_to(&mut self, playlist: u64, i: Item) {
        let (Some(t), Some(p)) = (self.tracks(&i), self.plex.clone()) else { return };
        let ids: Vec<u64> = t.iter().map(|t| t.id).collect();
        let name = self.lib.playlists.iter().find(|p| p.id == playlist).map(|p| p.title.clone()).unwrap_or_default();
        self.lists.remove(&playlist);
        self.asked.remove(&playlist);
        let tx = self.tx.clone();
        self.rt.spawn(async move {
            let _ = tx.send(match p.add_to_playlist(playlist, &ids).await {
                Ok(()) => Msg::Say(format!("Added to {name}"), false),
                Err(e) => Msg::Say(format!("Couldn't add to {name}: {e:#}"), true),
            });
        });
    }

    fn want(&mut self, w: Want) {
        let Want::Playlist(id) = w;
        let Some(p) = self.plex.clone() else { return };
        if !self.asked.insert(id) {
            return;
        }
        let tx = self.tx.clone();
        self.rt.spawn(async move {
            let _ = tx.send(Msg::List(id, p.playlist_tracks(id).await.map_err(|e| format!("{e:#}"))));
        });
    }

    // --- mouse ------------------------------------------------------------

    fn at(&self, x: u16, y: u16) -> Option<Hit> {
        self.hits.iter().rev().find(|(r, _)| r.contains((x, y).into())).map(|h| h.1.clone())
    }

    fn point(&mut self, m: MouseEvent) {
        let at = (m.column, m.row);
        if self.mouse != Some(at) {
            self.mouse = Some(at);
            self.moving = true;
            if self.zen {
                self.zen_info = 3.0;
            }
        }
        let share = |r: Rect| ((m.column.saturating_sub(r.x)) as f32 + 0.5) / r.width.max(1) as f32;
        match m.kind {
            MouseEventKind::Down(b) => {
                self.idle = 0.0;
                let Some(h) = self.at(at.0, at.1) else { return };
                let twice = self.clicked.take().is_some_and(|(t, old)| old == h && t.elapsed().as_millis() < 450);
                self.clicked = Some((Instant::now(), h.clone()));
                if let Some(o) = &mut self.overlay
                    && !o.closing()
                {
                    match h {
                        Hit::Outside => self.dismiss(),
                        Hit::Spot(200, i) => {
                            let was = o.rows.sel == i;
                            o.rows.sel = i;
                            if o.is_drawer() {
                                let knobs = o.knobs(&self.cfg, &self.th, None);
                                let left = self
                                    .hits
                                    .iter()
                                    .rev()
                                    .find(|(_, x)| *x == h)
                                    .is_some_and(|(r, _)| m.column < r.x + r.width * 3 / 5);
                                if let Some(k) = knobs.get(i)
                                    && (was || matches!(k.val, drawer::Val::Toggle(_) | drawer::Val::Press))
                                {
                                    self.turn(k.id, if left { -1 } else { 1 });
                                }
                            } else if let Some(r) = o.chosen().map(|c| c.run.clone()) {
                                self.choose(r);
                            }
                        }
                        Hit::Star(n) => {
                            if let Kind::Menu { item, .. } = &o.kind {
                                let id = pages::home::id_of(item);
                                self.set_stars(id, n as f32);
                            }
                        }
                        _ => {}
                    }
                    return;
                }
                match h {
                    Hit::Act(a) => self.act(a),
                    Hit::Tab(i) if i == SEARCH => self.act(Act::Search),
                    Hit::Tab(i) => self.tab(i),
                    Hit::Mode(i) => self.pages.library.set_mode(i),
                    Hit::Letter(i) => self.pages.library.jump_to(i),
                    Hit::Spot(z, i) => {
                        let was = self.pages.current().click(z, i);
                        if b == MouseButton::Right {
                            self.act(Act::Menu);
                        } else if twice || was {
                            self.act(Act::Open);
                        }
                    }
                    Hit::Seek(r) => {
                        self.dragging = Some(Hit::Seek(r));
                        self.deck.seek(self.deck.duration() * share(r) as f64);
                    }
                    Hit::Volume(r) => {
                        self.dragging = Some(Hit::Volume(r));
                        self.volume(share(r));
                    }
                    Hit::Time(t) => self.deck.seek(t),
                    _ => {}
                }
            }
            MouseEventKind::Drag(_) => match self.dragging {
                Some(Hit::Volume(r)) => self.volume(share(r).min(1.0)),
                Some(Hit::Seek(r)) => self.deck.seek(self.deck.duration() * share(r).min(1.0) as f64),
                _ => {}
            },
            MouseEventKind::Up(_) => self.dragging = None,
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown => {
                let by = if m.kind == MouseEventKind::ScrollUp { -1 } else { 1 };
                let h = self.at(at.0, at.1);
                if let Some(o) = &mut self.overlay
                    && !o.closing()
                {
                    let n = o.len(o.knobs(&self.cfg, &self.th, None).len());
                    return o.rows.wheel(by, n);
                }
                if matches!(h, Some(Hit::Volume(_))) || self.zen {
                    return self.volume(self.cfg.volume - by as f32 * 0.03);
                }
                let zone = match h {
                    Some(Hit::Spot(z, _)) => Some(z),
                    _ => None,
                };
                let edits = RefCell::default();
                let l = look!(self, &edits);
                self.pages.current().wheel(by, zone, &l);
            }
            _ => {}
        }
    }

    // --- drawing ----------------------------------------------------------

    /// The theme of this frame, on its way from the last one.
    fn dress(&mut self, dt: f32) {
        let mut moving = self.theme_fade.tick(dt);
        self.th =
            if self.theme_fade.finished() { self.to.clone() } else { self.from.mix(&self.to, self.theme_fade.eased()) };
        let want = if self.cfg.accent == "cover" {
            self.palette_of_song().and_then(|p| p.into_iter().max_by(|a, b| a.chroma().total_cmp(&b.chroma())))
        } else {
            None
        };
        let want = want.filter(|c| c.chroma() > 0.03).map(|c| c.readable_on(self.th.bg, 0.38));
        let own = self.th.accent;
        match (self.accent, want) {
            (None, None) => {}
            (now, want) => {
                let to = want.unwrap_or(own);
                let now = now.unwrap_or(own);
                if now.dist(to) < 0.000_02 {
                    self.accent = want;
                } else {
                    self.accent = Some(now.mix(to, 1.0 - (-dt * 5.0).exp()));
                    moving = true;
                }
            }
        }
        if let Some(a) = self.accent {
            self.th.accent = a;
        }
        self.moving = moving;
    }

    fn draw(&mut self, term: &mut crate::Term, dt: f32) -> Result<()> {
        self.dress(dt);
        self.art.begin();
        let th = self.th.clone();
        let cover =
            self.deck.track().and_then(|t| t.thumb.clone()).and_then(|t| self.art.picture(&t, false)).map(|p| p.0);
        self.moving |= self.enter.tick(dt);
        if let Some(s) = &mut self.shape {
            self.moving |= s.grown.tick(dt);
        }
        if self.overlay.as_ref().is_some_and(|o| o.gone()) {
            self.overlay = None;
        }
        self.toasts.iter_mut().for_each(|t| t.age += dt);
        self.toasts.retain(|t| t.age < if t.bad { 6.0 } else { 2.6 });
        self.moving |= !self.toasts.is_empty();
        self.art.still = self.overlay.as_ref().is_none_or(|o| o.is_drawer()) && self.enter.finished();
        let size = term.size()?;
        let screen = Rect::new(0, 0, size.width, size.height);
        self.art.above = toast_places(&self.toasts, screen).into_iter().map(|t| t.0).collect();
        self.art.above.extend(self.overlay.iter().filter(|o| o.is_drawer()).map(|o| o.drawer_at(screen)));
        self.zen_info = (self.zen_info - dt).max(0.0);

        let edits = RefCell::default();
        let (mut hits, mut wants) = (vec![], vec![]);
        let (mut moving, mut soon) = (false, false);
        let me = self;
        crate::begin_frame();
        term.draw(|f| {
            let area = f.area();
            let buf = f.buffer_mut();
            let mut p: P = Paint::new(buf, &th, me.pixels);
            p.mouse = me.mouse;
            p.ratio = me.art.ratio();
            for c in p.buf.content.iter_mut() {
                c.bg = th.bg.into();
                c.fg = th.fg.into();
            }
            let mut cx = Cx {
                l: Look { lib: &me.lib, lib_version: me.lib_version, deck: &me.deck, lists: &me.lists, edits: &edits },
                art: &mut me.art,
                an: &me.an,
                cfg: &me.cfg,
                stage: &mut me.stage,
                cover: cover.clone(),
                shape: me.shape.as_ref(),
                lyrics: me.lyrics.as_ref().and_then(|l| l.1.as_ref()),
                volume: me.cfg.volume,
                muted: me.muted,
                dt,
                time: me.time,
                idle: me.idle,
                song_time: me.song_time,
                moving: false,
                soon: false,
                ambient: None,
                wants: vec![],
                stage_used: false,
            };
            if area.width < 30 || area.height < 8 {
                p.center(area, (area.y + area.height / 2) as i32, "tmi needs a little more room", ink(th.dim));
            } else if let Some(l) = &mut me.login {
                l.draw(&mut p, &mut cx);
            } else if me.zen {
                cx.visual(&mut p, area, false);
                let t = (me.zen_info * 2.0).min(1.0);
                if t > 0.01
                    && let Some(song) = cx.l.deck.track().cloned()
                {
                    cx.moving = true;
                    // Out of the light, so it can be read.
                    let foot = 5.min(area.height);
                    for i in 0..foot {
                        let k = (i + 1) as f32 / foot as f32;
                        p.dim(Rect::new(area.x, area.bottom() - foot + i, area.width, 1), 0.8 * k.sqrt() * t);
                    }
                    p.faded(t, |p| {
                        let y = area.bottom() as i32 - 3;
                        let w = area.width.saturating_sub(8).min(60);
                        p.text(3, y, w, &song.title, ink(th.bright).bold());
                        p.text(3, y + 1, w, &song.artist, ink(th.accent));
                        let e = viz::entry(&cx.cfg.visualizer.kind);
                        p.right(area.right() as i32 - 3, y, 40, e.title, ink(th.bright).bold());
                        p.right(
                            area.right() as i32 - 3,
                            y + 1,
                            60,
                            "v next   c colors   V settings   z back",
                            ink(th.dim),
                        );
                    });
                }
            } else {
                let playing_tab = me.pages.tab == 4 && me.pages.stack.is_empty();
                // The light goes on first, so everything else sits in it.
                let head = if area.height >= 20 { 3 } else { 2 };
                let dock_h = if playing_tab {
                    0
                } else if area.height >= 34 {
                    6
                } else if area.height >= 24 {
                    5
                } else if area.height >= 14 {
                    3
                } else {
                    2
                };
                let loaded = cx.l.deck.track().is_some();
                let strip = if !playing_tab && me.cfg.visualizer.strip && loaded && area.height >= 30 {
                    (area.height / 8).clamp(4, 8)
                } else {
                    0
                };
                let gap = (area.height >= 24) as u16;
                let page =
                    Rect { y: area.y + head, height: area.height.saturating_sub(head + dock_h + strip + gap), ..area };
                if me.cfg.ambient {
                    cx.moving |= me.ambient.draw(&mut p, dt);
                }
                let t = me.enter.eased();
                header(
                    &mut p,
                    &mut cx,
                    Rect { height: head, ..area },
                    me.pages.tab,
                    &mut me.tab_x,
                    &mut me.tab_w,
                    &me.server,
                    me.loading,
                    me.offline.is_some(),
                );
                if cx.l.lib.is_empty() {
                    waiting(&mut p, &mut cx, page, me.loading, me.offline.is_some());
                } else {
                    let slide = ((1.0 - t) * 3.0).round() as u16;
                    let shown =
                        Rect { y: page.y + slide.min(page.height), height: page.height.saturating_sub(slide), ..page };
                    p.within(page, |p| p.faded(0.15 + t * 0.85, |p| me.pages.current().draw(p, &mut cx, shown)));
                }
                if strip > 0 {
                    let r = Rect { y: page.bottom() + gap, height: strip, ..area };
                    cx.visual(&mut p, r, true);
                }
                if dock_h > 0 {
                    // Overlays push the page back, but the dock's cover may stay sharp behind a slide.
                    let old = cx.art.still;
                    cx.art.still |= me.overlay.as_ref().is_none_or(|o| o.is_drawer());
                    dock::draw(&mut p, &mut cx, Rect { y: area.bottom() - dock_h, height: dock_h, ..area });
                    cx.art.still = old;
                }
                if me.cfg.ambient {
                    let light = cx.ambient.take().or_else(|| cx.l.deck.track().and_then(|t| t.thumb.clone()));
                    // While a cover loads, the light stays as it is.
                    if let Some(pal) = light.and_then(|t| cx.art.palette(&t)) {
                        me.ambient.aim(Some(&pal));
                    }
                } else {
                    me.ambient.aim(None);
                }
            }
            if let Some(o) = &mut me.overlay {
                let pal = cover.as_ref().map(|c| c.palette.clone());
                o.draw(&mut p, &mut cx, pal.as_deref());
            }
            toasts(&mut p, &me.toasts, area);
            moving = cx.moving || cx.art.busy;
            soon = cx.soon;
            wants = std::mem::take(&mut cx.wants);
            hits = std::mem::take(&mut p.hits);
            let (sealed, letters) = (std::mem::take(&mut p.sealed), std::mem::take(&mut p.letters));
            finish(buf, &th, me.cfg.transparent, me.depth, &sealed, &letters);
        })?;
        crate::end_frame();
        me.hits = hits;
        me.moving |= moving;
        me.soon = soon;
        for w in wants {
            me.want(w);
        }
        let title = match me.deck.track() {
            Some(t) if me.deck.playing() => format!("{} – {}", t.title, t.artist),
            _ => "tmi".to_string(),
        };
        if title != me.title {
            crate::set_title(&title);
            me.title = title;
        }
        Ok(())
    }
}

#[allow(clippy::too_many_arguments)]
fn header(
    p: &mut P,
    cx: &mut Cx,
    r: Rect,
    tab: usize,
    x: &mut Glide,
    w: &mut Glide,
    server: &str,
    loading: Option<(usize, usize)>,
    offline: bool,
) {
    let th = p.th;
    let y = r.y as i32 + (r.height >= 3) as i32;
    let narrow = r.width < 76;
    let mut at = r.x as i32 + 3;
    if !narrow {
        let g = th.sweep();
        p.rich(at, y, 3, "tmi", ratatui::style::Modifier::BOLD, &g);
        at += 7;
    }
    let mut mark = None;
    for (i, t) in TABS.iter().enumerate() {
        let on = i == tab;
        let used = p.text(at, y, 12, t, ink(if on { th.bright } else { th.dim }).bold_if(on));
        p.hit(Rect::new(at as u16 - 1, y as u16, used + 2, 1), Hit::Tab(i));
        if on {
            mark = Some((at as f32, used as f32));
        }
        at += used as i32 + if narrow { 2 } else { 4 };
    }
    let mut right = r.right() as i32 - 3;
    if !narrow {
        let (dot, c) = if offline {
            ("○", th.red)
        } else if loading.is_some() {
            ("◌", th.yellow)
        } else {
            ("●", th.green)
        };
        p.right(right, y, 1, dot, ink(c));
        right -= 2;
        let status = match loading {
            Some((a, b)) if b > 0 && a < b => format!("{}%", a * 100 / b),
            _ if offline => "offline".into(),
            _ => server.to_string(),
        };
        right -= p.right(right, y, 28, &status, ink(th.dim)) as i32 + 3;
        p.hit(Rect::new(right.max(0) as u16 + 3, y as u16, 30, 1), Hit::Act(Act::Library));
    }
    let on = tab == SEARCH;
    let s = "⌕ Search";
    let used = p.right(right, y, 10, s, ink(if on { th.bright } else { th.dim }).bold_if(on));
    p.hit(Rect::new((right - used as i32) as u16, y as u16, used, 1), Hit::Tab(SEARCH));
    if on {
        mark = Some(((right - used as i32) as f32, used as f32));
    }
    // The line under the tabs slides, half a cell at a time.
    if let Some((mx, mw)) = mark {
        if w.to == 0.0 {
            x.jump(mx);
            w.jump(mw);
        }
        x.set(mx);
        w.set(mw);
        cx.moving |= x.tick(cx.dt) | w.tick(cx.dt);
        if r.height >= 2 {
            let mut cv = crate::gfx::canvas::Canvas::new(r.width, 1);
            let (a, b) = ((x.now - r.x as f32) * 2.0, (x.now - r.x as f32 + w.now) * 2.0);
            let g = th.sweep();
            for i in a.floor().max(0.0) as i32..b.ceil() as i32 {
                let k = ((i + 1) as f32 - a).min(1.0) * (b - i as f32).min(1.0);
                cv.put(i, 0, g.at((i as f32 - a) / (b - a)), k.clamp(0.0, 1.0));
            }
            cv.draw(p.buf, Rect::new(r.x, y as u16 + 1, r.width, 1), p.pixels, th.bg, 1.0);
        }
    }
}

/// Nothing to browse yet.
fn waiting(p: &mut P, cx: &mut Cx, r: Rect, loading: Option<(usize, usize)>, offline: bool) {
    let th = p.th;
    let y = (r.y + r.height / 2) as i32;
    if offline {
        p.center(r, y - 1, "The server can't be reached", ink(th.fg).bold());
        p.center(r, y, "Trying again every few seconds", ink(th.dim));
        return;
    }
    cx.moving = true;
    let what = match loading {
        Some((a, b)) if b > 0 => format!("Reading your library, {} of {}", a, widgets::count(b, "track", "tracks")),
        Some(_) => "Reading your library".into(),
        None => "Connecting".into(),
    };
    p.center(r, y - 1, &what, ink(th.fg).bold());
    let w = 40.min(r.width.saturating_sub(4));
    let bar = Rect::new(r.x + (r.width - w) / 2, y as u16 + 1, w, 1);
    let part = loading.map_or(0.0, |(a, b)| a as f32 / b.max(1) as f32);
    let time = cx.time;
    let mut cv = crate::gfx::canvas::Canvas::new(w, 1);
    for i in 0..cv.w {
        let t = i as f32 / cv.w as f32;
        let sweep = (1.0 - ((t - (time * 0.6).fract() * 1.4 + 0.2) * 5.0).abs()).max(0.0);
        let on = if t < part { 1.0 } else { 0.0 };
        let c = th.faint.mix(th.accent, (on + sweep * 0.6).min(1.0));
        cv.put(i as i32, 1, c, 1.0);
        cv.put(i as i32, 2, c, 1.0);
    }
    cv.draw(p.buf, bar, p.pixels, th.bg, 1.0);
}

/// Where the toasts go, newest at the bottom, and how much of each is there.
fn toast_places(all: &[Toast], area: Rect) -> Vec<(Rect, f32)> {
    use unicode_width::UnicodeWidthStr;
    let mut y = area.bottom().saturating_sub(if area.height >= 24 { 8 } else { 5 });
    let mut out = vec![];
    for t in all.iter().rev() {
        let life = if t.bad { 6.0 } else { 2.6 };
        let k = (t.age * 7.0).min(1.0) * ((life - t.age) * 4.0).clamp(0.0, 1.0);
        let w = (t.text.width() as u16 + 6).min(area.width.saturating_sub(4));
        out.push((Rect::new(area.right().saturating_sub(w + 2), y.saturating_sub(((1.0 - k) * 1.5) as u16), w, 1), k));
        y = y.saturating_sub(2);
    }
    out
}

fn toasts(p: &mut P, all: &[Toast], area: Rect) {
    let th = p.th;
    for (t, (r, k)) in all.iter().rev().zip(toast_places(all, area)) {
        let c = if t.bad { th.red } else { th.accent };
        let back = th.bg.mix(c, 0.22 * k);
        p.wipe(r, back);
        p.faded(k, |p| {
            p.text(r.x as i32, r.y as i32, 1, "▎", ink(c));
            p.text(r.x as i32 + 2, r.y as i32, r.width - 4, &t.text, ink(th.bright));
        });
    }
}

/// How the terminal can show pictures.
pub fn picker(setting: &str) -> Option<ratatui_image::picker::Picker> {
    use ratatui_image::picker::{Picker, ProtocolType};
    // Through tmux they get lost or stay behind when the window changes.
    if setting == "blocks" || (setting == "auto" && std::env::var_os("TMUX").is_some()) {
        return None;
    }
    let mut p = Picker::from_query_stdio().ok()?;
    match setting {
        "kitty" => p.set_protocol_type(ProtocolType::Kitty),
        "sixel" => p.set_protocol_type(ProtocolType::Sixel),
        "iterm2" => p.set_protocol_type(ProtocolType::Iterm2),
        _ => {}
    }
    Some(p)
}
