//! The music library, trimmed to what is shown and played.

use plex_api::models as m;
use plex_api::{JsonInteger, JsonNumber};
use serde::{Deserialize, Serialize};

/// A biography without the notice that Last.fm puts under it.
fn about(s: &str) -> String {
    let end =
        s.find("Read more on Last.fm").or_else(|| s.find("User-contributed text is available")).unwrap_or(s.len());
    s[..end].trim_end().to_string()
}

pub fn num(v: &JsonInteger) -> Option<i64> {
    v.to_i128().and_then(|v| i64::try_from(v).ok())
}
fn opt(v: &Option<JsonInteger>) -> Option<i64> {
    v.as_ref().and_then(num)
}
fn float(v: &Option<JsonNumber>) -> Option<f32> {
    v.as_ref().and_then(|v| v.as_str().parse().ok())
}
fn id(v: &Option<String>) -> Option<u64> {
    v.as_ref().and_then(|v| v.parse().ok())
}
fn tags(v: &Option<Vec<m::Tag>>) -> Vec<String> {
    v.iter().flatten().map(|t| t.tag.clone()).collect()
}
fn text(v: &Option<String>) -> String {
    v.clone().unwrap_or_default()
}
fn when(v: &Option<JsonInteger>) -> i64 {
    opt(v).unwrap_or(0)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    pub id: u64,
    pub title: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Artist {
    pub id: u64,
    pub title: String,
    pub sort: String,
    pub thumb: Option<String>,
    pub genres: Vec<String>,
    pub summary: String,
    pub added: i64,
    pub played: i64,
    pub plays: u32,
    pub stars: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Album {
    pub id: u64,
    pub title: String,
    pub sort: String,
    pub artist: String,
    pub artist_id: u64,
    pub year: Option<i32>,
    pub thumb: Option<String>,
    pub genres: Vec<String>,
    pub studio: String,
    pub added: i64,
    pub played: i64,
    pub plays: u32,
    pub stars: f32,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Track {
    pub id: u64,
    pub title: String,
    /// Who performs this track; differs from the album's artist on compilations.
    pub artist: String,
    pub album_artist: String,
    pub artist_id: u64,
    pub album: String,
    pub album_id: u64,
    pub number: u32,
    pub disc: u32,
    pub year: Option<i32>,
    pub ms: u64,
    pub thumb: Option<String>,
    pub stars: f32,
    pub plays: u32,
    pub added: i64,
    pub played: i64,
    pub audio: Option<Audio>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Audio {
    /// `/library/parts/…/file.flac`
    pub key: String,
    pub container: String,
    pub codec: String,
    pub size: u64,
    pub kbps: u32,
    pub channels: u32,
    pub rate: u32,
    pub bits: u32,
    /// Decibels to the reference level, for this track and for its album.
    pub gain: Option<f32>,
    pub album_gain: Option<f32>,
    pub peak: Option<f32>,
    pub lyrics: Vec<LyricStream>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct LyricStream {
    pub id: u64,
    pub ext: String,
    pub timed: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Playlist {
    pub id: u64,
    pub title: String,
    pub summary: String,
    pub smart: bool,
    pub count: u32,
    pub ms: u64,
    pub thumb: Option<String>,
    pub updated: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Item {
    Artist(Artist),
    Album(Album),
    Track(Track),
    Playlist(Playlist),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Hub {
    pub id: String,
    pub title: String,
    pub items: Vec<Item>,
}

impl Artist {
    pub fn from_plex(d: &m::Metadata) -> Option<Self> {
        Some(Self {
            id: id(&d.rating_key)?,
            sort: d.title_sort.clone().unwrap_or_else(|| d.title.clone()),
            title: d.title.clone(),
            thumb: d.thumb.clone(),
            genres: tags(&d.genre),
            summary: about(&text(&d.summary)),
            added: when(&d.added_at),
            played: when(&d.last_viewed_at),
            plays: opt(&d.view_count).unwrap_or(0) as u32,
            stars: float(&d.user_rating).unwrap_or(0.0) / 2.0,
        })
    }
}

impl Album {
    pub fn from_plex(d: &m::Metadata) -> Option<Self> {
        Some(Self {
            id: id(&d.rating_key)?,
            sort: d.title_sort.clone().unwrap_or_else(|| d.title.clone()),
            title: d.title.clone(),
            artist: text(&d.parent_title),
            artist_id: id(&d.parent_rating_key).unwrap_or(0),
            year: opt(&d.year).map(|y| y as i32),
            thumb: d.thumb.clone(),
            genres: tags(&d.genre),
            studio: text(&d.studio),
            added: when(&d.added_at),
            played: when(&d.last_viewed_at),
            plays: opt(&d.view_count).unwrap_or(0) as u32,
            stars: float(&d.user_rating).unwrap_or(0.0) / 2.0,
        })
    }
}

impl Track {
    pub fn from_plex(d: &m::Metadata) -> Option<Self> {
        if d.type_.as_deref().is_some_and(|t| t != "track") {
            return None;
        }
        let album_artist = text(&d.grandparent_title);
        Some(Self {
            id: id(&d.rating_key)?,
            title: d.title.clone(),
            artist: d.original_title.clone().filter(|t| !t.is_empty()).unwrap_or_else(|| album_artist.clone()),
            album_artist,
            artist_id: id(&d.grandparent_rating_key).unwrap_or(0),
            album: text(&d.parent_title),
            album_id: id(&d.parent_rating_key).unwrap_or(0),
            number: opt(&d.index).unwrap_or(0).max(0) as u32,
            disc: opt(&d.parent_index).unwrap_or(1).max(1) as u32,
            year: opt(&d.parent_year).or(opt(&d.year)).map(|y| y as i32),
            ms: opt(&d.duration).unwrap_or(0).max(0) as u64,
            thumb: d.parent_thumb.clone().or_else(|| d.thumb.clone()).or_else(|| d.grandparent_thumb.clone()),
            stars: float(&d.user_rating).unwrap_or(0.0) / 2.0,
            plays: opt(&d.view_count).unwrap_or(0) as u32,
            added: when(&d.added_at),
            played: when(&d.last_viewed_at),
            audio: d.media.iter().flatten().find_map(Audio::from_plex),
        })
    }
}

impl Audio {
    fn from_plex(media: &m::Media) -> Option<Self> {
        let part = media.part.as_ref()?.first()?;
        let streams = part.stream.as_deref().unwrap_or_default();
        let sound = streams.iter().find(|s| matches!(s.stream_type, m::StreamCommonStreamType::Value2));
        let db = |v: Option<&String>| v.and_then(|v| v.parse::<f32>().ok());
        Some(Self {
            key: part.key.clone(),
            container: part.container.clone().or_else(|| media.container.clone()).unwrap_or_default(),
            codec: media.audio_codec.clone().or_else(|| sound.map(|s| s.codec.clone())).unwrap_or_default(),
            size: opt(&part.size).unwrap_or(0).max(0) as u64,
            kbps: opt(&media.bitrate).or_else(|| sound.and_then(|s| opt(&s.bitrate))).unwrap_or(0) as u32,
            channels: opt(&media.audio_channels).unwrap_or(2) as u32,
            rate: sound.and_then(|s| opt(&s.sampling_rate)).unwrap_or(0) as u32,
            bits: sound.and_then(|s| opt(&s.bit_depth)).unwrap_or(0) as u32,
            gain: db(sound.and_then(|s| s.gain.as_ref())),
            album_gain: db(sound.and_then(|s| s.album_gain.as_ref())),
            peak: sound.and_then(|s| match s.peak.as_ref()? {
                m::StreamCommonPeak::Variant1(v) => v.as_str().parse().ok(),
                m::StreamCommonPeak::Variant2(v) => v.parse().ok(),
            }),
            lyrics: streams
                .iter()
                .filter(|s| matches!(s.stream_type, m::StreamCommonStreamType::Value4))
                .filter_map(|s| {
                    let ext = s.format.clone().unwrap_or_else(|| s.codec.clone());
                    Some(LyricStream { id: u64::try_from(num(&s.id)?).ok()?, timed: ext != "txt", ext })
                })
                .collect(),
        })
    }

    pub fn lossless(&self) -> bool {
        matches!(self.codec.as_str(), "flac" | "alac" | "pcm" | "wav" | "aiff" | "ape" | "wavpack" | "tta")
            || self.codec.starts_with("pcm")
            || self.codec.starts_with("dsd")
    }

    /// Whether this app can decode the file, or Plex has to convert it.
    pub fn playable(&self) -> bool {
        matches!(self.codec.as_str(), "flac" | "mp3" | "aac" | "alac" | "vorbis" | "wav")
            || self.codec.starts_with("pcm")
    }

    /// `FLAC 24/96` or `MP3 320`.
    pub fn label(&self) -> String {
        let codec = self.codec.to_uppercase();
        if self.lossless() && self.rate > 0 {
            let khz = self.rate as f32 / 1000.0;
            let bits = if self.bits > 0 { self.bits } else { 16 };
            return format!("{codec} {bits}/{}", khz.to_string().trim_end_matches(".0"));
        }
        if self.kbps > 0 { format!("{codec} {}", self.kbps) } else { codec }
    }
}

impl Playlist {
    pub fn from_plex(d: &m::MediaContainerWithPlaylistMetadataMediaContainerMetadataItem) -> Option<Self> {
        Some(Self {
            id: id(&d.rating_key)?,
            title: d.title.clone(),
            summary: text(&d.summary),
            smart: d.smart.unwrap_or(false),
            count: opt(&d.leaf_count).unwrap_or(0) as u32,
            ms: opt(&d.duration).unwrap_or(0).max(0) as u64,
            thumb: d.thumb.clone().or_else(|| d.composite.clone()),
            updated: when(&d.updated_at),
        })
    }
}

impl Item {
    pub fn from_plex(d: &m::Metadata) -> Option<Self> {
        match d.type_.as_deref()? {
            "artist" => Artist::from_plex(d).map(Item::Artist),
            "album" => Album::from_plex(d).map(Item::Album),
            "track" => Track::from_plex(d).map(Item::Track),
            "playlist" if d.playlist_type.as_deref() == Some("audio") => Some(Item::Playlist(Playlist {
                id: id(&d.rating_key)?,
                title: d.title.clone(),
                summary: text(&d.summary),
                smart: d.smart.unwrap_or(false),
                count: opt(&d.leaf_count).unwrap_or(0) as u32,
                ms: opt(&d.duration).unwrap_or(0).max(0) as u64,
                thumb: d.composite.clone().or_else(|| d.thumb.clone()),
                updated: when(&d.updated_at),
            })),
            _ => None,
        }
    }

    pub fn title(&self) -> &str {
        match self {
            Item::Artist(a) => &a.title,
            Item::Album(a) => &a.title,
            Item::Track(t) => &t.title,
            Item::Playlist(p) => &p.title,
        }
    }

    pub fn subtitle(&self) -> String {
        match self {
            Item::Artist(a) => a.genres.first().cloned().unwrap_or_else(|| "Artist".into()),
            Item::Album(a) => a.artist.clone(),
            Item::Track(t) => t.artist.clone(),
            Item::Playlist(p) => format!("{} tracks", p.count),
        }
    }

    pub fn thumb(&self) -> Option<&String> {
        match self {
            Item::Artist(a) => a.thumb.as_ref(),
            Item::Album(a) => a.thumb.as_ref(),
            Item::Track(t) => t.thumb.as_ref(),
            Item::Playlist(p) => p.thumb.as_ref(),
        }
    }
}

impl Hub {
    pub fn from_plex(h: &m::Hub) -> Self {
        Self {
            id: h.hub_identifier.clone(),
            title: h.title.clone(),
            items: h.metadata.iter().flatten().filter_map(Item::from_plex).collect(),
        }
    }
}
