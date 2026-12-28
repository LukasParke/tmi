use super::{Do, Page, open};
use crate::anim::{Fade, Glide};
use crate::color::Gradient;
use crate::gfx::art::Cover;
use crate::gfx::ink;
use crate::plex::model::{Hub, Item};
use crate::ui::act::Act;
use crate::ui::widgets::{Card, Shelf, count, heading, long_time, stars, title};
use crate::ui::{Cx, Look, P};
use ratatui::layout::Rect;

pub struct Home {
    shelves: Vec<(Hub, Shelf)>,
    sel: usize,
    scroll: Glide,
    built: u64,
    seed: u64,
    fade: Fade,
    shown: Option<(u64, String)>,
}

impl Home {
    pub fn new(seed: u64) -> Self {
        Self {
            shelves: vec![],
            sel: 0,
            scroll: Glide::dots(0.21),
            built: u64::MAX,
            seed,
            fade: Fade::done(0.35),
            shown: None,
        }
    }

    fn item(&self) -> Option<&Item> {
        let (h, s) = self.shelves.get(self.sel)?;
        h.items.get(s.sel)
    }
}

pub fn id_of(i: &Item) -> u64 {
    match i {
        Item::Artist(a) => a.id,
        Item::Album(a) => a.id,
        Item::Track(t) => t.id,
        Item::Playlist(p) => p.id,
    }
}

/// `1994 · Jazz · 12 tracks`
pub fn facts(i: &Item, l: &Look) -> String {
    let mut out: Vec<String> = vec![];
    match i {
        Item::Album(a) => {
            out.extend(a.year.map(|y| y.to_string()));
            out.extend(a.genres.iter().take(2).cloned());
            let t = l.lib.tracks_of(a.id);
            if !t.is_empty() {
                out.push(count(t.len(), "track", "tracks"));
                out.push(long_time(t.iter().map(|t| t.ms).sum()));
            }
        }
        Item::Artist(a) => {
            out.extend(a.genres.iter().take(3).cloned());
            out.push(count(l.lib.albums_of(a.id).len(), "album", "albums"));
        }
        Item::Track(t) => {
            out.push(t.album.clone());
            out.extend(t.year.map(|y| y.to_string()));
            out.push(crate::ui::widgets::clock(t.ms as f64 / 1000.0));
        }
        Item::Playlist(p) => {
            out.push(count(p.count as usize, "track", "tracks"));
            out.push(long_time(p.ms));
        }
    }
    out.join("  ·  ")
}

