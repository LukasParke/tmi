//! Plex, through the generated `plex-api` SDK, in the shapes a music player needs.

pub mod auth;
pub mod model;

use anyhow::{Result, anyhow};
use model::*;
use plex_api::models as m;
use plex_api::operations as op;
use plex_api::reqwest_transport::ReqwestTransport;
use plex_api::{Client, ClientOptions, ClientParameters, Credentials, JsonInteger, JsonNonNullValue, Presence};
use std::time::Duration;

const LIBRARY: &str = "com.plexapp.plugins.library";

pub fn int(v: impl TryInto<i64>) -> JsonInteger {
    v.try_into().unwrap_or_default().to_string().parse().expect("an i64 is a JSON integer")
}

/// How this app introduces itself, on every request.
pub fn identity(client_id: &str) -> ClientParameters {
    let os = if cfg!(target_os = "macos") { "macOS" } else { "Linux" };
    ClientParameters {
        client_identifier: Some(client_id.to_string()),
        product: Some("tmi".into()),
        version: Some(env!("CARGO_PKG_VERSION").into()),
        platform: Some(os.into()),
        device: Some(os.into()),
        device_name: Some("tmi".into()),
        ..Default::default()
    }
}

/// A connection to one server. Cheap to clone; clones share connections.
#[derive(Clone)]
pub struct Plex {
    sdk: Client<ReqwestTransport>,
    /// For audio, which has to arrive in ranges while it plays. The SDK
    /// returns a media part in one piece.
    http: reqwest::Client,
    pub base: String,
    token: String,
    client_id: String,
    pub machine: String,
}

/// What to do about failures, seen from the interface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    SignIn,
    Offline,
    Other,
}

macro_rules! call {
    ($e:expr) => {
        $e.await.map_err(|e| {
            let trouble = match e.status() {
                Some(401 | 403) => Trouble::SignIn,
                None if e.to_string().contains("connection") => Trouble::Offline,
                _ => Trouble::Other,
            };
            anyhow!(e).context(TroubleContext(trouble))
        })
    };
}

#[derive(Debug)]
pub struct TroubleContext(pub Trouble);
impl std::fmt::Display for TroubleContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self.0 {
            Trouble::SignIn => "Plex didn't accept the sign-in",
            Trouble::Offline => "The server can't be reached",
            Trouble::Other => "Plex couldn't answer",
        })
    }
}

pub fn trouble(e: &anyhow::Error) -> Trouble {
    e.downcast_ref::<TroubleContext>().map_or(Trouble::Other, |t| t.0)
}

