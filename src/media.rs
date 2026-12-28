//! Media keys and the desktop's player controls: MPRIS on Linux, Now Playing on macOS.

use crate::plex::model::Track;
use souvlaki::{MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig};
use std::path::Path;
use std::time::Duration;

pub struct Media {
    controls: MediaControls,
    told: Option<(u64, bool, i64, bool)>,
    #[cfg(target_os = "linux")]
    volume: f32,
}

impl Media {
    pub fn start(f: impl Fn(MediaControlEvent) + Send + 'static) -> Option<Self> {
        #[cfg(target_os = "linux")]
        if !bus() {
            return None;
        }
        let mut controls =
            MediaControls::new(PlatformConfig { dbus_name: "tmi", display_name: "tmi", hwnd: None }).ok()?;
        controls.attach(f).ok()?;
        Some(Self {
            controls,
            told: None,
            #[cfg(target_os = "linux")]
            volume: -1.0,
        })
    }

    /// Only MPRIS has a place for it.
    #[cfg(target_os = "linux")]
    pub fn volume(&mut self, v: f32) {
        if self.volume != v {
            self.volume = v;
            let _ = self.controls.set_volume(v as f64);
        }
    }

    /// Say what plays, but only when something changed.
    pub fn tell(&mut self, t: Option<&Track>, playing: bool, secs: f64, cover: Option<&Path>) {
        // Others count along by themselves, so only a jump is news.
        let start = secs as i64 - if playing { now() } else { 0 };
        let next = (t.map_or(0, |t| t.id), playing, start, cover.is_some());
        let same =
            self.told.is_some_and(|o| o.0 == next.0 && o.1 == next.1 && (o.2 - next.2).abs() <= 2 && o.3 == next.3);
        if same {
            return;
        }
        let new_song = self.told.is_none_or(|o| o.0 != next.0 || o.3 != next.3);
        self.told = Some(next);
        if new_song && let Some(t) = t {
            let url = cover.map(|c| format!("file://{}", c.display()));
            let _ = self.controls.set_metadata(MediaMetadata {
                title: Some(&t.title),
                album: Some(&t.album),
                artist: Some(&t.artist),
                cover_url: url.as_deref(),
                duration: Some(Duration::from_millis(t.ms)),
            });
        }
        let progress = Some(MediaPosition(Duration::from_secs_f64(secs.max(0.0))));
        let _ = self.controls.set_playback(match (t, playing) {
            (None, _) => MediaPlayback::Stopped,
            (_, true) => MediaPlayback::Playing { progress },
            (_, false) => MediaPlayback::Paused { progress },
        });
    }

    /// macOS delivers media keys through the main thread's run loop.
    pub fn pump(&self) {
        #[cfg(target_os = "macos")]
        {
            #[link(name = "CoreFoundation", kind = "framework")]
            unsafe extern "C" {
                static kCFRunLoopDefaultMode: *const std::ffi::c_void;
                fn CFRunLoopRunInMode(mode: *const std::ffi::c_void, seconds: f64, once: u8) -> i32;
            }
            // SAFETY: called from the main thread with the system's own constant; returns at once.
            unsafe {
                CFRunLoopRunInMode(kCFRunLoopDefaultMode, 0.0, 0);
            }
        }
    }
}

/// Is there a session bus? Over SSH and in containers there often isn't.
#[cfg(target_os = "linux")]
fn bus() -> bool {
    use std::os::unix::net::UnixStream;
    let own = std::env::var("DBUS_SESSION_BUS_ADDRESS").ok();
    let path = own.as_deref().map_or_else(
        || std::env::var("XDG_RUNTIME_DIR").ok().map(|d| format!("{d}/bus")),
        |a| Some(a.split([';', ',']).next()?.strip_prefix("unix:path=")?.to_string()),
    );
    // An address of another kind is for the library to try.
    path.map_or(own.is_some(), |p| UnixStream::connect(p).is_ok())
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}
