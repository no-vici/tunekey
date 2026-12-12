# tunekey Codebase Dump

## `Cargo.toml`

```toml
[package]
name = "tunekey"
version = "0.1.0"
edition = "2021"
description = "A hybrid mocp + cmus terminal music player with background daemon, 2-pane TUI, and Vim navigation"

[dependencies]
clap = { version = "4", features = ["derive"] }
crossterm = "0.28"
dirs = "6"
lofty = "0.22"
rand = "0.8"
ratatui = "0.29"
rodio = { version = "0.20", features = ["symphonia-all"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"

```

## `README.md`

```md
<p align="center">
  <img src="assets/tunekey.svg" alt="tunekey logo" width="112" />
</p>

<h1 align="center">tunekey</h1>

<p align="center">
  A hybrid <strong>mocp</strong> + <strong>cmus</strong> terminal music player in Rust — 2-pane TUI, background daemon, Vim-style navigation, and drop-in WezTerm status bar support.
</p>

---

## Features

- **Background Daemon (`mocp`-style)**: Closing the TUI (`q`) keeps music playing in the background.
- **2-Pane Layout**: Left pane for folder/file browsing, right pane for the active playlist/queue, plus a bottom progress & status bar.
- **Vim-Style Navigation (`cmus`-style)**: `j/k/h/l`, `gg/G`, `Tab` to switch panes, `/` live search, `:` command mode (`:add`, `:seek`, `:save`, `:load`, `:clear`, `:theme`, `:q`).
- **Pure Rust Audio**: Powered by `rodio` + `symphonia` (MP3, FLAC, WAV, OGG, AAC/M4A) with zero external C media dependencies.
- **Playback Controls**: Shuffle (`S`), Repeat (`R`), AutoNext (`X`), global seek (`[`/`]` for ±5s, `<`/`>` for ±30s), `.m3u` playlist save/load, volume control (`+/-`), and in-app help (`?`).
- **WezTerm Integration**: `tunekey status` outputs `cmus-remote -Q`-compatible metadata for [`wezterm/status.lua`](wezterm/status.lua).

## Installation

```bash
cargo install --path .
```

Or on Arch/Manjaro:

```bash
./scripts/arch-install.sh
```

## Quick Start

```bash
# Launch TUI (auto-starts background daemon)
tunekey

# Control playback from CLI
tunekey status
tunekey toggle
tunekey next
tunekey prev
tunekey stop
tunekey quit
```

## Documentation

See [`docs/tunekey-manual/tunekey-manual.tex`](docs/tunekey-manual/tunekey-manual.tex) for the full ConTeXt manual.

```

## `assets/tunekey.svg`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" width="128" height="128">
  <!-- Outer keycap base (3D bevel) -->
  <rect x="8" y="8" width="112" height="112" rx="22" fill="#27272a" stroke="#f59e0b" stroke-width="4"/>
  <!-- Keycap top surface -->
  <rect x="18" y="14" width="92" height="88" rx="14" fill="#18181b" stroke="#52525b" stroke-width="2.5"/>
  <!-- Minimalist eighth-note inside keycap -->
  <path d="M54 72V38l28-6v34" fill="none" stroke="#e4e4e7" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round"/>
  <circle cx="47" cy="72" r="7" fill="none" stroke="#f59e0b" stroke-width="3.5"/>
  <circle cx="75" cy="66" r="7" fill="none" stroke="#f59e0b" stroke-width="3.5"/>
  <!-- Subtle keycap label -->
  <text x="64" y="114" text-anchor="middle" font-family="monospace, sans-serif" font-size="11" font-weight="bold" fill="#f59e0b" letter-spacing="1.5">TUNE</text>
</svg>

```

## `docs/tunekey-manual/tunekey-manual.tex`

```tex
\setuppapersize[A4]
\setuplayout[
  location=middle,
  width=middle,
  height=middle,
  topspace=0.95cm,
  bottomspace=1.5cm,
  header=0.6cm,
  headerdistance=1.0cm
]

\setupbodyfont[pagella, 11pt]
\setuphead[section][style=\bfa]
\setuphead[title][align=middle]
\setupitemize[each][indentnext=no]

\setupinteraction[
  state=start,
  title={Tunekey Manual},
  subtitle={A hybrid mocp + cmus terminal music player with background daemon and Vim navigation (Version 0.1.0)},
  author={Tunekey Contributors},
  subject={User manual and keyboard shortcut reference for the Tunekey terminal music player},
  keyword={Tunekey, mocp, cmus, Rust, terminal music player, keyboard shortcuts, manual},
]

\placebookmarks[section,subsection]
\setupinteractionscreen[option=bookmark]

% Keycaps follow Foliokey/Sioyek's TikZ macro. Needs ConTeXt's TikZ module (PGF).
\usemodule[tikz]
\usetikzlibrary[backgrounds,calc]

\def\keystroke#1{%
  \starttikzpicture[baseline=(key.base), very thin, line cap=round, black, rounded corners=0pt]%
    \node [draw, fill=white, fill opacity=1, rectangle, rounded corners=2pt, inner sep=1pt, minimum width=1.2em, font=\ss\tfx] (key) {#1\strut};
    \startscope[on background layer]
      \draw [rounded corners=1pt, fill=white] ($ (key.north west) + (-2pt, 2pt) $) rectangle ($ (key.south east) + (2pt, -2pt) $);
      \fill [gray!60] ($ (key.south west) + (2pt, 0.1pt) $) -- ($ (key.south west) + (-1pt, -2pt) $)
                  -- ($ (key.south east) + (1pt, -2pt) $)  -- ($ (key.south east) + (-2pt, 0.1pt) $) -- cycle;
      \fill [gray!60] ($ (key.south east) + (-0.1pt, 2pt) $) -- ($ (key.south east) + (2pt, -1pt) $)
                  -- ($ (key.north east) + (2pt, 1pt) $)    -- ($ (key.north east) + (-0.1pt, -2pt) $) -- cycle;
    \stopscope
    \draw ($ (key.north west) + (0.1pt, -2pt) $) -- ($ (key.north west) + (-2pt, 1pt) $);
    \draw ($ (key.north west) + (2pt, -0.1pt) $) -- ($ (key.north west) + (-1pt, 2pt) $);
    \draw ($ (key.north east) + (-0.1pt, -2pt) $) -- ($ (key.north east) + (2pt, 1pt) $);
    \draw ($ (key.north east) + (-2pt, -0.1pt) $) -- ($ (key.north east) + (1pt, 2pt) $);
    \draw ($ (key.south west) + (0.1pt, 2pt) $) -- ($ (key.south west) + (-2pt, -1pt) $);
    \draw ($ (key.south west) + (2pt, 0.1pt) $) -- ($ (key.south west) + (-1pt, -2pt) $);
    \draw ($ (key.south east) + (-0.1pt, 2pt) $) -- ($ (key.south east) + (2pt, -1pt) $);
    \draw ($ (key.south east) + (-2pt, 0.1pt) $) -- ($ (key.south east) + (-1pt, -2pt) $);
  \stoptikzpicture%
}

\def\pagenum#1{%
  \keystroke{#1}%
}
\setuppagenumbering[state=start, location={header,middle}, command=\pagenum]

\startluacode
  interfaces.definecommand("keycombo", {
    arguments = { { "content", "string" } },
    macro = function(spec)
      local first = true
      for part in string.gmatch(spec, "[^+]+") do
        if part ~= "" then
          if not first then context("+") end
          context("\\keystroke{") context(part) context("}")
          first = false
        end
      end
    end,
  })
\stopluacode

\starttext

\startalignment[middle]
  \title{Tunekey Manual}
  \blank[small]
  \midaligned{\externalfigure[../../assets/tunekey.svg][width=2.2cm]}
  \blank[small]
  \it{A hybrid mocp + cmus terminal music player with background daemon and Vim navigation.\\
  Version 0.1.0}
\stopalignment

\blank[big]

Tunekey is a Rust terminal music player that combines the straightforward
two-pane layout and background daemon of \type{mocp} with the Vim-style
navigation and command-line ergonomics of \type{cmus}. Audio playback is
powered by pure Rust (\type{rodio} + \type{symphonia}), supporting MP3, FLAC,
WAV, OGG, and AAC/M4A out of the box.

Keycaps follow the Foliokey/Sioyek convention: \keystroke{j} means one key
press, while \keycombo{Ctrl+d} means holding \keystroke{Ctrl} and pressing
\keystroke{d}.

\section{Navigation (Vim-style)}

