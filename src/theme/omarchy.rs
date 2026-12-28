//! Omarchy keeps the active theme in one place and swaps it as a whole.

use super::{Base, Theme};
use crate::color::Rgb;
use std::path::{Path, PathBuf};

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// The active theme's directory: the current location, then the older one.
fn active_dirs() -> Vec<PathBuf> {
    let Some(home) = home() else { return vec![] };
    let state = std::env::var_os("XDG_STATE_HOME").map_or_else(|| home.join(".local/state"), PathBuf::from);
    let config = std::env::var_os("XDG_CONFIG_HOME").map_or_else(|| home.join(".config"), PathBuf::from);
    vec![state.join("omarchy/current/theme"), config.join("omarchy/current/theme")]
}

fn theme_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from("/usr/share/omarchy/themes")];
    if let Some(home) = home() {
        dirs.insert(0, home.join(".config/omarchy/themes"));
        dirs.push(home.join(".local/share/omarchy/themes"));
    }
    dirs
}

/// The theme in use and the file to watch for the next one.
pub fn current() -> Option<(PathBuf, Theme)> {
    active_dirs().into_iter().find_map(|dir| {
        let name = std::fs::read_to_string(dir.parent()?.join("theme.name"))
            .map(|n| n.trim().to_string())
            .ok()
            .or_else(|| Some(std::fs::canonicalize(&dir).ok()?.file_name()?.to_string_lossy().into_owned()))?;
        read_dir(&dir, &name)
    })
}

pub fn named(name: &str) -> Option<Theme> {
    theme_dirs().into_iter().find_map(|d| read_dir(&d.join(name), name).map(|(_, t)| t))
}

pub fn installed() -> Vec<String> {
    theme_dirs()
        .iter()
        .filter_map(|d| std::fs::read_dir(d).ok())
        .flatten()
        .flatten()
        .filter(|e| e.path().join("colors.toml").exists() || e.path().join("alacritty.toml").exists())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}

fn read_dir(dir: &Path, name: &str) -> Option<(PathBuf, Theme)> {
    for (file, parse) in
        [("colors.toml", parse_colors as fn(&str, &str) -> Option<Theme>), ("alacritty.toml", parse_alacritty)]
    {
        let path = dir.join(file);
        if let Some(theme) = std::fs::read_to_string(&path).ok().and_then(|text| parse(&text, name)) {
            return Some((path, theme));
        }
    }
    None
}

pub fn parse_colors(text: &str, name: &str) -> Option<Theme> {
    let t: toml::Table = text.parse().ok()?;
    let c = |keys: &[&str]| keys.iter().find_map(|k| Rgb::parse(t.get(*k)?.as_str()?));
    // Early versions of the file only had color0 to color15.
    Some(Theme::derive(Base {
        name: name.to_string(),
        bg: c(&["background"])?,
        fg: c(&["bright_foreground", "foreground"])?,
        accent: c(&["accent"]),
        selection: c(&["selection", "selection_background"]),
        ansi: [
            c(&["red", "color1"])?,
            c(&["green", "color2"])?,
            c(&["yellow", "color3"])?,
            c(&["blue", "color4"])?,
            c(&["magenta", "color5"])?,
            c(&["cyan", "color6"])?,
        ],
        orange: c(&["orange"]),
    }))
}

fn parse_alacritty(text: &str, name: &str) -> Option<Theme> {
    let t: toml::Table = text.parse().ok()?;
    let colors = t.get("colors")?;
    let c = |group: &str, key: &str| Rgb::parse(colors.get(group)?.get(key)?.as_str()?);
    Some(Theme::derive(Base {
        name: name.to_string(),
        bg: c("primary", "background")?,
        fg: c("primary", "foreground")?,
        accent: None,
        selection: c("selection", "background"),
        ansi: [
            c("normal", "red")?,
            c("normal", "green")?,
            c("normal", "yellow")?,
            c("normal", "blue")?,
            c("normal", "magenta")?,
            c("normal", "cyan")?,
        ],
        orange: None,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_both_generations_of_theme_files() {
        let new = "background = \"#1a1b26\"\nforeground = \"#a9b1d6\"\naccent = \"#7aa2f7\"\nred = \"#f7768e\"\n\
                   green = \"#9ece6a\"\nyellow = \"#e0af68\"\nblue = \"#7aa2f7\"\nmagenta = \"#ad8ee6\"\ncyan = \"#449dab\"";
        let theme = parse_colors(new, "x").unwrap();
        assert!(theme.dark);
        assert_eq!(theme.accent.to_u8(), [0x7a, 0xa2, 0xf7]);
        let old = "[colors.primary]\nbackground = '#ffffff'\nforeground = '0x222222'\n[colors.normal]\nred = '#aa0000'\n\
                   green = '#00aa00'\nyellow = '#aaaa00'\nblue = '#0000aa'\nmagenta = '#aa00aa'\ncyan = '#00aaaa'";
        assert!(!parse_alacritty(old, "x").unwrap().dark);
        assert!(parse_colors("background = 3", "x").is_none());
    }
}
