//! The whole music library in memory, so browsing never waits for the network.

use crate::plex::Plex;
use crate::plex::model::*;
use anyhow::Result;
use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Default, Serialize, Deserialize)]
struct Stored {
    version: u32,
    artists: Vec<Artist>,
    albums: Vec<Album>,
    tracks: Vec<Arc<Track>>,
    playlists: Vec<Playlist>,
    hubs: Vec<Hub>,
}

const VERSION: u32 = 2;

/// Sorted by title, with the shortcuts that views need.
#[derive(Default)]
pub struct Library {
    pub artists: Vec<Artist>,
    pub albums: Vec<Album>,
    pub tracks: Vec<Arc<Track>>,
    pub playlists: Vec<Playlist>,
    pub hubs: Vec<Hub>,
    artist_at: HashMap<u64, usize>,
    album_at: HashMap<u64, usize>,
    track_at: HashMap<u64, usize>,
    by_artist: HashMap<u64, Vec<usize>>,
    by_album: HashMap<u64, Vec<usize>>,
    /// Genre and how many albums it has, most first.
    pub genres: Vec<(String, usize)>,
    /// Decade and how many albums it has, newest first.
    pub decades: Vec<(i32, usize)>,
    /// What each track is searched by.
    haystack: Vec<String>,
}

/// How titles sort: without case, accents left to the server's sort title.
pub fn sort_key(s: &str) -> String {
    let low = s.to_lowercase();
    let low = low.trim_start_matches(|c: char| !c.is_alphanumeric());
    if low.is_empty() { s.to_lowercase() } else { low.to_string() }
}

/// The letter a title is filed under.
pub fn letter(sort: &str) -> char {
    match sort_key(sort).chars().next() {
        Some(c) if c.is_ascii_alphabetic() => c.to_ascii_uppercase(),
        Some(c) if c.is_alphabetic() => c.to_uppercase().next().unwrap_or(c),
        _ => '#',
    }
}

impl Library {
    fn build(s: Stored) -> Self {
        let Stored { mut artists, mut albums, mut tracks, playlists, hubs, .. } = s;
        artists.sort_by_cached_key(|a| sort_key(&a.sort));
        albums.sort_by_cached_key(|a| (sort_key(&a.sort), a.year));
        tracks.sort_by_cached_key(|t| sort_key(&t.title));
        let mut me = Self { playlists, hubs, ..Default::default() };
        me.artist_at = artists.iter().enumerate().map(|(i, a)| (a.id, i)).collect();
        me.album_at = albums.iter().enumerate().map(|(i, a)| (a.id, i)).collect();
        me.track_at = tracks.iter().enumerate().map(|(i, t)| (t.id, i)).collect();
        for (i, a) in albums.iter().enumerate() {
            me.by_artist.entry(a.artist_id).or_default().push(i);
        }
        for v in me.by_artist.values_mut() {
            v.sort_by_key(|i| std::cmp::Reverse(albums[*i].year.unwrap_or(0)));
        }
        for (i, t) in tracks.iter().enumerate() {
            me.by_album.entry(t.album_id).or_default().push(i);
        }
        for v in me.by_album.values_mut() {
            v.sort_by_key(|i| (tracks[*i].disc, tracks[*i].number, tracks[*i].id));
        }
        // Files often carry the year of a remaster or none; the album knows better.
        for t in &mut tracks {
            let year = me.album_at.get(&t.album_id).and_then(|i| albums[*i].year);
            if year.is_some() && t.year != year {
                Arc::make_mut(t).year = year;
            }
        }
        let mut genres: HashMap<&str, usize> = HashMap::new();
        let mut decades: HashMap<i32, usize> = HashMap::new();
        for a in &albums {
            for g in &a.genres {
                *genres.entry(g).or_default() += 1;
            }
            if let Some(y) = a.year.filter(|y| *y > 1000) {
                *decades.entry(y / 10 * 10).or_default() += 1;
            }
        }
        me.genres = genres.into_iter().map(|(g, n)| (g.to_string(), n)).collect();
        me.genres.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        me.decades = decades.into_iter().collect();
        me.decades.sort_by_key(|d| std::cmp::Reverse(d.0));
        me.haystack = tracks.iter().map(|t| format!("{} {} {}", t.title, t.artist, t.album)).collect();
        (me.artists, me.albums, me.tracks) = (artists, albums, tracks);
        me
    }

