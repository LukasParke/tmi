use super::record::{ArtistPane, Columns, track_row};
use super::{Dest, Do, Page, select};
use crate::gfx::ink;
use crate::library::{letter, sort_key};
use crate::plex::model::Item;
use crate::ui::act::Act;
use crate::ui::widgets::{Card, Grid, Rows, count};
use crate::ui::{Cx, Hit, Look, P};
use ratatui::layout::Rect;

const MODES: [&str; 5] = ["Artists", "Albums", "Tracks", "Genres", "Decades"];
const ALBUM_SORTS: [&str; 5] = ["title", "artist", "newest", "recently added", "most played"];
const TRACK_SORTS: [&str; 6] = ["title", "artist", "recently added", "most played", "best rated", "longest"];

#[derive(Default)]
pub struct LibraryPage {
    pub mode: usize,
    /// Whether the cursor is in the right half.
    inside: bool,
    artists: Rows,
    pane: ArtistPane,
    albums: Grid,
    album_order: Vec<usize>,
    album_sort: usize,
    tracks: Rows,
    track_order: Vec<usize>,
    track_sort: usize,
    genres: Rows,
    decades: Rows,
    part: Grid,
    part_of: Option<(u64, usize, usize)>,
    part_order: Vec<usize>,
    built: Option<(u64, usize, usize)>,
}

impl LibraryPage {
    fn build(&mut self, l: &Look) {
        let key = (l.lib_version, self.album_sort, self.track_sort);
        if self.built == Some(key) {
            return;
        }
        self.built = Some(key);
        self.part_of = None;
        let lib = l.lib;
        let mut a: Vec<usize> = (0..lib.albums.len()).collect();
        let al = &lib.albums;
        match self.album_sort {
            1 => a.sort_by_cached_key(|i| (sort_key(&al[*i].artist), al[*i].year)),
            2 => a.sort_by_key(|i| std::cmp::Reverse(al[*i].year)),
            3 => a.sort_by_key(|i| std::cmp::Reverse(al[*i].added)),
            4 => a.sort_by_key(|i| std::cmp::Reverse(al[*i].plays)),
            _ => {}
        }
        self.album_order = a;
        let mut t: Vec<usize> = (0..lib.tracks.len()).collect();
        let tr = &lib.tracks;
        match self.track_sort {
            1 => t.sort_by_cached_key(|i| (sort_key(&tr[*i].artist), tr[*i].album_id, tr[*i].disc, tr[*i].number)),
            2 => t.sort_by_key(|i| std::cmp::Reverse(tr[*i].added)),
            3 => t.sort_by_key(|i| std::cmp::Reverse(tr[*i].plays)),
            4 => t.sort_by(|a, b| tr[*b].stars.total_cmp(&tr[*a].stars)),
            5 => t.sort_by_key(|i| std::cmp::Reverse(tr[*i].ms)),
            _ => {}
        }
        self.track_order = t;
    }

    fn build_part(&mut self, l: &Look) {
        let sel = if self.mode == 3 { self.genres.sel } else { self.decades.sel };
        let key = (l.lib_version, self.mode, sel);
        if self.part_of == Some(key) {
            return;
        }
        self.part_of = Some(key);
        self.part = Grid::default();
        self.part_order = if self.mode == 3 {
            let Some((g, _)) = l.lib.genres.get(sel) else { return };
            l.lib.albums_where(|a| a.genres.contains(g))
        } else {
            let Some((d, _)) = l.lib.decades.get(sel) else { return };
            let mut v = l.lib.albums_where(|a| a.year.is_some_and(|y| y / 10 * 10 == *d));
            v.sort_by_key(|i| l.lib.albums[*i].year);
            v
        };
    }

    /// The sorted names behind the letter rail, for the modes that have one.
    fn letters(&self, l: &Look) -> Option<(usize, usize, Vec<char>)> {
        let lib = l.lib;
        let of = |n: usize, f: &dyn Fn(usize) -> char| (0..n).map(f).collect::<Vec<_>>();
        match self.mode {
            0 => Some((self.artists.sel, lib.artists.len(), of(lib.artists.len(), &|i| letter(&lib.artists[i].sort)))),
            1 if self.album_sort == 0 => Some((
                self.albums.sel,
                self.album_order.len(),
                of(self.album_order.len(), &|i| letter(&lib.albums[self.album_order[i]].sort)),
            )),
            1 if self.album_sort == 1 => Some((
                self.albums.sel,
                self.album_order.len(),
                of(self.album_order.len(), &|i| letter(&lib.albums[self.album_order[i]].artist)),
            )),
            2 if self.track_sort == 0 => Some((
                self.tracks.sel,
                self.track_order.len(),
                of(self.track_order.len(), &|i| letter(&lib.tracks[self.track_order[i]].title)),
            )),
            2 if self.track_sort == 1 => Some((
                self.tracks.sel,
                self.track_order.len(),
                of(self.track_order.len(), &|i| letter(&lib.tracks[self.track_order[i]].artist)),
            )),
            _ => None,
        }
    }

