use super::record::dancing;
use super::{Do, Page, select};
use crate::gfx::art::Cover;
use crate::gfx::ink;
use crate::plex::model::Item;
use crate::ui::act::Act;
use crate::ui::widgets::{Rows, clock, count, long_time, stars};
use crate::ui::{Cx, Edit, Look, P};
use ratatui::layout::Rect;

#[derive(Default)]
pub struct Queue {
    rows: Rows,
    at: Option<u64>,
}

impl Page for Queue {
    fn draw(&mut self, p: &mut P, cx: &mut Cx, r: Rect) {
        let th = p.th;
        let d = cx.l.deck;
        if d.queue.is_empty() {
            let y = (r.y + r.height / 2) as i32;
            p.center(r, y - 1, "Nothing is queued", ink(th.fg).bold());
            p.center(r, y, "Press ⏎ on an album or track to play it, or a to add it here", ink(th.dim));
            return;
        }
        // Follow the music when it moves on, but not while somebody looks around.
        let now = d.queue.get(d.at).map(|e| e.id);
        if self.at != now {
            let was = self.at.and_then(|id| d.queue.iter().position(|e| e.id == id));
            if self.at.is_none() || was == Some(self.rows.sel) {
                if self.at.is_none() { self.rows.place(d.at) } else { self.rows.go(d.at) }
            }
            self.at = now;
        }
        cx.ambient = d.queue.get(self.rows.sel).and_then(|e| e.track.thumb.clone());
        let left: u64 = d.queue.iter().skip(d.at + 1).map(|e| e.track.ms).sum::<u64>()
            + ((d.duration() - d.position()).max(0.0) * 1000.0) as u64;
        p.text(
            r.x as i32 + 3,
            r.y as i32,
            40,
            &format!("{} of {}", d.at + 1, count(d.queue.len(), "track", "tracks")),
            ink(th.bright).bold(),
        );
        p.right(r.right() as i32 - 2, r.y as i32, 40, &format!("{} left", long_time(left)), ink(th.dim));
        let list =
            Rect { x: r.x + 1, y: r.y + 2, width: r.width.saturating_sub(2), height: r.height.saturating_sub(2) };
        self.rows.draw(p, cx, list, d.queue.len(), 3, 0, true, |p, cx, i, row, heat| {
            let t = &d.queue[i].track;
            let (live, past) = (i == d.at, i < d.at);
            p.faded(if past { 0.5 + heat * 0.5 } else { 1.0 }, |p| {
                let (x, y) = (row.x as i32, row.y as i32);
                cx.art.draw(
                    p,
                    &Cover {
                        x: (x + 1) * 2,
                        y: y * 4,
                        cols: p.cols(2),
                        rows: 2.min(row.height),
                        thumb: t.thumb.as_deref(),
                        title: &t.album,
                        lift: heat,
                        large: false,
                    },
                );
                let right = row.right() as i32 - 1;
                p.right(right, y, 8, &clock(t.ms as f64 / 1000.0), ink(th.dim));
                if t.stars > 0.0 && row.width > 60 {
                    stars(p, right - 14, y, t.stars);
                }
                let (tx, w) = (x + 3 + p.cols(2) as i32, (row.width as i32 - 24).max(8) as u16);
                let mut used = 0;
                if live {
                    dancing(p, cx, tx, y);
                    used = 4;
                }
                p.text(
                    tx + used,
                    y,
                    w - used as u16,
                    &t.title,
                    ink(if live { th.accent } else { th.fg.mix(th.bright, heat) }).bold_if(live || heat > 0.5),
                );
                p.text(tx, y + 1, w, &format!("{}  ·  {}", t.artist, t.album), ink(th.dim));
            });
        });
    }

    fn act(&mut self, a: Act, l: &Look) -> Do {
        let n = l.deck.queue.len();
        let i = self.rows.sel;
        match a {
            Act::Open if n > 0 => l.edits.borrow_mut().push(Edit::Jump(i)),
            Act::Remove if n > 0 => l.edits.borrow_mut().push(Edit::Remove(i)),
            Act::MoveUp if i > 0 => {
                l.edits.borrow_mut().push(Edit::Shift(i, -1));
                self.rows.go(i - 1);
            }
            Act::MoveDown if i + 1 < n => {
                l.edits.borrow_mut().push(Edit::Shift(i, 1));
                self.rows.go(i + 1);
            }
            _ if self.rows.act(a, n) => {}
            _ => return Do::No,
        }
        Do::Done
    }

    fn subject(&self, l: &Look) -> Option<Item> {
        l.deck.queue.get(self.rows.sel).map(|e| Item::Track((*e.track).clone()))
    }

    fn click(&mut self, _: u8, i: usize) -> bool {
        select(&mut self.rows.sel, i)
    }

    fn wheel(&mut self, by: i32, _: Option<u8>, l: &Look) {
        self.rows.wheel(by, l.deck.queue.len());
    }
}
