use crate::audio::AudioEngine;
use crate::ipc::{socket_path, IpcCommand, IpcResponse, PlayStatus, PlayerState};
use crate::playlist::{collect_audio_files, load_m3u, read_track_info, save_m3u};
use rand::Rng;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn state_path() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".local")
        .join("state")
        .join("tunekey")
        .join("state.json")
}

struct DaemonState {
    audio: AudioEngine,
    player: PlayerState,
    should_quit: bool,
    last_save: Instant,
}

impl DaemonState {
    fn new() -> Result<Self, String> {
        let cfg = crate::config::load_config();
        let mut audio = AudioEngine::new()?;
        let mut player = Self::load_state().unwrap_or_default();
        if player.playlist.is_empty() {
            player.volume = (cfg.default_volume.min(100) as f32) / 100.0;
        }
        player.status = PlayStatus::Stopped;
        audio.set_volume(player.volume);
        Ok(Self {
            audio,
            player,
            should_quit: false,
            last_save: Instant::now(),
        })
    }

    fn load_state() -> Option<PlayerState> {
        let content = std::fs::read_to_string(state_path()).ok()?;
        serde_json::from_str::<PlayerState>(&content).ok()
    }

    fn track_key(path: &std::path::Path) -> String {
        std::fs::canonicalize(path)
            .unwrap_or_else(|_| path.to_path_buf())
            .to_string_lossy()
            .into_owned()
    }

    fn record_current_position(&mut self) {
        let Some(track) = &self.player.current_track else {
            return;
        };
        let pos = if self.player.status == PlayStatus::Stopped {
            self.player.position_secs
        } else {
            self.audio.position().as_secs()
        };
        self.player.position_secs = pos;

        let key = Self::track_key(&track.path);
        if track.duration_secs >= 300 {
            if pos >= 5 && pos + 10 < track.duration_secs {
                self.player.track_positions.insert(key, pos);
            } else {
                self.player.track_positions.remove(&key);
            }
        }
    }

    fn saved_position_for(&self, path: &std::path::Path) -> Duration {
        let key = Self::track_key(path);
        self.player
            .track_positions
            .get(&key)
            .copied()
            .map(Duration::from_secs)
            .unwrap_or(Duration::ZERO)
    }

    fn save_state(&mut self) {
        self.record_current_position();
        let path = state_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(&self.player) {
            let _ = std::fs::write(&path, json);
        }
    }

    fn play_index(&mut self, idx: usize) -> IpcResponse {
        self.record_current_position();
        let resume_pos = self
            .player
            .playlist
            .get(idx)
            .map(|t| self.saved_position_for(&t.path))
            .unwrap_or(Duration::ZERO);
        self.play_index_at(idx, resume_pos)
    }

    fn play_index_at(&mut self, idx: usize, initial_pos: Duration) -> IpcResponse {
        if idx >= self.player.playlist.len() {
            return IpcResponse::Error("Playlist index out of bounds".to_string());
        }
        let track = self.player.playlist[idx].clone();
        let path = track.path.clone();
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            self.audio.play_file_at(&path, initial_pos)
        }));
        match res {
            Ok(Ok(())) => {
                self.player.current_index = Some(idx);
                self.player.duration_secs = track.duration_secs;
                self.player.current_track = Some(track);
                self.player.status = PlayStatus::Playing;
                self.player.position_secs = initial_pos.as_secs();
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
                if path.is_file() {
                    let target_canon = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
                    if let Some(existing_idx) = self.player.playlist.iter().position(|t| {
                        std::fs::canonicalize(&t.path).unwrap_or_else(|_| t.path.clone())
                            == target_canon
                    }) {
                        return self.play_index(existing_idx);
                    }
                }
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
                            let resume_pos = if self.player.position_secs > 0 {
                                Duration::from_secs(self.player.position_secs)
                            } else {
                                self.player
                                    .playlist
                                    .get(idx)
                                    .map(|t| self.saved_position_for(&t.path))
                                    .unwrap_or(Duration::ZERO)
                            };
                            return self.play_index_at(idx, resume_pos);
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
                self.save_state();
                self.audio.stop();
                self.should_quit = true;
                IpcResponse::Ok
            }
        }
    }

    fn tick(&mut self) {
        if self.player.status == PlayStatus::Playing {
            if self.last_save.elapsed() >= Duration::from_secs(60) {
                self.save_state();
                self.last_save = Instant::now();
            }
            if self.audio.is_finished() {
                if let Some(track) = &self.player.current_track {
                    let key = Self::track_key(&track.path);
                    self.player.track_positions.remove(&key);
                }
                if self.player.auto_next {
                    self.next_track();
                } else if self.player.repeat {
                    if let Some(idx) = self.player.current_index {
                        self.play_index_at(idx, Duration::ZERO);
                    }
                } else {
                    self.audio.stop();
                    self.player.status = PlayStatus::Stopped;
                    self.player.position_secs = 0;
                }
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
    if crate::ipc::is_daemon_running() {
        return Err("Daemon already running".to_string());
    }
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
