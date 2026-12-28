//! `cargo run --manifest-path dev/seed/Cargo.toml -- <output dir>`
//!
//! Writes a small music library made from nothing: every note, cover, artist
//! and lyric is invented here, so it can be shared and scanned freely.
//! Needs `ffmpeg` for the encoders.

mod art;
mod synth;

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::LazyLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use synth::{RATE, Style};

struct Album {
    artist: &'static str,
    title: &'static str,
    year: u32,
    genre: &'static str,
    style: Style,
    art: (&'static str, &'static str),
    format: &'static str,
    tracks: &'static [&'static str],
}

use Style::*;
#[rustfmt::skip]
const ALBUMS: &[Album] = &[
    Album { artist: "Neon Cartographer", title: "Midnight Meridian", year: 2024, genre: "Synthwave", style: Synthwave, art: ("sun", "sunset"), format: "flac",
        tracks: &["Coastline at 140", "Glass Harbor", "Meridian", "Overpass Lullaby", "The Last Arcade", "Afterimage"] },
    Album { artist: "Neon Cartographer", title: "Paper Satellites", year: 2021, genre: "Synthwave", style: Synthwave, art: ("glass", "violet"), format: "mp3",
        tracks: &["Launch Window", "Low Orbit", "Paper Satellites", "Telemetry", "Splashdown"] },
    Album { artist: "Harbour & Pine", title: "Slow Weather", year: 2023, genre: "Ambient", style: Ambient, art: ("peaks", "ocean"), format: "flac",
        tracks: &["First Frost", "Barometer", "Slow Weather", "The Long Field", "Lantern Room"] },
    Album { artist: "Harbour & Pine", title: "Tidewater Hymns", year: 2019, genre: "Ambient", style: Ambient, art: ("moon", "ice"), format: "flac",
        tracks: &["Low Tide", "Salt Hymn", "Breakwater", "Moonrise, Unhurried"] },
    Album { artist: "Velvet Transit", title: "Night Service", year: 2025, genre: "House", style: House, art: ("bauhaus", "ember"), format: "flac",
        tracks: &["Platform Two", "Turnstile", "Night Service", "Mind the Gap", "Terminus"] },
    Album { artist: "Velvet Transit", title: "Express Line", year: 2022, genre: "House", style: House, art: ("dots", "rose"), format: "m4a",
        tracks: &["Doors Closing", "Express Line", "Third Rail", "Transfer"] },
    Album { artist: "Ada Winterbourne", title: "Rooms Without Clocks", year: 2020, genre: "Modern Classical", style: Keys, art: ("ridges", "mono"), format: "flac",
        tracks: &["Hallway", "Rooms Without Clocks", "A Letter, Unsent", "Dust in Sunlight", "The Quiet Part"] },
    Album { artist: "Ada Winterbourne", title: "Small Hours", year: 2024, genre: "Modern Classical", style: Strings, art: ("moon", "violet"), format: "flac",
        tracks: &["Two in the Morning", "Small Hours", "Kettle", "First Bus"] },
    Album { artist: "Kestrel Dynamics", title: "Terminal Velocity", year: 2023, genre: "Drum & Bass", style: Breaks, art: ("flow", "acid"), format: "flac",
        tracks: &["Stoop", "Updraft", "Terminal Velocity", "Feather & Steel", "Ground Effect"] },
    Album { artist: "Mossy Cassette", title: "Rain on the Window Seat", year: 2022, genre: "Lo-Fi", style: Lofi, art: ("rings", "sand"), format: "mp3",
        tracks: &["Second Cup", "Window Seat", "Crossword", "Cardigan", "Rewind", "Left on Read"] },
    Album { artist: "Mossy Cassette", title: "Library Voices", year: 2024, genre: "Lo-Fi", style: Lofi, art: ("peaks", "forest"), format: "ogg",
        tracks: &["Overdue", "Quiet Floor", "Marginalia", "Closing Time"] },
    Album { artist: "8 Bit Orchard", title: "Pixel Harvest", year: 2018, genre: "Chiptune", style: Chip, art: ("bauhaus", "acid"), format: "mp3",
        tracks: &["Press Start", "Apple Cart", "Boss Scarecrow", "Pixel Harvest", "High Score Cider"] },
    Album { artist: "Solar Archive", title: "Heliograph", year: 2025, genre: "Electronic", style: Synthwave, art: ("nebula", "ember"), format: "flac",
        tracks: &["Corona", "Heliograph", "Eight Minutes", "Flare Season", "Photosphere"] },
    Album { artist: "Solar Archive", title: "Dark Side Broadcast", year: 2023, genre: "Electronic", style: Ambient, art: ("nebula", "violet"), format: "opus",
        tracks: &["Signal Lost", "Dark Side Broadcast", "Regolith", "Earthrise"] },
    Album { artist: "The Cobalt Sundays", title: "Swimming Lessons", year: 2021, genre: "Indie", style: Keys, art: ("flow", "ocean"), format: "flac",
        tracks: &["Deep End", "Chlorine", "Swimming Lessons", "Lifeguard", "Towel Off"] },
    Album { artist: "Rue Delacroix", title: "Café Cinéma", year: 2017, genre: "Jazz", style: Lofi, art: ("rings", "rose"), format: "flac",
        tracks: &["Première", "Strapontin", "Café Cinéma", "Générique"] },
];