\startitemize
  \item \keystroke{j} / \keystroke{Down}: move cursor down one entry.
  \item \keystroke{k} / \keystroke{Up}: move cursor up one entry.
  \item \keystroke{h} / \keystroke{Left}: go to parent directory (Browser) or seek \type{-5s} (Playlist).
  \item \keystroke{l} / \keystroke{Right}: enter directory / play file (Browser) or seek \type{+5s} (Playlist).
  \item \keystroke{g}\keystroke{g} / \keystroke{G}: jump to the first / last entry.
  \item \keystroke{Tab}: switch active pane (Browser $\leftrightarrow$ Playlist).
  \item \keystroke{/}: live search/filter in the Browser pane.
  \item \keystroke{:}: enter command mode (\type{:add}, \type{:seek}, \type{:save}, \type{:load}, \type{:clear}, \type{:theme}, \type{:q}).
\stopitemize

\section{Playback \& Playlist Controls}

\startitemize
  \item \keystroke{Enter}: open directory, play file, or play selected playlist track.
  \item \keystroke{a}: add selected file or folder to the playlist.
  \item \keystroke{d} / \keystroke{c}: remove selected track / clear playlist.
  \item \keystroke{Space} / \keystroke{p}: toggle play / pause.
  \item \keystroke{n} / \keystroke{b} / \keystroke{s}: next track / previous track / stop.
  \item \keystroke{[} / \keystroke{]}: seek \type{-5s} / \type{+5s} (global).
  \item \keystroke{<} / \keystroke{>}: fast seek \type{-30s} / \type{+30s} (global).
  \item \keystroke{+} / \keystroke{-}: volume up / down (5\% steps).
  \item \keystroke{S} / \keystroke{R} / \keystroke{X}: toggle Shuffle / Repeat / AutoNext.
  \item \keystroke{T}: cycle color theme.
  \item \keystroke{?}: toggle the in-app help overlay.
  \item \keystroke{q} / \keystroke{Q}: detach TUI (keep playing in background) / quit and stop daemon.
\stopitemize

\section{CLI \& WezTerm Integration}

Tunekey exposes subcommands for scripting and status bars:
\type{tunekey status} outputs \type{cmus-remote -Q}-compatible metadata
(\type{status}, \type{file}, \type{tag artist}, \type{tag title},
\type{duration}, \type{position}), making it a drop-in replacement for
WezTerm's bottom status bar.

\stoptext

```

## `scripts/arch-install.sh`

```sh
#!/usr/bin/env bash
# Build the Arch/Manjaro package from a clean temporary directory and install it.
set -euo pipefail

if [[ "${EUID:-$(id -u)}" -eq 0 ]]; then
  echo "error: do not run arch-install as root; makepkg refuses to run as root" >&2
  echo "       run it as your normal user; pacman uses sudo for installation" >&2
  exit 1
fi

if ! command -v makepkg >/dev/null 2>&1; then
  echo "error: makepkg not found (this is for Manjaro/Arch)" >&2
  exit 1
fi

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

"$root/scripts/make-source-tarball.sh" >/dev/null

version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)"
if [[ -z "$version" ]]; then
  echo "could not read version from Cargo.toml" >&2
  exit 1
fi

tarball="tunekey-$version.tar.gz"
if [[ ! -f "$tarball" ]]; then
  echo "source tarball not found: $tarball" >&2
  exit 1
fi

build="$(mktemp -d)"
trap 'rm -rf "$build"' EXIT

cp PKGBUILD "$tarball" "$build"/
cd "$build"

makepkg -C -si --nocheck "$@"

```

## `scripts/dump_codebase.py`

```py
#!/usr/bin/env python3
"""Dump the tunekey codebase into a single markdown file for review or LLM context."""
import os
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "codebase_dump.md"
SKIP_DIRS = {"target", ".git", "node_modules"}
INCLUDE_EXTS = {".rs", ".toml", ".md", ".tex", ".lua", ".sh", ".py", ".svg"}

def main() -> None:
    files = []
    for dirpath, dirnames, filenames in os.walk(ROOT):
        dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
        for name in sorted(filenames):
            p = Path(dirpath) / name
            if p == OUT:
                continue
            if p.suffix in INCLUDE_EXTS:
                files.append(p)

    with OUT.open("w", encoding="utf-8") as out:
        out.write("# tunekey Codebase Dump\n\n")
        for p in files:
            rel = p.relative_to(ROOT)
            lang = p.suffix.lstrip(".")
            out.write(f"## `{rel}`\n\n```{lang}\n")
            out.write(p.read_text(encoding="utf-8", errors="replace"))
            out.write("\n```\n\n")

    print(f"Wrote {len(files)} files to {OUT}")

if __name__ == "__main__":
    main()

```

## `scripts/make-source-tarball.sh`

```sh
#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)"
if [[ -z "$version" ]]; then
  echo "could not read version from Cargo.toml" >&2
  exit 1
fi

tarball="tunekey-$version.tar.gz"
tmp_tar="$(mktemp)"
tar \
  --exclude='./target' \
  --exclude='./.git' \
  --exclude="./$tarball" \
  --transform="s,^\.,tunekey-$version," \
  -czf "$tmp_tar" .
mv "$tmp_tar" "$tarball"

echo "Created $tarball"

```

## `src/audio.rs`

```rs
use rodio::{Decoder, OutputStream, OutputStreamHandle, Sink, Source};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

struct FfmpegPcmSource {
    child: Child,
    stdout: BufReader<std::process::ChildStdout>,
}

impl FfmpegPcmSource {
    fn new_at(path: &Path, offset: Duration) -> Result<Self, String> {
        let mut cmd = Command::new("ffmpeg");
        if !offset.is_zero() {
            cmd.args(["-ss", &offset.as_secs().to_string()]);
        }
        let mut child = cmd
            .args(["-v", "quiet", "-i"])
            .arg(path)
            .args(["-f", "s16le", "-ac", "2", "-ar", "44100", "-"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("Failed to spawn ffmpeg: {}", e))?;

        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "Failed to capture ffmpeg stdout".to_string())?;

        Ok(Self {
            child,
            stdout: BufReader::new(stdout),
        })
    }
}

impl Drop for FfmpegPcmSource {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Iterator for FfmpegPcmSource {
    type Item = i16;

    fn next(&mut self) -> Option<Self::Item> {
        let mut buf = [0u8; 2];
        match self.stdout.read_exact(&mut buf) {
            Ok(()) => Some(i16::from_le_bytes(buf)),
            Err(_) => None,
        }
    }
}

impl Source for FfmpegPcmSource {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        44100
    }
    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

pub struct AudioEngine {
    _stream: OutputStream,
    stream_handle: OutputStreamHandle,
    sink: Option<Sink>,
    current_path: Option<PathBuf>,
    volume: f32,
    started_at: Option<Instant>,
    paused_at: Option<Duration>,
    seek_offset: Duration,
}

impl AudioEngine {
    pub fn new() -> Result<Self, String> {
        let (stream, stream_handle) =
            OutputStream::try_default().map_err(|e| format!("Audio output error: {}", e))?;
        Ok(Self {
            _stream: stream,
            stream_handle,
            sink: None,
            current_path: None,
            volume: 0.8,
            started_at: None,
            paused_at: None,
            seek_offset: Duration::ZERO,
        })
    }

