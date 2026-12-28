//! The first thing somebody sees: a code to type, or an address.

use super::input::Input;
use super::widgets::title;
use super::{Cx, Hit, P};
use crate::color::Rgb;
use crate::gfx::canvas::Canvas;
use crate::gfx::{font, ink};
use crate::plex::Plex;
use crate::plex::auth::{self, Pin, Server};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use std::sync::Arc;
use std::time::Duration;

pub enum News {
    Code(Pin),
    Servers(Vec<Server>),
    /// Signed in: the connection, its name and its token.
    Ready(Box<Plex>, String, String),
    Failed(String),
}

enum Step {
    Waiting(&'static str),
    Code(Pin, Option<qrcode::QrCode>),
    Servers(Vec<Server>),
    Manual,
}

pub struct Login {
    step: Step,
    error: Option<String>,
    sel: usize,
    address: Input,
    token: Input,
    on_token: bool,
    client_id: String,
    rt: tokio::runtime::Handle,
    send: Arc<dyn Fn(News) + Send + Sync>,
    task: Option<tokio::task::JoinHandle<()>>,
}

pub enum Said {
    Nothing,
    Quit,
}

impl Login {
    pub fn new(
        client_id: String,
        address: &str,
        rt: tokio::runtime::Handle,
        send: Arc<dyn Fn(News) + Send + Sync>,
    ) -> Self {
        let mut me = Self {
            step: Step::Waiting(""),
            error: None,
            sel: 0,
            address: Input::default(),
            token: Input::default(),
            on_token: false,
            client_id,
            rt,
            send,
            task: None,
        };
        me.address.set(if address.is_empty() { "http://" } else { address });
        me.ask();
        me
    }

    fn run(&mut self, f: impl Future<Output = ()> + Send + 'static) {
        if let Some(t) = self.task.replace(self.rt.spawn(f)) {
            t.abort();
        }
    }

    /// Get a code from plex.tv and wait until somebody has typed it in.
    fn ask(&mut self) {
        self.step = Step::Waiting("Asking plex.tv for a code");
        let (id, send) = (self.client_id.clone(), self.send.clone());
        self.run(async move {
            let pin = match auth::new_pin(&id).await {
                Ok(p) => p,
                Err(e) => return send(News::Failed(format!("{e:#}"))),
            };
            send(News::Code(pin.clone()));
            // Codes last a quarter of an hour.
            for _ in 0..430 {
                tokio::time::sleep(Duration::from_secs(2)).await;
                if let Ok(Some(token)) = auth::check_pin(&pin, &id).await {
                    return match auth::servers(&token, &id).await {
                        Ok(s) if s.is_empty() => send(News::Failed("This account has no Plex server".into())),
                        Ok(s) => send(News::Servers(s)),
                        Err(e) => send(News::Failed(format!("{e:#}"))),
                    };
                }
            }
            send(News::Failed("The code ran out. Press r for a new one".into()));
        });
    }

    fn reach(&mut self, s: Server) {
        self.step = Step::Waiting("Looking for the server");
        let (id, send) = (self.client_id.clone(), self.send.clone());
        self.run(async move {
            match auth::reach(&s, &id).await {
                Ok((p, name)) => send(News::Ready(Box::new(p), name, s.token)),
                Err(e) => send(News::Failed(format!("{e:#}"))),
            }
        });
    }

    fn manual(&mut self) {
        let mut base = self.address.text.trim().trim_end_matches('/').to_string();
        if !base.contains("://") {
            base = format!("http://{base}");
        }
        let token = self.token.text.trim().to_string();
        self.step = Step::Waiting("Connecting");
        let (id, send) = (self.client_id.clone(), self.send.clone());
        self.run(async move {
            let limit = Duration::from_secs(12);
            let slow = Err(anyhow::anyhow!("Nothing answers at {base}"));
            match tokio::time::timeout(limit, Plex::connect(&base, &token, &id)).await.unwrap_or(slow) {
                Ok((p, name)) => send(News::Ready(Box::new(p), name, token)),
                Err(e) => send(News::Failed(format!("{e:#}"))),
            }
        });
    }