    fn jump(&mut self, i: usize) {
        match self.mode {
            0 => self.artists.go(i),
            1 => self.albums.go(i),
            _ => self.tracks.go(i),
        }
    }

    pub fn set_mode(&mut self, m: usize) {
        self.mode = m;
        self.inside = false;
    }

    /// A narrow column of letters to click; the current one shines.
    fn rail(&self, p: &mut P, l: &Look, r: Rect) {
        let Some((sel, _, all)) = self.letters(l) else { return };
        let mut seen: Vec<(char, usize)> = vec![];
        for (i, c) in all.iter().enumerate() {
            if seen.last().is_none_or(|s| s.0 != *c) && !seen.iter().any(|s| s.0 == *c) {
                seen.push((*c, i));
            }
        }
        if seen.len() < 3 || r.height < 8 {
            return;
        }
        let now = all.get(sel).copied();
        let step = (r.height as f32 / seen.len() as f32).min(1.0);
        let top = r.y as f32 + (r.height as f32 - seen.len() as f32 * step) * 0.5;
        let mut last = -1;
        for (i, (c, at)) in seen.iter().enumerate() {
            let y = (top + i as f32 * step) as i32;
            let on = Some(*c) == now;
            if y == last && !on {
                continue;
            }
            last = y;
            let th = p.th;
            p.text(
                r.x as i32,
                y,
                1,
                &c.to_string(),
                ink(if on { th.accent } else { th.faint.mix(th.dim, 0.4) }).bold_if(on),
            );
            p.hit(Rect::new(r.x.saturating_sub(1), y as u16, 3, 1), Hit::Letter(*at));
        }
    }
}