impl Plex {
    pub async fn connect(base: &str, token: &str, client_id: &str) -> Result<(Self, String)> {
        let base = base.trim_end_matches('/').to_string();
        // A server can let its own network in without a token, but the SDK insists on one.
        let sdk = Client::with_reqwest(Credentials::token(if token.is_empty() { "none" } else { token }))?
            .with_options(ClientOptions {
                server_url: Some(base.clone()),
                parameters: identity(client_id),
                timeout: Some(Duration::from_secs(25)),
                ..Default::default()
            });
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(8))
            .read_timeout(Duration::from_secs(20))
            .no_proxy()
            .build()?;
        let mut me = Self {
            sdk,
            http,
            base,
            token: token.to_string(),
            client_id: client_id.to_string(),
            machine: String::new(),
        };
        let info = call!(me.sdk.get_server_info_default())?.into_data();
        let c = info.media_container;
        let name = c.friendly_name.unwrap_or_else(|| "Plex".into());
        me.machine = match c.machine_identifier {
            Presence::Value(JsonNonNullValue::String(id)) => id,
            _ => String::new(),
        };
        Ok((me, name))
    }

    pub async fn music_sections(&self) -> Result<Vec<Section>> {
        let r = call!(self.sdk.get_sections_default())?.into_data();
        Ok(r.media_container
            .and_then(|c| c.directory)
            .unwrap_or_default()
            .into_iter()
            .filter(|s| matches!(s.type_, m::MediaTypeString::Artist))
            .filter_map(|s| {
                Some(Section { id: s.key?.parse().ok()?, title: s.title.unwrap_or_else(|| "Music".into()) })
            })
            .collect())
    }

    /// One page of a library. `kind` picks artists, albums or tracks.
    async fn page(&self, q: &Query, start: usize, size: usize) -> Result<(Vec<m::Metadata>, usize)> {
        let mut media = m::MediaQuery::new();
        media.type_ = Some(match q.kind {
            Kind::Artist => m::MediaType::Value8,
            Kind::Album => m::MediaType::Value9,
            Kind::Track => m::MediaType::Value10,
        });
        media.sort = Some(q.sort.clone());
        let mut input = op::list_content::ListContent::new(int(q.section))
            .with_media_query(media)
            .with_x_plex_container_start(int(start))
            .with_x_plex_container_size(int(size));
        if let Some(g) = &q.genre {
            input = input.with_genre(g.clone());
        }
        let c = call!(self.sdk.list_content(input))?.into_data().media_container;
        let total = c.total_size.as_ref().and_then(num).unwrap_or(0).max(0) as usize;
        Ok((c.metadata.unwrap_or_default(), total))
    }

    /// Everything that matches, in order. Pages load side by side, and `progress`
    /// hears about each one.
    pub async fn all(&self, q: Query, progress: impl Fn(usize, usize)) -> Result<Vec<m::Metadata>> {
        const PAGE: usize = 250;
        let (mut items, total) = self.page_or_split(&q, 0, PAGE).await?;
        progress(items.len(), total);
        let mut starts = (PAGE..total).step_by(PAGE);
        let mut running = tokio::task::JoinSet::new();
        let mut pages = std::collections::BTreeMap::new();
        let launch = |start: usize, set: &mut tokio::task::JoinSet<_>| {
            let (me, q) = (self.clone(), q.clone());
            set.spawn(async move { (start, me.page_or_split(&q, start, PAGE).await) });
        };
        for start in starts.by_ref().take(6) {
            launch(start, &mut running);
        }
        let mut have = items.len();
        while let Some(done) = running.join_next().await {
            let (start, page) = done?;
            let page = page?.0;
            have += page.len();
            progress(have, total);
            pages.insert(start, page);
            if let Some(next) = starts.next() {
                launch(next, &mut running);
            }
        }
        items.extend(pages.into_values().flatten());
        Ok(items)
    }

    /// The SDK checks every answer against the API description. One item that
    /// breaks it would hide the whole page, so find that item and leave it out.
    async fn page_or_split(&self, q: &Query, start: usize, size: usize) -> Result<(Vec<m::Metadata>, usize)> {
        let first = match self.page(q, start, size).await {
            Err(e) if size > 1 && trouble(&e) == Trouble::Other => e,
            other => return other,
        };
        let (mut out, mut total, mut failed) = (vec![], 0, 0usize);
        let mut todo = vec![(start, size)];
        while let Some((s, n)) = todo.pop() {
            match self.page(q, s, n).await {
                Ok((items, t)) => {
                    out.push((s, items));
                    total = total.max(t);
                }
                Err(e) if trouble(&e) != Trouble::Other => return Err(e),
                Err(_) if n > 1 => {
                    todo.push((s, n / 2));
                    todo.push((s + n / 2, n - n / 2));
                }
                Err(_) => {
                    failed += 1;
                    // Not a stray item: the whole library is unreadable.
                    if failed > 20 && out.is_empty() {
                        return Err(first);
                    }
                }
            }
        }
        out.sort_by_key(|(s, _)| *s);
        Ok((out.into_iter().flat_map(|(_, i)| i).collect(), total))
    }

    pub async fn artists(&self, section: u64) -> Result<Vec<Artist>> {
        let q = Query { section, kind: Kind::Artist, sort: "titleSort".into(), genre: None };
        Ok(self.all(q, |_, _| {}).await?.iter().filter_map(Artist::from_plex).collect())
    }

    pub async fn albums(&self, section: u64) -> Result<Vec<Album>> {
        let q = Query {
            section,
            kind: Kind::Album,
            sort: "artist.titleSort,album.titleSort,album.index,album.id".into(),
            genre: None,
        };
        Ok(self.all(q, |_, _| {}).await?.iter().filter_map(Album::from_plex).collect())
    }

    pub async fn tracks(&self, section: u64, progress: impl Fn(usize, usize)) -> Result<Vec<Track>> {
        let q = Query { section, kind: Kind::Track, sort: "titleSort".into(), genre: None };
        Ok(self.all(q, progress).await?.iter().filter_map(Track::from_plex).collect())
    }

    async fn item(&self, id: u64) -> Result<m::Metadata> {
        let input = op::get_metadata_item::GetMetadataItem::new(vec![id.to_string()]);
        let c = call!(self.sdk.get_metadata_item(input))?.into_data().media_container;
        c.metadata.and_then(|m| m.into_iter().next()).ok_or_else(|| anyhow!("Plex no longer has this item"))
    }

    /// Everything about a track, including what only the full record has:
    /// the audio format, loudness and lyrics.
    pub async fn track(&self, id: u64) -> Result<Track> {
        Track::from_plex(&self.item(id).await?).ok_or_else(|| anyhow!("This item isn't a track"))
    }

    pub async fn hubs(&self, section: u64) -> Result<Vec<Hub>> {
        let input = op::get_section_hubs::GetSectionHubs::new(int(section)).with_count(int(24));
        let hubs = call!(self.sdk.get_section_hubs(input))?.into_data().media_container.hub.unwrap_or_default();
        Ok(hubs.iter().map(Hub::from_plex).filter(|h| !h.items.is_empty()).collect())
    }

    pub async fn playlists(&self) -> Result<Vec<Playlist>> {
        let input =
            op::list_playlists::ListPlaylists::new().with_playlist_type(m::ListPlaylistsQueryPlaylistType::Audio);
        let c = call!(self.sdk.list_playlists(input))?.into_data().media_container;
        Ok(c.metadata.unwrap_or_default().iter().filter_map(Playlist::from_plex).collect())
    }

    pub async fn playlist_tracks(&self, id: u64) -> Result<Vec<Track>> {
        let input = op::get_playlist_items::GetPlaylistItems::new(int(id));
        let c = call!(self.sdk.get_playlist_items(input))?.into_data().media_container;
        Ok(c.metadata.unwrap_or_default().iter().filter_map(Track::from_plex).collect())
    }

    /// Tracks that sound alike. Needs Plex's sonic analysis; empty without it.
    pub async fn similar_tracks(&self, id: u64, limit: u32) -> Result<Vec<Track>> {
        let input = op::get_nearest_metadata::GetNearestMetadata::new(int(id)).with_limit(int(limit));
        let c = call!(self.sdk.get_nearest_metadata(input))?.into_data().media_container;
        Ok(c.metadata.unwrap_or_default().iter().filter_map(Track::from_plex).collect())
    }

    /// Stars from 0 to 5, in halves. Plex counts to ten.
    pub async fn rate(&self, id: u64, stars: f32) -> Result<()> {
        let rating = if stars <= 0.0 { "-1".to_string() } else { format!("{}", (stars * 2.0).round() as i32) };
        let input = op::set_rating::SetRating::new(LIBRARY.into(), id.to_string(), rating.parse()?);
        call!(self.sdk.set_rating(input)).map(|_| ())
    }

    pub async fn add_to_playlist(&self, playlist: u64, tracks: &[u64]) -> Result<()> {
        let uri = self.uri(tracks);
        let input = op::add_playlist_items::AddPlaylistItems::new(int(playlist)).with_uri(uri);
        call!(self.sdk.add_playlist_items(input)).map(|_| ())
    }

    fn uri(&self, tracks: &[u64]) -> String {
        let ids: Vec<String> = tracks.iter().map(u64::to_string).collect();
        format!("server://{}/{LIBRARY}/library/metadata/{}", self.machine, ids.join(","))
    }

    /// Tell Plex where playback is. It counts the play once enough was heard.
    pub async fn report(&self, r: &Report) -> Result<()> {
        let mut input = op::report::Report::new()
            .with_key(format!("/library/metadata/{}", r.track))
            .with_rating_key(r.track.to_string())
            .with_state(match r.state {
                State::Playing => m::ReportQueryState::Playing,
                State::Paused => m::ReportQueryState::Paused,
                State::Stopped => m::ReportQueryState::Stopped,
            })
            .with_time(int(r.at_ms))
            .with_duration(int(r.duration_ms))
            .with_x_plex_session_identifier(r.session.clone());
        if r.continuing {
            input = input.with_continuing(m::BoolInt::Value1);
        }
        call!(self.sdk.report(input)).map(|_| ())
    }

    /// Artwork, scaled by the server so that a cover is a few kilobytes.
    pub async fn image(&self, thumb: &str, px: u32) -> Result<Vec<u8>> {
        let input = op::transcode_image::TranscodeImage::new()
            .with_url(thumb.to_string())
            .with_width(int(px))
            .with_height(int(px))
            .with_min_size(m::BoolInt::Value1)
            .with_upscale(m::BoolInt::Value1)
            .with_format(m::TranscodeImageQueryFormat::Jpeg);
        use op::transcode_image::TranscodeImageSuccess as Success;
        Ok(match call!(self.sdk.transcode_image(input))? {
            Success::Status200ImageJpeg(r)
            | Success::Status200ImagePng(r)
            | Success::Status200ImageXPortablePixmap(r) => r.data,
        })
    }

    pub async fn lyrics(&self, stream: u64, ext: &str) -> Result<String> {
        // Plex sends these as text/html, which its API description and so the generated client don't allow.
        let r = self.authed(self.http.get(format!("{}/library/streams/{stream}.{ext}", self.base))).send().await?;
        Ok(r.error_for_status()?.text().await?)
    }

    /// The file itself, from byte `from`.
    pub fn original(&self, part_key: &str, from: u64) -> reqwest::RequestBuilder {
        let r = self.authed(self.http.get(format!("{}{part_key}", self.base)));
        if from > 0 { r.header("Range", format!("bytes={from}-")) } else { r }
    }

    /// The track converted by Plex, for formats tmi can't decode and for slow links.
    pub fn converted(&self, track: u64, kbps: u32, offset_secs: u32, session: &str) -> reqwest::RequestBuilder {
        let profile =
            "add-transcode-target(type=musicProfile&context=streaming&protocol=http&container=mp3&audioCodec=mp3)";
        self.authed(self.http.get(format!("{}/music/:/transcode/universal/start.mp3", self.base)))
            .query(&[
                ("path", format!("/library/metadata/{track}").as_str()),
                ("protocol", "http"),
                ("directPlay", "0"),
                ("directStream", "0"),
                ("mediaIndex", "0"),
                ("partIndex", "0"),
                ("musicBitrate", kbps.to_string().as_str()),
                ("offset", offset_secs.to_string().as_str()),
                ("session", session),
            ])
            // Plex only converts for a profile it knows. The name is case-sensitive.
            .header("X-Plex-Client-Profile-Name", "Generic")
            .header("X-Plex-Client-Profile-Extra", profile)
            .header("X-Plex-Session-Identifier", session)
    }

    fn authed(&self, r: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        let r = if self.token.is_empty() { r } else { r.header("X-Plex-Token", &self.token) };
        r.header("X-Plex-Client-Identifier", &self.client_id)
            .header("X-Plex-Product", "tmi")
            .header("X-Plex-Platform", if cfg!(target_os = "macos") { "macOS" } else { "Linux" })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Artist,
    Album,
    Track,
}

