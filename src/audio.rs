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

    pub fn play_file_at(&mut self, path: &Path, initial_pos: Duration) -> Result<(), String> {
        self.stop();
        let path_buf = path.to_path_buf();

        let sink = Sink::try_new(&self.stream_handle)
            .map_err(|e| format!("Failed to create audio sink: {}", e))?;
        sink.set_volume(self.volume);

        if initial_pos > Duration::ZERO {
            if let Ok(ff_source) = FfmpegPcmSource::new_at(path, initial_pos) {
                sink.append(ff_source);
                sink.play();
                self.sink = Some(sink);
                self.current_path = Some(path_buf);
                self.started_at = Some(Instant::now());
                self.paused_at = None;
                self.seek_offset = initial_pos;
                return Ok(());
            }
        }

        let pure_rust = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let file = File::open(&path_buf)
                .map_err(|e| format!("Failed to open {:?}: {}", path_buf, e))?;
            Decoder::new(BufReader::new(file))
                .map_err(|e| format!("Failed to decode {:?}: {}", path_buf, e))
        }));

        match pure_rust {
            Ok(Ok(source)) => {
                sink.append(source);
                if initial_pos > Duration::ZERO && sink.try_seek(initial_pos).is_err() {
                    sink.stop();
                    let new_sink = Sink::try_new(&self.stream_handle)
                        .map_err(|e| format!("Failed to create audio sink: {}", e))?;
                    new_sink.set_volume(self.volume);
                    let ff_source = FfmpegPcmSource::new_at(path, initial_pos)?;
                    new_sink.append(ff_source);
                    new_sink.play();
                    self.sink = Some(new_sink);
                    self.current_path = Some(path_buf);
                    self.started_at = Some(Instant::now());
                    self.paused_at = None;
                    self.seek_offset = initial_pos;
                    return Ok(());
                }
            }
            _ => {
                let source = FfmpegPcmSource::new_at(path, initial_pos)?;
                sink.append(source);
            }
        }

        sink.play();

        self.sink = Some(sink);
        self.current_path = Some(path_buf);
        self.started_at = Some(Instant::now());
        self.paused_at = None;
        self.seek_offset = initial_pos;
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