/// (track, lines). Times are spread over the track when the file is written.
const LYRICS: &[(&str, &[&str])] = &[
    ("Meridian", &[
        "Every map we folded wrong", "still led us to the shore", "Streetlights counting all along",
        "the miles we had before", "♪", "Meet me where the numbers end", "where midnight draws the line",
        "Half the world is waking up", "and half of it is mine", "♪", "Meridian, meridian",
        "hold the dark in place", "I have crossed a hundred time zones", "to find you in this space",
        "♪", "Meridian, meridian", "the compass comes undone", "We were never lost at all",
        "just early for the sun",
    ]),
    ("Night Service", &[
        "Last train sliding out of town", "neon on the rail", "Got a pocket full of silver",
        "and a very tall tale", "♪", "Night service, night service", "running till the light",
        "Night service, night service", "carry me tonight", "♪", "Every stranger has a rhythm",
        "every window has a moon", "If the morning wants to find us", "it had better not come soon",
        "♪", "Night service, night service", "running till the light",
    ]),
    ("Swimming Lessons", &[
        "You said the water would remember", "every name it ever held", "So I floated on my back",
        "and listened to it spell", "♪", "Breathe out slow", "let go of the side",
        "These are only swimming lessons", "nobody has to hide", "♪", "I kept my eyes wide open",
        "through all the blue and green", "The bottom is a ceiling", "in a house I've never seen",
    ]),
    ("Heliograph", &[
        "Send it with a mirror", "send it with a flame", "Eight minutes from the morning",
        "it will still sound the same", "♪", "Light is just a letter", "that never learned to wait",
        "Read it by the window", "before it gets too late", "♪", "Oh, heliograph", "write me into gold",
        "Oh, heliograph", "keep me from the cold",
    ]),
];

fn safe(s: &str) -> String {
    s.chars().map(|c| if r#"/\:*?"<>|"#.contains(c) { '_' } else { c }).collect()
}

/// Homebrew's ffmpeg comes without it. The one built in is worse, but always there.
static LIBVORBIS: LazyLock<bool> = LazyLock::new(|| {
    let out = Command::new("ffmpeg").args(["-hide_banner", "-encoders"]).output();
    out.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains(" libvorbis "))
});

fn encode(path: &Path, pcm: &[i16], album: &Album, title: &str, number: usize) {
    let codec: &[&str] = match album.format {
        "mp3" => &["-c:a", "libmp3lame", "-b:a", "320k"],
        "m4a" => &["-c:a", "aac", "-b:a", "256k"],
        "ogg" if *LIBVORBIS => &["-c:a", "libvorbis", "-q:a", "7"],
        "ogg" => &["-c:a", "vorbis", "-strict", "experimental", "-q:a", "7"],
        "opus" => &["-c:a", "libopus", "-b:a", "160k"],
        _ => &["-c:a", "flac"],
    };
    let mut child = Command::new("ffmpeg")
        .args(["-hide_banner", "-loglevel", "error", "-y", "-f", "s16le", "-ar", &RATE.to_string(), "-ac", "2", "-i", "-"])
        .args(codec)
        .args([
            "-metadata", &format!("title={title}"), "-metadata", &format!("artist={}", album.artist),
            "-metadata", &format!("album_artist={}", album.artist), "-metadata", &format!("album={}", album.title),
            "-metadata", &format!("track={number}/{}", album.tracks.len()), "-metadata", "disc=1/1",
            "-metadata", &format!("date={}", album.year), "-metadata", &format!("genre={}", album.genre),
        ])
        .arg(path)
        .stdin(Stdio::piped())
        .spawn()
        .expect("ffmpeg is needed to encode the tracks");
    let bytes: Vec<u8> = pcm.iter().flat_map(|s| s.to_le_bytes()).collect();
    child.stdin.take().unwrap().write_all(&bytes).unwrap();
    assert!(child.wait().unwrap().success(), "ffmpeg failed on {}", path.display());
}

fn main() {
    let out = PathBuf::from(std::env::args().nth(1).expect("usage: tmi-seed <output dir>"));
    let jobs: Vec<(usize, usize)> =
        ALBUMS.iter().enumerate().flat_map(|(a, al)| (0..al.tracks.len()).map(move |t| (a, t))).collect();
    for (n, album) in ALBUMS.iter().enumerate() {
        let dir = out.join(safe(album.artist)).join(safe(album.title));
        std::fs::create_dir_all(&dir).unwrap();
        art::cover(album.art.0, album.art.1, n as u64 + 3, 1000).save(dir.join("cover.jpg")).unwrap();
        // The artist picture is the first album's motif in another crop.
        let portrait = out.join(safe(album.artist)).join("artist.jpg");
        if !portrait.exists() {
            art::cover("flow", album.art.1, n as u64 + 90, 800).save(portrait).unwrap();
        }
    }
    let next = AtomicUsize::new(0);
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get() / 2).max(1);
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                while let Some((a, t)) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let (album, title) = (&ALBUMS[*a], ALBUMS[*a].tracks[*t]);
                    let seed = (*a as u64) * 131 + *t as u64 * 17 + 5;
                    let secs = 78.0 + (seed * 37 % 90) as f32;
                    let dir = out.join(safe(album.artist)).join(safe(album.title));
                    let stem = format!("{:02} - {}", t + 1, safe(title));
                    encode(&dir.join(format!("{stem}.{}", album.format)), &synth::render(album.style, seed, secs), album, title, t + 1);
                    if let Some((_, lines)) = LYRICS.iter().find(|(name, _)| *name == title) {
                        let step = (secs - 14.0) / lines.len() as f32;
                        let lrc: String = lines
                            .iter()
                            .enumerate()
                            .map(|(i, line)| {
                                let at = 8.0 + step * i as f32;
                                format!("[{:02}:{:05.2}]{line}\n", (at / 60.0) as u32, at % 60.0)
                            })
                            .collect();
                        std::fs::write(dir.join(format!("{stem}.lrc")), lrc).unwrap();
                    }
                    println!("{} / {} / {title}", album.artist, album.title);
                }
            });
        }
    });
}