#[derive(Clone, Debug)]
pub struct Query {
    pub section: u64,
    pub kind: Kind,
    pub sort: String,
    pub genre: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Playing,
    Paused,
    Stopped,
}

#[derive(Clone, Debug)]
pub struct Report {
    pub track: u64,
    pub state: State,
    pub at_ms: u64,
    pub duration_ms: u64,
    /// Another track follows, so the session goes on.
    pub continuing: bool,
    pub session: String,
}

#[cfg(test)]
mod live {
    /// `dev/server.sh up`, then `TMI_SERVER=http://127.0.0.1:32411 cargo test live -- --ignored`
    #[tokio::test(flavor = "multi_thread")]
    #[ignore = "needs the test server"]
    async fn a_song_with_words() {
        let base = std::env::var("TMI_SERVER").expect("TMI_SERVER");
        let (p, _) = super::Plex::connect(&base, "none", "tmi-tests").await.unwrap();
        let s = p.music_sections().await.unwrap()[0].id;
        let all = p.tracks(s, |_, _| {}).await.unwrap();
        let t = p.track(all.iter().find(|t| t.title == "Meridian").unwrap().id).await.unwrap();
        let l = &t.audio.as_ref().unwrap().lyrics;
        assert_eq!(l.len(), 1, "{:?}", t.audio);
        let text = p.lyrics(l[0].id, &l[0].ext).await.unwrap();
        assert!(crate::library::Lyrics::parse(&text).unwrap().timed);
    }
}