impl Page for LibraryPage {
    fn draw(&mut self, p: &mut P, cx: &mut Cx, r: Rect) {
        self.build(&cx.l);
        let th = p.th;
        let lib = cx.l.lib;
        // The kinds of lists, as a quiet second row of tabs.
        let mut x = r.x as i32 + 2;
        for (i, m) in MODES.iter().enumerate() {
            let on = i == self.mode;
            if on {
                let n = m.len() as u16 + 2;
                p.tint(Rect::new(x as u16 - 1, r.y, n, 1), th.accent, if th.dark { 0.24 } else { 0.18 });
            }
            let used = p.text(x, r.y as i32, 12, m, ink(if on { th.bright } else { th.dim }).bold_if(on));
            p.hit(Rect::new(x as u16 - 1, r.y, used + 2, 1), Hit::Mode(i));
            x += used as i32 + 3;
        }
        let info = match self.mode {
            0 => count(lib.artists.len(), "artist", "artists"),
            1 => format!("{}, {}", count(lib.albums.len(), "album", "albums"), ALBUM_SORTS[self.album_sort]),
            2 => format!("{}, {}", count(lib.tracks.len(), "track", "tracks"), TRACK_SORTS[self.track_sort]),
            3 => count(lib.genres.len(), "genre", "genres"),
            _ => count(self.part_order.len(), "album", "albums"),
        };
        p.right(r.right() as i32 - 2, r.y as i32, 40, &info, ink(th.dim));
        let body = Rect { y: r.y + 2, height: r.height.saturating_sub(2), ..r };
        let two = r.width >= 78;
        let side = if two { (r.width / 4).clamp(26, 40) } else { r.width };
        let left = Rect { width: side, ..body };
        let gap = 3;
        let right = Rect { x: body.x + side + gap, width: body.width.saturating_sub(side + gap + 1), ..body };
        match self.mode {
            0 => {
                let list = Rect { x: left.x + 1, width: left.width - 1, ..left };
                let focused = !self.inside;
                let live = cx.l.deck.track().map(|t| t.artist_id);
                self.artists.draw(
                    p,
                    cx,
                    Rect { x: list.x + 2, width: list.width - 2, ..list },
                    lib.artists.len(),
                    1,
                    0,
                    focused,
                    |p, _, i, row, heat| {
                        let a = &lib.artists[i];
                        let on = live == Some(a.id);
                        let n = lib.albums_of(a.id).len();
                        let c = if on { th.accent } else { th.fg.mix(th.bright, heat) };
                        p.text(
                            row.x as i32,
                            row.y as i32,
                            row.width.saturating_sub(5),
                            &a.title,
                            ink(c).bold_if(on || heat > 0.5),
                        );
                        p.right(
                            row.right() as i32 - 1,
                            row.y as i32,
                            4,
                            &n.to_string(),
                            ink(th.faint.mix(th.dim, 0.4 + heat * 0.6)),
                        );
                    },
                );
                self.rail(p, &cx.l, Rect { width: 1, ..list });
                if let Some(a) = lib.artists.get(self.artists.sel) {
                    self.pane.show(a.id);
                }
                if two {
                    self.pane.draw(p, cx, right, self.inside, 1);
                }
            }
            1 => {
                let area = Rect { x: body.x + 1, width: body.width.saturating_sub(4), ..body };
                let live = cx.l.deck.track().map(|t| t.album_id);
                let order = &self.album_order;
                if let Some(a) = order.get(self.albums.sel) {
                    cx.ambient = lib.albums[*a].thumb.clone();
                }
                self.albums.draw(p, cx, area, order.len(), 0, true, |i| album_card(&lib.albums[order[i]], live));
                self.rail(p, &cx.l, Rect { x: body.right() - 2, width: 1, ..body });
            }
            2 => {
                let area = Rect { x: body.x + 1, width: body.width.saturating_sub(4), ..body };
                let order = &self.track_order;
                if let Some(t) = order.get(self.tracks.sel) {
                    cx.ambient = lib.tracks[*t].thumb.clone();
                }
                self.tracks.draw(p, cx, area, order.len(), 1, 0, true, |p, cx, i, row, heat| {
                    let t = &lib.tracks[order[i]];
                    let n = if t.plays > 0 { format!("{}×", t.plays) } else { String::new() };
                    track_row(p, cx, row, t, n, heat, Columns::Full, "");
                });
                self.rail(p, &cx.l, Rect { x: body.right() - 2, width: 1, ..body });
            }
            m => {
                let focused = !self.inside;
                let names: Vec<(String, usize)> = if m == 3 {
                    lib.genres.clone()
                } else {
                    lib.decades.iter().map(|(d, n)| (format!("{d}s"), *n)).collect()
                };
                let most = names.iter().map(|n| n.1).max().unwrap_or(1).max(1) as f32;
                let rows = if m == 3 { &mut self.genres } else { &mut self.decades };
                rows.draw(
                    p,
                    cx,
                    Rect { x: left.x + 1, width: left.width - 1, ..left },
                    names.len(),
                    1,
                    0,
                    focused,
                    |p, _, i, row, heat| {
                        let (name, n) = &names[i];
                        // A faint bar says how much there is.
                        let long = ((*n as f32 / most).sqrt() * row.width as f32 * 0.9) as u16;
                        p.shade(Rect { width: long, ..row }, |x, _| (th.accent, 0.15 * (1.0 - x as f32 / long as f32)));
                        p.text(
                            row.x as i32,
                            row.y as i32,
                            row.width.saturating_sub(6),
                            name,
                            ink(th.fg.mix(th.bright, heat)).bold_if(heat > 0.5),
                        );
                        p.right(row.right() as i32 - 1, row.y as i32, 5, &n.to_string(), ink(th.dim));
                    },
                );
                self.build_part(&cx.l);
                if two {
                    let live = cx.l.deck.track().map(|t| t.album_id);
                    let order = &self.part_order;
                    if let Some(a) = order.get(self.part.sel) {
                        cx.ambient = lib.albums[*a].thumb.clone();
                    }
                    self.part
                        .draw(p, cx, right, order.len(), 1, self.inside, |i| album_card(&lib.albums[order[i]], live));
                }
            }
        }
    }

