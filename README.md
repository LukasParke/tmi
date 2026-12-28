# tmi

A terminal music interface for your [Plex](https://plex.tv) library.

![The album that is playing, with the spectrum beside it](docs/playing.png)

- **Your whole library.** Artists, albums, tracks, genres, decades, playlists, and the shelves your server suggests. It is all loaded once and kept on disk, so it opens at once and search answers as you type, typos included.
- **Real playback.** The original files (FLAC, ALAC, MP3, AAC, Vorbis, WAV, AIFF), decoded in the app: gapless, seekable, evened out in loudness. Plex converts what tmi can't decode, such as Opus, or everything to a bitrate you choose, for slow links.
- **Fifteen visualizers.** In a strip above the player, beside the cover, or filling the screen. Each has its own settings and takes its colors from your theme, the album that is playing, one of ten palettes, or a gradient of your own.
- **Matches your desktop.** On [Omarchy](https://omarchy.org) it wears the current theme and changes along with it. Elsewhere, macOS included, it reads the terminal's own colors. Or pick one of the built-in themes.
- **Sharp.** Covers are real images in terminals that can show them (kitty, Ghostty, foot, iTerm2, WezTerm), and fine mosaics in those that can't and inside tmux.
- **At home on the system.** Media keys and player controls through MPRIS and Now Playing, time-synced lyrics, ratings, play counts and "recently played" reported back to Plex. The mouse works everywhere. When nothing moves, it uses no CPU.

| | |
|---|---|
| ![Home](docs/home.png) | ![Library](docs/library.png) |
| ![Lyrics on a light theme](docs/lyrics.png) | ![Terrain, one of the visualizers](docs/terrain.png) |

The music in these pictures is invented; see [Working on it](#working-on-it).

## Install

You need Rust 1.90 or newer, and on Linux the ALSA headers (`alsa-lib` on Arch, `libasound2-dev` on Debian).

```sh
cargo install --locked --git https://github.com/LukasParke/tmi tmi
tmi
```

The first start shows a code to enter at plex.tv/link. To skip plex.tv and use a server's address and token, press `m` there, or run:

```sh
tmi login http://192.168.1.20:32400
```

On Omarchy and other Linux desktops, `tmi install` adds it to the app launcher.

## Keys

`?` shows all of them and `ctrl-p` finds any of them by name.

| | |
|---|---|
| `1` – `5` | Home, Library, Playlists, Queue, Playing |
| arrows or `hjkl`, `enter`, `esc` | Move, open or play, go back |
| `tab` | Next section |
| `/` | Search |
| `space`  `n`  `p`  `,`  `.` | Pause, next, previous, back and forward 10 seconds |
| `-`  `=`  `m`  `s`  `r` | Volume, mute, shuffle, repeat |
| `a`  `A`  `x`  `o` | Add to the queue, play next, play shuffled, more actions |
| `{`  `}`  `P` | Rate, add to a playlist |
| `v`  `c`  `V` | Next visualizer, next colors, visualizer settings |
| `z`  `b`  `L` | Fullscreen, strip on or off, lyrics or visualizer |
| `T`  `f2` | Themes, settings |

## Settings

Everything can be changed inside the app. It ends up in `~/.config/tmi/config.toml` (`tmi config` prints the place), where only what differs from the defaults is written and your comments are kept:

```toml
theme = "auto"          # or a name from `tmi themes`
accent = "cover"        # take the accent color from the album that is playing
transparent = true      # let the terminal's background and blur show through
quality = "original"    # or a bitrate in kbps, such as "320"
report = true           # tell Plex what is playing

[visualizer]
kind = "ridges"         # `tmi visualizers` lists them
colors = "custom"
custom = ["#7aa2f7", "#bb9af7", "#ff9e64"]

[keys]
"ctrl-n" = "Next track"
```

If something looks or sounds wrong, `tmi doctor` checks the terminal, the sound and the server.

## Working on it

`dev/server.sh up` composes a small library of original music and starts a Plex server with it in Docker or Podman. It needs no Plex account.

```sh
dev/server.sh up
TMI_TOKEN=none cargo run -- login http://127.0.0.1:32411
cargo run
dev/server.sh down
```

`vendor/plex-api` is the Rust SDK generated from [plex-api-spec](https://github.com/LukasParke/plex-api-spec). It is a copy because it isn't published yet. Don't edit it by hand.

## License

MIT. The typeface in the titles is [Outfit](https://github.com/Outfitio/Outfit-Fonts), under the [SIL Open Font License](assets/fonts/OFL.txt).

tmi is not made or endorsed by Plex.
