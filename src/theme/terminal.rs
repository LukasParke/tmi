//! Ask the terminal for its own colours and name (OSC 10, 11 and 4, XTVERSION).
//! Works in Ghostty, kitty, foot, Alacritty, WezTerm, iTerm2 and Terminal.app.

use super::{Base, Theme};
use crate::color::{Rgb, rgb};
use std::time::{Duration, Instant};

#[derive(Default, Debug, Clone)]
pub struct Reply {
    pub fg: Option<Rgb>,
    pub bg: Option<Rgb>,
    pub ansi: [Option<Rgb>; 16],
    /// Such as `foot(1.28.0)` or `ghostty 1.3.0`.
    pub version: Option<String>,
}

pub fn query() -> Option<Theme> {
    theme(&ask()?)
}

fn theme(r: &Reply) -> Option<Theme> {
    let (bg, fg) = (r.bg?, r.fg?);
    let fallback = super::builtin::get(if bg.oklab()[0] < 0.6 { "tokyo-night" } else { "catppuccin-latte" })?;
    let pick = |i: usize, f: Rgb| r.ansi[i].or(r.ansi[i + 8]).unwrap_or(f);
    Some(Theme::derive(Base {
        name: "terminal".into(),
        bg,
        fg,
        accent: None,
        selection: None,
        ansi: [
            pick(1, fallback.red),
            pick(2, fallback.green),
            pick(3, fallback.yellow),
            pick(4, fallback.blue),
            pick(5, fallback.magenta),
            pick(6, fallback.cyan),
        ],
        orange: None,
    }))
}

/// Needs raw mode, and nobody else reading the terminal at the same time.
pub fn ask() -> Option<Reply> {
    let mut q = String::from("\x1b]10;?\x1b\\\x1b]11;?\x1b\\");
    for i in 1..=14 {
        q.push_str(&format!("\x1b]4;{i};?\x1b\\"));
    }
    // Every terminal answers the last question, so its reply marks the end.
    q.push_str("\x1b[>q\x1b[c");
    let raw = exchange(&q, Duration::from_millis(400))?;
    let mut r = parse(&raw);
    if std::env::var_os("TMUX").is_some() {
        r.version = outside_tmux().or(r.version);
    }
    Some(r)
}

/// The terminal that tmux runs in, since that one draws the characters.
fn outside_tmux() -> Option<String> {
    let out = std::process::Command::new("tmux").args(["display-message", "-p", "#{client_termtype}"]).output().ok()?;
    let name = String::from_utf8(out.stdout).ok()?.trim().to_string();
    (!name.is_empty()).then_some(name)
}

#[cfg(unix)]
fn exchange(query: &str, patience: Duration) -> Option<Vec<u8>> {
    use std::io::{Read, Write};
    use std::os::fd::AsRawFd;
    let mut tty = std::fs::OpenOptions::new().read(true).write(true).open("/dev/tty").ok()?;
    tty.write_all(query.as_bytes()).ok()?;
    tty.flush().ok()?;
    let (start, mut out, mut buf) = (Instant::now(), Vec::new(), [0u8; 1024]);
    while let Some(left) = patience.checked_sub(start.elapsed()) {
        if !readable(tty.as_raw_fd(), left) {
            break;
        }
        let n = tty.read(&mut buf).ok()?;
        out.extend_from_slice(&buf[..n]);
        if ends_with_attributes(&out) {
            break;
        }
    }
    (!out.is_empty()).then_some(out)
}

/// Wait for something to read. Not with `poll`: on macOS it can't watch /dev/tty and returns at once.
#[cfg(unix)]
fn readable(fd: std::os::fd::RawFd, patience: Duration) -> bool {
    if !(0..libc::FD_SETSIZE as i32).contains(&fd) {
        return false;
    }
    let mut time = libc::timeval { tv_sec: patience.as_secs() as _, tv_usec: patience.subsec_micros() as _ };
    // SAFETY: the set is initialised before use, and `fd` was just checked to fit into it.
    unsafe {
        let mut set = std::mem::zeroed();
        libc::FD_ZERO(&mut set);
        libc::FD_SET(fd, &mut set);
        libc::select(fd + 1, &mut set, std::ptr::null_mut(), std::ptr::null_mut(), &mut time) > 0
    }
}