    pub async fn fetch(plex: &Plex, section: u64, progress: impl Fn(usize, usize)) -> Result<Self> {
        let (artists, albums, playlists, hubs) =
            tokio::join!(plex.artists(section), plex.albums(section), plex.playlists(), plex.hubs(section));
        let tracks = plex.tracks(section, progress).await?.into_iter().map(Arc::new).collect();
        Ok(Self::build(Stored {
            version: VERSION,
            artists: artists?,
            albums: albums?,
            tracks,
            // A library without its shelves is still worth having.
            playlists: playlists.unwrap_or_default(),
            hubs: hubs.unwrap_or_default(),
        }))
    }

    pub fn file(dir: &Path, machine: &str, section: u64) -> PathBuf {
        dir.join(format!("library-{:016x}-{section}.json", crate::gfx::art::hash(machine)))
    }

    pub fn load(path: &Path) -> Option<Self> {
        let s: Stored = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
        (s.version == VERSION).then(|| Self::build(s))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        #[derive(Serialize)]
        struct View<'a> {
            version: u32,
            artists: &'a [Artist],
            albums: &'a [Album],
            tracks: &'a [Arc<Track>],
            playlists: &'a [Playlist],
            hubs: &'a [Hub],
        }
        let v = View {
            version: VERSION,
            artists: &self.artists,
            albums: &self.albums,
            tracks: &self.tracks,
            playlists: &self.playlists,
            hubs: &self.hubs,
        };
        std::fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, serde_json::to_vec(&v)?)?;
        Ok(std::fs::rename(tmp, path)?)
    }

    pub fn is_empty(&self) -> bool {
        self.albums.is_empty() && self.tracks.is_empty()
    }

    pub fn artist(&self, id: u64) -> Option<&Artist> {
        self.artist_at.get(&id).map(|i| &self.artists[*i])
    }
    pub fn album(&self, id: u64) -> Option<&Album> {
        self.album_at.get(&id).map(|i| &self.albums[*i])
    }
    pub fn track(&self, id: u64) -> Option<&Arc<Track>> {
        self.track_at.get(&id).map(|i| &self.tracks[*i])
    }

    /// Positions in `albums`, newest first.
    pub fn albums_of(&self, artist: u64) -> &[usize] {
        self.by_artist.get(&artist).map_or(&[], Vec::as_slice)
    }

    pub fn tracks_of(&self, album: u64) -> Vec<Arc<Track>> {
        self.by_album.get(&album).into_iter().flatten().map(|i| self.tracks[*i].clone()).collect()
    }

    /// Everything by an artist, album after album, oldest first.
    pub fn tracks_by(&self, artist: u64) -> Vec<Arc<Track>> {
        self.albums_of(artist).iter().rev().flat_map(|i| self.tracks_of(self.albums[*i].id)).collect()
    }

    /// An artist's tracks that get played the most.
    pub fn favourites_of(&self, artist: u64, n: usize) -> Vec<Arc<Track>> {
        let mut all = self.tracks_by(artist);
        let score = |t: &Track| (t.stars * 10.0) as u32 * 3 + t.plays;
        if all.iter().any(|t| score(t) > 0) {
            all.sort_by_key(|t| std::cmp::Reverse(score(t)));
        }
        all.truncate(n);
        all
    }

    pub fn albums_where(&self, f: impl Fn(&Album) -> bool) -> Vec<usize> {
        (0..self.albums.len()).filter(|i| f(&self.albums[*i])).collect()
    }

    pub fn set_stars(&mut self, id: u64, stars: f32) {
        if let Some(i) = self.track_at.get(&id) {
            Arc::make_mut(&mut self.tracks[*i]).stars = stars;
        } else if let Some(i) = self.album_at.get(&id) {
            self.albums[*i].stars = stars;
        } else if let Some(i) = self.artist_at.get(&id) {
            self.artists[*i].stars = stars;
        }
    }

    /// Fuzzy search over everything, best first.
    pub fn search(&self, text: &str) -> Found {
        if text.trim().is_empty() {
            return Found::default();
        }
        let pat = Pattern::parse(text, CaseMatching::Ignore, Normalization::Smart);
        let mut m = Matcher::new(Config::DEFAULT);
        let mut buf = vec![];
        let low = text.trim().to_lowercase();
        // Whole-word starts count more than letters strewn over a title.
        let mut best = |name: &str, all: &str| -> Option<u32> {
            let s = pat.score(Utf32Str::new(all, &mut buf), &mut m)?;
            let name = name.to_lowercase();
            let bonus = if name == low {
                400
            } else if name.starts_with(&low) {
                160
            } else if name.contains(&low) {
                80
            } else {
                0
            };
            Some(s + bonus)
        };
        fn top<T: Clone>(mut v: Vec<(u32, T)>, n: usize) -> Vec<(u32, T)> {
            v.sort_by_key(|(s, _)| std::cmp::Reverse(*s));
            // Far weaker matches than the best one are noise.
            let floor = v.first().map_or(0, |f| f.0 * 2 / 5);
            v.retain(|(s, _)| *s >= floor);
            v.truncate(n);
            v
        }
        let artists =
            self.artists.iter().enumerate().filter_map(|(i, a)| Some((best(&a.title, &a.title)?, i))).collect();
        let albums = self
            .albums
            .iter()
            .enumerate()
            .filter_map(|(i, a)| Some((best(&a.title, &format!("{} {}", a.title, a.artist))?, i)))
            .collect();
        let tracks = self
            .tracks
            .iter()
            .zip(&self.haystack)
            .enumerate()
            .filter_map(|(i, (t, h))| Some((best(&t.title, h)?, i)))
            .collect();
        let playlists =
            self.playlists.iter().enumerate().filter_map(|(i, p)| Some((best(&p.title, &p.title)?, i))).collect();
        let mut cards: Vec<(u32, Item)> =
            top(artists, 12).into_iter().map(|(s, i)| (s + 30, Item::Artist(self.artists[i].clone()))).collect();
        cards.extend(top(albums, 24).into_iter().map(|(s, i)| (s, Item::Album(self.albums[i].clone()))));
        cards.extend(top(playlists, 6).into_iter().map(|(s, i)| (s, Item::Playlist(self.playlists[i].clone()))));
        cards.sort_by_key(|(s, _)| std::cmp::Reverse(*s));
        Found {
            cards: cards.into_iter().map(|(_, c)| c).collect(),
            tracks: top(tracks, 200).into_iter().map(|(_, i)| self.tracks[i].clone()).collect(),
        }
    }

    /// Plex's shelves, plus a few the library can fill by itself.
    pub fn shelves(&self, seed: u64) -> Vec<Hub> {
        let mut out: Vec<Hub> = vec![];
        let mut order: Vec<&Hub> = self.hubs.iter().collect();
        // What somebody was listening to comes before what is new.
        order.sort_by_key(|h| if h.id.contains("recent.played") || h.id.contains("recentlyViewed") { 0 } else { 1 });
        for h in order {
            if h.items.len() >= 2 {
                out.push(h.clone());
            }
        }
        let own = |id: &str, title: &str, mut v: Vec<&Album>, n: usize| {
            v.truncate(n);
            Hub { id: id.into(), title: title.into(), items: v.into_iter().cloned().map(Item::Album).collect() }
        };
        let has = |out: &[Hub], word: &str| out.iter().any(|h| h.title.to_lowercase().contains(word));
        if !has(&out, "added") {
            let mut v: Vec<&Album> = self.albums.iter().collect();
            v.sort_by_key(|a| std::cmp::Reverse(a.added));
            out.insert(0, own("tmi.added", "Recently Added", v, 24));
        }
        let mix = |a: &Album| crate::gfx::art::hash(&format!("{}{seed}", a.id));
        // Played once, then left alone: the ones worth hearing again.
        let mut old: Vec<&Album> = self.albums.iter().filter(|a| a.played > 0).collect();
        old.sort_by_key(|a| a.played);
        old.truncate(60);
        old.sort_by_key(|a| mix(a));
        if old.len() >= 6 {
            out.push(own("tmi.again", "Rediscover", old, 24));
        }
        let mut never: Vec<&Album> = self.albums.iter().filter(|a| a.plays == 0 && a.played == 0).collect();
        never.sort_by_key(|a| mix(a));
        if never.len() >= 6 && never.len() < self.albums.len() {
            out.push(own("tmi.never", "Never Played", never, 24));
        }
        let mut any: Vec<&Album> = self.albums.iter().collect();
        any.sort_by_key(|a| mix(a).rotate_left(17));
        if any.len() >= 4 {
            out.push(own("tmi.mix", "Pulled From the Shelf", any, 24));
        }
        for (g, n) in self.genres.iter().take(3) {
            if *n >= 5 {
                let mut v: Vec<&Album> = self.albums.iter().filter(|a| a.genres.contains(g)).collect();
                v.sort_by_key(|a| mix(a));
                out.push(own(&format!("tmi.genre.{g}"), g, v, 24));
            }
        }
        out
    }
}