    pub fn play_file(&mut self, path: &Path) -> Result<(), String> {
        self.stop();
        let path_buf = path.to_path_buf();
        let pure_rust = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let file = File::open(&path_buf).map_err(|e| format!("Failed to open {:?}: {}", path_buf, e))?;
            Decoder::new(BufReader::new(file)).map_err(|e| format!("Failed to decode {:?}: {}", path_buf, e))
        }));

        let sink = Sink::try_new(&self.stream_handle)
            .map_err(|e| format!("Failed to create audio sink: {}", e))?;
        sink.set_volume(self.volume);

        match pure_rust {
            Ok(Ok(source)) => {
                sink.append(source);
            }
            _ => {
                // Stream PCM directly from ffmpeg without buffering the whole file
                let source = FfmpegPcmSource::new_at(path, Duration::ZERO)?;
                sink.append(source);
            }
        }

        sink.play();

        self.sink = Some(sink);
        self.current_path = Some(path_buf);
        self.started_at = Some(Instant::now());
        self.paused_at = None;
        self.seek_offset = Duration::ZERO;
        Ok(())
    }

    pub fn pause(&mut self) {
        if let Some(sink) = &self.sink {
            if !sink.is_paused() {
                self.paused_at = Some(self.position());
                sink.pause();
            }
        }
    }

    pub fn resume(&mut self) {
        if let Some(sink) = &self.sink {
            if sink.is_paused() {
                if let Some(paused_pos) = self.paused_at.take() {
                    self.seek_offset = paused_pos;
                    self.started_at = Some(Instant::now());
                }
                sink.play();
            }
        }
    }

    pub fn stop(&mut self) {
        if let Some(sink) = self.sink.take() {
            sink.stop();
        }
        self.current_path = None;
        self.started_at = None;
        self.paused_at = None;
        self.seek_offset = Duration::ZERO;
    }

    pub fn set_volume(&mut self, vol: f32) {
        self.volume = vol.clamp(0.0, 1.0);
        if let Some(sink) = &self.sink {
            sink.set_volume(self.volume);
        }
    }

    pub fn seek(&mut self, target: Duration) -> Result<(), String> {
        if let Some(sink) = &self.sink {
            if sink.try_seek(target).is_ok() {
                self.seek_offset = target;
                if sink.is_paused() {
                    self.paused_at = Some(target);
                } else {
                    self.started_at = Some(Instant::now());
                }
                return Ok(());
            }
            // Fallback for streaming ffmpeg sources: respawn ffmpeg with -ss
            if let Some(path) = self.current_path.clone() {
                let was_paused = sink.is_paused();
                if let Some(old_sink) = self.sink.take() {
                    old_sink.stop();
                }
                let new_sink = Sink::try_new(&self.stream_handle)
                    .map_err(|e| format!("Failed to create audio sink: {}", e))?;
                new_sink.set_volume(self.volume);
                let source = FfmpegPcmSource::new_at(&path, target)?;
                new_sink.append(source);
                if was_paused {
                    new_sink.pause();
                    self.paused_at = Some(target);
                } else {
                    new_sink.play();
                    self.started_at = Some(Instant::now());
                    self.paused_at = None;
                }
                self.seek_offset = target;
                self.sink = Some(new_sink);
                return Ok(());
            }
            Err("Seek not supported".to_string())
        } else {
            Err("Nothing playing".to_string())
        }
    }

    pub fn position(&self) -> Duration {
        if let Some(paused) = self.paused_at {
            return paused;
        }
        if let Some(started) = self.started_at {
            return self.seek_offset + started.elapsed();
        }
        Duration::ZERO
    }

    pub fn is_finished(&self) -> bool {
        self.sink.as_ref().map(|s| s.empty()).unwrap_or(false)
    }
}

```

## `src/config.rs`

```rs
use ratatui::style::Color;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorConfig {
    pub accent: String,
    pub playing: String,
    pub border: String,
    pub highlight_bg: String,
    pub highlight_fg: String,
}

impl Default for ColorConfig {
    fn default() -> Self {
        Self {
            accent: "#00bcd4".to_string(),
            playing: "#4caf50".to_string(),
            border: "#52525b".to_string(),
            highlight_bg: "#fae38c".to_string(),
            highlight_fg: "#000000".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub music_dir: Option<String>,
    pub default_volume: u8,
    pub colors: ColorConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            music_dir: None,
            default_volume: 80,
            colors: ColorConfig::default(),
        }
    }
}

pub fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("tunekey")
        .join("config.json")
}

pub fn load_config() -> Config {
    let path = config_path();
    if let Ok(content) = std::fs::read_to_string(&path) {
        if let Ok(cfg) = serde_json::from_str::<Config>(&content) {
            return cfg;
        }
    }
    let default_cfg = Config::default();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(&default_cfg) {
        let _ = std::fs::write(&path, json);
    }
    default_cfg
}

pub fn parse_color(spec: &str, fallback: Color) -> Color {
    let s = spec.trim();
    if let Some(hex) = s.strip_prefix('#') {
        if hex.len() == 6 {
            if let (Ok(r), Ok(g), Ok(b)) = (
                u8::from_str_radix(&hex[0..2], 16),
                u8::from_str_radix(&hex[2..4], 16),
                u8::from_str_radix(&hex[4..6], 16),
            ) {
                return Color::Rgb(r, g, b);
            }
        }
    }
    match s.to_lowercase().as_str() {
        "black" => Color::Black,
        "red" => Color::Red,
        "green" => Color::Green,
        "yellow" => Color::Yellow,
        "lightyellow" => Color::LightYellow,
        "blue" => Color::Blue,
        "magenta" => Color::Magenta,
        "cyan" => Color::Cyan,
        "gray" | "grey" => Color::Gray,
        "darkgray" | "darkgrey" => Color::DarkGray,
        "white" => Color::White,
        _ => fallback,
    }
}

```

## `src/daemon.rs`

```rs
use crate::audio::AudioEngine;
use crate::ipc::{socket_path, IpcCommand, IpcResponse, PlayStatus, PlayerState};
use crate::playlist::{collect_audio_files, load_m3u, read_track_info, save_m3u};
use rand::Rng;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::time::Duration;

struct DaemonState {
    audio: AudioEngine,
    player: PlayerState,
    should_quit: bool,
}

impl DaemonState {
    fn new() -> Result<Self, String> {
        let cfg = crate::config::load_config();
        let mut audio = AudioEngine::new()?;
        let vol = (cfg.default_volume.min(100) as f32) / 100.0;
        audio.set_volume(vol);
        let mut player = PlayerState::default();
        player.volume = vol;
        Ok(Self {
            audio,
            player,
            should_quit: false,
        })
    }

