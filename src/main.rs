//! tmi: your Plex music, beautifully, in the terminal.

mod anim;
mod audio;
mod color;
mod config;
mod deck;
mod gfx;
mod library;
mod media;
mod plex;
mod theme;
mod ui;
mod viz;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use config::{Config, Paths, Session};
use crossterm::{event, execute, queue, terminal};
use ratatui::backend::CrosstermBackend;
use std::io::{BufWriter, IsTerminal, Stdout, Write, stdout};

pub type Term = ratatui::Terminal<CrosstermBackend<BufWriter<Stdout>>>;

/// Your Plex music, beautifully, in the terminal.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    cmd: Option<Cmd>,
    /// Use this theme, without remembering it
    #[arg(long)]
    theme: Option<String>,
    /// Start with this visualizer, without remembering it
    #[arg(long)]
    visualizer: Option<String>,
    /// Part of the name of the sound output to use
    #[arg(long)]
    output: Option<String>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Connect to a server by its address instead of signing in with a code
    Login {
        /// Such as http://192.168.1.10:32400
        server: String,
        /// Read from TMI_TOKEN or asked for if left out
        #[arg(long)]
        token: Option<String>,
    },
    /// Forget the server and its token
    Logout,
    /// List the themes
    Themes,
    /// List the visualizers and palettes
    Visualizers,
    /// Check the terminal, the sound and the server
    Doctor,
    /// Print where the settings are
    Config,
    /// Add tmi to the app launcher (Linux)
    Install,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let paths = Paths::find();
    match cli.cmd {
        Some(Cmd::Login { server, token }) => login(&paths, &server, token),
        Some(Cmd::Logout) => {
            let old = Session::load(&paths.session);
            Session { client_id: old.client_id, ..Default::default() }.save(&paths.session)?;
            let _ = std::fs::remove_file(paths.state.join("queue.json"));
            println!("Signed out.");
            Ok(())
        }
        Some(Cmd::Themes) => {
            theme::names().iter().for_each(|n| println!("{n}"));
            Ok(())
        }
        Some(Cmd::Visualizers) => {
            viz::ALL.iter().for_each(|v| println!("{:<12} {}", v.name, v.about));
            println!("\ncolors: {}", viz::PALETTES.join(", "));
            Ok(())
        }
        Some(Cmd::Config) => {
            println!("{}", paths.config.display());
            Ok(())
        }
        Some(Cmd::Doctor) => doctor(&paths),
        Some(Cmd::Install) => install(),
        None => run(cli, paths),
    }
}

fn run(cli: Cli, paths: Paths) -> Result<()> {
    anyhow::ensure!(stdout().is_terminal(), "tmi needs a terminal to draw in");
    let mut cfg = Config::load(&paths.config)?;
    let own = [cfg.theme.clone(), cfg.visualizer.kind.clone()];
    if let Some(t) = cli.theme {
        cfg.theme = t;
    }
    if let Some(v) = cli.visualizer {
        cfg.visualizer.kind = v;
    }
    let [theme, kind] = own;
    let asked = [(cfg.theme.clone(), theme), (cfg.visualizer.kind.clone(), kind)];
    let (old, main, log) = (std::panic::take_hook(), std::thread::current().id(), paths.state.join("trouble.log"));
    std::panic::set_hook(Box::new(move |info| {
        if std::thread::current().id() == main {
            restore();
            return old(info);
        }
        // A helper that dies, like the media controls without D-Bus, must not take the screen along.
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&log) {
            let _ = writeln!(f, "{info}");
        }
    }));
    terminal::enable_raw_mode().context("the terminal refuses raw mode")?;
    let app = ui::App::new(cfg.clone(), asked, paths, cli.output);
    let app = match app {
        Ok(a) => a,
        Err(e) => {
            restore();
            return Err(e);
        }
    };
    // Remember the shell's title, and say when the window gets the focus.
    print!("\x1b[22;2t");
    execute!(
        stdout(),
        terminal::EnterAlternateScreen,
        event::EnableFocusChange,
        event::EnableBracketedPaste,
        crossterm::cursor::Hide,
        terminal::Clear(terminal::ClearType::All)
    )?;
    mouse(cfg.mouse);
    let mut term = ratatui::Terminal::new(CrosstermBackend::new(BufWriter::with_capacity(1 << 18, stdout())))?;
    let done = app.run(&mut term);
    drop(term);
    restore();
    done
}

fn restore() {
    let _ = execute!(
        stdout(),
        terminal::EndSynchronizedUpdate,
        event::DisableMouseCapture,
        event::DisableBracketedPaste,
        event::DisableFocusChange,
        terminal::LeaveAlternateScreen,
        crossterm::cursor::Show
    );
    print!("\x1b[23;2t");
    let _ = stdout().flush();
    let _ = terminal::disable_raw_mode();
}

pub fn mouse(on: bool) {
    let _ =
        if on { execute!(stdout(), event::EnableMouseCapture) } else { execute!(stdout(), event::DisableMouseCapture) };
}

/// Terminals hold the picture until the frame is whole, so nothing tears.
pub fn begin_frame() {
    let _ = queue!(stdout(), terminal::BeginSynchronizedUpdate);
}
pub fn end_frame() {
    let _ = execute!(stdout(), terminal::EndSynchronizedUpdate);
}
pub fn set_title(s: &str) {
    let clean: String = s.chars().filter(|c| !c.is_control()).collect();
    let _ = execute!(stdout(), terminal::SetTitle(clean));
}

