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
    themes: Vec<Theme>,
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

        let mut themes = vec![custom_theme];
        themes.extend_from_slice(THEMES);

        let mut app = Self {
            active_pane: Pane::Browser,
            input_mode: InputMode::Normal,
            input_buffer: String::new(),
            search_query: String::new(),
            show_help: false,
            theme_idx: 0,
            themes,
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
        self.themes[self.theme_idx % self.themes.len()]
    }

    fn refresh_player(&mut self) {
        if let Ok(IpcResponse::State(state)) = send_command(&IpcCommand::GetState) {
            self.player = state;
            if let Some(sel) = self.playlist_state.selected() {
                if self.player.playlist.is_empty() {
                    self.playlist_state.select(None);
                } else if sel >= self.player.playlist.len() {
                    self.playlist_state.select(Some(self.player.playlist.len() - 1));
                }
            } else if !self.player.playlist.is_empty() {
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
                let p = expand_tilde(arg);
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
                self.theme_idx = (self.theme_idx + 1) % self.themes.len();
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
                    KeyCode::Char('0') => {
                        let _ = send_command(&IpcCommand::SeekAbsolute(0));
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
                        self.theme_idx = (self.theme_idx + 1) % self.themes.len();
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

fn expand_tilde(arg: &str) -> PathBuf {
    if let Some(rest) = arg.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    } else if arg == "~" {
        if let Some(home) = dirs::home_dir() {
            return home;
        }
    }
    PathBuf::from(arg)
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
            let key = std::fs::canonicalize(&t.path)
                .unwrap_or_else(|_| t.path.clone())
                .to_string_lossy()
                .into_owned();
            if let Some(&saved_pos) = app.player.track_positions.get(&key) {
                ListItem::new(Line::from(vec![
                    Span::styled(text, style),
                    Span::raw(" "),
                    Span::styled(
                        "≡",
                        Style::default()
                            .bg(Color::Rgb(255, 215, 0))
                            .fg(Color::Rgb(218, 37, 29))
                            .add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format!(" [{}]", format_time(saved_pos)),
                        Style::default().fg(Color::Yellow),
                    ),
                ]))
            } else {
                ListItem::new(Line::from(Span::styled(text, style)))
            }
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
    let bar_line = if bar_width == 0 {
        Line::from("")
    } else {
        let filled = ((bar_width as f64) * ratio).round() as usize;
        let filled = filled.min(bar_width.saturating_sub(1));
        let remaining = bar_width.saturating_sub(filled).saturating_sub(1);
        Line::from(vec![
            Span::raw(" "),
            Span::styled("━".repeat(filled), Style::default().fg(theme.accent)),
            Span::styled("●", Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
            Span::styled("─".repeat(remaining), Style::default().fg(Color::DarkGray)),
        ])
    };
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
            Line::from("  0              Restart current track (seek 00:00)"),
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

struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = execute!(stdout, LeaveAlternateScreen);
    }
}

pub fn run_tui() -> Result<(), String> {
    ensure_daemon()?;
    enable_raw_mode().map_err(|e| e.to_string())?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen).map_err(|e| e.to_string())?;
    let _guard = TerminalGuard;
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

    terminal.show_cursor().map_err(|e| e.to_string())?;
    Ok(())
}