#[derive(Default)]
pub struct Found {
    pub cards: Vec<Item>,
    pub tracks: Vec<Arc<Track>>,
}

/// Lines of a song, with the moment each one starts if known.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lyrics {
    pub timed: bool,
    pub lines: Vec<(f64, String)>,
}

impl Lyrics {
    /// LRC, Plex's own JSON, or plain text.
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim_start_matches('\u{feff}').trim();
        if text.starts_with('{') {
            return Self::from_json(&serde_json::from_str(text).ok()?);
        }
        let (mut timed, mut plain) = (vec![], vec![]);
        let mut offset = 0.0;
        for line in text.lines() {
            let mut rest = line.trim();
            let mut stamps = vec![];
            while let Some((tag, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
                if let Some(t) = stamp(tag) {
                    stamps.push(t);
                } else if let Some(ms) = tag.strip_prefix("offset:") {
                    offset = ms.trim().parse::<f64>().unwrap_or(0.0) / 1000.0;
                } else if !tag.contains(':') {
                    // `[Chorus]` belongs to the text.
                    break;
                }
                rest = after.trim();
            }
            if stamps.is_empty() {
                if !line.trim_start().starts_with('[') || !rest.is_empty() {
                    plain.push((0.0, rest.to_string()));
                }
            } else {
                timed.extend(stamps.into_iter().map(|t| (t, rest.to_string())));
            }
        }
        Self::finish(if timed.is_empty() { (false, plain) } else { (true, timed) }, offset)
    }