    fn play_index(&mut self, idx: usize) -> IpcResponse {
        if idx >= self.player.playlist.len() {
            return IpcResponse::Error("Playlist index out of bounds".to_string());
        }
        let track = self.player.playlist[idx].clone();
        let path = track.path.clone();
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.audio.play_file(&path)
        }));
        match res {
            Ok(Ok(())) => {
                self.player.current_index = Some(idx);
                self.player.duration_secs = track.duration_secs;
                self.player.current_track = Some(track);
                self.player.status = PlayStatus::Playing;
                self.player.position_secs = 0;
                IpcResponse::Ok
            }
            Ok(Err(e)) => IpcResponse::Error(e),
            Err(_) => IpcResponse::Error(format!("Audio decoder panicked on {:?}", path)),
        }
    }

    fn next_track(&mut self) -> IpcResponse {
        let len = self.player.playlist.len();
        if len == 0 {
            self.audio.stop();
            self.player.status = PlayStatus::Stopped;
            self.player.current_index = None;
            self.player.current_track = None;
            return IpcResponse::Ok;
        }

        let next_idx = if self.player.shuffle && len > 1 {
            let mut rng = rand::thread_rng();
            let mut candidate = rng.gen_range(0..len);
            if Some(candidate) == self.player.current_index {
                candidate = (candidate + 1) % len;
            }
            candidate
        } else {
            match self.player.current_index {
                Some(i) if i + 1 < len => i + 1,
                Some(_) if self.player.repeat => 0,
                Some(_) => {
                    self.audio.stop();
                    self.player.status = PlayStatus::Stopped;
                    return IpcResponse::Ok;
                }
                None => 0,
            }
        };
        self.play_index(next_idx)
    }

    fn prev_track(&mut self) -> IpcResponse {
        let len = self.player.playlist.len();
        if len == 0 {
            return IpcResponse::Ok;
        }
        let prev_idx = match self.player.current_index {
            Some(0) => {
                if self.player.repeat {
                    len - 1
                } else {
                    0
                }
            }
            Some(i) => i - 1,
            None => 0,
        };
        self.play_index(prev_idx)
    }

    fn handle_command(&mut self, cmd: IpcCommand) -> IpcResponse {
        match cmd {
            IpcCommand::GetState => {
                self.player.position_secs = self.audio.position().as_secs();
                IpcResponse::State(self.player.clone())
            }
            IpcCommand::PlayIndex(idx) => self.play_index(idx),
            IpcCommand::PlayPath(path) => {
                let files = collect_audio_files(&path);
                if files.is_empty() {
                    return IpcResponse::Error("No audio files found".to_string());
                }
                let start_idx = self.player.playlist.len();
                for f in files {
                    self.player.playlist.push(read_track_info(&f));
                }
                self.play_index(start_idx)
            }
            IpcCommand::AddPath(path) => {
                let files = collect_audio_files(&path);
                if files.is_empty() {
                    return IpcResponse::Error("No audio files found".to_string());
                }
                for f in files {
                    self.player.playlist.push(read_track_info(&f));
                }
                IpcResponse::Ok
            }
            IpcCommand::RemoveIndex(idx) => {
                if idx < self.player.playlist.len() {
                    self.player.playlist.remove(idx);
                    if let Some(cur) = self.player.current_index {
                        if cur == idx {
                            self.audio.stop();
                            self.player.status = PlayStatus::Stopped;
                            self.player.current_index = None;
                            self.player.current_track = None;
                        } else if cur > idx {
                            self.player.current_index = Some(cur - 1);
                        }
                    }
                }
                IpcResponse::Ok
            }
            IpcCommand::ClearPlaylist => {
                self.audio.stop();
                self.player.playlist.clear();
                self.player.current_index = None;
                self.player.current_track = None;
                self.player.status = PlayStatus::Stopped;
                self.player.position_secs = 0;
                self.player.duration_secs = 0;
                IpcResponse::Ok
            }
            IpcCommand::TogglePause => {
                match self.player.status {
                    PlayStatus::Playing => {
                        self.audio.pause();
                        self.player.status = PlayStatus::Paused;
                    }
                    PlayStatus::Paused => {
                        self.audio.resume();
                        self.player.status = PlayStatus::Playing;
                    }
                    PlayStatus::Stopped => {
                        if let Some(idx) = self.player.current_index {
                            return self.play_index(idx);
                        } else if !self.player.playlist.is_empty() {
                            return self.play_index(0);
                        }
                    }
                }
                IpcResponse::Ok
            }
            IpcCommand::Stop => {
                self.audio.stop();
                self.player.status = PlayStatus::Stopped;
                self.player.position_secs = 0;
                IpcResponse::Ok
            }
            IpcCommand::Next => self.next_track(),
            IpcCommand::Prev => self.prev_track(),
            IpcCommand::SeekRelative(delta) => {
                let cur = self.audio.position().as_secs() as i64;
                let target = (cur + delta).max(0) as u64;
                match self.audio.seek(Duration::from_secs(target)) {
                    Ok(()) => {
                        self.player.position_secs = target;
                        IpcResponse::Ok
                    }
                    Err(e) => IpcResponse::Error(e),
                }
            }
            IpcCommand::SeekAbsolute(secs) => match self.audio.seek(Duration::from_secs(secs)) {
                Ok(()) => {
                    self.player.position_secs = secs;
                    IpcResponse::Ok
                }
                Err(e) => IpcResponse::Error(e),
            },
            IpcCommand::SetVolume(vol) => {
                let clamped = vol.clamp(0.0, 1.0);
                self.audio.set_volume(clamped);
                self.player.volume = clamped;
                IpcResponse::Ok
            }
            IpcCommand::ToggleShuffle => {
                self.player.shuffle = !self.player.shuffle;
                IpcResponse::Ok
            }
            IpcCommand::ToggleRepeat => {
                self.player.repeat = !self.player.repeat;
                IpcResponse::Ok
            }
            IpcCommand::ToggleAutoNext => {
                self.player.auto_next = !self.player.auto_next;
                IpcResponse::Ok
            }
            IpcCommand::SaveM3u(path) => match save_m3u(&path, &self.player.playlist) {
                Ok(()) => IpcResponse::Ok,
                Err(e) => IpcResponse::Error(e),
            },
            IpcCommand::LoadM3u(path) => match load_m3u(&path) {
                Ok(tracks) => {
                    self.player.playlist = tracks;
                    IpcResponse::Ok
                }
                Err(e) => IpcResponse::Error(e),
            },
            IpcCommand::Shutdown => {
                self.audio.stop();
                self.should_quit = true;
                IpcResponse::Ok
            }
        }
    }

    fn tick(&mut self) {
        if self.player.status == PlayStatus::Playing && self.audio.is_finished() {
            if self.player.auto_next {
                self.next_track();
            } else if self.player.repeat {
                if let Some(idx) = self.player.current_index {
                    self.play_index(idx);
                }
            } else {
                self.audio.stop();
                self.player.status = PlayStatus::Stopped;
            }
        }
    }
}

fn handle_client(stream: UnixStream, state: &mut DaemonState) {
    let _ = stream.set_nonblocking(false);
    let mut reader = BufReader::new(&stream);
    let mut line = String::new();
    if reader.read_line(&mut line).is_ok() && !line.trim().is_empty() {
        let resp = match serde_json::from_str::<IpcCommand>(&line) {
            Ok(cmd) => state.handle_command(cmd),
            Err(e) => IpcResponse::Error(format!("Invalid command: {}", e)),
        };
        if let Ok(json) = serde_json::to_string(&resp) {
            let mut writer = stream;
            let _ = writeln!(writer, "{}", json);
            let _ = writer.flush();
        }
    }
}

pub fn run_daemon() -> Result<(), String> {
    let sock: PathBuf = socket_path();
    if sock.exists() {
        let _ = std::fs::remove_file(&sock);
    }

    let listener = UnixListener::bind(&sock)
        .map_err(|e| format!("Failed to bind socket {:?}: {}", sock, e))?;
    listener
        .set_nonblocking(true)
        .map_err(|e| format!("Failed to set nonblocking: {}", e))?;

    let mut state = DaemonState::new()?;

    while !state.should_quit {
        match listener.accept() {
            Ok((stream, _)) => handle_client(stream, &mut state),
            Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(80));
            }
            Err(_) => {
                std::thread::sleep(Duration::from_millis(80));
            }
        }
        state.tick();
    }

    let _ = std::fs::remove_file(&sock);
    Ok(())
}

```

## `src/ipc.rs`

```rs
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Command as ProcessCommand, Stdio};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlayStatus {
    Playing,
    Paused,
    Stopped,
}

