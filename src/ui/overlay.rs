//! Things that float above the page.

use super::act::{Act, BINDINGS, pretty};
use super::input::Input;
use super::widgets::{Rows, stars};
use super::{Cx, Hit, P, drawer};
use crate::anim::Glide;
use crate::color::Rgb;
use crate::config::Config;
use crate::gfx::art::Cover;
use crate::gfx::ink;
use crate::plex::model::Item;
use crate::theme::Theme;
use crate::viz;
use nucleo_matcher::pattern::{CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config as Fuzzy, Matcher, Utf32Str};
use ratatui::layout::Rect;

#[derive(Clone, Debug, PartialEq)]
pub enum Run {
    Act(Act),
    Visual(&'static str),
    Colors(&'static str),
    Theme(String),
    Section(u64),
    Switch,
    ToPlaylist(u64),
}

#[derive(Clone, Debug)]
pub struct Choice {
    pub label: String,
    pub hint: String,
    pub group: &'static str,
    pub run: Run,
}

pub enum Kind {
    Palette {
        all: Vec<Choice>,
        found: Vec<usize>,
    },
    Help,
    Menu {
        item: Box<Item>,
        all: Vec<Choice>,
    },
    /// A plain list to choose from.
    List {
        title: String,
        all: Vec<Choice>,
    },
    /// The theme that was on before, in case somebody changes their mind.
    Themes {
        all: Vec<Choice>,
        was: String,
    },
    Visual,
    Settings,
}

pub struct Overlay {
    pub kind: Kind,
    pub open: Glide,
    pub rows: Rows,
    pub input: Input,
    /// Typing a colour in the drawer.
    pub hex: bool,
}

fn choice(label: impl Into<String>, hint: impl Into<String>, group: &'static str, run: Run) -> Choice {
    Choice { label: label.into(), hint: hint.into(), group, run }
}

impl Overlay {
    fn new(kind: Kind) -> Self {
        let mut open = Glide::new(0.0, 0.13);
        open.set(1.0);
        Self { kind, open, rows: Rows::default(), input: Input::default(), hex: false }
    }

    pub fn palette(themes: Vec<String>) -> Self {
        let mut all: Vec<Choice> = BINDINGS
            .iter()
            .filter(|b| b.group != "Move" && b.act != Act::Palette)
            .map(|b| choice(b.name, b.keys.first().map(|k| pretty(k)).unwrap_or_default(), b.group, Run::Act(b.act)))
            .collect();
        all.extend(
            viz::ALL
                .iter()
                .map(|v| choice(format!("Visualizer: {}", v.title), v.about, "Visualizer", Run::Visual(v.name))),
        );
        all.extend(viz::PALETTES.iter().map(|c| choice(format!("Colors: {c}"), "", "Colors", Run::Colors(c))));
        all.extend(themes.into_iter().map(|t| choice(format!("Theme: {t}"), "", "Theme", Run::Theme(t))));
        let found = (0..all.len()).collect();
        Self::new(Kind::Palette { all, found })
    }

    pub fn help() -> Self {
        Self::new(Kind::Help)
    }
    pub fn visual() -> Self {
        Self::new(Kind::Visual)
    }
    pub fn settings() -> Self {
        Self::new(Kind::Settings)
    }

    pub fn menu(item: Item) -> Self {
        let mut all = vec![];
        let mut add = |label: &str, a: Act| {
            let key = BINDINGS
                .iter()
                .find(|b| b.act == a)
                .and_then(|b| b.keys.first())
                .map(|k| pretty(k))
                .unwrap_or_default();
            all.push(choice(label, key, "", Run::Act(a)));
        };
        match &item {
            Item::Track(_) => {
                add("Play from here", Act::Open);
                add("Play next", Act::PlayNext);
                add("Add to queue", Act::Enqueue);
                add("Play similar tracks", Act::Similar);
                add("Go to the album", Act::ToAlbum);
                add("Go to the artist", Act::ToArtist);
                add("Add to a playlist", Act::AddToPlaylist);
            }
            Item::Album(_) => {
                add("Open", Act::Open);
                add("Play", Act::PlayAll);
                add("Play shuffled", Act::PlayShuffled);
                add("Play next", Act::PlayNext);
                add("Add to queue", Act::Enqueue);
                add("Go to the artist", Act::ToArtist);
                add("Add to a playlist", Act::AddToPlaylist);
            }
            _ => {
                add("Open", Act::Open);
                add("Play", Act::PlayAll);
                add("Play shuffled", Act::PlayShuffled);
                add("Play next", Act::PlayNext);
                add("Add to queue", Act::Enqueue);
            }
        }
        if !matches!(item, Item::Playlist(_)) {
            add("Rate higher", Act::StarUp);
            add("Rate lower", Act::StarDown);
        }
        Self::new(Kind::Menu { item: Box::new(item), all })
    }

    pub fn list(title: &str, all: Vec<(String, String, Run)>) -> Self {
        Self::new(Kind::List {
            title: title.into(),
            all: all.into_iter().map(|(l, h, r)| choice(l, h, "", r)).collect(),
        })
    }

    pub fn themes(names: Vec<String>, was: String) -> Self {
        let sel = names.iter().position(|n| *n == was).unwrap_or(0);
        let all = names.into_iter().map(|n| choice(n.clone(), "", "", Run::Theme(n))).collect();
        let mut me = Self::new(Kind::Themes { all, was });
        me.rows.place(sel);
        me
    }

    pub fn close(&mut self) {
        self.open.set(0.0);
    }
    pub fn closing(&self) -> bool {
        self.open.to == 0.0
    }
    pub fn gone(&self) -> bool {
        self.closing() && self.open.now < 0.03
    }

    /// Where a drawer is on its way in or out.
    pub fn drawer_at(&self, area: Rect) -> Rect {
        let w = (area.width * 2 / 5).clamp(38, 52).min(area.width);
        let slide = ((1.0 - self.open.now.clamp(0.0, 1.0)) * w as f32) as u16;
        Rect::new(area.right() - w + slide, area.y, w, area.height)
    }

    pub fn is_drawer(&self) -> bool {
        matches!(self.kind, Kind::Visual | Kind::Settings)
    }

    pub fn len(&self, knobs: usize) -> usize {
        match &self.kind {
            Kind::Palette { found, .. } => found.len(),
            Kind::Menu { all, .. } | Kind::List { all, .. } | Kind::Themes { all, .. } => all.len(),
            Kind::Help => 0,
            _ => knobs,
        }
    }

    pub fn chosen(&self) -> Option<&Choice> {
        match &self.kind {
            Kind::Palette { all, found } => found.get(self.rows.sel).and_then(|i| all.get(*i)),
            Kind::Menu { all, .. } | Kind::List { all, .. } | Kind::Themes { all, .. } => all.get(self.rows.sel),
            _ => None,
        }
    }

    /// The palette's list follows what is typed.
    pub fn filter(&mut self) {
        let text = self.input.text.clone();
        if let Kind::Palette { all, found } = &mut self.kind {
            if text.trim().is_empty() {
                *found = (0..all.len()).collect();
            } else {
                let pat = Pattern::parse(&text, CaseMatching::Ignore, Normalization::Smart);
                let (mut m, mut buf) = (Matcher::new(Fuzzy::DEFAULT), vec![]);
                let mut s: Vec<(u32, usize)> = all
                    .iter()
                    .enumerate()
                    .filter_map(|(i, c)| {
                        Some((pat.score(Utf32Str::new(&format!("{} {}", c.label, c.group), &mut buf), &mut m)?, i))
                    })
                    .collect();
                s.sort_by_key(|(s, i)| (std::cmp::Reverse(*s), *i));
                *found = s.into_iter().map(|(_, i)| i).collect();
            }
            self.rows = Rows::default();
        }
    }

    pub fn knobs(&self, cfg: &Config, th: &Theme, cover: Option<&[Rgb]>) -> Vec<drawer::Knob> {
        match self.kind {
            Kind::Visual => drawer::visual(cfg, th, cover),
            Kind::Settings => drawer::app(cfg, th),
            _ => vec![],
        }
    }

    pub fn draw(&mut self, p: &mut P, cx: &mut Cx, cover: Option<&[Rgb]>) {
        cx.moving |= self.open.tick(cx.dt);
        let t = self.open.now.clamp(0.0, 1.0);
        let area = p.area();
        let th = p.th;
        if !self.is_drawer() {
            p.dim(area, t * 0.55);
        }
        p.hit(area, Hit::Outside);
        let center = |w: u16, h: u16, top: u16| {
            let (w, h) = (w.min(area.width.saturating_sub(2)), h.min(area.height.saturating_sub(2)));
            let y = area.height.checked_div(top).map_or((area.height - h) / 2, |y| y.min(area.height - h));
            // Grows into place.
            let tall = ((h as f32 * (0.55 + 0.45 * t)) as u16).max(3);
            Rect::new(area.x + (area.width - w) / 2, area.y + y + (h - tall) / 2, w, tall)
        };
        let inner = |r: Rect| Rect::new(r.x + 2, r.y + 1, r.width.saturating_sub(4), r.height.saturating_sub(2));
        if self.is_drawer() {
            let knobs = self.knobs(cx.cfg, th, cover);
            let r = self.drawer_at(area);
            let shown = r.intersection(area);
            p.within(shown, |p| {
                p.panel(r, if matches!(self.kind, Kind::Visual) { "Visualizer" } else { "Settings" });
                p.hit(shown, Hit::Nothing);
                let i = inner(r);
                let list = Rect { x: i.x - 1, y: i.y + 1, width: i.width + 2, height: i.height.saturating_sub(5) };
                self.rows.draw(p, cx, list, knobs.len(), 1, 200, true, |p, _, i, row, heat| {
                    drawer::draw(p, row, &knobs[i], heat)
                });
                let help = knobs.get(self.rows.sel).map_or("", |k| k.help);
                let y = i.bottom() as i32 - 3;
                for (n, l) in crate::gfx::wrap(help, i.width as usize).iter().take(2).enumerate() {
                    p.text(i.x as i32, y + n as i32, i.width, l, ink(th.dim).italic());
                }
                if self.hex {
                    let n = p.text(i.x as i32, y + 1, i.width, "Hex color: #", ink(th.fg));
                    p.text(i.x as i32 + n as i32, y + 1, 7, &format!("{}▏", self.input.text), ink(th.accent).bold());
                }
                p.text(i.x as i32, y + 2, i.width, "↑↓ choose   ←→ change   esc close", ink(th.faint.mix(th.dim, 0.5)));
            });
            return;
        }
        let row = |p: &mut P, c: &Choice, r: Rect, heat: f32| {
            let n = p.right(
                r.right() as i32 - 1,
                r.y as i32,
                r.width / 2,
                &c.hint,
                ink(th.faint.mix(th.dim, 0.4 + heat * 0.6)),
            );
            p.text(
                r.x as i32,
                r.y as i32,
                r.width.saturating_sub(n + 3),
                &c.label,
                ink(th.fg.mix(th.bright, heat)).bold_if(heat > 0.5),
            );
        };
        match &self.kind {
            Kind::Palette { all, found } => {
                let r = center(70, 22, 7);
                p.panel(r, "");
                p.hit(r, Hit::Nothing);
                let i = inner(r);
                p.text(i.x as i32, i.y as i32, 2, "›", ink(th.accent).bold());
                self.input.draw(p, cx, i.x as i32 + 2, i.y as i32, i.width - 2, "What would you like to do?", true);
                let list = Rect { x: i.x - 1, y: i.y + 2, width: i.width + 2, height: i.height.saturating_sub(2) };
                if found.is_empty() {
                    p.text(i.x as i32 + 2, list.y as i32, i.width, "Nothing like that", ink(th.dim));
                }
                self.rows
                    .draw(p, cx, list, found.len(), 1, 200, true, |p, _, i, r, heat| row(p, &all[found[i]], r, heat));
            }
            Kind::Menu { item, all } => {
                let r = center(46, all.len() as u16 + 8, 0);
                p.panel(r, "");
                p.hit(r, Hit::Nothing);
                let i = inner(r);
                cx.art.draw(
                    p,
                    &Cover {
                        x: i.x as i32 * 2,
                        y: (i.y as i32) * 4,
                        cols: 8,
                        rows: 4.min(i.height),
                        thumb: item.thumb().map(String::as_str),
                        title: item.title(),
                        lift: 0.0,
                        large: false,
                    },
                );
                let (x, w) = (i.x as i32 + 10, i.width.saturating_sub(10));
                p.text(x, i.y as i32, w, item.title(), ink(th.bright).bold());
                p.text(x, i.y as i32 + 1, w, &item.subtitle(), ink(th.accent));
                let id = super::pages::home::id_of(item);
                let n = match &**item {
                    Item::Track(t) => cx.l.lib.track(id).map_or(t.stars, |t| t.stars),
                    Item::Album(a) => cx.l.lib.album(id).map_or(a.stars, |a| a.stars),
                    Item::Artist(a) => cx.l.lib.artist(id).map_or(a.stars, |a| a.stars),
                    Item::Playlist(_) => -1.0,
                };
                if n >= 0.0 {
                    stars(p, x, i.y as i32 + 3, n);
                    for s in 0..5 {
                        p.hit(Rect::new((x + s) as u16, i.y + 3, 1, 1), Hit::Star(s as u8 + 1));
                    }
                }
                let list = Rect { x: i.x - 1, y: i.y + 5, width: i.width + 2, height: i.height.saturating_sub(5) };
                self.rows.draw(p, cx, list, all.len(), 1, 200, true, |p, _, i, r, heat| row(p, &all[i], r, heat));
            }
            Kind::List { title, all } => {
                let r = center(52, all.len() as u16 + 4, 0);
                p.panel(r, title);
                p.hit(r, Hit::Nothing);
                let i = inner(r);
                self.rows.draw(
                    p,
                    cx,
                    Rect { x: i.x - 1, y: i.y + 1, width: i.width + 2, height: i.height.saturating_sub(1) },
                    all.len(),
                    1,
                    200,
                    true,
                    |p, _, i, r, heat| row(p, &all[i], r, heat),
                );
            }
            Kind::Themes { all, .. } => {
                let r = center(44, (all.len() as u16 + 4).min(26), 0);
                p.panel(r, "Theme");
                p.hit(r, Hit::Nothing);
                let i = inner(r);
                self.rows.draw(
                    p,
                    cx,
                    Rect { x: i.x - 1, y: i.y + 1, width: i.width + 2, height: i.height.saturating_sub(1) },
                    all.len(),
                    1,
                    200,
                    true,
                    |p, _, i, r, heat| {
                        let c = &all[i];
                        row(p, c, r, heat);
                        if let Some(t) = swatch(&c.label) {
                            let x = r.right() - 13;
                            p.shade(Rect::new(x, r.y, 12, 1), |_, _| (t.bg, 1.0));
                            for (k, col) in [t.accent, t.red, t.yellow, t.green, t.cyan, t.magenta].iter().enumerate() {
                                p.text(x as i32 + k as i32 * 2, r.y as i32, 2, " ●", ink(*col));
                            }
                        }
                    },
                );
            }
            Kind::Help => {
                let mut groups: Vec<(&str, Vec<(String, &str)>)> = vec![];
                for b in BINDINGS.iter().filter(|b| !b.keys.is_empty()) {
                    let keys = b.keys.iter().map(|k| pretty(k)).collect::<Vec<_>>().join(" ");
                    match groups.iter_mut().find(|g| g.0 == b.group) {
                        Some(g) => g.1.push((keys, b.name)),
                        None => groups.push((b.group, vec![(keys, b.name)])),
                    }
                }
                const WIDE: u16 = 39;
                let most = (area.width.saturating_sub(4) / WIDE).clamp(1, 3);
                // Where every group goes when a column holds `tall` lines.
                let lay = |tall: usize| {
                    let (mut x, mut y, mut used, mut out) = (0u16, 0usize, 0, vec![]);
                    for (_, keys) in &groups {
                        if y > 0 && y + keys.len() + 1 > tall {
                            x += 1;
                            y = 0;
                        }
                        out.push((x, y));
                        y += keys.len() + 1;
                        used = used.max(y);
                        y += 1;
                    }
                    (out, x + 1, used)
                };
                let room = area.height.saturating_sub(6) as usize;
                let tall = (8..room).find(|t| lay(*t).1 <= most).unwrap_or(room);
                let (places, columns, used) = lay(tall);
                let r = center(columns.min(most) * WIDE + 3, used as u16 + 4, 0);
                p.panel(r, "Keys");
                p.hit(r, Hit::Outside);
                let i = inner(r);
                p.within(i, |p| {
                    for ((name, keys), (col, y)) in groups.iter().zip(places) {
                        let (x, y) = (i.x as i32 + (col * WIDE) as i32, i.y as i32 + 1 + y as i32);
                        p.text(x, y, 34, name, ink(th.accent).bold());
                        for (n, (k, what)) in keys.iter().enumerate() {
                            p.text(x, y + 1 + n as i32, 12, k, ink(th.bright).bold());
                            p.text(x + 13, y + 1 + n as i32, WIDE - 14, what, ink(th.dim));
                        }
                    }
                });
            }
            _ => {}
        }
    }
}

/// Themes are parsed once; the list is drawn many times.
fn swatch(name: &str) -> Option<Theme> {
    use std::cell::RefCell;
    use std::collections::HashMap;
    thread_local!(static SEEN: RefCell<HashMap<String, Option<Theme>>> = RefCell::default());
    SEEN.with(|s| {
        s.borrow_mut()
            .entry(name.to_string())
            .or_insert_with(|| crate::theme::builtin::get(name).or_else(|| crate::theme::omarchy::named(name)))
            .clone()
    })
}
