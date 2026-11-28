use egui::Color32;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub ui_scale: f32,
    pub accent_hex: String,
    pub animations: bool,
    pub game_directory: Option<String>,
    pub download_concurrency: u8,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            ui_scale: 1.0,
            accent_hex: "#C87943".into(),
            animations: false,
            game_directory: None,
            download_concurrency: 4,
        }
    }
}
impl Settings {
    pub fn parse_color(value: &str) -> Option<Color32> {
        let value = value.strip_prefix('#')?;
        if value.len() != 6 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        Some(Color32::from_rgb(
            u8::from_str_radix(&value[0..2], 16).ok()?,
            u8::from_str_radix(&value[2..4], 16).ok()?,
            u8::from_str_radix(&value[4..6], 16).ok()?,
        ))
    }
    pub fn accent_color(&self) -> Color32 {
        Self::parse_color(&self.accent_hex).unwrap_or(Color32::WHITE)
    }
}
pub fn settings_path(dirs: Option<&directories::ProjectDirs>) -> Option<PathBuf> {
    dirs.map(|d| d.config_dir().join("settings.toml"))
}
pub fn load_settings(dirs: Option<&directories::ProjectDirs>) -> Result<Settings, std::io::Error> {
    let Some(path) = settings_path(dirs) else {
        return Ok(Settings::default());
    };
    match fs::read_to_string(path) {
        Ok(content) => {
            let settings: Settings = toml::from_str(&content).map_err(|error| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("Could not parse settings file: {error}"),
                )
            })?;
            if !(0.8..=2.0).contains(&settings.ui_scale)
                || !(1..=16).contains(&settings.download_concurrency)
                || Settings::parse_color(&settings.accent_hex).is_none()
            {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Settings contain an invalid scale, concurrency, or accent color",
                ));
            }
            Ok(settings)
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Settings::default()),
        Err(e) => Err(e),
    }
}
pub fn save_settings(
    dirs: Option<&directories::ProjectDirs>,
    settings: &Settings,
) -> Result<(), std::io::Error> {
    let Some(path) = settings_path(dirs) else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            "XDG config directory is unavailable",
        ));
    };
    let parent = path.parent().ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "Settings path has no parent",
        )
    })?;
    fs::create_dir_all(parent)?;
    let bytes = toml::to_string_pretty(settings).map_err(std::io::Error::other)?;
    let temp = path.with_extension("toml.tmp");
    fs::write(&temp, bytes)?;
    fs::rename(temp, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Settings;
    #[test]
    fn parses_only_six_digit_hex_colors() {
        assert_eq!(
            Settings::parse_color("#C87943"),
            Some(egui::Color32::from_rgb(200, 121, 67))
        );
        assert!(Settings::parse_color("#fff").is_none());
        assert!(Settings::parse_color("C87943").is_none());
        assert!(Settings::parse_color("#GG0000").is_none());
    }
}
