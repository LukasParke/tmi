//! Covers: fetched and scaled in the background, drawn as a mosaic while things
//! move and as a real image once they rest, where the terminal can show one.

use super::Paint;
use super::canvas::{Pixels, paint_cell};
use super::{cell_bg, font};
use crate::anim::ease_out;
use crate::color::{Gradient, Rgb, extract_palette};
use crate::plex::Plex;
use image::{DynamicImage, RgbImage};
use ratatui::layout::{Rect, Size};
use ratatui::widgets::Widget;
use ratatui_image::picker::{Picker, ProtocolType};
use ratatui_image::protocol::Protocol;
use ratatui_image::{Image, Resize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;
use tokio::sync::Semaphore;

const SMALL: u32 = 360;
const LARGE: u32 = 960;

pub struct Picture {
    pub img: RgbImage,
    pub palette: Vec<Rgb>,
    mean: Rgb,
}

enum Slot {
    Loading,
    Ready(Arc<Picture>, Instant),
    Missing,
}

/// A cover scaled to the dots it will cover.
struct Mosaic {
    w: usize,
    px: Vec<Rgb>,
    mean: Rgb,
}

pub enum Done {
    Loaded(String, bool, Option<Box<Picture>>),
    /// Scrolled past before its turn came.
    Skipped(String, bool),
    Encoded(Sharp, Option<Box<Protocol>>),
}

/// Which picture, how large, and which part of it is in view.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Sharp {
    thumb: String,
    cols: u16,
    rows: u16,
    part: Rect,
}

/// Type drawn as a picture that lets the background through.
#[derive(Clone)]
pub enum Letters {
    /// Goes on top of freshly painted cells.
    Sixel(Arc<str>),
    /// Already in the cells.
    Cells,
}

enum Type {
    Sixel(Arc<str>),
    Kitty(Box<Protocol>),
}

struct Used<T> {
    v: T,
    seen: Arc<AtomicU64>,
}

pub struct Art {
    plex: Option<Plex>,
    rt: tokio::runtime::Handle,
    send: Arc<dyn Fn(Done) + Send + Sync>,
    dir: PathBuf,
    gate: Arc<Semaphore>,
    picker: Option<Picker>,
    pics: HashMap<(String, bool), Used<Slot>>,
    mosaics: HashMap<(String, u16, u16), Used<Mosaic>>,
    sharp: HashMap<Sharp, Used<Option<Box<Protocol>>>>,
    letters: HashMap<u64, Used<Type>>,
    /// Shows covers another way, but understands sixels, which let type float on the background.
    pub also_sixel: bool,
    clock: Arc<AtomicU64>,
    /// Real images are off while something floats above or slides by.
    pub still: bool,
    /// Where something floats, so that no image may lie there.
    pub above: Vec<Rect>,
    /// Something on screen is loading or fading in.
    pub busy: bool,
    /// A cell in pixels.
    cell: (u16, u16),
}

/// One cover on the screen, placed in dots so it can slide smoothly.
pub struct Cover<'a> {
    pub x: i32,
    pub y: i32,
    pub cols: u16,
    pub rows: u16,
    pub thumb: Option<&'a str>,
    pub title: &'a str,
    /// Extra light, for the one under the cursor.
    pub lift: f32,
    pub large: bool,
}

impl Art {
    pub fn new(
        rt: tokio::runtime::Handle,
        dir: PathBuf,
        picker: Option<Picker>,
        send: Arc<dyn Fn(Done) + Send + Sync>,
    ) -> Self {
        let picker = picker.filter(|p| p.protocol_type() != ProtocolType::Halfblocks);
        let (d, r) = (dir.clone(), rt.clone());
        r.spawn_blocking(move || prune(&d, 400 << 20));
        Self {
            plex: None,
            rt,
            send,
            dir,
            gate: Arc::new(Semaphore::new(8)),
            picker,
            pics: HashMap::new(),
            mosaics: HashMap::new(),
            sharp: HashMap::new(),
            letters: HashMap::new(),
            also_sixel: false,
            clock: Arc::default(),
            still: true,
            above: vec![],
            busy: false,
            cell: (10, 20),
        }
    }

    pub fn connect(&mut self, plex: Option<Plex>) {
        self.plex = plex;
        self.pics.retain(|_, s| matches!(s.v, Slot::Ready(..)));
    }