impl Page for Home {
    fn draw(&mut self, p: &mut P, cx: &mut Cx, r: Rect) {
        if self.built != cx.l.lib_version {
            self.built = cx.l.lib_version;
            let mut old: std::collections::HashMap<String, Shelf> =
                self.shelves.drain(..).map(|(h, s)| (h.id, s)).collect();
            self.shelves =
                cx.l.lib
                    .shelves(self.seed)
                    .into_iter()
                    .map(|h| {
                        let s = old.remove(&h.id).unwrap_or_default();
                        (h, s)
                    })
                    .collect();
            self.sel = self.sel.min(self.shelves.len().saturating_sub(1));
        }
        let Some(item) = self.item().cloned() else { return };
        let th = p.th;
        let now = (id_of(&item), item.title().to_string());
        if self.shown.as_ref() != Some(&now) {
            self.shown = Some(now);
            self.fade.restart();
        }
        cx.moving |= self.fade.tick(cx.dt);
        cx.ambient = item.thumb().cloned();

        let hero = if r.height >= 27 && r.width >= 70 { (r.height * 2 / 5).clamp(10, 17) } else { 0 };
        if hero > 0 {
            let rows = hero - 1;
            let cols = p.cols(rows);
            let x = r.x + 2;
            let t = self.fade.eased();
            cx.art.draw(
                p,
                &Cover {
                    x: x as i32 * 2,
                    y: r.y as i32 * 4,
                    cols,
                    rows,
                    thumb: item.thumb().map(String::as_str),
                    title: item.title(),
                    lift: 0.0,
                    // Not for every cover somebody flies past.
                    large: self.fade.finished(),
                },
            );
            let (tx, mut w) = (x + cols + 4, r.right().saturating_sub(x + cols + 6));
            // With room to spare, show what is on it.
            let list: Vec<_> = match &item {
                Item::Album(a) if w >= 96 => cx.l.lib.tracks_of(a.id),
                Item::Artist(a) if w >= 96 => cx.l.lib.favourites_of(a.id, 20),
                _ => vec![],
            };
            if !list.is_empty() {
                let lw = 44;
                let lx = (r.right() - lw - 3) as i32;
                w -= lw + 4;
                let n = (rows as usize).saturating_sub(1).min(list.len());
                let ly = r.y as i32 + (rows as i32 - n as i32) / 2;
                p.faded(0.2 + t * 0.8, |p| {
                    for (i, s) in list.iter().take(n).enumerate() {
                        // The last lines fade when there are more.
                        let left = if list.len() > n { ((n - i) as f32 / 4.0).min(1.0) } else { 1.0 };
                        let y = ly + i as i32;
                        p.faded(left, |p| {
                            p.right(lx + 3, y, 3, &(i + 1).to_string(), ink(th.faint.mix(th.dim, 0.35)));
                            p.text(lx + 5, y, lw - 12, &s.title, ink(th.dim.mix(th.fg, 0.35)));
                            p.right(
                                lx + lw as i32,
                                y,
                                6,
                                &crate::ui::widgets::clock(s.ms as f64 / 1000.0),
                                ink(th.faint.mix(th.dim, 0.6)),
                            );
                        });
                    }
                });
            }
            let big = if hero >= 13 { 4 } else { 3 };
            let mut y = r.y + rows.saturating_sub(big + 6) / 2;
            let slide = ((1.0 - t) * 3.0).round() as i32;
            p.faded(0.25 + t * 0.75, |p| {
                let label = self.shelves[self.sel].0.title.to_uppercase();
                p.text(tx as i32, y as i32, w, &label, ink(th.accent).bold());
                y += 1;
                let g = Gradient::new(&[th.bright, th.bright.blend(th.accent, 0.45)]);
                y += title(p, cx.art, tx, y, w, big, item.title(), &g) + 1;
                let sub = match &item {
                    Item::Artist(_) => String::new(),
                    i => i.subtitle(),
                };
                if !sub.is_empty() {
                    p.text(tx as i32 + slide, y as i32, w, &sub, ink(th.fg).bold());
                    y += 1;
                }
                p.text(tx as i32 + slide, y as i32, w, &facts(&item, &cx.l), ink(th.dim));
                y += 1;
                let n = match &item {
                    Item::Album(a) => a.stars,
                    Item::Artist(a) => a.stars,
                    Item::Track(t) => t.stars,
                    _ => 0.0,
                };
                if n > 0.0 && y < r.y + rows {
                    stars(p, tx as i32 + slide, y as i32, n);
                }
            });
        }

        let rest = Rect { y: r.y + hero, height: r.height - hero, ..r };
        let rows =
            ((rest.height as f32 / 1.6) as u16).saturating_sub(4).clamp(4, 11).min(rest.height.saturating_sub(3));
        let cols = p.cols(rows);
        let pitch = (rows + 4) as f32 * 4.0;
        let view = rest.height as f32 * 4.0;
        let all = self.shelves.len() as f32 * pitch;
        let y = self.sel as f32 * pitch;
        // The chosen shelf comes to the top; the last ones end at the bottom.
        let to = y.min((all - view).max(0.0)).max(y + pitch - view).max(0.0);
        self.scroll.set((to / 4.0).round() * 4.0);
        let sliding = self.scroll.tick(cx.dt);
        cx.moving |= sliding;
        let old = cx.art.still;
        cx.art.still &= !sliding;
        let off = self.scroll.now.round() as i32;
        p.within(rest, |p| {
            for i in 0..self.shelves.len() {
                let y = rest.y as i32 * 4 + (i as f32 * pitch) as i32 - off;
                if y + pitch as i32 <= rest.y as i32 * 4 || y >= rest.bottom() as i32 * 4 {
                    continue;
                }
                let on = i == self.sel;
                let (hub, shelf) = &mut self.shelves[i];
                let ty = y.div_euclid(4);
                let used = heading(p, r.x as i32 + 2, ty, r.width - 14, &hub.title, on);
                p.text(
                    r.x as i32 + 3 + used as i32,
                    ty,
                    8,
                    &format!(" {}", hub.items.len()),
                    ink(th.dim.mix(th.faint, 0.5)),
                );
                let live = cx.l.deck.track().map(|t| (t.album_id, t.id, t.artist_id));
                shelf.draw(
                    p,
                    cx,
                    Rect { x: r.x + 1, width: r.width - 2, ..rest },
                    y + 4,
                    cols,
                    hub.items.len(),
                    i as u8,
                    on,
                    |k| {
                        let it = &hub.items[k];
                        let id = id_of(it);
                        Card {
                            thumb: it.thumb().map(String::as_str),
                            title: it.title(),
                            sub: it.subtitle(),
                            live: live.is_some_and(|l| l.0 == id || l.1 == id || l.2 == id),
                        }
                    },
                );
            }
        });
        cx.art.still = old;
    }

    fn act(&mut self, a: Act, l: &Look) -> Do {
        let n = self.shelves.len();
        let Some((hub, shelf)) = self.shelves.get_mut(self.sel) else { return Do::No };
        match a {
            Act::Up if self.sel > 0 => self.sel -= 1,
            Act::Down if self.sel + 1 < n => self.sel += 1,
            Act::NextMode => self.sel = (self.sel + 1) % n,
            Act::PrevMode => self.sel = (self.sel + n - 1) % n,
            Act::Open => return self.item().map_or(Do::No, |i| open(i, l)),
            _ if shelf.act(a, hub.items.len()) => {}
            _ => return Do::No,
        }
        Do::Done
    }

    fn subject(&self, _: &Look) -> Option<Item> {
        self.item().cloned()
    }

    fn click(&mut self, zone: u8, i: usize) -> bool {
        let z = zone as usize;
        let was = self.sel == z && self.shelves.get(z).is_some_and(|s| s.1.sel == i);
        if let Some(s) = self.shelves.get_mut(z) {
            s.1.sel = i;
            self.sel = z;
        }
        was
    }

    fn wheel(&mut self, by: i32, _: Option<u8>, _: &Look) {
        self.sel = (self.sel as i32 + by).clamp(0, self.shelves.len() as i32 - 1).max(0) as usize;
    }
}
