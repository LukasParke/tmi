//! One album, one artist, and the track table they share with others.

use super::{Dest, Do, Page, select};
use crate::color::Gradient;
use crate::gfx::art::Cover;
use crate::gfx::{ink, wrap};
use crate::plex::model::{Item, Track};
use crate::ui::act::Act;
use crate::ui::widgets::{Card, Rows, Shelf, clock, count, heading, long_time, stars, title};
use crate::ui::{Cx, Look, P};
use ratatui::layout::Rect;
use std::sync::Arc;

/// Three little bars that dance next to what is playing.
pub fn dancing(p: &mut P, cx: &mut Cx, x: i32, y: i32) {
    let on = cx.l.deck.playing();
    let (c, th) = (p.th.accent, p.th);
    for (i, v) in [cx.an.bass, cx.an.mid, cx.an.treble].into_iter().enumerate() {
        let v = if on { (v * 1.6 + 0.1).min(1.0) } else { 0.12 };
        let ch = ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"][(v * 7.99) as usize];
        p.text(x + i as i32, y, 1, ch, ink(if on { c } else { th.dim }));
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Columns {
    /// Inside its album: number, title, time.
    Album,
    /// With their artist: title, album, year, time.
    Artist,
    /// Anywhere else: title, artist, album, year, time.
    Full,
}

/// One row of a track table.
pub fn track_row(p: &mut P, cx: &mut Cx, r: Rect, t: &Track, n: String, heat: f32, kind: Columns, album_artist: &str) {
    let th = p.th;
    let live = cx.l.deck.track().is_some_and(|c| c.id == t.id);
    let (x, y) = (r.x as i32, r.y as i32);
    if live {
        dancing(p, cx, x + 1, y);
    } else {
        p.right(x + 4, y, 4, &n, ink(th.faint.mix(th.dim, 0.4 + heat * 0.6)));
    }
    let mut right = r.right() as i32 - 1;
    p.right(right, y, 8, &clock(t.ms as f64 / 1000.0), ink(th.dim));
    right -= 9;
    if r.width >= 50 {
        if t.stars > 0.0 {
            stars(p, right - 5, y, t.stars);
        }
        right -= 7;
    }
    let left = x + 6;
    let room = (right - left).max(4) as u16;
    let name = ink(if live { th.accent } else { th.fg.mix(th.bright, heat) }).bold_if(live || heat > 0.5);
    if kind == Columns::Album {
        // Guests get named; the artist of the whole album doesn't need to be.
        let guest = !t.artist.is_empty() && t.artist != album_artist;
        let used = p.text(left, y, room, &t.title, name);
        if guest && used + 6 < room {
            p.text(left + used as i32 + 2, y, room - used - 2, &t.artist, ink(th.dim));
        }
        return;
    }
    let of = if kind == Columns::Artist { &t.album } else { &t.artist };
    if room < 44 {
        let used = p.text(left, y, room * 3 / 5, &t.title, name);
        p.text(left + used as i32 + 2, y, room - used - 2, of, ink(th.dim));
        return;
    }
    let year = room > 84;
    let room = if year { room - 6 } else { room };
    let (a, b) = if kind == Columns::Artist { (room * 55 / 100, 0) } else { (room * 42 / 100, room * 28 / 100) };
    p.text(left, y, a - 2, &t.title, name);
    if b > 0 {
        p.text(left + a as i32, y, b - 2, &t.artist, ink(th.dim.mix(th.fg, 0.35 + heat * 0.4)));
    }
    p.text(left + (a + b) as i32, y, room - a - b - 1, &t.album, ink(th.dim));
    if year {
        p.text(
            left + room as i32,
            y,
            5,
            &t.year.map(|y| y.to_string()).unwrap_or_default(),
            ink(th.faint.mix(th.dim, 0.5)),
        );
    }
}

pub struct AlbumPage {
    id: u64,
    rows: Rows,
}

impl AlbumPage {
    pub fn new(id: u64, l: &Look) -> Self {
        let mut rows = Rows::default();
        // Coming from the player, start at the song.
        if let Some(t) = l.deck.track().filter(|t| t.album_id == id) {
            rows.place(l.lib.tracks_of(id).iter().position(|x| x.id == t.id).unwrap_or(0));
        }
        Self { id, rows }
    }
}

impl Page for AlbumPage {
    fn draw(&mut self, p: &mut P, cx: &mut Cx, r: Rect) {
        let th = p.th;
        let Some(a) = cx.l.lib.album(self.id).cloned() else {
            p.center(r, (r.y + r.height / 2) as i32, "This album is no longer in the library", ink(th.dim));
            return;
        };
        let tracks = cx.l.lib.tracks_of(self.id);
        cx.ambient = a.thumb.clone();
        let g = Gradient::new(&[th.bright, th.bright.blend(th.accent, 0.5)]);
        let total = long_time(tracks.iter().map(|t| t.ms).sum());
        let sound = tracks.iter().find_map(|t| t.audio.as_ref()).map(|a| a.label());
        let discs = tracks.iter().map(|t| t.disc).max().unwrap_or(1) > 1;
        let list = if r.width >= 84 && r.height >= 16 {
            let rows = p.rows(r.width * 2 / 5).min(r.height.saturating_sub(6)).min(26);
            let cols = p.cols(rows);
            let x = r.x + 2;
            cx.art.draw(
                p,
                &Cover {
                    x: x as i32 * 2,
                    y: (r.y as i32 + 1) * 4,
                    cols,
                    rows,
                    thumb: a.thumb.as_deref(),
                    title: &a.title,
                    lift: 0.0,
                    large: true,
                },
            );
            let mut y = (r.y + rows + 2) as i32;
            let mut facts: Vec<String> = a.genres.iter().take(3).cloned().collect();
            if !a.studio.is_empty() {
                facts.push(a.studio.clone());
            }
            let used = p.right((x + cols) as i32, y, cols, sound.as_deref().unwrap_or(""), ink(th.dim));
            p.text(x as i32, y, cols.saturating_sub(used + 2), &facts.join("  ·  "), ink(th.dim));
            y += 1;
            if a.stars > 0.0 {
                stars(p, x as i32, y, a.stars);
            }
            let (tx, w) = (x + cols + 4, r.right().saturating_sub(x + cols + 6));
            let big = if r.height >= 24 { 4 } else { 3 };
            let used = title(p, cx.art, tx, r.y + 1, w, big, &a.title, &g);
            let mut y = r.y + 2 + used;
            let n = p.text(tx as i32, y as i32, w, &a.artist, ink(th.accent).bold());
            let mut rest: Vec<String> = a.year.map(|y| y.to_string()).into_iter().collect();
            rest.push(count(tracks.len(), "track", "tracks"));
            rest.push(total);
            p.text(
                (tx + n) as i32 + 2,
                y as i32,
                w.saturating_sub(n + 2),
                &format!("·  {}", rest.join("  ·  ")),
                ink(th.dim),
            );
            y += 2;
            Rect { x: tx - 2, y, width: r.right().saturating_sub(tx - 1), height: r.bottom().saturating_sub(y) }
        } else {
            let rows = r.height.saturating_sub(8).clamp(0, 5);
            let cols = p.cols(rows);
            cx.art.draw(
                p,
                &Cover {
                    x: (r.x as i32 + 1) * 2,
                    y: r.y as i32 * 4,
                    cols,
                    rows,
                    thumb: a.thumb.as_deref(),
                    title: &a.title,
                    lift: 0.0,
                    large: false,
                },
            );
            let (tx, w) = (r.x + cols + 3, r.width.saturating_sub(cols + 4));
            title(p, cx.art, tx, r.y, w, 1, &a.title, &g);
            p.text(tx as i32, r.y as i32 + 1, w, &a.artist, ink(th.accent));
            let year = a.year.map(|y| format!("{y}  ·  ")).unwrap_or_default();
            p.text(
                tx as i32,
                r.y as i32 + 2,
                w,
                &format!("{year}{}  ·  {total}", count(tracks.len(), "track", "tracks")),
                ink(th.dim),
            );
            let y = r.y + rows.max(3) + 1;
            Rect { x: r.x, y, width: r.width, height: r.bottom().saturating_sub(y) }
        };
        self.rows.draw(p, cx, list, tracks.len(), 1, 0, true, |p, cx, i, row, heat| {
            let t = &tracks[i];
            let n = if discs { format!("{}.{:02}", t.disc, t.number) } else { t.number.to_string() };
            track_row(p, cx, row, t, n, heat, Columns::Album, &a.artist);
        });
    }

    fn act(&mut self, a: Act, l: &Look) -> Do {
        let tracks = l.lib.tracks_of(self.id);
        match a {
            Act::Open if !tracks.is_empty() => Do::Play(tracks, self.rows.sel),
            Act::Left => Do::Also(Act::Back),
            _ if self.rows.act(a, tracks.len()) => Do::Done,
            _ => Do::No,
        }
    }

    fn subject(&self, l: &Look) -> Option<Item> {
        l.lib.tracks_of(self.id).get(self.rows.sel).map(|t| Item::Track((**t).clone()))
    }

    fn click(&mut self, _: u8, i: usize) -> bool {
        select(&mut self.rows.sel, i)
    }

    fn wheel(&mut self, by: i32, _: Option<u8>, l: &Look) {
        self.rows.wheel(by, l.lib.tracks_of(self.id).len());
    }

    fn dest(&self) -> Option<Dest> {
        Some(Dest::Album(self.id))
    }
}

/// An artist: picture, words, albums and favourites. Also the right half of
/// the library's artist view.
#[derive(Default)]
pub struct ArtistPane {
    pub id: u64,
    shelf: Shelf,
    rows: Rows,
    /// 0 is the albums, 1 the tracks.
    part: u8,
    top: Vec<Arc<Track>>,
    built: Option<(u64, u64)>,
}

impl ArtistPane {
    pub fn show(&mut self, id: u64) {
        if self.id != id {
            *self = Self { id, ..Default::default() };
        }
    }

    pub fn draw(&mut self, p: &mut P, cx: &mut Cx, r: Rect, focused: bool, zone: u8) {
        let th = p.th;
        let Some(a) = cx.l.lib.artist(self.id).cloned() else { return };
        if self.built != Some((cx.l.lib_version, self.id)) {
            self.built = Some((cx.l.lib_version, self.id));
            self.top = cx.l.lib.favourites_of(self.id, 25);
        }
        let albums = cx.l.lib.albums_of(self.id);
        cx.ambient = a.thumb.clone().or_else(|| albums.first().and_then(|i| cx.l.lib.albums[*i].thumb.clone()));
        let head = (r.height / 3).clamp(4, 10);
        let cols = p.cols(head);
        let x = r.x + 1;
        cx.art.draw(
            p,
            &Cover {
                x: x as i32 * 2,
                y: r.y as i32 * 4,
                cols,
                rows: head,
                thumb: a.thumb.as_deref(),
                title: &a.title,
                lift: 0.0,
                large: head > 8,
            },
        );
        let (tx, w) = (x + cols + 3, r.right().saturating_sub(x + cols + 4));
        let g = Gradient::new(&[th.bright, th.bright.blend(th.accent, 0.5)]);
        let big = if head >= 8 {
            4
        } else if head >= 6 {
            3
        } else {
            1
        };
        let mut y = r.y + title(p, cx.art, tx, r.y, w, big, &a.title, &g);
        let mut facts: Vec<String> = a.genres.iter().take(3).cloned().collect();
        facts.push(count(albums.len(), "album", "albums"));
        facts.push(count(cx.l.lib.tracks_by(self.id).len(), "track", "tracks"));
        p.text(tx as i32, y as i32, w, &facts.join("  ·  "), ink(th.accent));
        y += 2;
        let lines = wrap(&a.summary, w.min(96) as usize);
        let room = (r.y + head).saturating_sub(y) as usize;
        for (i, l) in lines.iter().take(room).enumerate() {
            let more = i + 1 == room && lines.len() > room;
            p.text(tx as i32, y as i32, w, &if more { format!("{l} …") } else { l.clone() }, ink(th.dim));
            y += 1;
        }

        let y = r.y + head + 1;
        let rest = r.bottom().saturating_sub(y);
        let rows = (rest / 2).saturating_sub(2).clamp(4, 9).min(rest.saturating_sub(3));
        let cols = p.cols(rows);
        heading(p, x as i32, y as i32, 20, "Albums", focused && self.part == 0);
        let live = cx.l.deck.track().map(|t| t.album_id);
        let lib = cx.l.lib;
        self.shelf.draw(
            p,
            cx,
            Rect { x: r.x, y, width: r.width, height: rest },
            (y as i32 + 1) * 4,
            cols,
            albums.len(),
            zone,
            focused && self.part == 0,
            |i| {
                let al = &lib.albums[albums[i]];
                Card {
                    thumb: al.thumb.as_deref(),
                    title: &al.title,
                    sub: al.year.map(|y| y.to_string()).unwrap_or_default(),
                    live: live == Some(al.id),
                }
            },
        );
        let y = y + rows + 4;
        if y + 2 < r.bottom() {
            let played = self.top.iter().any(|t| t.plays > 0 || t.stars > 0.0);
            heading(p, x as i32, y as i32, 20, if played { "Favourites" } else { "Tracks" }, focused && self.part == 1);
            let list = Rect { x: r.x - 1, y: y + 1, width: r.width + 1, height: r.bottom() - y - 1 };
            let top = std::mem::take(&mut self.top);
            self.rows.draw(p, cx, list, top.len(), 1, zone + 1, focused && self.part == 1, |p, cx, i, row, heat| {
                let heat = if focused && self.part == 1 { heat } else { heat * 0.3 };
                track_row(p, cx, row, &top[i], (i + 1).to_string(), heat, Columns::Artist, "");
            });
            self.top = top;
        }
    }

    pub fn act(&mut self, a: Act, l: &Look) -> Do {
        let albums = l.lib.albums_of(self.id);
        match (self.part, a) {
            (0, Act::Down | Act::NextMode) if !self.top.is_empty() => self.part = 1,
            (1, Act::Up) if self.rows.sel == 0 => self.part = 0,
            (1, Act::PrevMode) => self.part = 0,
            (0, Act::Open) => {
                return albums.get(self.shelf.sel).map_or(Do::No, |i| Do::Go(Dest::Album(l.lib.albums[*i].id)));
            }
            (1, Act::Open) => return Do::Play(self.top.clone(), self.rows.sel),
            (0, _) if self.shelf.act(a, albums.len()) => {}
            (1, _) if self.rows.act(a, self.top.len()) => {}
            _ => return Do::No,
        }
        Do::Done
    }

    pub fn subject(&self, l: &Look) -> Option<Item> {
        if self.part == 1 {
            return self.top.get(self.rows.sel).map(|t| Item::Track((**t).clone()));
        }
        l.lib.albums_of(self.id).get(self.shelf.sel).map(|i| Item::Album(l.lib.albums[*i].clone()))
    }

    pub fn click(&mut self, part: u8, i: usize) -> bool {
        let same = self.part == part;
        self.part = part;
        select(if part == 0 { &mut self.shelf.sel } else { &mut self.rows.sel }, i) && same
    }

    pub fn wheel(&mut self, by: i32) {
        self.rows.wheel(by, self.top.len());
    }
}

pub struct ArtistPage(ArtistPane);

impl ArtistPage {
    pub fn new(id: u64) -> Self {
        Self(ArtistPane { id, ..Default::default() })
    }
}

impl Page for ArtistPage {
    fn draw(&mut self, p: &mut P, cx: &mut Cx, r: Rect) {
        self.0.draw(p, cx, Rect { x: r.x + 1, width: r.width - 2, ..r }, true, 0);
    }
    fn act(&mut self, a: Act, l: &Look) -> Do {
        match self.0.act(a, l) {
            Do::No if a == Act::Left => Do::Also(Act::Back),
            d => d,
        }
    }
    fn subject(&self, l: &Look) -> Option<Item> {
        self.0.subject(l)
    }
    fn click(&mut self, zone: u8, i: usize) -> bool {
        self.0.click(zone, i)
    }
    fn wheel(&mut self, by: i32, _: Option<u8>, _: &Look) {
        self.0.wheel(by);
    }
    fn dest(&self) -> Option<Dest> {
        Some(Dest::Artist(self.0.id))
    }
}
