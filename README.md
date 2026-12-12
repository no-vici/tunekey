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
- **Playback Controls**: Shuffle (`S`), Repeat (`R`), AutoNext (`X`), global seek (`[`/`]` for ±5s, `<`/`>` for ±30s, `0` to restart track), `.m3u` playlist save/load, volume control (`+/-`), and in-app help (`?`).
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

See [`docs/tunekey-manual/tunekey-manual.pdf`](docs/tunekey-manual/tunekey-manual.tex) for the full ConTeXt manual.