fn login(paths: &Paths, server: &str, token: Option<String>) -> Result<()> {
    let token = match token.or_else(|| std::env::var("TMI_TOKEN").ok()) {
        Some(t) => t,
        None => {
            eprint!("Token: ");
            let hide = std::io::stdin().is_terminal() && terminal::enable_raw_mode().is_ok();
            let t = if hide { read_hidden() } else { read_line() };
            if hide {
                let _ = terminal::disable_raw_mode();
                eprintln!();
            }
            t?
        }
    };
    let mut s = Session::load(&paths.session);
    let base = if server.contains("://") { server.to_string() } else { format!("http://{server}") };
    let rt = tokio::runtime::Runtime::new()?;
    let (p, name) = rt.block_on(plex::Plex::connect(&base, token.trim(), &s.client_id))?;
    let sections = rt.block_on(p.music_sections())?;
    (s.server, s.server_name, s.token) = (p.base.clone(), name, token.trim().to_string());
    s.save(&paths.session)?;
    let names: Vec<String> = sections.into_iter().map(|s| s.title).collect();
    println!(
        "Connected to {}. Music: {}",
        s.server_name,
        if names.is_empty() { "none".into() } else { names.join(", ") }
    );
    Ok(())
}

fn read_line() -> Result<String> {
    let mut s = String::new();
    std::io::stdin().read_line(&mut s)?;
    Ok(s.trim().to_string())
}

fn read_hidden() -> Result<String> {
    use event::{Event, KeyCode, KeyModifiers};
    let mut s = String::new();
    loop {
        if let Event::Key(k) = event::read()? {
            match k.code {
                KeyCode::Enter => return Ok(s),
                KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL) => {
                    let _ = terminal::disable_raw_mode();
                    std::process::exit(130);
                }
                KeyCode::Char(c) => s.push(c),
                KeyCode::Backspace => {
                    s.pop();
                }
                _ => {}
            }
        }
    }
}

fn doctor(paths: &Paths) -> Result<()> {
    let cfg = Config::load(&paths.config)?;
    println!("settings   {}", paths.config.display());
    if stdout().is_terminal() {
        terminal::enable_raw_mode()?;
        let r = theme::terminal::ask().unwrap_or_default();
        let picker = ui::picker(&cfg.artwork);
        terminal::disable_raw_mode()?;
        println!("terminal   {}", r.version.as_deref().unwrap_or("doesn't say what it is"));
        println!("colors     {:?}", color::Depth::detect());
        println!("pixels     {:?}", gfx::canvas::Pixels::pick(&cfg.pixels, r.version.as_deref()));
        println!(
            "covers     {}",
            picker.map_or("blocks".into(), |p| format!("{:?}", p.protocol_type()).to_lowercase())
        );
    }
    // This may ask the terminal for its colors, and the answer must not land on the screen.
    let raw = terminal::enable_raw_mode().is_ok();
    let (_, th) = theme::Source::load(&cfg.theme);
    if raw {
        terminal::disable_raw_mode()?;
    }
    println!("theme      {} ({})", th.name, cfg.theme);
    println!("sound      {}", audio::engine::describe(&cfg.output));
    let s = Session::load(&paths.session);
    if s.server.is_empty() {
        println!("server     not signed in");
        return Ok(());
    }
    let rt = tokio::runtime::Runtime::new()?;
    let start = std::time::Instant::now();
    match rt.block_on(plex::Plex::connect(&s.server, &s.token, &s.client_id)) {
        Ok((_, name)) => println!("server     {name} at {} ({} ms)", s.server, start.elapsed().as_millis()),
        Err(e) => println!("server     {} doesn't answer: {e:#}", s.server),
    }
    Ok(())
}

fn install() -> Result<()> {
    anyhow::ensure!(cfg!(target_os = "linux"), "This is for Linux. On macOS, run tmi from any terminal");
    let data = std::env::var_os("XDG_DATA_HOME").map(std::path::PathBuf::from).filter(|p| p.is_absolute());
    let data =
        data.or_else(|| directories::BaseDirs::new().map(|d| d.data_dir().to_path_buf())).context("no home folder")?;
    let me = std::env::current_exe()?;
    // Omarchy opens terminal apps in its own window class, so they can be told apart.
    let omarchy = std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join("omarchy-launch-tui").exists()));
    let exec = if omarchy { format!("omarchy-launch-tui {}", me.display()) } else { me.display().to_string() };
    let entry = format!(
        "[Desktop Entry]\nType=Application\nName=tmi\nComment=Your Plex music in the terminal\nExec={exec}\nIcon=tmi\nTerminal={}\nCategories=AudioVideo;Audio;Player;\nKeywords=plex;music;\n",
        !omarchy
    );
    let apps = data.join("applications");
    let icons = data.join("icons/hicolor/scalable/apps");
    std::fs::create_dir_all(&apps)?;
    std::fs::create_dir_all(&icons)?;
    std::fs::write(apps.join("tmi.desktop"), entry)?;
    std::fs::write(icons.join("tmi.svg"), include_str!("../assets/tmi.svg"))?;
    println!("tmi is in your app launcher now.");
    Ok(())
}