    fn from_json(v: &serde_json::Value) -> Option<Self> {
        let l = v.pointer("/MediaContainer/Lyrics/0")?;
        let lines = l.get("Line")?.as_array()?;
        let is_timed = lines.iter().any(|l| l.pointer("/Span/0/startOffset").or(l.get("startOffset")).is_some());
        let out = lines
            .iter()
            .map(|l| {
                let at =
                    l.get("startOffset").or(l.pointer("/Span/0/startOffset")).and_then(|v| v.as_f64()).unwrap_or(0.0)
                        / 1000.0;
                let spans = l.get("Span").and_then(|s| s.as_array()).into_iter().flatten();
                (at, spans.filter_map(|s| s.get("text")?.as_str()).collect::<Vec<_>>().join(" "))
            })
            .collect();
        Self::finish((is_timed, out), 0.0)
    }

    fn finish((timed, mut lines): (bool, Vec<(f64, String)>), offset: f64) -> Option<Self> {
        if timed {
            for l in &mut lines {
                l.0 = (l.0 - offset).max(0.0);
            }
            lines.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
        lines.dedup_by(|a, b| a.1.is_empty() && b.1.is_empty());
        lines.iter().any(|l| !l.1.is_empty()).then_some(Self { timed, lines })
    }

    /// The line being sung, if any has started.
    pub fn at(&self, secs: f64) -> Option<usize> {
        if !self.timed {
            return None;
        }
        self.lines.partition_point(|l| l.0 <= secs).checked_sub(1)
    }
}

/// `mm:ss.xx`
fn stamp(tag: &str) -> Option<f64> {
    let (m, s) = tag.split_once(':')?;
    let s = s.replace(':', ".");
    Some(m.trim().parse::<u32>().ok()? as f64 * 60.0 + s.parse::<f64>().ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library() -> Library {
        let artist = |id, title: &str| Artist { id, title: title.into(), sort: title.into(), ..Default::default() };
        let album = |id, title: &str, artist_id, year| Album {
            id,
            title: title.into(),
            sort: title.into(),
            artist: format!("artist {artist_id}"),
            artist_id,
            year: Some(year),
            genres: vec!["Jazz".into()],
            ..Default::default()
        };
        let track = |id, title: &str, album_id, number| {
            Arc::new(Track {
                id,
                title: title.into(),
                album_id,
                number,
                disc: 1,
                artist: "Somebody".into(),
                ..Default::default()
            })
        };
        Library::build(Stored {
            version: VERSION,
            artists: vec![artist(1, "Zebra"), artist(2, "\"Alpha\"")],
            albums: vec![album(10, "Second", 1, 1999), album(11, "First", 1, 1984)],
            tracks: vec![track(100, "Closing", 10, 2), track(101, "Night Train", 10, 1), track(102, "Night", 11, 1)],
            ..Default::default()
        })
    }

    #[test]
    fn everything_finds_its_place() {
        let l = library();
        assert_eq!(l.artists[0].id, 2);
        assert_eq!(l.albums_of(1).iter().map(|i| l.albums[*i].id).collect::<Vec<_>>(), [10, 11]);
        assert_eq!(l.tracks_of(10).iter().map(|t| t.id).collect::<Vec<_>>(), [101, 100]);
        assert_eq!(l.tracks_by(1).iter().map(|t| t.id).collect::<Vec<_>>(), [102, 101, 100]);
        assert_eq!(l.decades, [(1990, 1), (1980, 1)]);
        assert_eq!(l.genres, [("Jazz".to_string(), 2)]);
        assert_eq!((letter("\"Alpha\""), letter("99 Problems"), letter("Émile")), ('A', '#', 'É'));
    }

    #[test]
    fn search_puts_the_exact_title_first() {
        let l = library();
        let f = l.search("night");
        assert_eq!(f.tracks[0].id, 102);
        assert_eq!(f.tracks.len(), 2);
        assert!(l.search("  ").tracks.is_empty());
        assert!(l.search("qqqq").tracks.is_empty());
    }

    #[test]
    fn a_library_survives_the_disk() {
        let path = std::env::temp_dir().join(format!("tmi-lib-{}.json", crate::config::new_id()));
        let l = library();
        l.save(&path).unwrap();
        let back = Library::load(&path).unwrap();
        assert_eq!(back.albums, l.albums);
        assert_eq!(back.tracks.len(), 3);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn lyrics_in_every_form() {
        let l = Lyrics::parse("[ar:X]\n[offset:+500]\n[00:12.50][00:40.00]Hello\n[00:20.00]World\n").unwrap();
        assert!(l.timed);
        assert_eq!(l.lines[0], (12.0, "Hello".into()));
        assert_eq!((l.at(1.0), l.at(20.0), l.at(99.0)), (None, Some(1), Some(2)));
        let l = Lyrics::parse("Just\nwords").unwrap();
        assert!(!l.timed && l.lines.len() == 2 && l.at(5.0).is_none());
        let json = r#"{"MediaContainer":{"Lyrics":[{"Line":[{"startOffset":1500,"Span":[{"text":"Hi"}]}]}]}}"#;
        assert_eq!(Lyrics::parse(json).unwrap().lines, [(1.5, "Hi".to_string())]);
        assert!(Lyrics::parse("").is_none());
    }
}