    pub fn news(&mut self, n: News) {
        match n {
            News::Code(pin) => {
                let qr = qrcode::QrCode::with_error_correction_level(pin.url().as_bytes(), qrcode::EcLevel::L).ok();
                self.step = Step::Code(pin, qr);
            }
            News::Servers(mut s) => {
                self.sel = 0;
                if s.len() == 1 {
                    self.reach(s.remove(0));
                } else {
                    self.step = Step::Servers(s);
                }
            }
            News::Failed(e) => {
                self.error = Some(e);
                if !matches!(self.step, Step::Manual) {
                    self.step = Step::Manual;
                }
            }
            News::Ready(..) => {}
        }
    }

    pub fn paste(&mut self, s: &str) {
        if matches!(self.step, Step::Manual) {
            if self.on_token { self.token.insert(s.trim()) } else { self.address.insert(s.trim()) }
        }
    }

    pub fn key(&mut self, k: &KeyEvent) -> Said {
        if k.modifiers.contains(KeyModifiers::CONTROL) && k.code == KeyCode::Char('c') {
            return Said::Quit;
        }
        match &self.step {
            Step::Manual => match k.code {
                KeyCode::Esc => {
                    self.error = None;
                    self.ask();
                }
                KeyCode::Tab | KeyCode::BackTab | KeyCode::Up | KeyCode::Down => self.on_token = !self.on_token,
                KeyCode::Enter if !self.on_token => self.on_token = true,
                KeyCode::Enter => {
                    self.error = None;
                    self.manual();
                }
                _ => {
                    let _ = if self.on_token { self.token.key(k) } else { self.address.key(k) };
                }
            },
            Step::Servers(s) => match k.code {
                KeyCode::Up | KeyCode::Char('k') => self.sel = self.sel.saturating_sub(1),
                KeyCode::Down | KeyCode::Char('j') => self.sel = (self.sel + 1).min(s.len() - 1),
                KeyCode::Enter => {
                    let s = s[self.sel].clone();
                    self.reach(s);
                }
                KeyCode::Esc | KeyCode::Char('q') => return Said::Quit,
                _ => {}
            },
            _ => match k.code {
                KeyCode::Char('m') => {
                    if let Some(t) = self.task.take() {
                        t.abort();
                    }
                    self.step = Step::Manual;
                }
                KeyCode::Char('r') => self.ask(),
                KeyCode::Esc | KeyCode::Char('q') => return Said::Quit,
                _ => {}
            },
        }
        Said::Nothing
    }

