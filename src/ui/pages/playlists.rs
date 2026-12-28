use super::record::{Columns, track_row};
use super::{Dest, Do, Page};
use crate::color::Gradient;
use crate::gfx::art::Cover;
use crate::gfx::ink;
use crate::plex::model::{Item, Track};
use crate::ui::act::Act;
use crate::ui::widgets::{Rows, count, long_time, title};
use crate::ui::{Cx, Look, P, Want};
use ratatui::layout::Rect;
use std::sync::Arc;

#[derive(Default)]
pub struct Playlists {
    list: Rows,
    tracks: Rows,
    inside: bool,
    shown: u64,
    /// Opened from elsewhere: only this one, without the list.
    only: Option<u64>,
}

impl Playlists {
    pub fn one(id: u64) -> Self {
        Self { only: Some(id), inside: true, ..Default::default() }
    }

    fn id(&self, l: &Look) -> Option<u64> {
        self.only.or_else(|| l.lib.playlists.get(self.list.sel).map(|p| p.id))
    }

    fn items<'a>(&self, l: &Look<'a>) -> &'a [Arc<Track>] {
        self.id(l).and_then(|id| l.lists.get(&id)).map_or(&[], Vec::as_slice)
    }
}

impl Page for Playlists {
    fn draw(&mut self, p: &mut P, cx: &mut Cx, r: Rect) {
        let th = p.th;
        let lib = cx.l.lib;
        if lib.playlists.is_empty() {
            let y = (r.y + r.height / 2) as i32;
            p.center(r, y - 1, "No playlists yet", ink(th.fg).bold());
            p.center(r, y, "Audio playlists you make in Plex show up here", ink(th.dim));
            return;
        }
        let two = self.only.is_none() && r.width >= 78;
        let side = if self.only.is_some() {
            0
        } else if two {
            (r.width / 4).clamp(28, 42)
        } else {
            r.width
        };
        if side > 0 && (two || !self.inside) {
            self.list.draw(
                p,
                cx,
                Rect { x: r.x + 1, width: side - 1, ..r },
                lib.playlists.len(),
                3,
                0,
                !self.inside,
                |p, cx, i, row, heat| {
                    let l = &lib.playlists[i];
                    cx.art.draw(
                        p,
                        &Cover {
                            x: row.x as i32 * 2,
                            y: row.y as i32 * 4,
                            cols: p.cols(2),
                            rows: 2.min(row.height),
                            thumb: l.thumb.as_deref(),
                            title: &l.title,
                            lift: heat,
                            large: false,
                        },
                    );
                    let (x, w) = (row.x as i32 + 2 + p.cols(2) as i32, row.width.saturating_sub(3 + p.cols(2)));
                    p.text(x, row.y as i32, w, &l.title, ink(th.fg.mix(th.bright, heat)).bold_if(heat > 0.5));
                    p.text(
                        x,
                        row.y as i32 + 1,
                        w,
                        &format!("{}{}", if l.smart { "✦ " } else { "" }, count(l.count as usize, "track", "tracks")),
                        ink(th.dim),
                    );
                },
            );
        }
        let Some(id) = self.id(&cx.l) else { return };
        if self.shown != id {
            self.shown = id;
            self.tracks = Rows::default();
        }
        let Some(l) = lib.playlists.iter().find(|l| l.id == id) else { return };
        cx.ambient = l.thumb.clone();
        if !cx.l.lists.contains_key(&id) {
            cx.wants.push(Want::Playlist(id));
        }
        if !two && !self.inside {
            return;
        }
        let gap = if two { 3 } else { 1 };
        let x = if two { r.x + side + gap } else { r.x + gap };
        let body = Rect { x, width: r.right().saturating_sub(x + 1), ..r };
        let head = if r.height >= 20 { 7 } else { 3 };
        cx.art.draw(
            p,
            &Cover {
                x: (x as i32 + 1) * 2,
                y: r.y as i32 * 4,
                cols: p.cols(head),
                rows: head,
                thumb: l.thumb.as_deref(),
                title: &l.title,
                lift: 0.0,
                large: false,
            },
        );
        let (tx, w) = (x + p.cols(head) + 4, body.width.saturating_sub(p.cols(head) + 5));
        let g = Gradient::new(&[th.bright, th.bright.blend(th.accent, 0.5)]);
        let mut y = r.y + title(p, cx.art, tx, r.y, w, if head > 5 { 4 } else { 1 }, &l.title, &g);
        let kind = if l.smart { "  ·  smart playlist" } else { "" };
        p.text(
            tx as i32,
            y as i32,
            w,
            &format!("{}  ·  {}{kind}", count(l.count as usize, "track", "tracks"), long_time(l.ms)),
            ink(th.accent),
        );
        y += 1;
        if y < r.y + head {
            p.text(tx as i32, y as i32, w, &l.summary, ink(th.dim));
        }
        let list =
            Rect { x: x - 1, y: r.y + head + 1, width: body.width + 1, height: r.height.saturating_sub(head + 1) };
        match cx.l.lists.get(&id) {
            None => {
                p.text(tx as i32, list.y as i32 + 1, w, "Loading…", ink(th.dim));
                cx.moving = true;
            }
            Some(items) => {
                self.tracks.draw(p, cx, list, items.len(), 1, 1, self.inside, |p, cx, i, row, heat| {
                    track_row(p, cx, row, &items[i], (i + 1).to_string(), heat, Columns::Full, "");
                });
            }
        }
    }

    fn act(&mut self, a: Act, l: &Look) -> Do {
        let items = self.items(l);
        if self.inside {
            return match a {
                Act::Open if !items.is_empty() => Do::Play(items.to_vec(), self.tracks.sel),
                Act::Left | Act::Back if self.only.is_none() => {
                    self.inside = false;
                    Do::Done
                }
                Act::Left => Do::Also(Act::Back),
                _ if self.tracks.act(a, items.len()) => Do::Done,
                _ => Do::No,
            };
        }
        match a {
            Act::Open | Act::Right => {
                self.inside = true;
                Do::Done
            }
            _ if self.list.act(a, l.lib.playlists.len()) => Do::Done,
            _ => Do::No,
        }
    }

    fn subject(&self, l: &Look) -> Option<Item> {
        if self.inside {
            return self.items(l).get(self.tracks.sel).map(|t| Item::Track((**t).clone()));
        }
        l.lib.playlists.get(self.list.sel).cloned().map(Item::Playlist)
    }

    fn click(&mut self, zone: u8, i: usize) -> bool {
        let same = self.inside == (zone == 1);
        self.inside = zone == 1;
        if zone == 0 {
            self.list.sel = i;
            return false;
        }
        super::select(&mut self.tracks.sel, i) && same
    }

    fn wheel(&mut self, by: i32, zone: Option<u8>, l: &Look) {
        if zone.map_or(self.inside, |z| z == 1) {
            let n = self.items(l).len();
            self.tracks.wheel(by, n);
        } else {
            self.list.wheel(by, l.lib.playlists.len());
        }
    }

    fn dest(&self) -> Option<Dest> {
        self.only.map(Dest::Playlist)
    }
}
