use super::record::{Columns, track_row};
use super::{Do, Page, open, select};
use crate::gfx::ink;
use crate::library::Found;
use crate::plex::model::Item;
use crate::ui::act::Act;
use crate::ui::input::Input;
use crate::ui::pages::home::id_of;
use crate::ui::widgets::{Card, Rows, Shelf, count, heading};
use crate::ui::{Cx, Look, P};
use ratatui::layout::Rect;
use ratatui::style::Modifier;

#[derive(Default)]
pub struct Search {
    input: Input,
    /// Keys go into the text until somebody moves down.
    writing: bool,
    found: Found,
    shelf: Shelf,
    rows: Rows,
    /// 0 is the covers, 1 the tracks.
    part: u8,
}

impl Search {
    pub fn focus(&mut self) {
        self.writing = true;
        let t = self.input.text.clone();
        self.input.set(&t);
    }

    fn first(&mut self) {
        self.part = if self.found.cards.is_empty() { 1 } else { 0 };
    }
}

impl Page for Search {
    fn draw(&mut self, p: &mut P, cx: &mut Cx, r: Rect) {
        let th = p.th;
        let x = r.x as i32 + 3;
        let w = r.width.saturating_sub(6).min(90);
        let bar = Rect::new(r.x + 2, r.y, w + 2, 1);
        p.shade(bar, |i, _| {
            (th.accent, (if self.writing { 0.20 } else { 0.08 }) * (1.0 - i as f32 / bar.width as f32 * 0.8))
        });
        p.text(x, r.y as i32, 2, "⌕", ink(th.accent).bold());
        self.input.draw(p, cx, x + 3, r.y as i32, w - 4, "Artists, albums, tracks, playlists", self.writing);
        if self.input.text.trim().is_empty() {
            let y = (r.y + r.height / 2) as i32;
            p.center(r, y - 1, &count(cx.l.lib.tracks.len(), "track", "tracks"), ink(th.fg).bold());
            p.center(r, y, "Type to search all of them at once", ink(th.dim));
            return;
        }
        if self.found.cards.is_empty() && self.found.tracks.is_empty() {
            let y = (r.y + r.height / 2) as i32;
            p.center(r, y, &format!("Nothing matches “{}”", self.input.text.trim()), ink(th.dim));
            return;
        }
        let mut y = r.y + 2;
        let busy = !self.writing;
        if !self.found.cards.is_empty() && r.height >= 14 {
            let rows = ((r.height - 2) * 2 / 5).saturating_sub(2).clamp(4, 9);
            heading(p, x - 1, y as i32, 30, "Artists & Albums", busy && self.part == 0);
            let live = cx.l.deck.track().map(|t| (t.album_id, t.artist_id));
            let cards = &self.found.cards;
            self.shelf.draw(
                p,
                cx,
                Rect { x: r.x + 1, y, width: r.width - 2, height: r.height },
                (y as i32 + 1) * 4,
                p.cols(rows),
                cards.len(),
                0,
                self.part == 0,
                |i| {
                    let c = &cards[i];
                    let sub = match c {
                        Item::Artist(_) => "Artist".to_string(),
                        Item::Playlist(_) => "Playlist".into(),
                        c => c.subtitle(),
                    };
                    Card {
                        thumb: c.thumb().map(String::as_str),
                        title: c.title(),
                        sub,
                        live: live.is_some_and(|l| l.0 == id_of(c) || l.1 == id_of(c)),
                    }
                },
            );
            y += rows + 4;
        }
        if self.part == 0 {
            cx.ambient = self.found.cards.get(self.shelf.sel).and_then(|c| c.thumb().cloned());
        } else {
            cx.ambient = self.found.tracks.get(self.rows.sel).and_then(|t| t.thumb.clone());
        }
        if !self.found.tracks.is_empty() && y + 2 < r.bottom() {
            let n = heading(p, x - 1, y as i32, 30, "Tracks", busy && self.part == 1);
            p.write(x + n as i32 + 1, y as i32, 6, &self.found.tracks.len().to_string(), Modifier::empty(), |_| {
                th.faint
            });
            let list = Rect { x: r.x + 1, y: y + 1, width: r.width - 2, height: r.bottom() - y - 1 };
            let t = &self.found.tracks;
            let on = self.part == 1;
            self.rows.draw(p, cx, list, t.len(), 1, 1, on, |p, cx, i, row, heat| {
                track_row(
                    p,
                    cx,
                    row,
                    &t[i],
                    (i + 1).to_string(),
                    if on { heat } else { heat * 0.3 },
                    Columns::Full,
                    "",
                );
            });
        }
    }

    fn act(&mut self, a: Act, l: &Look) -> Do {
        let (cards, tracks) = (self.found.cards.len(), self.found.tracks.len());
        if self.writing {
            match a {
                Act::Open | Act::Down | Act::NextMode if cards + tracks > 0 => {
                    self.writing = false;
                    self.first();
                    if a != Act::Open {
                        return Do::Done;
                    }
                }
                Act::Back if self.input.text.is_empty() => return Do::No,
                Act::Back => {
                    self.writing = false;
                    return Do::Done;
                }
                _ => return Do::Done,
            }
        }
        match (self.part, a) {
            (0, Act::Up) | (1, Act::Up) if self.part == 0 || self.rows.sel == 0 => {
                if self.part == 1 && cards > 0 {
                    self.part = 0;
                } else {
                    self.writing = true;
                }
            }
            (0, Act::Down | Act::NextMode) if tracks > 0 => self.part = 1,
            (1, Act::NextMode | Act::PrevMode) if cards > 0 => self.part = 0,
            (0, Act::Open) => return self.found.cards.get(self.shelf.sel).map_or(Do::No, |c| open(c, l)),
            (1, Act::Open) if tracks > 0 => return Do::Play(self.found.tracks.clone(), self.rows.sel),
            (0, _) if self.shelf.act(a, cards) => {}
            (1, _) if self.rows.act(a, tracks) => {}
            _ => return Do::No,
        }
        Do::Done
    }

    fn subject(&self, _: &Look) -> Option<Item> {
        if self.part == 0 {
            return self.found.cards.get(self.shelf.sel).cloned();
        }
        self.found.tracks.get(self.rows.sel).map(|t| Item::Track((**t).clone()))
    }

    fn click(&mut self, zone: u8, i: usize) -> bool {
        self.writing = false;
        let same = self.part == zone;
        self.part = zone;
        select(if zone == 0 { &mut self.shelf.sel } else { &mut self.rows.sel }, i) && same
    }

    fn wheel(&mut self, by: i32, _: Option<u8>, _: &Look) {
        self.rows.wheel(by, self.found.tracks.len());
    }

    fn typing(&mut self) -> Option<&mut Input> {
        self.writing.then_some(&mut self.input)
    }

    fn typed(&mut self, l: &Look) {
        self.found = l.lib.search(&self.input.text);
        self.shelf = Shelf::default();
        self.rows = Rows::default();
        self.first();
    }
}