#[cfg(not(unix))]
fn exchange(_: &str, _: Duration) -> Option<Vec<u8>> {
    None
}

/// The device attributes report: `ESC [ ? 62 ; 4 c`.
fn ends_with_attributes(out: &[u8]) -> bool {
    out.last() == Some(&b'c')
        && out
            .windows(3)
            .rposition(|w| w == b"\x1b[?")
            .is_some_and(|i| out[i + 3..out.len() - 1].iter().all(|b| b.is_ascii_digit() || *b == b';'))
}

fn parse(raw: &[u8]) -> Reply {
    let text = String::from_utf8_lossy(raw);
    let mut r = Reply::default();
    for part in text.split('\x1b') {
        let part = part.trim_end_matches(['\x07', '\\']);
        if let Some(rest) = part.strip_prefix("]10;") {
            r.fg = colour(rest);
        } else if let Some(rest) = part.strip_prefix("]11;") {
            r.bg = colour(rest);
        } else if let Some((i, c)) = part.strip_prefix("]4;").and_then(|p| p.split_once(';')) {
            if let Some(slot) = i.parse::<usize>().ok().and_then(|i| r.ansi.get_mut(i)) {
                *slot = colour(c);
            }
        } else if let Some(rest) = part.strip_prefix("P>|") {
            r.version = Some(rest.to_string());
        }
    }
    r
}

/// `rgb:1a1a/1b1b/2626` with one to four digits a channel, or `#1a1b26`.
fn colour(s: &str) -> Option<Rgb> {
    let Some(body) = s.strip_prefix("rgb:").or_else(|| s.strip_prefix("rgba:")) else { return Rgb::parse(s) };
    let mut ch = body.split('/').map(|c| {
        let max = 16u32.checked_pow(c.len() as u32)? - 1;
        Some(u32::from_str_radix(c, 16).ok()? as f32 / max.max(1) as f32)
    });
    Some(rgb(ch.next()??, ch.next()??, ch.next()??))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(unix)]
    fn silence_is_not_waited_for_forever() {
        use std::io::Write;
        use std::os::fd::AsRawFd;
        let (mut near, far) = std::os::unix::net::UnixStream::pair().unwrap();
        let start = Instant::now();
        assert!(!readable(far.as_raw_fd(), Duration::from_millis(60)));
        assert!((50..2000).contains(&start.elapsed().as_millis()));
        near.write_all(b"x").unwrap();
        assert!(readable(far.as_raw_fd(), Duration::from_secs(5)));
    }

    #[test]
    fn parses_a_real_reply() {
        let raw = b"\x1b]10;rgb:f6f6/dcdc/acac\x1b\\\x1b]11;rgb:05/18/2e\x07\x1b]4;1;rgb:f8f8/5555/2525\x1b\\\
                    \x1bP>|foot(1.28.0)\x1b\\\x1b[?62;4;22c";
        assert!(ends_with_attributes(raw));
        let r = parse(raw);
        assert_eq!(r.fg.unwrap().to_u8(), [0xf6, 0xdc, 0xac]);
        assert_eq!(r.bg.unwrap().to_u8(), [0x05, 0x18, 0x2e]);
        assert_eq!(r.ansi[1].unwrap().to_u8(), [0xf8, 0x55, 0x25]);
        assert_eq!(r.version.as_deref(), Some("foot(1.28.0)"));
        assert_eq!(theme(&r).unwrap().name, "terminal");
    }

    #[test]
    fn a_silent_terminal_is_not_a_theme() {
        assert!(theme(&parse(b"\x1b[?6c")).is_none());
        assert!(!ends_with_attributes(b"\x1b]10;rgb:cc"));
    }
}
