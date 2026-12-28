use super::{Do, Page};
use crate::anim::{Fade, Glide, smooth};
use crate::color::Gradient;
use crate::gfx::art::Cover;
use crate::gfx::{ink, wrap};
use crate::plex::model::Item;
use crate::ui::act::Act;
use crate::ui::dock::{controls, status, waveform};
use crate::ui::widgets::{clock, stars, title};
use crate::ui::{Cx, Hit, Look, P};
use ratatui::layout::Rect;
use ratatui::style::Modifier;

pub struct Playing {
    fade: Fade,
    shown: u64,
    scroll: Glide,
    /// Somebody scrolls the lyrics by hand.
    by_hand: f32,
    pub lyrics: bool,
}

impl Default for Playing {
    fn default() -> Self {
        Self { fade: Fade::done(0.6), shown: 0, scroll: Glide::new(0.0, 0.42), by_hand: 0.0, lyrics: true }
    }
}

impl Page for Playing {
    fn draw(&mut self, p: &mut P, cx: &mut Cx, r: Rect) {
        let th = p.th;
        let d = cx.l.deck;
        let Some(t) = d.track().cloned() else {
            let y = (r.y + r.height / 2) as i32;
            p.center(r, y - 1, "Silence", ink(th.fg).bold());
            p.center(r, y, "Play something and it takes the stage here", ink(th.dim));
            return;
        };
        if self.shown != t.id {
            self.shown = t.id;
            self.fade.restart();
            self.scroll.jump(0.0);
            self.by_hand = 0.0;
        }
        cx.moving |= self.fade.tick(cx.dt);
        cx.ambient = t.thumb.clone();
        let a = 0.2 + self.fade.eased() * 0.8;

        // From the bottom up: transport, waveform, then the stage.
        let foot = if r.height >= 24 { 6 } else { 4 };
        let stage = Rect { height: r.height.saturating_sub(foot + 1), ..r };
        let base = r.bottom() - foot;
        let (l, right) = (r.x as i32 + 3, r.right() as i32 - 3);
        let wave_h = foot - 2;
        let (now, all) = (clock(d.position()), clock(d.duration()));
        let n = now.len().max(all.len()) as u16;
        p.right(l + n as i32, (base + wave_h / 2) as i32, n, &now, ink(th.bright).bold());
        p.right(right, (base + wave_h / 2) as i32, n, &all, ink(th.dim));
        waveform(p, cx, Rect::new(l as u16 + n + 2, base, (right - l) as u16 - n * 2 - 4, wave_h));
        let y = r.bottom() as i32 - 1;
        controls(p, cx, r.x as i32 + (r.width as i32 - 12) / 2, y);
        status(p, cx, right, y, true);
        if let Some(next) = d.queue.get(d.at + 1)
            && r.width > 110
        {
            let used = p.text(l, y, 6, "Next  ", ink(th.faint.mix(th.dim, 0.5)));
            p.text(
                l + used as i32 + 1,
                y,
                r.width / 2 - 24,
                &format!("{}  ·  {}", next.track.title, next.track.artist),
                ink(th.dim),
            );
        }

        let lyrics = cx.lyrics.filter(|l| self.lyrics && !l.lines.is_empty());
        let wide = stage.width >= 88 && stage.height >= 14;
        if !wide {
            // Cover on top, or beside the title when there is no height.
            let rows = stage.height.saturating_sub(5).min(p.rows(stage.width - 4)).min(20);
            let cols = p.cols(rows);
            cx.art.draw(
                p,
                &Cover {
                    x: (stage.x as i32 + (stage.width as i32 - cols as i32) / 2) * 2,
                    y: stage.y as i32 * 4,
                    cols,
                    rows,
                    thumb: t.thumb.as_deref(),
                    title: &t.album,
                    lift: 0.0,
                    large: true,
                },
            );
            let y = (stage.y + rows + 1) as i32;
            p.center(stage, y, &t.title, ink(th.bright).bold());
            p.center(stage, y + 1, &format!("{}  ·  {}", t.artist, t.album), ink(th.accent));
            return;
        }
        let rows = stage.height.saturating_sub(2).min(p.rows(stage.width * 42 / 100)).min(34);
        let cols = p.cols(rows);
        let cy = stage.y + (stage.height - rows) / 2;
        let cxl = stage.x + 3;
        cx.art.draw(
            p,
            &Cover {
                x: cxl as i32 * 2,
                y: cy as i32 * 4,
                cols,
                rows,
                thumb: t.thumb.as_deref(),
                title: &t.album,
                lift: 0.0,
                large: true,
            },
        );
        p.hit(Rect::new(cxl, cy, cols, rows), Hit::Act(Act::ToPlaying));
        let (tx, w) = (cxl + cols + 5, stage.right().saturating_sub(cxl + cols + 8));
        let big = if stage.height >= 26 { 5 } else { 4 };
        let g = Gradient::new(&[th.bright, th.bright.blend(th.accent, 0.55)]);
        let slide = ((1.0 - self.fade.eased()) * 4.0).round() as u16;
        let mut y = cy;
        p.faded(a, |p| {
            y += title(p, cx.art, tx + slide, y, w - slide.min(w), big, &t.title, &g);
            let n = p.text((tx + slide) as i32, y as i32, w, &t.artist, ink(th.accent).bold());
            let year =
                cx.l.lib
                    .album(t.album_id)
                    .and_then(|a| a.year)
                    .or(t.year)
                    .map(|y| format!("  ·  {y}"))
                    .unwrap_or_default();
            p.text(
                (tx + slide + n) as i32,
                y as i32,
                w.saturating_sub(n),
                &format!("  ·  {}{year}", t.album),
                ink(th.dim),
            );
            y += 1;
            if t.stars > 0.0 {
                stars(p, (tx + slide) as i32, y as i32, t.stars);
            }
        });
        y += 2;
        let rest = Rect::new(tx, y, w, (cy + rows).max(stage.bottom() - 1).saturating_sub(y));
        let Some(ly) = lyrics else {
            cx.visual(p, rest, false);
            return;
        };
        self.sing(p, cx, rest, ly);
    }

