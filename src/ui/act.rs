//! Everything a key, a click or the command palette can ask for.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    Top,
    Bottom,
    Open,
    Back,
    PrevLetter,
    NextLetter,
    NextMode,
    PrevMode,
    Tab(u8),
    Search,
    Palette,
    Help,
    Toggle,
    Next,
    Previous,
    Forward,
    Rewind,
    Louder,
    Quieter,
    Mute,
    Shuffle,
    Repeat,
    PlayShuffled,
    PlayAll,
    Enqueue,
    PlayNext,
    Menu,
    Sort,
    ToAlbum,
    ToArtist,
    ToPlaying,
    ToArtistPlaying,
    Similar,
    StarUp,
    StarDown,
    AddToPlaylist,
    Remove,
    MoveUp,
    MoveDown,
    ClearRest,
    Player,
    Lyrics,
    Zen,
    NextVisual,
    PrevVisual,
    NextColors,
    VisualSettings,
    Strip,
    Themes,
    Settings,
    Refresh,
    Library,
    SignOut,
    Quit,
}

pub struct Binding {
    pub keys: &'static [&'static str],
    pub act: Act,
    pub name: &'static str,
    pub group: &'static str,
}

const fn b(group: &'static str, keys: &'static [&'static str], act: Act, name: &'static str) -> Binding {
    Binding { keys, act, name, group }
}

pub static BINDINGS: &[Binding] = &[
    b("Play", &["space"], Act::Toggle, "Play or pause"),
    b("Play", &["n", ">"], Act::Next, "Next track"),
    b("Play", &["p", "<"], Act::Previous, "Previous track"),
    b("Play", &[".", "shift-right"], Act::Forward, "Forward 10 seconds"),
    b("Play", &[",", "shift-left"], Act::Rewind, "Back 10 seconds"),
    b("Play", &["=", "+"], Act::Louder, "Louder"),
    b("Play", &["-"], Act::Quieter, "Quieter"),
    b("Play", &["m"], Act::Mute, "Mute"),
    b("Play", &["s"], Act::Shuffle, "Shuffle"),
    b("Play", &["r"], Act::Repeat, "Repeat"),
    b("Go", &["1"], Act::Tab(0), "Home"),
    b("Go", &["2"], Act::Tab(1), "Library"),
    b("Go", &["3"], Act::Tab(2), "Playlists"),
    b("Go", &["4"], Act::Tab(3), "Queue"),
    b("Go", &["5", "f"], Act::Player, "Now playing"),
    b("Go", &["/", "ctrl-f"], Act::Search, "Search"),
    b("Go", &["ctrl-p", ":"], Act::Palette, "Command palette"),
    b("Go", &["esc", "backspace"], Act::Back, "Back"),
    b("Go", &["tab"], Act::NextMode, "Next section"),
    b("Go", &["shift-tab"], Act::PrevMode, "Previous section"),
    b("Move", &["up", "k"], Act::Up, "Up"),
    b("Move", &["down", "j"], Act::Down, "Down"),
    b("Move", &["left", "h"], Act::Left, "Left"),
    b("Move", &["right", "l"], Act::Right, "Right"),
    b("Move", &["pageup", "ctrl-u"], Act::PageUp, "Page up"),
    b("Move", &["pagedown", "ctrl-d"], Act::PageDown, "Page down"),
    b("Move", &["g", "home"], Act::Top, "First"),
    b("Move", &["G", "end"], Act::Bottom, "Last"),
    b("Move", &["["], Act::PrevLetter, "Previous letter"),
    b("Move", &["]"], Act::NextLetter, "Next letter"),
    b("Selection", &["enter"], Act::Open, "Open or play"),
    b("Selection", &["X"], Act::PlayAll, "Play all of it"),
    b("Selection", &["a"], Act::Enqueue, "Add to queue"),
    b("Selection", &["A"], Act::PlayNext, "Play next"),
    b("Selection", &["x"], Act::PlayShuffled, "Play shuffled"),
    b("Selection", &["o"], Act::Menu, "More actions"),
    b("Selection", &["S"], Act::Sort, "Change the order"),
    b("Selection", &["}"], Act::StarUp, "Rate higher"),
    b("Selection", &["{"], Act::StarDown, "Rate lower"),
    b("Selection", &["P"], Act::AddToPlaylist, "Add to a playlist"),
    b("Selection", &[], Act::ToAlbum, "Go to the album"),
    b("Selection", &[], Act::ToArtist, "Go to the artist"),
    b("Selection", &["i"], Act::ToPlaying, "Go to the playing album"),
    b("Selection", &[], Act::Similar, "Play similar tracks"),
    b("Queue", &["d", "delete"], Act::Remove, "Remove from the queue"),
    b("Queue", &["K", "ctrl-up"], Act::MoveUp, "Move up"),
    b("Queue", &["J", "ctrl-down"], Act::MoveDown, "Move down"),
    b("Queue", &["D"], Act::ClearRest, "Clear what's next"),
    b("Look", &["v"], Act::NextVisual, "Next visualizer"),
    b("Look", &["ctrl-v"], Act::PrevVisual, "Previous visualizer"),
    b("Look", &["V"], Act::VisualSettings, "Visualizer settings"),
    b("Look", &["c"], Act::NextColors, "Next colors"),
    b("Look", &["b"], Act::Strip, "Visualizer above the player"),
    b("Look", &["z"], Act::Zen, "Fullscreen visualizer"),
    b("Look", &["L"], Act::Lyrics, "Lyrics or visualizer"),
    b("Look", &["T"], Act::Themes, "Themes"),
    b("App", &["?", "f1"], Act::Help, "All keys"),
    b("App", &["f2"], Act::Settings, "Settings"),
    b("App", &["f5"], Act::Refresh, "Refresh the library"),
    b("App", &[], Act::Library, "Switch library or server"),
    b("App", &[], Act::SignOut, "Sign out"),
    b("App", &["q", "ctrl-c"], Act::Quit, "Quit"),
];

/// `ctrl-p`, `shift-tab`, `A`: how a key press is written in the table.
pub fn name_of(k: &KeyEvent) -> String {
    let (code, mut shift) = match k.code {
        KeyCode::Char(' ') => ("space".to_string(), false),
        // Terminals already turn shift into another character.
        KeyCode::Char(c) if k.modifiers.contains(KeyModifiers::SHIFT) && c.is_alphabetic() => {
            (c.to_uppercase().collect(), false)
        }
        KeyCode::Char(c) => (c.to_string(), false),
        KeyCode::BackTab => ("tab".into(), true),
        KeyCode::F(n) => (format!("f{n}"), false),
        KeyCode::Null => (String::new(), false),
        other => (format!("{other:?}").to_lowercase(), k.modifiers.contains(KeyModifiers::SHIFT)),
    };
    if matches!(k.code, KeyCode::Enter | KeyCode::Esc | KeyCode::Backspace) {
        shift = false;
    }
    let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
    let alt = k.modifiers.contains(KeyModifiers::ALT);
    let code = if ctrl { code.to_lowercase() } else { code };
    format!(
        "{}{}{}{code}",
        if ctrl { "ctrl-" } else { "" },
        if alt { "alt-" } else { "" },
        if shift { "shift-" } else { "" }
    )
}

pub fn find(k: &KeyEvent, custom: &std::collections::BTreeMap<String, String>) -> Option<Act> {
    let name = name_of(k);
    if let Some(want) = custom.get(&name) {
        // An empty name switches a key off.
        return BINDINGS.iter().find(|b| slug(b.name) == slug(want)).map(|b| b.act);
    }
    BINDINGS.iter().find(|b| b.keys.contains(&name.as_str())).map(|b| b.act)
}

/// `Next track` and `next-track` are the same thing.
pub fn slug(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

/// How a key looks on screen.
pub fn pretty(key: &str) -> String {
    key.split_inclusive('-')
        .map(|p| match p {
            "ctrl-" => "^".to_string(),
            "shift-" => "⇧".into(),
            "alt-" => "⌥".into(),
            "up" => "↑".into(),
            "down" => "↓".into(),
            "left" => "←".into(),
            "right" => "→".into(),
            "enter" => "⏎".into(),
            "backspace" => "⌫".into(),
            p => p.to_string(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(code: KeyCode, m: KeyModifiers) -> Option<Act> {
        find(&KeyEvent::new(code, m), &Default::default())
    }

    #[test]
    fn keys_reach_their_actions() {
        assert_eq!(press(KeyCode::Char(' '), KeyModifiers::NONE), Some(Act::Toggle));
        assert_eq!(press(KeyCode::Char('A'), KeyModifiers::SHIFT), Some(Act::PlayNext));
        assert_eq!(press(KeyCode::Char('?'), KeyModifiers::SHIFT), Some(Act::Help));
        assert_eq!(press(KeyCode::Char('d'), KeyModifiers::CONTROL), Some(Act::PageDown));
        assert_eq!(press(KeyCode::BackTab, KeyModifiers::SHIFT), Some(Act::PrevMode));
        assert_eq!(press(KeyCode::Right, KeyModifiers::SHIFT), Some(Act::Forward));
        assert_eq!(press(KeyCode::F(1), KeyModifiers::NONE), Some(Act::Help));
    }

    #[test]
    fn no_key_means_two_things() {
        let mut seen = std::collections::HashMap::new();
        for b in BINDINGS {
            for k in b.keys {
                assert!(seen.insert(k, b.name).is_none(), "{k} is taken twice");
            }
        }
    }

    #[test]
    fn keys_can_be_changed() {
        let custom = [("n".to_string(), "Quit".to_string()), ("q".into(), String::new())].into();
        let k = |c| KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE);
        assert_eq!(find(&k('n'), &custom), Some(Act::Quit));
        assert_eq!(find(&k('q'), &custom), None);
    }
}