    /// The size of a cell in pixels. It changes when somebody zooms.
    pub fn set_cell(&mut self, w: u16, h: u16) {
        if (w, h) == self.cell || w == 0 || h == 0 {
            return;
        }
        self.cell = (w, h);
        self.sharp.clear();
        self.mosaics.clear();
        self.letters.clear();
        if let Some(old) = &self.picker {
            #[allow(deprecated)]
            let mut p = Picker::from_fontsize(ratatui_image::FontSize::new(w, h));
            p.set_protocol_type(old.protocol_type());
            self.picker = Some(p);
        }
    }

    pub fn ratio(&self) -> f32 {
        (self.cell.1 as f32 / self.cell.0 as f32).clamp(1.2, 3.5)
    }

    /// Start of a frame.
    pub fn begin(&mut self) {
        self.busy = false;
        let now = self.clock.fetch_add(1, Relaxed);
        // Keep what was on screen lately; the rest is a disk read away.
        fn trim<K: Clone + Eq + std::hash::Hash, T>(m: &mut HashMap<K, Used<T>>, cap: usize) {
            if m.len() > cap {
                let mut ages: Vec<u64> = m.values().map(|u| u.seen.load(Relaxed)).collect();
                ages.sort_unstable();
                let cut = ages[m.len() - cap * 3 / 4];
                m.retain(|_, u| u.seen.load(Relaxed) >= cut);
            }
        }
        if now.is_multiple_of(32) {
            trim(&mut self.pics, 220);
            trim(&mut self.mosaics, 500);
            trim(&mut self.sharp, 90);
            trim(&mut self.letters, 30);
        }
    }

    pub fn finish(&mut self, d: Done) {
        match d {
            Done::Loaded(thumb, large, pic) => {
                if let Some(u) = self.pics.get_mut(&(thumb, large)) {
                    u.v = pic.map_or(Slot::Missing, |p| Slot::Ready(Arc::from(p), Instant::now()));
                }
            }
            Done::Skipped(thumb, large) => {
                self.pics.remove(&(thumb, large));
            }
            Done::Encoded(key, p) => {
                if let Some(u) = self.sharp.get_mut(&key) {
                    u.v = p;
                }
            }
        }
    }

