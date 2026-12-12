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