    fn act(&mut self, a: Act, l: &Look) -> Do {
        match a {
            Act::Lyrics => self.lyrics = !self.lyrics,
            Act::Up | Act::Down | Act::PageUp | Act::PageDown => {
                let by = match a {
                    Act::Up => -1,
                    Act::Down => 1,
                    Act::PageUp => -6,
                    _ => 6,
                };
                self.wheel(by, None, l);
            }
            Act::Open => return Do::Also(Act::ToPlaying),
            Act::Left => return Do::Also(Act::Rewind),
            Act::Right => return Do::Also(Act::Forward),
            _ => return Do::No,
        }
        Do::Done
    }

    fn subject(&self, l: &Look) -> Option<Item> {
        l.deck.track().map(|t| Item::Track((**t).clone()))
    }

    fn click(&mut self, _: u8, _: usize) -> bool {
        false
    }

    fn wheel(&mut self, by: i32, _: Option<u8>, _: &Look) {
        self.by_hand = 4.0;
        self.scroll.set((self.scroll.to + by as f32 * 2.0).max(0.0));
    }
}

impl Playing {
    /// The words, with the line being sung in the light.
    fn sing(&mut self, p: &mut P, cx: &mut Cx, r: Rect, ly: &crate::library::Lyrics) {
        let th = p.th;
        let at = cx.l.deck.position() + 0.15;
        let now = ly.at(at);
        // Long lines wrap, and every row knows which line it belongs to.
        let mut rows: Vec<(usize, String)> = vec![];
        let mut starts = vec![];
        for (i, (_, s)) in ly.lines.iter().enumerate() {
            starts.push(rows.len());
            if s.is_empty() {
                rows.push((i, "♪".into()));
            } else {
                rows.extend(wrap(s, r.width as usize).into_iter().map(|l| (i, l)));
            }
            if ly.timed {
                rows.push((usize::MAX, String::new()));
            }
        }
        self.by_hand = (self.by_hand - cx.dt).max(0.0);
        let most = rows.len() as f32;
        if self.by_hand <= 0.0 && ly.timed {
            let mid = r.height as f32 * 0.38;
            self.scroll.set(now.map_or(0.0, |i| (starts[i] as f32 - mid).max(0.0)));
        }
        self.scroll.set(self.scroll.to.clamp(0.0, (most - 3.0).max(0.0)));
        cx.moving |= self.scroll.tick(cx.dt);
        let off = self.scroll.now;
        let g = Gradient::new(&[th.bright, th.accent]);
        for k in 0..r.height {
            let i = k as f32 + off.round();
            let Some((line, s)) = rows.get(i as usize) else { break };
            if *line == usize::MAX {
                continue;
            }
            // Softer towards the edges.
            let edge = smooth(0.0, 3.0, k as f32 + 1.0) * smooth(0.0, 4.0, (r.height - k) as f32);
            let y = (r.y + k) as i32;
            let on = now == Some(*line);
            if on {
                // The light arrives with the line.
                let t = smooth(0.0, 0.35, (at - ly.lines[*line].0) as f32);
                if t < 1.0 {
                    cx.moving = true;
                }
                p.rich(r.x as i32, y, r.width, s, Modifier::BOLD, &g.lerp(&Gradient::new(&[th.dim]), 1.0 - t));
            } else {
                let far = now.map_or(0.5, |n| ((*line as f32 - n as f32).abs() / 7.0).min(1.0));
                let c = if ly.timed { th.dim.mix(th.faint, far * 0.8) } else { th.fg };
                p.faded(edge.max(0.15), |p| p.text(r.x as i32, y, r.width, s, ink(c)));
                if ly.timed {
                    p.hit(Rect::new(r.x, y as u16, r.width, 1), Hit::Time(ly.lines[*line].0));
                }
            }
        }
    }
}