    /// Ask for a cover and get it once it is there.
    pub fn picture(&mut self, thumb: &str, large: bool) -> Option<(Arc<Picture>, f32)> {
        let now = self.clock.load(Relaxed);
        let key = (thumb.to_string(), large);
        if let Some(u) = self.pics.get(&key) {
            u.seen.store(now, Relaxed);
            return match &u.v {
                Slot::Ready(p, at) => Some((p.clone(), at.elapsed().as_secs_f32())),
                Slot::Loading => {
                    self.busy = true;
                    None
                }
                Slot::Missing => None,
            };
        }
        let plex = self.plex.clone()?;
        self.busy = true;
        let seen = Arc::new(AtomicU64::new(now));
        self.pics.insert(key, Used { v: Slot::Loading, seen: seen.clone() });
        let (gate, clock, send, thumb) = (self.gate.clone(), self.clock.clone(), self.send.clone(), thumb.to_string());
        let path = self.file(&plex, &thumb, large);
        self.rt.spawn(async move {
            let Ok(_turn) = gate.acquire().await else { return };
            if clock.load(Relaxed).saturating_sub(seen.load(Relaxed)) > 40 {
                return send(Done::Skipped(thumb, large));
            }
            let bytes = match tokio::fs::read(&path).await {
                Ok(b) => Some(b),
                Err(_) => {
                    let b = plex.image(&thumb, if large { LARGE } else { SMALL }).await.ok();
                    if let Some(b) = &b {
                        let _ = tokio::fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).await;
                        let _ = tokio::fs::write(&path, b).await;
                    }
                    b
                }
            };
            let pic = match bytes {
                Some(b) => tokio::task::spawn_blocking(move || decode(&b)).await.ok().flatten(),
                None => None,
            };
            send(Done::Loaded(thumb, large, pic.map(Box::new)));
        });
        None
    }

    fn file(&self, plex: &Plex, thumb: &str, large: bool) -> PathBuf {
        self.dir.join(format!(
            "{:016x}-{}.jpg",
            hash(&format!("{}{thumb}", plex.machine)),
            if large { LARGE } else { SMALL }
        ))
    }

    /// Where a cover is on disk, for the desktop's media controls.
    pub fn path(&self, thumb: &str) -> Option<PathBuf> {
        let plex = self.plex.as_ref()?;
        [true, false].map(|l| self.file(plex, thumb, l)).into_iter().find(|p| p.exists())
    }

    /// Whether an image may go here. Sixels on the last row scroll the screen.
    fn allowed<H>(&self, p: &Paint<H>, r: Rect) -> bool {
        self.still
            && p.alpha > 0.995
            && !r.is_empty()
            && !self.above.iter().any(|a| a.intersects(r))
            && self
                .picker
                .as_ref()
                .is_some_and(|k| k.protocol_type() != ProtocolType::Sixel || r.bottom() < p.buf.area.bottom())
    }

    /// Set text as a picture, if the terminal can show one with a clear
    /// background. `size` and `base` are in rows.
    pub fn letters<H>(
        &mut self,
        p: &mut Paint<H>,
        mut r: Rect,
        text: &str,
        size: f32,
        base: f32,
        ink: &Gradient,
    ) -> bool {
        // What disappears behind a drawer is left out.
        for a in &self.above {
            if a.x > r.x && a.y <= r.y && a.bottom() >= r.bottom() {
                r.width = r.width.min(a.x - r.x);
            }
        }
        if !self.allowed(p, r) || p.clip.intersection(r) != r || std::env::var_os("TMUX").is_some() {
            return false;
        }
        let Some(picker) = self.picker.clone() else { return false };
        let kind = match picker.protocol_type() {
            ProtocolType::Iterm2 if self.also_sixel => ProtocolType::Sixel,
            k => k,
        };
        if !matches!(kind, ProtocolType::Sixel | ProtocolType::Kitty) {
            return false;
        }
        // Half-covered edge pixels need to know what they lie on.
        let base_bg = p.th.bg;
        let mean = if kind == ProtocolType::Sixel {
            let (mut sum, mut n) = (Rgb::BLACK, 0.0);
            for x in (r.left()..r.right()).step_by(3) {
                sum = sum.add(cell_bg(&p.buf[(x, r.y + r.height / 2)], base_bg));
                n += 1.0;
            }
            Rgb::from_u8(sum.scale(1.0 / n).to_u8().map(|v| v & 0xfc))
        } else {
            Rgb::BLACK
        };
        let (cw, ch) = (self.cell.0 as u32, self.cell.1 as u32);
        let (a, b, c) = (ink.at(0.0).to_u8(), ink.at(0.5).to_u8(), ink.at(1.0).to_u8());
        let key = hash(&format!("{text}{size}{base}{a:?}{b:?}{c:?}{}x{}{:?}", r.width, r.height, mean.to_u8()));
        let now = self.clock.load(Relaxed);
        let u = self.letters.entry(key).or_insert_with(|| {
            let img = font::picture(
                text,
                r.width as u32 * cw,
                r.height as u32 * ch,
                base * ch as f32,
                size * ch as f32,
                ink,
                if kind == ProtocolType::Kitty { 256 } else { 18 },
            );
            let v = if kind == ProtocolType::Kitty {
                let size = Size::new(r.width, r.height);
                match picker.new_protocol(DynamicImage::ImageRgba8(img), size, Resize::Fit(None)) {
                    Ok(p) => Type::Kitty(Box::new(p)),
                    Err(_) => Type::Sixel("".into()),
                }
            } else {
                Type::Sixel(sixel(&img, mean).into())
            };
            Used { v, seen: Arc::default() }
        });
        u.seen.store(now, Relaxed);
        match &u.v {
            Type::Kitty(proto) => {
                Image::new(proto).render(r, p.buf);
                p.letters.push((r, Letters::Cells));
            }
            Type::Sixel(s) => p.letters.push((r, Letters::Sixel(s.clone()))),
        }
        true
    }

    /// The colours of a cover, from whichever size is at hand.
    pub fn palette(&mut self, thumb: &str) -> Option<Vec<Rgb>> {
        self.picture(thumb, false).map(|(p, _)| p.palette.clone())
    }

    pub fn draw<H>(&mut self, p: &mut Paint<H>, c: &Cover) {
        let (w, h) = (c.cols as i32 * 2, c.rows as i32 * 4);
        let clip = p.clip;
        if c.cols == 0
            || c.rows == 0
            || c.x + w <= clip.x as i32 * 2
            || c.y + h <= clip.y as i32 * 4
            || c.x >= clip.right() as i32 * 2
            || c.y >= clip.bottom() as i32 * 4
        {
            return;
        }
        let found = c
            .thumb
            .and_then(|t| self.picture(t, c.large).or_else(|| if c.large { self.picture(t, false) } else { None }));
        let Some((pic, age)) = found else {
            let waiting = c.thumb.is_some_and(|t| {
                self.pics.get(&(t.to_string(), c.large)).is_some_and(|u| matches!(u.v, Slot::Loading))
            });
            return blank(p, c, waiting, self.clock.load(Relaxed));
        };
        let thumb = c.thumb.unwrap_or_default();
        const DEVELOP: f32 = 0.5;
        let t = ease_out(age / DEVELOP);
        if age < DEVELOP {
            self.busy = true;
        }
        let now = self.clock.load(Relaxed);
        // On the grid and nothing above it: show the real thing, or the part of it in view.
        let (left, top) = (c.x.div_euclid(2), c.y.div_euclid(4));
        let (x0, y0) = (left.max(clip.x as i32), top.max(clip.y as i32));
        let (x1, y1) =
            ((left + c.cols as i32).min(clip.right() as i32), (top + c.rows as i32).min(clip.bottom() as i32));
        let cell = Rect::new(x0.max(0) as u16, y0.max(0) as u16, (x1 - x0).max(0) as u16, (y1 - y0).max(0) as u16);
        let part = Rect { x: (x0 - left) as u16, y: (y0 - top) as u16, ..cell };
        if self.allowed(p, cell)
            && age >= DEVELOP
            && c.x % 2 == 0
            && c.y % 4 == 0
            && let Some(picker) = &self.picker
        {
            // A small stand-in must not end up as the large picture.
            let thumb = format!("{thumb}{}", if pic.img.width() > SMALL { "+" } else { "" });
            let key = Sharp { thumb, cols: c.cols, rows: c.rows, part };
            if let Some(u) = self.sharp.get(&key) {
                u.seen.store(now, Relaxed);
                if let Some(proto) = &u.v {
                    Image::new(proto).render(cell, p.buf);
                    p.sealed.push(cell);
                    return;
                }
                self.busy = true;
            } else {
                self.busy = true;
                self.sharp.insert(key.clone(), Used { v: None, seen: Arc::new(AtomicU64::new(now)) });
                let (picker, pic, send) = (picker.clone(), pic.clone(), self.send.clone());
                self.rt.spawn_blocking(move || {
                    let f = picker.font_size();
                    let (fw, fh, k) = (f.width as u32, f.height as u32, key.part);
                    let mut img = cover_fit(&pic.img, key.cols as u32 * fw, key.rows as u32 * fh, true, 1.0);
                    if (k.width, k.height) != (key.cols, key.rows) {
                        img = image::imageops::crop_imm(
                            &img,
                            k.x as u32 * fw,
                            k.y as u32 * fh,
                            k.width as u32 * fw,
                            k.height as u32 * fh,
                        )
                        .to_image();
                    }
                    let proto = picker
                        .new_protocol(DynamicImage::ImageRgb8(img), Size::new(k.width, k.height), Resize::Fit(None))
                        .ok();
                    send(Done::Encoded(key, proto.map(Box::new)));
                });
            }
        }
        let tall = self.ratio() * 0.5;
        let key = (format!("{thumb}{}", pic.img.width()), c.cols, c.rows);
        let m = self.mosaics.entry(key).or_insert_with(|| {
            let small = cover_fit(&pic.img, w as u32, h as u32, false, tall);
            let px = small.pixels().map(|p| Rgb::from_u8(p.0)).collect();
            Used { v: Mosaic { w: w as usize, px, mean: pic.mean }, seen: Arc::default() }
        });
        m.seen.store(now, Relaxed);
        let m = &m.v;
        mosaic(
            p,
            c,
            |x, y| {
                let v = m.px[y * m.w + x];
                let v = if t < 1.0 { m.mean.mix(v, t) } else { v };
                if c.lift > 0.0 { v.mix(Rgb::WHITE, c.lift * 0.10) } else { v }
            },
            t.max(0.15),
        );
    }
}