impl std::fmt::Display for PlayStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PlayStatus::Playing => write!(f, "playing"),
            PlayStatus::Paused => write!(f, "paused"),
            PlayStatus::Stopped => write!(f, "stopped"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackInfo {
    pub path: PathBuf,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerState {
    pub status: PlayStatus,
    pub current_index: Option<usize>,
    pub current_track: Option<TrackInfo>,
    pub position_secs: u64,
    pub duration_secs: u64,
    pub volume: f32,
    pub shuffle: bool,
    pub repeat: bool,
    pub auto_next: bool,
    pub playlist: Vec<TrackInfo>,
}

impl Default for PlayerState {
    fn default() -> Self {
        Self {
            status: PlayStatus::Stopped,
            current_index: None,
            current_track: None,
            position_secs: 0,
            duration_secs: 0,
            volume: 0.8,
            shuffle: false,
            repeat: false,
            auto_next: true,
            playlist: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IpcCommand {
    GetState,
    PlayIndex(usize),
    PlayPath(PathBuf),
    AddPath(PathBuf),
    RemoveIndex(usize),
    ClearPlaylist,
    TogglePause,
    Stop,
    Next,
    Prev,
    SeekRelative(i64),
    SeekAbsolute(u64),
    SetVolume(f32),
    ToggleShuffle,
    ToggleRepeat,
    ToggleAutoNext,
    SaveM3u(PathBuf),
    LoadM3u(PathBuf),
    Shutdown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IpcResponse {
    State(PlayerState),
    Ok,
    Error(String),
}

pub fn socket_path() -> PathBuf {
    if let Some(runtime_dir) = dirs::runtime_dir() {
        runtime_dir.join("tunekey.sock")
    } else {
        PathBuf::from(format!("/tmp/tunekey-{}.sock", std::process::id()))
    }
}

pub fn send_command(cmd: &IpcCommand) -> Result<IpcResponse, String> {
    let path = socket_path();
    let mut stream = UnixStream::connect(&path)
        .map_err(|e| format!("Failed to connect to tunekey daemon at {:?}: {}", path, e))?;
    stream
        .set_read_timeout(Some(Duration::from_secs(2)))
        .ok();
    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .ok();

    let json = serde_json::to_string(cmd).map_err(|e| e.to_string())?;
    writeln!(stream, "{}", json).map_err(|e| e.to_string())?;
    stream.flush().map_err(|e| e.to_string())?;

    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).map_err(|e| e.to_string())?;
    serde_json::from_str(&line).map_err(|e| e.to_string())
}

pub fn is_daemon_running() -> bool {
    UnixStream::connect(socket_path()).is_ok()
}

pub fn ensure_daemon() -> Result<(), String> {
    if is_daemon_running() {
        return Ok(());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    ProcessCommand::new(exe)
        .arg("daemon")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("Failed to spawn daemon: {}", e))?;

    for _ in 0..30 {
        std::thread::sleep(Duration::from_millis(50));
        if is_daemon_running() {
            return Ok(());
        }
    }
    Err("Timed out waiting for tunekey daemon to start".to_string())
}

```

## `src/main.rs`

```rs
mod audio;
mod config;
mod daemon;
mod ipc;
mod playlist;
mod tui;

use clap::{Parser, Subcommand};
use ipc::{ensure_daemon, is_daemon_running, send_command, IpcCommand, IpcResponse};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "tunekey", version, about = "Hybrid mocp + cmus terminal music player")]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Run background audio daemon
    Daemon,
    /// Print player status (cmus-remote -Q compatible for WezTerm)
    Status,
    /// Toggle play/pause
    Toggle,
    /// Play next track
    Next,
    /// Play previous track
    Prev,
    /// Stop playback
    Stop,
    /// Play a file or directory
    Play { path: PathBuf },
    /// Add a file or directory to playlist
    Add { path: PathBuf },
    /// Set volume (0-100)
    Volume { level: u8 },
    /// Shutdown background daemon
    Quit,
}

fn main() {
    let cli = Cli::parse();

    let result = match cli.command {
        None => tui::run_tui(),
        Some(Commands::Daemon) => daemon::run_daemon(),
        Some(Commands::Status) => {
            if !is_daemon_running() {
                println!("status stopped");
                return;
            }
            match send_command(&IpcCommand::GetState) {
                Ok(IpcResponse::State(state)) => {
                    println!("status {}", state.status);
                    if let Some(track) = state.current_track {
                        println!("file {}", track.path.display());
                        println!("tag artist {}", track.artist);
                        println!("tag title {}", track.title);
                        println!("duration {}", track.duration_secs);
                        println!("position {}", state.position_secs);
                    }
                    Ok(())
                }
                Ok(IpcResponse::Error(e)) => Err(e),
                Err(e) => Err(e),
                _ => Ok(()),
            }
        }
        Some(Commands::Toggle) => send_and_print(IpcCommand::TogglePause),
        Some(Commands::Next) => send_and_print(IpcCommand::Next),
        Some(Commands::Prev) => send_and_print(IpcCommand::Prev),
        Some(Commands::Stop) => send_and_print(IpcCommand::Stop),
        Some(Commands::Play { path }) => {
            if let Err(e) = ensure_daemon() {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            send_and_print(IpcCommand::PlayPath(path))
        }
        Some(Commands::Add { path }) => {
            if let Err(e) = ensure_daemon() {
                eprintln!("Error: {}", e);
                std::process::exit(1);
            }
            send_and_print(IpcCommand::AddPath(path))
        }
        Some(Commands::Volume { level }) => {
            send_and_print(IpcCommand::SetVolume((level.min(100) as f32) / 100.0))
        }
        Some(Commands::Quit) => send_and_print(IpcCommand::Shutdown),
    };

    if let Err(e) = result {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn send_and_print(cmd: IpcCommand) -> Result<(), String> {
    match send_command(&cmd)? {
        IpcResponse::Ok | IpcResponse::State(_) => Ok(()),
        IpcResponse::Error(e) => Err(e),
    }
}

```

## `src/playlist.rs`

```rs
use crate::ipc::TrackInfo;
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::probe::Probe;
use lofty::tag::Accessor;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

const AUDIO_EXTENSIONS: &[&str] = &["mp3", "flac", "wav", "ogg", "m4a", "aac", "opus"];

pub fn is_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| AUDIO_EXTENSIONS.contains(&e.to_lowercase().as_str()))
        .unwrap_or(false)
}

pub fn read_track_info(path: &Path) -> TrackInfo {
    let fallback_title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown")
        .to_string();

    if let Ok(tagged_file) = Probe::open(path).and_then(|p| p.read()) {
        let duration_secs = tagged_file.properties().duration().as_secs();
        let tag = tagged_file
            .primary_tag()
            .or_else(|| tagged_file.first_tag());

        let (title, artist, album) = if let Some(t) = tag {
            (
                t.title()
                    .map(|s| s.to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| fallback_title.clone()),
                t.artist()
                    .map(|s| s.to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "Unknown Artist".to_string()),
                t.album()
                    .map(|s| s.to_string())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_default(),
            )
        } else {
            (fallback_title, "Unknown Artist".to_string(), String::new())
        };

        TrackInfo {
            path: path.to_path_buf(),
            title,
            artist,
            album,
            duration_secs,
        }
    } else {
        TrackInfo {
            path: path.to_path_buf(),
            title: fallback_title,
            artist: "Unknown Artist".to_string(),
            album: String::new(),
            duration_secs: 0,
        }
    }
}

pub fn collect_audio_files(path: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    if path.is_file() {
        if is_audio_file(path) {
            files.push(path.to_path_buf());
        }
    } else if path.is_dir() {
        if let Ok(entries) = std::fs::read_dir(path) {
            let mut dirs_to_visit = Vec::new();
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    dirs_to_visit.push(p);
                } else if is_audio_file(&p) {
                    files.push(p);
                }
            }
            dirs_to_visit.sort();
            files.sort();
            for d in dirs_to_visit {
                files.extend(collect_audio_files(&d));
            }
        }
    }
    files
}

pub fn save_m3u(path: &Path, playlist: &[TrackInfo]) -> Result<(), String> {
    let mut file = File::create(path).map_err(|e| format!("Failed to create m3u: {}", e))?;
    writeln!(file, "#EXTM3U").map_err(|e| e.to_string())?;
    for track in playlist {
        writeln!(
            file,
            "#EXTINF:{},{} - {}",
            track.duration_secs, track.artist, track.title
        )
        .map_err(|e| e.to_string())?;
        writeln!(file, "{}", track.path.display()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn load_m3u(path: &Path) -> Result<Vec<TrackInfo>, String> {
    let file = File::open(path).map_err(|e| format!("Failed to open m3u: {}", e))?;
    let reader = BufReader::new(file);
    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    let mut tracks = Vec::new();

    for line in reader.lines().map_while(Result::ok) {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let p = PathBuf::from(trimmed);
        let resolved = if p.is_absolute() { p } else { base_dir.join(p) };
        if resolved.exists() && is_audio_file(&resolved) {
            tracks.push(read_track_info(&resolved));
        }
    }
    Ok(tracks)
}

```

## `src/tui.rs`

```rs
use crate::config::{load_config, parse_color};
use crate::ipc::{ensure_daemon, send_command, IpcCommand, IpcResponse, PlayStatus, PlayerState};
use crate::playlist::is_audio_file;
use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph},
    Frame, Terminal,
};
use std::io;
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pane {
    Browser,
    Playlist,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InputMode {
    Normal,
    Search,
    Command,
}

#[derive(Clone, Copy)]
struct Theme {
    name: &'static str,
    accent: Color,
    playing: Color,
    border: Color,
    highlight_bg: Color,
    highlight_fg: Color,
}

const THEMES: &[Theme] = &[
    Theme {
        name: "Default",
        accent: Color::Cyan,
        playing: Color::Green,
        border: Color::DarkGray,
        highlight_bg: Color::Rgb(250, 227, 140),
        highlight_fg: Color::Black,
    },
    Theme {
        name: "Gruvbox",
        accent: Color::Yellow,
        playing: Color::LightGreen,
        border: Color::Gray,
        highlight_bg: Color::Rgb(60, 56, 54),
        highlight_fg: Color::White,
    },
    Theme {
        name: "TokyoNight",
        accent: Color::Blue,
        playing: Color::Magenta,
        border: Color::DarkGray,
        highlight_bg: Color::Rgb(41, 46, 66),
        highlight_fg: Color::White,
    },
];

struct BrowserEntry {
    name: String,
    path: PathBuf,
    is_dir: bool,
}

struct App {
    active_pane: Pane,
    input_mode: InputMode,
    input_buffer: String,
    search_query: String,
    show_help: bool,
    theme_idx: usize,
    custom_theme: Option<Theme>,
    status_msg: Option<String>,
    pending_g: bool,

    current_dir: PathBuf,
    browser_entries: Vec<BrowserEntry>,
    browser_state: ListState,
    playlist_state: ListState,
    player: PlayerState,
}

impl App {
    fn new() -> Self {
        let cfg = load_config();
        let start_dir = cfg
            .music_dir
            .as_deref()
            .map(PathBuf::from)
            .filter(|p| p.exists())
            .or_else(|| dirs::audio_dir().filter(|p| p.exists()))
            .or_else(dirs::home_dir)
            .unwrap_or_else(|| PathBuf::from("."));

        let custom_theme = Theme {
            name: "Custom",
            accent: parse_color(&cfg.colors.accent, Color::Cyan),
            playing: parse_color(&cfg.colors.playing, Color::Green),
            border: parse_color(&cfg.colors.border, Color::DarkGray),
            highlight_bg: parse_color(&cfg.colors.highlight_bg, Color::Rgb(250, 227, 140)),
            highlight_fg: parse_color(&cfg.colors.highlight_fg, Color::Black),
        };

        let mut app = Self {
            active_pane: Pane::Browser,
            input_mode: InputMode::Normal,
            input_buffer: String::new(),
            search_query: String::new(),
            show_help: false,
            theme_idx: 0,
            custom_theme: Some(custom_theme),
            status_msg: None,
            pending_g: false,
            current_dir: start_dir,
            browser_entries: Vec::new(),
            browser_state: ListState::default(),
            playlist_state: ListState::default(),
            player: PlayerState::default(),
        };
        app.refresh_browser();
        app.refresh_player();
        app
    }

    fn theme(&self) -> Theme {
        if self.theme_idx == 0 {
            if let Some(t) = self.custom_theme {
                return t;
            }
        }
        THEMES[self.theme_idx % THEMES.len()]
    }

    fn refresh_player(&mut self) {
        if let Ok(IpcResponse::State(state)) = send_command(&IpcCommand::GetState) {
            self.player = state;
            if !self.player.playlist.is_empty() && self.playlist_state.selected().is_none() {
                self.playlist_state.select(Some(0));
            }
        }
    }

    fn refresh_browser(&mut self) {
        self.browser_entries.clear();
        if let Some(parent) = self.current_dir.parent() {
            self.browser_entries.push(BrowserEntry {
                name: "..".to_string(),
                path: parent.to_path_buf(),
                is_dir: true,
            });
        }

        if let Ok(entries) = std::fs::read_dir(&self.current_dir) {
            let mut dirs = Vec::new();
            let mut files = Vec::new();

            for entry in entries.flatten() {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with('.') {
                    continue;
                }
                if !self.search_query.is_empty()
                    && !name.to_lowercase().contains(&self.search_query.to_lowercase())
                {
                    continue;
                }
                if path.is_dir() {
                    dirs.push(BrowserEntry {
                        name: format!("{}/", name),
                        path,
                        is_dir: true,
                    });
                } else if is_audio_file(&path) {
                    files.push(BrowserEntry {
                        name,
                        path,
                        is_dir: false,
                    });
                }
            }
            dirs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
            files.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
            self.browser_entries.extend(dirs);
            self.browser_entries.extend(files);
        }

        if self.browser_entries.is_empty() {
            self.browser_state.select(None);
        } else {
            self.browser_state.select(Some(0));
        }
    }

    fn move_selection(&mut self, delta: isize) {
        let (state, len) = match self.active_pane {
            Pane::Browser => (&mut self.browser_state, self.browser_entries.len()),
            Pane::Playlist => (&mut self.playlist_state, self.player.playlist.len()),
        };
        if len == 0 {
            state.select(None);
            return;
        }
        let cur = state.selected().unwrap_or(0) as isize;
        let next = (cur + delta).clamp(0, (len - 1) as isize) as usize;
        state.select(Some(next));
    }

    fn jump_top(&mut self) {
        match self.active_pane {
            Pane::Browser if !self.browser_entries.is_empty() => self.browser_state.select(Some(0)),
            Pane::Playlist if !self.player.playlist.is_empty() => {
                self.playlist_state.select(Some(0))
            }
            _ => {}
        }
    }

    fn jump_bottom(&mut self) {
        match self.active_pane {
            Pane::Browser if !self.browser_entries.is_empty() => {
                self.browser_state.select(Some(self.browser_entries.len() - 1));
            }
            Pane::Playlist if !self.player.playlist.is_empty() => {
                self.playlist_state
                    .select(Some(self.player.playlist.len() - 1));
            }
            _ => {}
        }
    }

    fn handle_enter(&mut self) {
        match self.active_pane {
            Pane::Browser => {
                if let Some(idx) = self.browser_state.selected() {
                    if let Some(entry) = self.browser_entries.get(idx) {
                        let path = entry.path.clone();
                        let is_dir = entry.is_dir;
                        if is_dir {
                            self.current_dir = path;
                            self.search_query.clear();
                            self.refresh_browser();
                        } else {
                            match send_command(&IpcCommand::PlayPath(path)) {
                                Ok(IpcResponse::Error(e)) => self.status_msg = Some(format!("Play error: {}", e)),
                                Err(e) => self.status_msg = Some(format!("IPC error: {}", e)),
                                _ => self.status_msg = None,
                            }
                            self.refresh_player();
                        }
                    }
                }
            }
            Pane::Playlist => {
                if let Some(idx) = self.playlist_state.selected() {
                    match send_command(&IpcCommand::PlayIndex(idx)) {
                        Ok(IpcResponse::Error(e)) => self.status_msg = Some(format!("Play error: {}", e)),
                        Err(e) => self.status_msg = Some(format!("IPC error: {}", e)),
                        _ => self.status_msg = None,
                    }
                    self.refresh_player();
                }
            }
        }
    }

    fn execute_command(&mut self, raw: &str) -> bool {
        let trimmed = raw.trim();
        let mut parts = trimmed.splitn(2, ' ');
        let cmd = parts.next().unwrap_or("");
        let arg = parts.next().unwrap_or("").trim();

        match cmd {
            "q" | "quit" => return true,
            "quit-daemon" | "qa" => {
                let _ = send_command(&IpcCommand::Shutdown);
                return true;
            }
            "add" if !arg.is_empty() => {
                let p = PathBuf::from(arg);
                match send_command(&IpcCommand::AddPath(p)) {
                    Ok(IpcResponse::Ok) => self.status_msg = Some(format!("Added {}", arg)),
                    Ok(IpcResponse::Error(e)) => self.status_msg = Some(e),
                    _ => {}
                }
                self.refresh_player();
            }
            "seek" if !arg.is_empty() => {
                if let Ok(secs) = arg.parse::<u64>() {
                    let _ = send_command(&IpcCommand::SeekAbsolute(secs));
                }
            }
            "save" if !arg.is_empty() => {
                let p = PathBuf::from(arg);
                match send_command(&IpcCommand::SaveM3u(p)) {
                    Ok(IpcResponse::Ok) => self.status_msg = Some(format!("Saved {}", arg)),
                    Ok(IpcResponse::Error(e)) => self.status_msg = Some(e),
                    _ => {}
                }
            }
            "load" if !arg.is_empty() => {
                let p = PathBuf::from(arg);
                match send_command(&IpcCommand::LoadM3u(p)) {
                    Ok(IpcResponse::Ok) => self.status_msg = Some(format!("Loaded {}", arg)),
                    Ok(IpcResponse::Error(e)) => self.status_msg = Some(e),
                    _ => {}
                }
                self.refresh_player();
            }
            "clear" => {
                let _ = send_command(&IpcCommand::ClearPlaylist);
                self.refresh_player();
            }
            "theme" => {
                self.theme_idx = (self.theme_idx + 1) % THEMES.len();
                self.status_msg = Some(format!("Theme: {}", self.theme().name));
            }
            _ => {
                self.status_msg = Some(format!("Unknown command: {}", cmd));
            }
        }
        false
    }

    fn handle_key(&mut self, key: KeyEvent) -> bool {
        if self.show_help {
            match key.code {
                KeyCode::Esc | KeyCode::Char('?') | KeyCode::Char('q') => self.show_help = false,
                _ => {}
            }
            return false;
        }

        match self.input_mode {
            InputMode::Search => match key.code {
                KeyCode::Esc => {
                    self.input_mode = InputMode::Normal;
                    self.input_buffer.clear();
                    self.search_query.clear();
                    self.refresh_browser();
                }
                KeyCode::Enter => {
                    self.input_mode = InputMode::Normal;
                    self.search_query = self.input_buffer.clone();
                    self.refresh_browser();
                }
                KeyCode::Backspace => {
                    self.input_buffer.pop();
                    self.search_query = self.input_buffer.clone();
                    self.refresh_browser();
                }
                KeyCode::Char(c) => {
                    self.input_buffer.push(c);
                    self.search_query = self.input_buffer.clone();
                    self.refresh_browser();
                }
                _ => {}
            },
            InputMode::Command => match key.code {
                KeyCode::Esc => {
                    self.input_mode = InputMode::Normal;
                    self.input_buffer.clear();
                }
                KeyCode::Enter => {
                    let cmd = self.input_buffer.clone();
                    self.input_mode = InputMode::Normal;
                    self.input_buffer.clear();
                    return self.execute_command(&cmd);
                }
                KeyCode::Backspace => {
                    self.input_buffer.pop();
                }
                KeyCode::Char(c) => {
                    self.input_buffer.push(c);
                }
                _ => {}
            },
            InputMode::Normal => {
                if key.code != KeyCode::Char('g') {
                    self.pending_g = false;
                }
                match key.code {
                    KeyCode::Char('q') => return true,
                    KeyCode::Char('Q') => {
                        let _ = send_command(&IpcCommand::Shutdown);
                        return true;
                    }
                    KeyCode::Char('?') => self.show_help = true,
                    KeyCode::Tab => {
                        self.active_pane = match self.active_pane {
                            Pane::Browser => Pane::Playlist,
                            Pane::Playlist => Pane::Browser,
                        };
                    }
                    KeyCode::Char('j') | KeyCode::Down => self.move_selection(1),
                    KeyCode::Char('k') | KeyCode::Up => self.move_selection(-1),
                    KeyCode::Char('g') => {
                        if self.pending_g {
                            self.jump_top();
                            self.pending_g = false;
                        } else {
                            self.pending_g = true;
                        }
                    }
                    KeyCode::Char('G') => self.jump_bottom(),
                    KeyCode::Char('h') | KeyCode::Left => {
                        if self.active_pane == Pane::Browser {
                            if let Some(parent) = self.current_dir.parent() {
                                self.current_dir = parent.to_path_buf();
                                self.refresh_browser();
                            }
                        } else {
                            let _ = send_command(&IpcCommand::SeekRelative(-5));
                            self.refresh_player();
                        }
                    }
                    KeyCode::Char('l') | KeyCode::Right => {
                        if self.active_pane == Pane::Browser {
                            self.handle_enter();
                        } else {
                            let _ = send_command(&IpcCommand::SeekRelative(5));
                            self.refresh_player();
                        }
                    }
                    KeyCode::Enter => self.handle_enter(),
                    KeyCode::Char('a') => {
                        if self.active_pane == Pane::Browser {
                            if let Some(idx) = self.browser_state.selected() {
                                if let Some(entry) = self.browser_entries.get(idx) {
                                    if entry.name != ".." {
                                        let _ =
                                            send_command(&IpcCommand::AddPath(entry.path.clone()));
                                        self.refresh_player();
                                    }
                                }
                            }
                        }
                    }
                    KeyCode::Char('d') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        self.move_selection(10);
                    }
                    KeyCode::Char('d') => {
                        if self.active_pane == Pane::Playlist {
                            if let Some(idx) = self.playlist_state.selected() {
                                let _ = send_command(&IpcCommand::RemoveIndex(idx));
                                self.refresh_player();
                            }
                        }
                    }
                    KeyCode::Char('c') => {
                        if self.active_pane == Pane::Playlist {
                            let _ = send_command(&IpcCommand::ClearPlaylist);
                            self.refresh_player();
                        }
                    }
                    KeyCode::Char(' ') | KeyCode::Char('p') => {
                        let _ = send_command(&IpcCommand::TogglePause);
                        self.refresh_player();
                    }
                    KeyCode::Char('s') => {
                        let _ = send_command(&IpcCommand::Stop);
                        self.refresh_player();
                    }
                    KeyCode::Char('n') => {
                        let _ = send_command(&IpcCommand::Next);
                        self.refresh_player();
                    }
                    KeyCode::Char('[') => {
                        let _ = send_command(&IpcCommand::SeekRelative(-5));
                        self.refresh_player();
                    }
                    KeyCode::Char(']') => {
                        let _ = send_command(&IpcCommand::SeekRelative(5));
                        self.refresh_player();
                    }
                    KeyCode::Char('<') => {
                        let _ = send_command(&IpcCommand::SeekRelative(-30));
                        self.refresh_player();
                    }
                    KeyCode::Char('>') => {
                        let _ = send_command(&IpcCommand::SeekRelative(30));
                        self.refresh_player();
                    }
                    KeyCode::Char('b') => {
                        let _ = send_command(&IpcCommand::Prev);
                        self.refresh_player();
                    }
                    KeyCode::Char('S') => {
                        let _ = send_command(&IpcCommand::ToggleShuffle);
                        self.refresh_player();
                    }
                    KeyCode::Char('R') => {
                        let _ = send_command(&IpcCommand::ToggleRepeat);
                        self.refresh_player();
                    }
                    KeyCode::Char('X') => {
                        let _ = send_command(&IpcCommand::ToggleAutoNext);
                        self.refresh_player();
                    }
                    KeyCode::Char('+') | KeyCode::Char('=') => {
                        let _ =
                            send_command(&IpcCommand::SetVolume((self.player.volume + 0.05).min(1.0)));
                        self.refresh_player();
                    }
                    KeyCode::Char('-') => {
                        let _ =
                            send_command(&IpcCommand::SetVolume((self.player.volume - 0.05).max(0.0)));
                        self.refresh_player();
                    }
                    KeyCode::Char('T') => {
                        self.theme_idx = (self.theme_idx + 1) % THEMES.len();
                    }
                    KeyCode::Char('/') => {
                        self.input_mode = InputMode::Search;
                        self.input_buffer.clear();
                    }
                    KeyCode::Char(':') => {
                        self.input_mode = InputMode::Command;
                        self.input_buffer.clear();
                    }
                    KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        self.move_selection(-10);
                    }
                    _ => {}
                }
            }
        }
        false
    }
}

fn format_time(secs: u64) -> String {
    format!("{:02}:{:02}", secs / 60, secs % 60)
}

fn draw_ui(f: &mut Frame, app: &mut App) {
    let theme = app.theme();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(5), Constraint::Length(5)])
        .split(f.area());

    let panes = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(45), Constraint::Percentage(55)])
        .split(chunks[0]);

    // Left Pane: Browser
    let browser_title = format!(" Browser: {} ", app.current_dir.display());
    let browser_border = if app.active_pane == Pane::Browser {
        theme.accent
    } else {
        theme.border
    };
    let browser_items: Vec<ListItem> = app
        .browser_entries
        .iter()
        .map(|e| {
            let style = if e.is_dir {
                Style::default().fg(theme.accent).add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            ListItem::new(Line::from(Span::styled(e.name.clone(), style)))
        })
        .collect();

    let browser_list = List::new(browser_items)
        .block(
            Block::default()
                .title(browser_title)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(browser_border)),
        )
        .highlight_style(
            Style::default()
                .bg(theme.highlight_bg)
                .fg(theme.highlight_fg)
                .add_modifier(Modifier::BOLD),
        );
    f.render_stateful_widget(browser_list, panes[0], &mut app.browser_state);

    // Right Pane: Playlist
    let playlist_title = format!(" Playlist ({}) ", app.player.playlist.len());
    let playlist_border = if app.active_pane == Pane::Playlist {
        theme.accent
    } else {
        theme.border
    };
    let playlist_items: Vec<ListItem> = app
        .player
        .playlist
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let is_cur = app.player.current_index == Some(i);
            let prefix = if is_cur {
                match app.player.status {
                    PlayStatus::Playing => "▶ ",
                    PlayStatus::Paused => "⏸ ",
                    PlayStatus::Stopped => "■ ",
                }
            } else {
                "  "
            };
            let style = if is_cur {
                Style::default()
                    .fg(theme.playing)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            let text = format!(
                "{}{}. {} - {} [{}]",
                prefix,
                i + 1,
                t.artist,
                t.title,
                format_time(t.duration_secs)
            );
            ListItem::new(Line::from(Span::styled(text, style)))
        })
        .collect();

    let playlist_list = List::new(playlist_items)
        .block(
            Block::default()
                .title(playlist_title)
                .borders(Borders::ALL)
                .border_style(Style::default().fg(playlist_border)),
        )
        .highlight_style(
            Style::default()
                .bg(theme.highlight_bg)
                .fg(theme.highlight_fg)
                .add_modifier(Modifier::BOLD),
        );
    f.render_stateful_widget(playlist_list, panes[1], &mut app.playlist_state);

    // Bottom Bar
    let bottom_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(
            Block::default()
                .borders(Borders::TOP)
                .border_style(Style::default().fg(theme.border))
                .inner(chunks[1]),
        );

    f.render_widget(
        Block::default()
            .borders(Borders::TOP)
            .border_style(Style::default().fg(theme.border)),
        chunks[1],
    );

    let (status_icon, status_color) = match app.player.status {
        PlayStatus::Playing => ("▶ PLAYING", theme.playing),
        PlayStatus::Paused => ("⏸ PAUSED", Color::Yellow),
        PlayStatus::Stopped => ("■ STOPPED", Color::DarkGray),
    };

    let track_line = if let Some(t) = &app.player.current_track {
        Line::from(vec![
            Span::styled(
                format!(" {} ", status_icon),
                Style::default().fg(status_color).add_modifier(Modifier::BOLD),
            ),
            Span::raw(format!("{} - {}", t.artist, t.title)),
            Span::styled(
                format!(
                    "  [{}/{}]",
                    format_time(app.player.position_secs),
                    format_time(app.player.duration_secs)
                ),
                Style::default().fg(theme.accent),
            ),
        ])
    } else {
        Line::from(Span::styled(
            " ■ STOPPED  No track loaded",
            Style::default().fg(Color::DarkGray),
        ))
    };
    f.render_widget(Paragraph::new(track_line), bottom_chunks[0]);

    let ratio = if app.player.duration_secs > 0 {
        (app.player.position_secs as f64 / app.player.duration_secs as f64).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let bar_width = bottom_chunks[1].width.saturating_sub(2) as usize;
    let filled = ((bar_width as f64) * ratio).round() as usize;
    let filled = filled.min(bar_width);
    let remaining = bar_width.saturating_sub(filled).saturating_sub(1);
    let bar_line = Line::from(vec![
        Span::raw(" "),
        Span::styled("━".repeat(filled), Style::default().fg(theme.accent)),
        Span::styled("●", Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
        Span::styled("─".repeat(remaining), Style::default().fg(Color::DarkGray)),
    ]);
    f.render_widget(Paragraph::new(bar_line), bottom_chunks[1]);

    let status_line = match app.input_mode {
        InputMode::Search => format!("/{}", app.input_buffer),
        InputMode::Command => format!(":{}", app.input_buffer),
        InputMode::Normal => {
            let flags = format!(
                "Vol: {}% | [S]huffle:{} [R]epeat:{} [X]Auto:{} | ?:Help  q:Detach",
                (app.player.volume * 100.0).round() as u32,
                if app.player.shuffle { "ON" } else { "off" },
                if app.player.repeat { "ON" } else { "off" },
                if app.player.auto_next { "ON" } else { "off" },
            );
            if let Some(msg) = &app.status_msg {
                format!("{} | {}", msg, flags)
            } else {
                flags
            }
        }
    };
    let footer = Paragraph::new(status_line).style(Style::default().fg(Color::Gray));
    f.render_widget(footer, bottom_chunks[2]);

    // Help Overlay
    if app.show_help {
        let area = centered_rect(70, 75, f.area());
        f.render_widget(Clear, area);
        let help_text = vec![
            Line::from(Span::styled(
                "tunekey - Hybrid mocp + cmus Help",
                Style::default().fg(theme.accent).add_modifier(Modifier::BOLD),
            )),
            Line::from(""),
            Line::from("Navigation (Vim-style):"),
            Line::from("  j/k, Down/Up   Move cursor"),
            Line::from("  h/l, Left/Right Dir up/enter (Browser) | Seek -/+5s (Playlist)"),
            Line::from("  gg / G         Jump to top / bottom"),
            Line::from("  Tab            Switch pane (Browser <-> Playlist)"),
            Line::from("  /              Search/filter in Browser"),
            Line::from("  :              Command mode (:add, :seek, :save, :load, :clear, :theme, :q)"),
            Line::from(""),
            Line::from("Playback & Playlist:"),
            Line::from("  Enter          Play file / Enter dir / Play selected track"),
            Line::from("  a              Add file/folder to playlist"),
            Line::from("  d / c          Remove track / Clear playlist"),
            Line::from("  Space / p      Play / Pause"),
            Line::from("  n / b / s      Next / Prev / Stop"),
            Line::from("  [ / ]          Seek -5s / +5s (global)"),
            Line::from("  < / >          Seek -30s / +30s (global)"),
            Line::from("  + / -          Volume Up / Down"),
            Line::from("  S / R / X      Toggle Shuffle / Repeat / AutoNext"),
            Line::from("  T              Cycle Theme"),
            Line::from("  q / Q          Detach TUI (keep playing) / Quit & Stop daemon"),
        ];
        let help = Paragraph::new(help_text).block(
            Block::default()
                .title(" Help (?) ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(theme.accent)),
        );
        f.render_widget(help, area);
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}

pub fn run_tui() -> Result<(), String> {
    ensure_daemon()?;
    enable_raw_mode().map_err(|e| e.to_string())?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen).map_err(|e| e.to_string())?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend).map_err(|e| e.to_string())?;

    let mut app = App::new();
    let mut last_tick = Instant::now();

    loop {
        terminal.draw(|f| draw_ui(f, &mut app)).map_err(|e| e.to_string())?;

        if event::poll(Duration::from_millis(100)).map_err(|e| e.to_string())? {
            if let Event::Key(key) = event::read().map_err(|e| e.to_string())? {
                if app.handle_key(key) {
                    break;
                }
            }
        }

        if last_tick.elapsed() >= Duration::from_millis(500) {
            app.refresh_player();
            last_tick = Instant::now();
        }
    }

    disable_raw_mode().map_err(|e| e.to_string())?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen).map_err(|e| e.to_string())?;
    terminal.show_cursor().map_err(|e| e.to_string())?;
    Ok(())
}

