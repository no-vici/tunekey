use serde::{Deserialize, Serialize};
use std::collections::HashMap;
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
    #[serde(default)]
    pub track_positions: HashMap<String, u64>,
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
            track_positions: HashMap::new(),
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
        let user = std::env::var("USER").unwrap_or_else(|_| "user".to_string());
        std::env::temp_dir().join(format!("tunekey-{}.sock", user))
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