/// Paint dots through the block characters, at any offset.
fn mosaic<H>(p: &mut Paint<H>, c: &Cover, dot: impl Fn(usize, usize) -> Rgb, alpha: f32) {
    let (w, h) = (c.cols as i32 * 2, c.rows as i32 * 4);
    let base = p.th.bg;
    let alpha = alpha * p.alpha;
    // Two colours a cell can't carry a picture in dots.
    let kind = if p.pixels == Pixels::Braille { Pixels::Half } else { p.pixels };
    let (x0, x1) = (c.x.div_euclid(2).max(p.clip.x as i32), (c.x + w - 1).div_euclid(2).min(p.clip.right() as i32 - 1));
    let (y0, y1) =
        (c.y.div_euclid(4).max(p.clip.y as i32), (c.y + h - 1).div_euclid(4).min(p.clip.bottom() as i32 - 1));
    for cy in y0..=y1 {
        for cx in x0..=x1 {
            let cell = &mut p.buf[(cx as u16, cy as u16)];
            let bg = cell_bg(cell, base);
            let dots: [Rgb; 8] = std::array::from_fn(|i| {
                let (x, y) = (cx * 2 + (i % 2) as i32 - c.x, cy * 4 + (i / 2) as i32 - c.y);
                if x < 0 || y < 0 || x >= w || y >= h { bg } else { bg.mix(dot(x as usize, y as usize), alpha) }
            });
            paint_cell(cell, &dots, bg, kind);
        }
    }
}

