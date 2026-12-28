//! Settings (`config.toml`), sign-in (`session.toml`) and where files live.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    /// `auto` follows Omarchy or the terminal. `tmi themes` lists the names.
    pub theme: String,
    /// `theme`, or `cover` to take the accent from the album that is playing.
    pub accent: String,
    /// Glow behind large covers.
    pub ambient: bool,
    /// Let the terminal's background, opacity and blur show through.
    pub transparent: bool,
    /// `auto`, `kitty`, `sixel`, `iterm2` or `blocks`.
    pub artwork: String,
    /// `auto`, `octant`, `sextant`, `quadrant`, `half` or `braille`.
    pub pixels: String,
    /// Frames a second while something moves. An idle tmi draws nothing.
    pub fps: u32,
    pub mouse: bool,
    pub volume: f32,
    /// Part of an output's name. Empty follows the system.
    pub output: String,
    /// Even out loudness between tracks, using Plex's analysis.
    pub loudness: bool,
    /// `original`, or a bitrate in kbps that Plex converts to.
    pub quality: String,
    /// Tell Plex what is playing, so play counts and "recently played" stay right.
    pub report: bool,
    /// The music library to open; empty for the first one.
    pub library: String,
    /// Other keys for actions: `"ctrl-n" = "Next track"`.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub keys: BTreeMap<String, String>,
    pub visualizer: Visualizer,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Visualizer {
    pub kind: String,
    /// A palette name, or `custom` to use `custom` below.
    pub colors: String,
    pub custom: Vec<String>,
    /// Show it above the player in every view.
    pub strip: bool,
    pub sensitivity: f32,
    /// 0 is nervous, 1 is syrup.
    pub smoothing: f32,
    /// How fast colours drift through the palette.
    pub drift: f32,
    pub glow: f32,
    /// Settings that belong to one visualizer, by its name.
    #[serde(flatten)]
    pub each: BTreeMap<String, BTreeMap<String, toml::Value>>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            theme: "auto".into(),
            accent: "theme".into(),
            ambient: true,
            transparent: true,
            artwork: "auto".into(),
            pixels: "auto".into(),
            fps: 60,
            mouse: true,
            volume: 0.8,
            output: String::new(),
            loudness: true,
            quality: "original".into(),
            report: true,
            library: String::new(),
            keys: BTreeMap::new(),
            visualizer: Visualizer::default(),
        }
    }
}

impl Default for Visualizer {
    fn default() -> Self {
        Self {
            kind: "bars".into(),
            colors: "theme".into(),
            custom: vec!["#7aa2f7".into(), "#bb9af7".into(), "#ff9e64".into()],
            strip: true,
            sensitivity: 1.0,
            smoothing: 0.5,
            drift: 0.0,
            glow: 0.5,
            each: BTreeMap::new(),
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        match std::fs::read_to_string(path) {
            Ok(text) => {
                let mut c: Config =
                    toml::from_str(&text).with_context(|| format!("{} has a mistake", path.display()))?;
                c.volume = c.volume.clamp(0.0, 1.0);
                c.fps = c.fps.clamp(10, 240);
                Ok(c)
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e).with_context(|| format!("could not read {}", path.display())),
        }
    }

    /// Only what differs from the defaults gets written, and comments and
    /// order stay as they are: this file belongs to its owner.
    pub fn save(&self, path: &Path) -> Result<()> {
        let old = std::fs::read_to_string(path).unwrap_or_default();
        write(path, &self.merged(&old)?, false)
    }

    fn merged(&self, old: &str) -> Result<String> {
        let mut doc: toml_edit::DocumentMut = old.parse()?;
        merge(doc.as_table_mut(), &toml::Table::try_from(self)?, &toml::Table::try_from(Self::default())?);
        Ok(doc.to_string())
    }
}

fn merge(doc: &mut toml_edit::Table, new: &toml::Table, usual: &toml::Table) {
    let none = toml::Table::new();
    for (k, v) in new {
        if let toml::Value::Table(v) = v {
            let usual = usual.get(k).and_then(|u| u.as_table()).unwrap_or(&none);
            if !doc.contains_key(k) && v == usual {
                continue;
            }
            let part = doc.entry(k).or_insert_with(|| {
                let mut t = toml_edit::Table::new();
                t.set_implicit(true);
                toml_edit::Item::Table(t)
            });
            // Somebody may have written `bars = { width = 3 }`.
            if let Some(t) = part.as_inline_table().cloned() {
                *part = toml_edit::Item::Table(t.into_table());
            }
            if let Some(t) = part.as_table_mut() {
                merge(t, v, usual);
            }
            continue;
        }
        // Settings are kept in single precision; nobody wants to read 0.6000000238.
        let tidy = |v: &toml::Value| match v {
            toml::Value::Float(f) => toml::Value::Float((f * 1e4).round() / 1e4),
            v => v.clone(),
        };
        let v = tidy(v);
        let same = |i: &toml_edit::Item| {
            i.as_value()
                .and_then(|i| format!("x = {}", i.to_string().trim()).parse::<toml::Table>().ok())
                .is_some_and(|t| t["x"] == v)
        };
        match doc.get_mut(k) {
            Some(i) if same(i) => {}
            None if usual.get(k).map(tidy).as_ref() == Some(&v) => {}
            now => {
                let Ok(mut to) = v.to_string().parse::<toml_edit::Value>() else { continue };
                if let Some(i) = now.and_then(|i| i.as_value()) {
                    *to.decor_mut() = i.decor().clone();
                }
                doc[k] = toml_edit::Item::Value(to);
            }
        }
    }
}

/// What signing in leaves behind.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    /// Identifies this installation to Plex. Made once and kept.
    pub client_id: String,
    pub server: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub server_name: String,
    pub token: String,
}