    pub fn draw(&mut self, p: &mut P, cx: &mut Cx) {
        let th = p.th;
        let area = p.area();
        // The lights behind never rest, and pictures need a calm background.
        cx.art.still = false;
        cx.visual_as(p, area, "aurora", 0.8);
        let tall = area.height >= 26;
        let w = 76.min(area.width.saturating_sub(4));
        let x = area.x + (area.width - w) / 2;
        let h = if tall { 23 } else { 15 }.min(area.height);
        let mut y = area.y + (area.height - h) / 2;
        if area.height >= h + 4 {
            p.panel(Rect::new(x.saturating_sub(2), y - 1, w + 4, h + 2), "");
        }
        let g = th.sweep();
        if tall && area.width >= 40 {
            let mut cv = Canvas::new(w, 8);
            let size = 34.0;
            cv.tall = p.ratio * 0.5;
            let wide = font::width("tmi", size, cv.tall);
            let left = (cv.w as f32 - wide) * 0.5;
            font::draw(&mut cv, "tmi", left, 28.0, size, p.pixels, |px| g.at((px - left) / wide));
            cv.bloom(0.7, 2);
            cv.draw(p.buf, Rect::new(x, y, w, 8), p.pixels, th.bg, 1.0);
            y += 8;
        } else {
            p.center(Rect::new(x, y, w, 1), y as i32, "tmi", ink(th.accent).bold());
            y += 2;
        }
        let r = Rect::new(x, y, w, 12);
        match &self.step {
            Step::Waiting(what) => {
                let dots = ".".repeat((cx.time * 3.0) as usize % 4);
                p.center(r, y as i32 + 2, &format!("{what}{dots:<3}"), ink(th.fg));
            }
            Step::Code(pin, qr) => {
                let side = qr.as_ref().map_or(0, |q| q.width() as u16 + 2);
                let qr_w = if w >= side + 40 { side } else { 0 };
                let tx = x + if qr_w > 0 { qr_w + 5 } else { 2 };
                if qr_w > 0
                    && let Some(q) = qr
                {
                    draw_qr(p, q, x + 2, y);
                }
                let room = w - (tx - x);
                p.text(tx as i32, y as i32, room, "Sign in to Plex", ink(th.bright).bold());
                p.text(tx as i32, y as i32 + 2, room, "Open plex.tv/link and enter", ink(th.dim));
                let code: String = pin.code.chars().flat_map(|c| [c.to_ascii_uppercase(), ' ']).collect();
                title(p, cx.art, tx, y + 3, room, 5, code.trim_end(), &g);
                let note = if qr_w > 0 { "or scan the code with your phone" } else { "" };
                p.text(tx as i32, y as i32 + 9, room, note, ink(th.dim));
                p.text(
                    tx as i32,
                    y as i32 + 11,
                    room,
                    "m  enter an address and token instead",
                    ink(th.faint.mix(th.dim, 0.5)),
                );
            }
            Step::Servers(s) => {
                p.center(r, y as i32, "Which server?", ink(th.bright).bold());
                for (i, s) in s.iter().enumerate().take(9) {
                    let row = Rect::new(x + w / 5, y + 2 + i as u16, w * 3 / 5, 1);
                    p.highlight(row, if i == self.sel { 1.0 } else { 0.0 }, true);
                    p.text(row.x as i32 + 2, row.y as i32, row.width - 4, &s.name, ink(th.fg).bold_if(i == self.sel));
                    let who = if s.owned { "yours".to_string() } else { s.owner.clone() };
                    p.right(row.right() as i32 - 1, row.y as i32, 20, &who, ink(th.dim));
                    p.hit(row, Hit::Spot(0, i));
                }
            }
            Step::Manual => {
                p.center(r, y as i32, "Connect to a Plex server", ink(th.bright).bold());
                let stars = "•".repeat(self.token.text.chars().count().min(48));
                for (i, (name, text)) in
                    [("Address", self.address.text.as_str()), ("Token", stars.as_str())].iter().enumerate()
                {
                    let on = self.on_token == (i == 1);
                    let row = Rect::new(x + 4, y + 2 + i as u16 * 2, w - 8, 1);
                    p.shade(row, |_, _| (th.accent, if on { 0.20 } else { 0.07 }));
                    p.text(row.x as i32 + 1, row.y as i32, 9, name, ink(if on { th.accent } else { th.dim }));
                    p.text(
                        row.x as i32 + 11,
                        row.y as i32,
                        row.width - 12,
                        &format!("{text}{}", if on { "▏" } else { "" }),
                        ink(th.bright),
                    );
                }
                p.center(
                    r,
                    y as i32 + if self.error.is_some() { 9 } else { 7 },
                    "⏎ connect   esc sign in with a code instead",
                    ink(th.dim),
                );
            }
        }
        if let Some(e) = &self.error {
            for (i, l) in crate::gfx::wrap(e, w as usize).iter().take(2).enumerate() {
                p.center(r, y as i32 + 6 + i as i32, l, ink(th.red));
            }
        }
    }
}

impl Drop for Login {
    fn drop(&mut self) {
        if let Some(t) = self.task.take() {
            t.abort();
        }
    }
}

/// Dark on light whatever the theme: that is what cameras expect.
fn draw_qr(p: &mut P, q: &qrcode::QrCode, x: u16, y: u16) {
    let n = q.width() as i32;
    let on = |cx: i32, cy: i32| {
        cx >= 0 && cy >= 0 && cx < n && cy < n && q[(cx as usize, cy as usize)] == qrcode::Color::Dark
    };
    let (light, dark) = (Rgb::hex(0xf4f4f6), Rgb::hex(0x101014));
    for cy in 0..(n + 3) / 2 {
        for cx in 0..n + 2 {
            let (a, b) = (on(cx - 1, cy * 2 - 1), on(cx - 1, cy * 2));
            let pick = |d: bool| if d { dark } else { light };
            let at = (x + cx as u16, y + cy as u16);
            if p.area().contains(at.into()) {
                let cell = &mut p.buf[at];
                cell.set_char('▀');
                cell.fg = pick(a).into();
                cell.bg = pick(b).into();
            }
        }
    }
}
