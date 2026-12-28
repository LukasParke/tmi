//! One line of text.

use crate::gfx::ink;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::Rect;
use unicode_segmentation::UnicodeSegmentation;
use unicode_width::UnicodeWidthStr;

#[derive(Default, Clone, Debug)]
pub struct Input {
    pub text: String,
    /// In bytes, always between letters.
    at: usize,
}

impl Input {
    pub fn set(&mut self, s: &str) {
        self.text = s.to_string();
        self.at = s.len();
    }

    pub fn before(&self) -> &str {
        &self.text[..self.at]
    }

    pub fn insert(&mut self, s: &str) {
        let s: String = s.chars().filter(|c| !c.is_control()).collect();
        self.text.insert_str(self.at, &s);
        self.at += s.len();
    }

    /// The text, or a hint while there is none, with a cursor that breathes.
    pub fn draw(&self, p: &mut super::P, cx: &mut super::Cx, x: i32, y: i32, w: u16, hint: &str, writing: bool) {
        let th = p.th;
        if self.text.is_empty() {
            p.text(x + 2, y, w.saturating_sub(2), hint, ink(th.dim).italic());
        } else {
            p.text(x, y, w, &self.text, ink(th.bright).bold());
        }
        if writing {
            let beat = 0.55 + 0.45 * (cx.idle * 4.5).cos();
            let cur = x + self.before().width() as i32;
            p.shade(Rect::new(cur.max(0) as u16, y as u16, 1, 1), |_, _| (th.accent, beat));
            cx.moving_soon();
        }
    }

    /// Returns `None` for keys that aren't about text, else whether it changed.
    pub fn key(&mut self, k: &KeyEvent) -> Option<bool> {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        let left = |me: &Self| me.before().grapheme_indices(true).next_back().map_or(0, |g| g.0);
        let word = |me: &Self| {
            let t = me.before().trim_end();
            t.rfind(char::is_whitespace).map_or(0, |i| i + 1)
        };
        match k.code {
            KeyCode::Char('u') if ctrl => {
                self.text.drain(..self.at);
                self.at = 0;
            }
            KeyCode::Char('w') if ctrl => {
                let from = word(self);
                self.text.drain(from..self.at);
                self.at = from;
            }
            KeyCode::Char('a') if ctrl => {
                self.at = 0;
                return Some(false);
            }
            KeyCode::Char('e') if ctrl => {
                self.at = self.text.len();
                return Some(false);
            }
            KeyCode::Char(c) if !ctrl && !k.modifiers.contains(KeyModifiers::ALT) => self.insert(&c.to_string()),
            KeyCode::Backspace => {
                if self.at == 0 {
                    return Some(false);
                }
                let from = if k.modifiers.contains(KeyModifiers::ALT) { word(self) } else { left(self) };
                self.text.drain(from..self.at);
                self.at = from;
            }
            KeyCode::Delete => {
                let to = self.text[self.at..].graphemes(true).next().map_or(0, str::len);
                self.text.drain(self.at..self.at + to);
            }
            KeyCode::Left => {
                self.at = left(self);
                return Some(false);
            }
            KeyCode::Right => {
                self.at += self.text[self.at..].graphemes(true).next().map_or(0, str::len);
                return Some(false);
            }
            _ => return None,
        }
        Some(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_by_letter_and_word() {
        let mut i = Input::default();
        i.insert("bjørk é live");
        let press = |i: &mut Input, c, m| i.key(&KeyEvent::new(c, m));
        press(&mut i, KeyCode::Char('w'), KeyModifiers::CONTROL);
        assert_eq!(i.text, "bjørk é ");
        press(&mut i, KeyCode::Backspace, KeyModifiers::NONE);
        press(&mut i, KeyCode::Backspace, KeyModifiers::NONE);
        press(&mut i, KeyCode::Left, KeyModifiers::NONE);
        press(&mut i, KeyCode::Left, KeyModifiers::NONE);
        press(&mut i, KeyCode::Char('!'), KeyModifiers::NONE);
        assert_eq!(i.text, "bjør!k ");
        assert_eq!(press(&mut i, KeyCode::Enter, KeyModifiers::NONE), None);
    }
}
