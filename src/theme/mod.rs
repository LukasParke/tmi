//! Where the colours come from.
//!
//! `auto` follows Omarchy's current theme live, and elsewhere reads the palette
//! of the terminal itself, so tmi looks at home without any setup.

pub mod builtin;
pub mod omarchy;
pub mod terminal;

use crate::color::{Gradient, Rgb, rgb};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub name: String,
    pub dark: bool,
    pub bg: Rgb,
    pub fg: Rgb,
    /// Headings and the selected row.
    pub bright: Rgb,
    /// Secondary text.
    pub dim: Rgb,
    /// Rules, empty tracks and other quiet furniture.
    pub faint: Rgb,
    pub selection: Rgb,
    pub accent: Rgb,
    pub red: Rgb,
    pub orange: Rgb,
    pub yellow: Rgb,
    pub green: Rgb,
    pub cyan: Rgb,
    pub blue: Rgb,
    pub magenta: Rgb,
}

/// The few colours a source has to know; the rest is derived from them.
pub struct Base {
    pub name: String,
    pub bg: Rgb,
    pub fg: Rgb,
    pub accent: Option<Rgb>,
    pub selection: Option<Rgb>,
    /// red, green, yellow, blue, magenta, cyan
    pub ansi: [Rgb; 6],
    pub orange: Option<Rgb>,
}

impl Theme {
    pub fn derive(b: Base) -> Self {
        let dark = b.bg.oklab()[0] < 0.6;
        let [red, green, yellow, blue, magenta, cyan] = b.ansi.map(|c| c.readable_on(b.bg, 0.22));
        let accent = b.accent.unwrap_or(blue).readable_on(b.bg, 0.30);
        let selection = b.selection.unwrap_or_else(|| b.bg.mix(b.fg, 0.14));
        // A selection close to the text would swallow it, so pull it to the background.
        let selection =
            if (selection.oklab()[0] - b.fg.oklab()[0]).abs() < 0.32 { b.bg.mix(accent, 0.24) } else { selection };
        Self {
            dark,
            bright: b.fg.mix(if dark { Rgb::WHITE } else { Rgb::BLACK }, 0.35),
            dim: b.bg.mix(b.fg, 0.62),
            faint: b.bg.mix(b.fg, 0.24),
            selection,
            accent,
            orange: b.orange.unwrap_or_else(|| red.blend(yellow, 0.5)).readable_on(b.bg, 0.22),
            red,
            green,
            yellow,
            blue,
            magenta,
            cyan,
            name: b.name,
            bg: b.bg,
            fg: b.fg,
        }
    }

    /// The colour the accent runs into in gradients: another one of the theme,
    /// near enough on the wheel that the way there doesn't lead through mud.
    pub fn partner(&self) -> Rgb {
        let hue = |c: Rgb| {
            let [_, a, b] = c.oklab();
            b.atan2(a)
        };
        let own = hue(self.accent);
        [self.magenta, self.orange, self.yellow, self.red, self.cyan, self.blue, self.green]
            .into_iter()
            .filter(|c| {
                let d = (hue(*c) - own).abs();
                let d = d.min(std::f32::consts::TAU - d).to_degrees();
                (14.0..100.0).contains(&d) && c.chroma() > 0.04
            })
            .max_by(|a, b| self.accent.blend(*a, 0.5).chroma().total_cmp(&self.accent.blend(*b, 0.5).chroma()))
            .unwrap_or_else(|| self.accent.blend(self.bright, 0.5))
    }

    /// The accent on its way to its partner.
    pub fn sweep(&self) -> Gradient {
        Gradient::new(&[self.accent, self.partner()])
    }

    /// Halfway between two themes, for the cross-fade when the desktop changes.
    pub fn mix(&self, o: &Theme, t: f32) -> Theme {
        let m = |a: Rgb, b: Rgb| a.mix(b, t);
        Theme {
            name: o.name.clone(),
            dark: o.dark,
            bg: m(self.bg, o.bg),
            fg: m(self.fg, o.fg),
            bright: m(self.bright, o.bright),
            dim: m(self.dim, o.dim),
            faint: m(self.faint, o.faint),
            selection: m(self.selection, o.selection),
            accent: m(self.accent, o.accent),
            red: m(self.red, o.red),
            orange: m(self.orange, o.orange),
            yellow: m(self.yellow, o.yellow),
            green: m(self.green, o.green),
            cyan: m(self.cyan, o.cyan),
            blue: m(self.blue, o.blue),
            magenta: m(self.magenta, o.magenta),
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        builtin::get("tokyo-night").unwrap_or_else(|| {
            Theme::derive(Base {
                name: "plain".into(),
                bg: rgb(0.08, 0.08, 0.1),
                fg: rgb(0.8, 0.8, 0.85),
                accent: None,
                selection: None,
                ansi: [0xf7768e, 0x9ece6a, 0xe0af68, 0x7aa2f7, 0xbb9af7, 0x7dcfff].map(Rgb::hex),
                orange: None,
            })
        })
    }
}

/// Keeps the theme in step with the setting, the desktop and the terminal.
pub struct Source {
    choice: String,
    /// The theme file and what it said.
    watched: Option<(PathBuf, String)>,
}

impl Source {
    /// Resolve the configured name: `auto`, `terminal`, `omarchy` or a theme.
    pub fn load(choice: &str) -> (Self, Theme) {
        let mut me = Self { choice: choice.to_string(), watched: None };
        let theme = me.resolve();
        (me, theme)
    }

    fn resolve(&mut self) -> Theme {
        self.watched = None;
        if matches!(self.choice.as_str(), "auto" | "omarchy")
            && let Some((path, theme)) = omarchy::current()
        {
            self.watched = Some((path.clone(), std::fs::read_to_string(&path).unwrap_or_default()));
            return theme;
        }
        if matches!(self.choice.as_str(), "auto" | "omarchy" | "terminal") {
            return terminal::query().unwrap_or_default();
        }
        builtin::get(&self.choice).or_else(|| omarchy::named(&self.choice)).unwrap_or_default()
    }

    /// Cheap enough to call every second: the file is a page of text. Its date
    /// wouldn't do, because packaged themes all have the same one.
    pub fn changed(&mut self) -> Option<Theme> {
        let (path, seen) = self.watched.as_ref()?;
        // A theme switch replaces the directory, so the file can be missing for a moment.
        let now = std::fs::read_to_string(path).ok()?;
        (now != *seen).then(|| self.resolve())
    }

    /// Terminals don't announce palette changes, so look again when they get the focus.
    pub fn follows_terminal(&self) -> bool {
        self.watched.is_none() && matches!(self.choice.as_str(), "auto" | "omarchy" | "terminal")
    }
}

/// Every name the theme setting accepts.
pub fn names() -> Vec<String> {
    let mut names: Vec<String> = vec!["auto".into(), "terminal".into()];
    let mut rest: Vec<String> = builtin::names().map(String::from).collect();
    rest.extend(omarchy::installed());
    rest.sort();
    rest.dedup();
    names.extend(rest);
    names
}