/// Stands in for a cover: a sleeve in colours made from the title.
fn blank<H>(p: &mut Paint<H>, c: &Cover, waiting: bool, clock: u64) {
    let (w, h) = (c.cols as f32 * 2.0, c.rows as f32 * 4.0);
    let th = p.th;
    if waiting {
        // Light sweeps over it while the picture is on its way.
        let sweep = (clock as f32 / 70.0).fract() * 2.4 - 0.7;
        let (a, b) = (th.bg.mix(th.fg, 0.05), th.bg.mix(th.fg, 0.13));
        return mosaic(
            p,
            c,
            |x, y| {
                let t = (x as f32 / w + y as f32 / h) * 0.5;
                a.mix(b, (1.0 - (t - sweep).abs() * 5.0).max(0.0))
            },
            1.0,
        );
    }
    let seed = hash(c.title);
    let wheel = [th.red, th.orange, th.yellow, th.green, th.cyan, th.blue, th.magenta, th.accent];
    let pick = |k: u64| wheel[(seed >> k) as usize % wheel.len()];
    let (a, b) = (th.bg.mix(pick(3), 0.55), th.bg.mix(pick(17), 0.30));
    let turn = (seed >> 24) as f32 % std::f32::consts::TAU;
    let (sin, cos) = turn.sin_cos();
    mosaic(
        p,
        c,
        |x, y| {
            let (u, v) = (x as f32 / w - 0.5, y as f32 / h - 0.5);
            let ring = ((u.hypot(v) * 9.0).sin() * 0.5 + 0.5) * 0.14;
            a.mix(b, (u * cos + v * sin + 0.5).clamp(0.0, 1.0)).mix(th.fg, ring)
        },
        1.0,
    );
    if c.cols >= 6 && c.rows >= 3 {
        let letter: String = c.title.chars().find(|c| c.is_alphanumeric()).unwrap_or('♪').to_uppercase().collect();
        let (x, y) = (c.x / 2 + c.cols as i32 / 2, c.y / 4 + c.rows as i32 / 2);
        p.text(x, y, 2, &letter, super::ink(th.bright).bold());
    }
}

impl Picture {
    pub fn of(img: RgbImage) -> Self {
        let palette = extract_palette(&img);
        let mean = Rgb::from_u8(image::imageops::thumbnail(&img, 1, 1).get_pixel(0, 0).0);
        Self { img, palette, mean }
    }
}

fn decode(bytes: &[u8]) -> Option<Picture> {
    Some(Picture::of(image::load_from_memory(bytes).ok()?.to_rgb8()))
}