    fn act(&mut self, a: Act, l: &Look) -> Do {
        self.build(l);
        match a {
            Act::NextMode => {
                self.set_mode((self.mode + 1) % MODES.len());
                return Do::Done;
            }
            Act::PrevMode => {
                self.set_mode((self.mode + MODES.len() - 1) % MODES.len());
                return Do::Done;
            }
            Act::Sort if self.mode == 1 => {
                self.album_sort = (self.album_sort + 1) % ALBUM_SORTS.len();
                self.albums.go(0);
                return Do::Done;
            }
            Act::Sort if self.mode == 2 => {
                self.track_sort = (self.track_sort + 1) % TRACK_SORTS.len();
                self.tracks.go(0);
                return Do::Done;
            }
            Act::NextLetter | Act::PrevLetter => {
                let Some((sel, n, all)) = self.letters(l) else { return Do::No };
                if n == 0 {
                    return Do::No;
                }
                let now = all[sel];
                let to = if a == Act::NextLetter {
                    (sel..n).find(|i| all[*i] != now).unwrap_or(n - 1)
                } else {
                    // To the start of this letter, or of the one before.
                    let start = |i: usize| (0..=i).rev().take_while(|k| all[*k] == all[i]).last().unwrap_or(i);
                    let s = start(sel);
                    if s < sel || s == 0 { s } else { start(s - 1) }
                };
                self.jump(to);
                return Do::Done;
            }
            _ => {}
        }
        if self.inside {
            let d = if self.mode == 0 {
                self.pane.act(a, l)
            } else {
                match a {
                    Act::Open => {
                        self.part_order.get(self.part.sel).map_or(Do::No, |i| Do::Go(Dest::Album(l.lib.albums[*i].id)))
                    }
                    _ if self.part.act(a, self.part_order.len()) => Do::Done,
                    _ => Do::No,
                }
            };
            if matches!(d, Do::No) && matches!(a, Act::Left | Act::Back) {
                self.inside = false;
                return Do::Done;
            }
            return d;
        }
        let ok = match (self.mode, a) {
            (0, Act::Open | Act::Right) => {
                self.inside = true;
                true
            }
            (3 | 4, Act::Open | Act::Right) => {
                self.build_part(l);
                self.inside = !self.part_order.is_empty();
                true
            }
            (1, Act::Open) => {
                return self
                    .album_order
                    .get(self.albums.sel)
                    .map_or(Do::No, |i| Do::Go(Dest::Album(l.lib.albums[*i].id)));
            }
            (2, Act::Open) => {
                // A window of the list is plenty: nobody queues ten thousand songs by hand.
                let from = self.tracks.sel.saturating_sub(50);
                let list = self.track_order.iter().skip(from).take(1000).map(|i| l.lib.tracks[*i].clone()).collect();
                return Do::Play(list, self.tracks.sel - from);
            }
            (0, _) => self.artists.act(a, l.lib.artists.len()),
            (1, _) => self.albums.act(a, self.album_order.len()),
            (2, _) => self.tracks.act(a, self.track_order.len()),
            (3, _) => self.genres.act(a, l.lib.genres.len()),
            _ => self.decades.act(a, l.lib.decades.len()),
        };
        if ok { Do::Done } else { Do::No }
    }

    fn subject(&self, l: &Look) -> Option<Item> {
        match (self.mode, self.inside) {
            (0, false) => l.lib.artists.get(self.artists.sel).cloned().map(Item::Artist),
            (0, true) => self.pane.subject(l),
            (1, _) => self.album_order.get(self.albums.sel).map(|i| Item::Album(l.lib.albums[*i].clone())),
            (2, _) => self.track_order.get(self.tracks.sel).map(|i| Item::Track((*l.lib.tracks[*i]).clone())),
            (_, true) => self.part_order.get(self.part.sel).map(|i| Item::Album(l.lib.albums[*i].clone())),
            _ => None,
        }
    }

    fn click(&mut self, zone: u8, i: usize) -> bool {
        let was_inside = self.inside;
        self.inside = zone > 0;
        let same = was_inside == self.inside;
        same & match (self.mode, zone) {
            (0, 0) => {
                self.artists.sel = i;
                false
            }
            (0, z) => self.pane.click(z - 1, i),
            (1, _) => select(&mut self.albums.sel, i),
            (2, _) => select(&mut self.tracks.sel, i),
            (3, 0) => {
                self.genres.sel = i;
                false
            }
            (_, 0) => {
                self.decades.sel = i;
                false
            }
            _ => select(&mut self.part.sel, i),
        }
    }

    fn wheel(&mut self, by: i32, zone: Option<u8>, l: &Look) {
        match (self.mode, zone.unwrap_or(self.inside as u8)) {
            (0, 0) => self.artists.wheel(by, l.lib.artists.len()),
            (0, _) => self.pane.wheel(by),
            (1, _) => self.albums.wheel(by, self.album_order.len()),
            (2, _) => self.tracks.wheel(by, self.track_order.len()),
            (3, 0) => self.genres.wheel(by, l.lib.genres.len()),
            (_, 0) => self.decades.wheel(by, l.lib.decades.len()),
            _ => self.part.wheel(by, self.part_order.len()),
        }
    }
}

impl LibraryPage {
    pub fn jump_to(&mut self, i: usize) {
        self.jump(i);
    }
}

fn album_card(a: &crate::plex::model::Album, live: Option<u64>) -> Card<'_> {
    let year = a.year.map(|y| format!("  {y}")).unwrap_or_default();
    Card { thumb: a.thumb.as_deref(), title: &a.title, sub: format!("{}{year}", a.artist), live: live == Some(a.id) }
}
