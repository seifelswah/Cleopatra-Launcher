use egui::Color32;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

/// Neutral grey accent shipped with the launcher. Colours are user-selectable,
/// but the default stays neutral so it never tints the interface.
pub const DEFAULT_ACCENT_HEX: &str = "#6B7280";
/// Older defaults, replaced on load so existing installations pick up the grey.
const LEGACY_ACCENT_HEXES: &[&str] = &["#7A5AF8", "#C87943"];

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub ui_scale: f32,
    pub dark_mode: bool,
    pub accent_hex: String,
    pub animations: bool,
    pub sidebar_collapsed: bool,
    pub translucent: bool,
    pub game_directory: Option<String>,
    pub download_concurrency: u8,
    pub offline_username: String,
    pub selected_instance: Option<String>,
    /// Registered public Microsoft Entra application ID used for device-code
    /// sign-in. This is not a secret and is stored in plain text.
    pub microsoft_client_id: String,
    pub default_memory_min_mb: u32,
    pub default_memory_max_mb: u32,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            ui_scale: 1.0,
            dark_mode: true,
            accent_hex: DEFAULT_ACCENT_HEX.into(),
            animations: false,
            sidebar_collapsed: false,
            translucent: false,
            game_directory: None,
            download_concurrency: 4,
            offline_username: String::new(),
            selected_instance: None,
            microsoft_client_id: String::new(),
            default_memory_min_mb: 1024,
            default_memory_max_mb: 2048,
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
            let mut settings: Settings = toml::from_str(&content).map_err(|error| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    format!("Could not parse settings file: {error}"),
                )
            })?;
            if !(0.8..=2.0).contains(&settings.ui_scale)
                || !(1..=16).contains(&settings.download_concurrency)
                || Settings::parse_color(&settings.accent_hex).is_none()
                || (!settings.offline_username.is_empty()
                    && !crate::minecraft::launch::valid_username(&settings.offline_username))
                || settings.default_memory_min_mb < 256
                || settings.default_memory_max_mb > 65_536
                || settings.default_memory_min_mb > settings.default_memory_max_mb
                || (!settings.microsoft_client_id.is_empty()
                    && !settings
                        .microsoft_client_id
                        .bytes()
                        .all(|b| b.is_ascii_hexdigit() || b == b'-'))
            {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "Settings contain an invalid scale, concurrency, accent color, memory default, client ID, or offline profile name",
                ));
            }
            if LEGACY_ACCENT_HEXES
                .iter()
                .any(|legacy| settings.accent_hex.eq_ignore_ascii_case(legacy))
            {
                settings.accent_hex = DEFAULT_ACCENT_HEX.to_owned();
                if let Err(error) = save_settings(dirs, &settings) {
                    tracing::warn!(%error, "Could not save migrated accent color");
                }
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
            "launcher config directory is unavailable",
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

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct InstancesFile {
    instances: Vec<crate::instances::Instance>,
}

pub fn instances_path(dirs: Option<&directories::ProjectDirs>) -> Option<PathBuf> {
    dirs.map(|d| d.config_dir().join("instances.toml"))
}

pub fn load_instances(
    dirs: Option<&directories::ProjectDirs>,
) -> Result<Vec<crate::instances::Instance>, String> {
    let Some(path) = instances_path(dirs) else {
        return Err("The launcher config directory is unavailable".into());
    };
    let content = match fs::read_to_string(&path) {
        Ok(content) => content,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(format!("Read {}: {error}", path.display())),
    };
    let file: InstancesFile =
        toml::from_str(&content).map_err(|error| format!("Parse instances file: {error}"))?;
    let mut folders = std::collections::HashSet::new();
    for instance in &file.instances {
        crate::instances::validate_name(&instance.name)?;
        crate::instances::validate_category(&instance.category)?;
        instance.settings.validate()?;
        if instance.folder.is_empty()
            || !instance
                .folder
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        {
            return Err(format!(
                "Instance {} has an invalid folder name",
                instance.name
            ));
        }
        if !folders.insert(instance.folder.clone()) {
            return Err(format!(
                "Instances file lists folder {} more than once",
                instance.folder
            ));
        }
        if instance.version.is_empty() {
            return Err(format!(
                "Instance {} has no Minecraft version",
                instance.name
            ));
        }
    }
    Ok(file.instances)
}

pub fn save_instances(
    dirs: Option<&directories::ProjectDirs>,
    instances: &[crate::instances::Instance],
) -> Result<(), String> {
    let Some(path) = instances_path(dirs) else {
        return Err("The launcher config directory is unavailable".into());
    };
    let parent = path
        .parent()
        .ok_or_else(|| "Instances path has no parent".to_owned())?;
    fs::create_dir_all(parent).map_err(|error| format!("Create {}: {error}", parent.display()))?;
    let bytes = toml::to_string_pretty(&InstancesFile {
        instances: instances.to_vec(),
    })
    .map_err(|error| format!("Serialize instances: {error}"))?;
    let temp = path.with_extension("toml.tmp");
    fs::write(&temp, bytes).map_err(|error| format!("Write {}: {error}", temp.display()))?;
    fs::rename(&temp, &path).map_err(|error| format!("Replace {}: {error}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Settings;
    #[test]
    fn parses_only_six_digit_hex_colors() {
        assert_eq!(
            Settings::parse_color("#6B7280"),
            Some(egui::Color32::from_rgb(107, 114, 128))
        );
        assert!(Settings::parse_color("#fff").is_none());
        assert!(Settings::parse_color("C87943").is_none());
        assert!(Settings::parse_color("#GG0000").is_none());
    }
}
