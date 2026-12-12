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