impl Session {
    pub fn load(path: &Path) -> Self {
        let mut s: Session =
            std::fs::read_to_string(path).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default();
        if s.client_id.is_empty() {
            s.client_id = new_id();
            let _ = s.save(path);
        }
        s
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        write(path, &toml::to_string(self)?, true)
    }
}

/// 32 random hex digits. `RandomState` is seeded by the system.
pub fn new_id() -> String {
    use std::hash::{BuildHasher, Hasher};
    let part = || std::collections::hash_map::RandomState::new().build_hasher().finish();
    format!("{:016x}{:016x}", part(), part())
}

/// Replace a file in one step, so a crash never leaves half of it.
fn write(path: &Path, text: &str, private: bool) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create(true).truncate(true);
    #[cfg(unix)]
    if private {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    let _ = private;
    let mut f = opts.open(&tmp)?;
    std::io::Write::write_all(&mut f, text.as_bytes())?;
    drop(f);
    // A symlinked config (dotfiles) keeps its link.
    let target = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    std::fs::rename(&tmp, &target)
        .or_else(|_| std::fs::copy(&tmp, &target).and_then(|_| std::fs::remove_file(&tmp)))
        .with_context(|| format!("could not write {}", path.display()))
}

#[derive(Clone, Debug)]
pub struct Paths {
    pub config: PathBuf,
    pub session: PathBuf,
    pub state: PathBuf,
    pub cache: PathBuf,
}

impl Paths {
    /// XDG locations on every Unix, macOS included: that is where terminal users look.
    pub fn find() -> Self {
        let home = directories::BaseDirs::new().map(|d| d.home_dir().to_path_buf()).unwrap_or_default();
        let dir = |var: &str, rest: &str| {
            std::env::var_os(var).map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| home.join(rest))
        };
        let state = dir("XDG_STATE_HOME", ".local/state").join("tmi");
        Self {
            config: dir("XDG_CONFIG_HOME", ".config").join("tmi/config.toml"),
            session: state.join("session.toml"),
            cache: dir("XDG_CACHE_HOME", ".cache").join("tmi"),
            state,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_round_trips_with_visualizer_settings() {
        let mut c = Config::default();
        c.visualizer.each.entry("bars".into()).or_default().insert("width".into(), toml::Value::Integer(3));
        let text = toml::to_string_pretty(&c).unwrap();
        assert!(text.contains("[visualizer.bars]"), "{text}");
        assert_eq!(toml::from_str::<Config>(&text).unwrap(), c);
    }

    #[test]
    fn saving_respects_what_is_written() {
        let old = "# mine\ntheme = \"nord\" # cold\n\n[visualizer]\nkind = \"wave\"\n";
        let mut c: Config = toml::from_str(old).unwrap();
        assert_eq!(c.merged(old).unwrap(), old);
        c.theme = "gruvbox".into();
        c.volume = 0.6;
        c.visualizer.each.entry("bars".into()).or_default().insert("width".into(), toml::Value::Integer(5));
        let new = c.merged(old).unwrap();
        assert!(new.starts_with("# mine\ntheme = \"gruvbox\" # cold\nvolume = 0.6\n"), "{new}");
        assert!(!new.contains("fps"), "{new}");
        assert_eq!(toml::from_str::<Config>(&new).unwrap(), c);
        assert_eq!(Config::default().merged("").unwrap(), "");
    }

    #[test]
    fn a_partial_file_keeps_the_defaults() {
        let c: Config = toml::from_str("theme = \"nord\"\n[visualizer]\nkind = \"aurora\"").unwrap();
        assert_eq!((c.theme.as_str(), c.fps, c.visualizer.kind.as_str()), ("nord", 60, "aurora"));
    }

    #[cfg(unix)]
    #[test]
    fn the_session_file_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let path = std::env::temp_dir().join(format!("tmi-{}/session.toml", new_id()));
        let s = Session::load(&path);
        assert_eq!(s.client_id.len(), 32);
        assert_eq!(Session::load(&path).client_id, s.client_id);
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }
}