```

## `wezterm/status.lua`

```lua
local wezterm = require 'wezterm'
local M = {}

-- Cache for right status segments
local cache = {
  tunekey = '',
  memory = '',
  last_update_ms = 0,
}

-- Helper to get full path for Homebrew binaries on Apple Silicon Mac
local function get_bin_path(cmd)
  -- Check if we are on Apple Silicon Mac
  if wezterm.target_triple:find("darwin") then
    return "/usr/local/bin/" .. cmd
  end
  -- Default for Linux or Intel Mac
  return cmd
end

local function is_process_running(image)
  -- Using 'pgrep -x' can be finicky on BSD (macOS). 
  -- 'pkill -0' is a reliable way to check if a process exists without killing it.
  local success, _, _ = wezterm.run_child_process { "pkill", "-0", "-x", image }
  return success
end

local function get_tunekey_status()
  local success, stdout, _ = wezterm.run_child_process {
    get_bin_path('tunekey'),
    'status'
  }

  if not success or not stdout then
    return "đmcs"
  end

  -- Parse cmus output
  local status = stdout:match("status (%w+)")
  local artist = stdout:match("tag artist ([^\n]+)")
  local title = stdout:match("tag title ([^\n]+)")

  if not title then
    title = stdout:match("file ([^\n]+)")
    if title then title = title:match("([^/]+)$") end
  end

  local display_text = ""
  if artist and title then
    display_text = artist .. " - " .. title
  elseif title then
    display_text = title
  else
    display_text = "Unknown Track"
  end

  -- Icons
  if status == "playing" then
    return "󰐊 " .. display_text
  elseif status == "paused" then
    return "󰏤 " .. display_text
  elseif status == "stopped" then
    return "󰓛 Stopped"
  else
    return "󰎊"
  end
