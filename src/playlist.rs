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