/// A picture with a clear background as a sixel: only what is ink gets painted.
fn sixel(img: &image::RgbaImage, bg: Rgb) -> String {
    use std::fmt::Write;
    let (w, h) = (img.width() as usize, img.height() as usize);
    // Twelve steps from clear to solid times the few colours of the ink stay below 256.
    let mut colors: HashMap<[u8; 3], u16> = HashMap::new();
    let px: Vec<u16> = img
        .pixels()
        .map(|p| {
            let a = (p.0[3] as f32 / 255.0 * 12.0).round() / 12.0;
            if a == 0.0 {
                return 0;
            }
            let c = bg.mix(Rgb::from_u8([p.0[0], p.0[1], p.0[2]]), a);
            let c = c.to_u8().map(|v| (v as u32 * 100).div_ceil(255) as u8);
            let n = colors.len() as u16 + 1;
            if n > 250 { colors.get(&c).copied().unwrap_or(1) } else { *colors.entry(c).or_insert(n) }
        })
        .collect();
    let mut out = format!("\x1bP0;1;0q\"1;1;{w};{h}");
    let mut list: Vec<_> = colors.into_iter().collect();
    list.sort_by_key(|c| c.1);
    for ([r, g, b], n) in &list {
        let _ = write!(out, "#{n};2;{r};{g};{b}");
    }
    let mut lines: Vec<Vec<u8>> = vec![vec![]; list.len() + 1];
    for band in (0..h).step_by(6) {
        lines.iter_mut().for_each(Vec::clear);
        for x in 0..w {
            for y in band..(band + 6).min(h) {
                let n = px[y * w + x] as usize;
                if n > 0 {
                    let l = &mut lines[n];
                    l.resize(x + 1, 0);
                    l[x] |= 1 << (y - band);
                }
            }
        }
        let mut first = true;
        for (n, l) in lines.iter().enumerate().filter(|l| !l.1.is_empty()) {
            if !first {
                out.push('$');
            }
            first = false;
            let _ = write!(out, "#{n}");
            let mut i = 0;
            while i < l.len() {
                let run = l[i..].iter().take_while(|v| **v == l[i]).count();
                let ch = (l[i] + 63) as char;
                if run > 3 {
                    let _ = write!(out, "!{run}{ch}");
                } else {
                    (0..run).for_each(|_| out.push(ch));
                }
                i += run;
            }
        }
        out.push('-');
    }
    out.push_str("\x1b\\");
    out
}

/// Scale to fill, cutting what sticks out.
fn cover_fit(img: &RgbImage, w: u32, h: u32, fine: bool, tall: f32) -> RgbImage {
    let (iw, ih) = img.dimensions();
    let (ratio, want) = (iw as f32 / ih as f32, w as f32 / (h as f32 * tall));
    // Covers land on whole cells. Rather stretch a little than cut the edge off.
    let close = (ratio / want - 1.0).abs() < 0.12;
    let (cw, ch) = if close {
        (iw, ih)
    } else if ratio > want {
        ((ih as f32 * want) as u32, ih)
    } else {
        (iw, (iw as f32 / want) as u32)
    };
    let (cw, ch) = (cw.clamp(1, iw), ch.clamp(1, ih));
    let view = image::imageops::crop_imm(img, (iw - cw) / 2, (ih - ch) / 3, cw, ch).to_image();
    if fine && w * 2 > cw {
        image::imageops::resize(&view, w.max(1), h.max(1), image::imageops::FilterType::CatmullRom)
    } else {
        image::imageops::thumbnail(&view, w.max(1), h.max(1))
    }
}

/// FNV-1a: the same on every run, unlike the standard hasher.
pub fn hash(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3))
}

/// Delete the oldest files until the folder is small enough.
fn prune(dir: &Path, limit: u64) {
    let Ok(list) = std::fs::read_dir(dir) else { return };
    let mut files: Vec<_> = list
        .flatten()
        .filter_map(|f| f.metadata().ok().and_then(|m| Some((m.modified().ok()?, m.len(), f.path()))))
        .collect();
    let mut total: u64 = files.iter().map(|f| f.1).sum();
    files.sort();
    for (_, size, path) in files {
        if total <= limit {
            break;
        }
        if std::fs::remove_file(path).is_ok() {
            total -= size;
        }
    }
}
