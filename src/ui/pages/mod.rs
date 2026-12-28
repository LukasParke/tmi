//! The screens.

pub mod home;
pub mod library;
pub mod playing;
pub mod playlists;
pub mod queue;
pub mod record;
pub mod search;

use super::act::Act;
use super::{Cx, Look, P};
use crate::plex::model::{Item, Track};
use ratatui::layout::Rect;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub enum Dest {
    Album(u64),
    Artist(u64),
    Playlist(u64),
}

/// What a page wants after a key press.
pub enum Do {
    /// Not for this page.
    No,
    Done,
    Go(Dest),
    Play(Vec<Arc<Track>>, usize),
    Also(Act),
}

pub trait Page {
    fn draw(&mut self, p: &mut P, cx: &mut Cx, r: Rect);
    fn act(&mut self, a: Act, l: &Look) -> Do;
    /// What the cursor is on, for menus, stars and the queue.
    fn subject(&self, l: &Look) -> Option<Item>;
    /// Select by mouse. True if it already was selected.
    fn click(&mut self, zone: u8, i: usize) -> bool;
    fn wheel(&mut self, by: i32, zone: Option<u8>, l: &Look);
    /// Where this page leads, to avoid opening it twice.
    fn dest(&self) -> Option<Dest> {
        None
    }
    /// Text goes to the page instead of being a shortcut.
    fn typing(&mut self) -> Option<&mut super::input::Input> {
        None
    }
    fn typed(&mut self, _l: &Look) {}
}

/// Opening an item: tracks play, the rest leads to its page.
pub fn open(item: &Item, l: &Look) -> Do {
    match item {
        Item::Artist(a) => Do::Go(Dest::Artist(a.id)),
        Item::Album(a) => Do::Go(Dest::Album(a.id)),
        Item::Playlist(p) => Do::Go(Dest::Playlist(p.id)),
        Item::Track(t) => {
            // A single track brings its album along.
            let all = l.lib.tracks_of(t.album_id);
            match all.iter().position(|x| x.id == t.id) {
                Some(i) => Do::Play(all, i),
                None => Do::Play(vec![Arc::new(t.clone())], 0),
            }
        }
    }
}

pub fn select(sel: &mut usize, i: usize) -> bool {
    let was = *sel == i;
    *sel = i;
    was
}