end

local function get_memory_usage()
  -- Ensure starship path is correct
  local pcall_ok, success, output, _ = pcall(wezterm.run_child_process, {
    get_bin_path('starship'),
    'module',
    'memory_usage'
  })
  
  if not pcall_ok or not success or not output or output == "" then 
    return "" 
  end

  -- Clean ANSI escape codes and whitespace
  output = output:gsub("\27%[[0-9;]*m", "")
  return output:match("^%s*(.-)%s*$")
end

local function is_stale(window)
  local now_ms = os.time() * 1000
  -- Use a default of 1000ms if not specified in config
  local interval_ms = window:effective_config().status_update_interval or 1000
  return (now_ms - cache.last_update_ms) >= interval_ms
end

local function refresh_cache()
  cache.tunekey = get_tunekey_status() or ''
  cache.memory = get_memory_usage() or ''
  cache.last_update_ms = os.time() * 1000
end

function M.get_right_status_segments(window, pane)
  local domain = pane:get_domain_name()
  local custom_title = pane:get_user_vars().WIN_TITLE
  local items = {}

  -- Only show detailed status for local domains
  if domain == 'local' or domain == 'default' then
    local domain_display = (domain == 'default') and 'MUX' or ''

    if is_stale(window) then
      refresh_cache()
    end

    items = {
      cache.tunekey,
      cache.memory,
      domain_display,
      custom_title
    }
  else
    local m = pane:get_metadata() or {}
    local ms = m.since_last_response_ms or ''
    items = { " " .. ms .. "ms", domain, custom_title }
  end

  local result = {}
  for _, v in ipairs(items) do
    if v and v ~= '' then 
      table.insert(result, v) 
    end
  end
  return result
end

return M

```

