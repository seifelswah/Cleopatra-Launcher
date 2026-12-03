use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LoaderKind {
    #[default]
    Vanilla,
    Fabric,
    Quilt,
    Forge,
    NeoForge,
}

impl LoaderKind {
    pub const ALL: [Self; 5] = [
        Self::Vanilla,
        Self::Fabric,
        Self::Quilt,
        Self::Forge,
        Self::NeoForge,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Vanilla => "Vanilla",
            Self::Fabric => "Fabric",
            Self::Quilt => "Quilt",
            Self::Forge => "Forge",
            Self::NeoForge => "NeoForge",
        }
    }

    /// The loader name used by Modrinth filters and version metadata.
    pub fn modrinth_name(self) -> &'static str {
        match self {
            Self::Vanilla => "minecraft",
            Self::Fabric => "fabric",
            Self::Quilt => "quilt",
            Self::Forge => "forge",
            Self::NeoForge => "neoforge",
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Loader {
    pub kind: LoaderKind,
    pub version: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct InstanceSettings {
    pub memory_min_mb: u32,
    pub memory_max_mb: u32,
    pub java_path: Option<String>,
    pub jvm_args: String,
    pub game_args: String,
    /// Server to join on launch. Empty means open the normal Minecraft menu.
    pub server: String,
    /// Zero means "let Minecraft choose its default window size".
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
    /// Working directory for saves, options and screenshots. Launcher-managed
    /// versions, libraries and assets stay in the instance folder.
    pub game_directory: Option<String>,
}

impl Default for InstanceSettings {
    fn default() -> Self {
        Self {
            memory_min_mb: 1024,
            memory_max_mb: 2048,
            java_path: None,
            jvm_args: String::new(),
            game_args: String::new(),
            server: String::new(),
            width: 0,
            height: 0,
            fullscreen: false,
            game_directory: None,
        }
    }
}

impl InstanceSettings {
    pub fn validate(&self) -> Result<(), String> {
        if self.memory_min_mb < 256 || self.memory_max_mb > 65_536 {
            return Err("Memory limits must be between 256 MiB and 64 GiB.".into());
        }
        if self.memory_min_mb > self.memory_max_mb {
            return Err("Minimum memory cannot be larger than maximum memory.".into());
        }
        if (self.width == 0) != (self.height == 0) {
            return Err("Set both window width and height, or leave both empty.".into());
        }
        if self.width != 0 && (self.width < 320 || self.height < 240) {
            return Err("Window size must be at least 320 by 240.".into());
        }
        if self.width > 16_384 || self.height > 16_384 {
            return Err("Window size is unreasonably large.".into());
        }
        if self
            .game_directory
            .as_deref()
            .is_some_and(|path| path.trim().is_empty())
        {
            return Err("The custom game directory cannot be empty.".into());
        }
        if !self.server.trim().is_empty() {
            crate::minecraft::launch::parse_server_address(&self.server)?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Instance {
    pub name: String,
    pub folder: String,
    pub version: String,
    pub version_url: String,
    pub version_sha1: String,
    pub kind: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub loader: Loader,
    #[serde(default)]
    pub icon: Option<PathBuf>,
    pub game_dir: PathBuf,
    #[serde(default)]
    pub installed: Option<crate::minecraft::installer::InstallReport>,
    #[serde(default)]
    pub settings: InstanceSettings,
}

impl Instance {
    pub fn version_entry(&self) -> crate::minecraft::VersionEntry {
        crate::minecraft::VersionEntry {
            id: self.version.clone(),
            url: self.version_url.clone(),
            sha1: self.version_sha1.clone(),
            kind: self.kind.clone(),
        }
    }

    /// Mods, saves and options live in the custom directory when the user set
    /// one; everything the launcher manages (versions, libraries, assets) stays
    /// in `game_dir`.
    pub fn effective_game_dir(&self) -> PathBuf {
        self.settings
            .game_directory
            .as_deref()
            .map(str::trim)
            .filter(|path| !path.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| self.game_dir.clone())
    }

    pub fn category_or_uncategorized(&self) -> &str {
        if self.category.trim().is_empty() {
            "Uncategorized"
        } else {
            &self.category
        }
    }

    pub fn loader_label(&self) -> String {
        if self.loader.kind == LoaderKind::Vanilla {
            "Vanilla".into()
        } else if self.loader.version.is_empty() {
            self.loader.kind.label().to_owned()
        } else {
            format!("{} {}", self.loader.kind.label(), self.loader.version)
        }
    }
}

pub fn validate_name(name: &str) -> Result<(), String> {
    if !(1..=32).contains(&name.chars().count()) {
        return Err("Instance names must be 1–32 characters.".into());
    }
    if name.trim() != name {
        return Err("Instance names cannot start or end with a space.".into());
    }
    if !name
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b' ' | b'-' | b'_' | b'.'))
    {
        return Err("Use only letters, numbers, spaces, periods, hyphens and underscores.".into());
    }
    Ok(())
}

pub fn validate_category(category: &str) -> Result<(), String> {
    if category.is_empty() {
        return Ok(());
    }
    if category.chars().count() > 32 {
        return Err("Folder names must be 32 characters or fewer.".into());
    }
    if category.trim() != category {
        return Err("Folder names cannot start or end with a space.".into());
    }
    if !category
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b' ' | b'-' | b'_' | b'.'))
    {
        return Err(
            "Folder names may use letters, numbers, spaces, periods, hyphens and underscores."
                .into(),
        );
    }
    Ok(())
}

pub fn folder_for(name: &str) -> String {
    let mut folder = String::with_capacity(name.len());
    let mut last_dash = false;
    for character in name.chars() {
        if character.is_ascii_alphanumeric() {
            folder.push(character.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash && !folder.is_empty() {
            folder.push('-');
            last_dash = true;
        }
    }
    while folder.ends_with('-') {
        folder.pop();
    }
    folder
}

pub fn create(
    name: &str,
    version: crate::minecraft::VersionEntry,
    base: &Path,
    loader: Loader,
    category: &str,
    settings: InstanceSettings,
) -> Result<Instance, String> {
    validate_name(name)?;
    validate_category(category)?;
    settings.validate()?;
    let folder = folder_for(name);
    if folder.is_empty() {
        return Err("Instance names must contain a letter or number.".into());
    }
    let game_dir = base.join(&folder);
    // Re-using a folder is intentional: removing an instance can keep its game
    // files, and Verify / repair adopts whatever is already installed.
    std::fs::create_dir_all(&game_dir)
        .map_err(|error| format!("Create instance folder {}: {error}", game_dir.display()))?;
    Ok(Instance {
        name: name.to_owned(),
        folder,
        version: version.id,
        version_url: version.url,
        version_sha1: version.sha1,
        kind: version.kind,
        category: category.to_owned(),
        loader,
        icon: None,
        game_dir,
        installed: None,
        settings,
    })
}

pub fn rename(instance: &mut Instance, name: &str) -> Result<(), String> {
    validate_name(name)?;
    instance.name = name.to_owned();
    Ok(())
}

/// Duplicate the configuration, loader and launch settings of an instance.
/// Game files are not copied: the duplicate starts as a fresh installation so
/// worlds and options are never silently shared.
pub fn duplicate(
    instance: &Instance,
    name: &str,
    base: &Path,
    existing_folders: &[String],
) -> Result<Instance, String> {
    validate_name(name)?;
    let folder = folder_for(name);
    if folder.is_empty() {
        return Err("Instance names must contain a letter or number.".into());
    }
    if existing_folders.iter().any(|item| item == &folder) {
        return Err("An instance already uses this name.".into());
    }
    let game_dir = base.join(&folder);
    std::fs::create_dir_all(&game_dir)
        .map_err(|error| format!("Create instance folder {}: {error}", game_dir.display()))?;
    let mut copy = instance.clone();
    copy.name = name.to_owned();
    copy.folder = folder;
    copy.game_dir = game_dir;
    copy.installed = None;
    copy.icon = instance.icon.clone();
    Ok(copy)
}

/// Find a vanilla installation in `game_dir` and match it to the Mojang
/// manifest so the launcher can verify and launch it without downloading a
/// second copy of the game.
pub fn detect_installation(
    game_dir: &Path,
    versions: &[crate::minecraft::VersionEntry],
) -> Result<(crate::minecraft::VersionEntry, Loader), String> {
    let versions_dir = game_dir.join("versions");
    let entries = std::fs::read_dir(&versions_dir)
        .map_err(|error| format!("Read {}: {error}", versions_dir.display()))?;
    let mut candidates = Vec::new();
    for entry in entries.flatten() {
        if !entry.path().is_dir() {
            continue;
        }
        let Some(id) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let json = entry.path().join(format!("{id}.json"));
        if !json.is_file() {
            continue;
        }
        let Ok(bytes) = std::fs::read(&json) else {
            continue;
        };
        let Ok(metadata) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
            continue;
        };
        let inherited = metadata["inheritsFrom"].as_str();
        let has_client = entry.path().join(format!("{id}.jar")).is_file();
        // A loader profile inherits from its vanilla parent and has no client
        // jar of its own; prefer the version Minecraft itself can launch.
        let (mc_version, loader_kind, loader_version) = match inherited {
            Some(parent) => {
                let lower = id.to_ascii_lowercase();
                let kind = if lower.contains("neoforge") {
                    LoaderKind::NeoForge
                } else if lower.contains("forge") {
                    LoaderKind::Forge
                } else if lower.contains("quilt") {
                    LoaderKind::Quilt
                } else if lower.contains("fabric") {
                    LoaderKind::Fabric
                } else {
                    continue;
                };
                let loader_version = match kind {
                    LoaderKind::Fabric => loader_version_from_id(&id, "fabric-loader-", parent),
                    LoaderKind::Quilt => loader_version_from_id(&id, "quilt-loader-", parent),
                    _ => Some(id.clone()),
                }
                .unwrap_or_else(|| id.clone());
                (parent.to_owned(), kind, loader_version)
            }
            None if has_client => (id.clone(), LoaderKind::Vanilla, String::new()),
            None => continue,
        };
        let Some(version) = versions.iter().find(|item| item.id == mc_version) else {
            continue;
        };
        let loader = Loader {
            kind: loader_kind,
            version: loader_version,
        };
        candidates.push((version.clone(), loader, has_client));
    }
    if candidates.is_empty() {
        return Err(format!(
            "No launchable Minecraft version was found in {}",
            versions_dir.display()
        ));
    }
    // Prefer a loader profile so modded imports keep working.
    candidates.sort_by_key(|(_, loader, _)| loader.kind == LoaderKind::Vanilla);
    let (version, loader, _) = candidates.remove(0);
    Ok((version, loader))
}

fn loader_version_from_id(id: &str, prefix: &str, game_version: &str) -> Option<String> {
    let rest = id.strip_prefix(prefix)?;
    let suffix = format!("-{game_version}");
    let version = rest.strip_suffix(&suffix)?;
    if version.is_empty() {
        None
    } else {
        Some(version.to_owned())
    }
}

pub fn import(
    name: &str,
    game_dir: &Path,
    versions: &[crate::minecraft::VersionEntry],
    category: &str,
    settings: InstanceSettings,
) -> Result<Instance, String> {
    validate_name(name)?;
    validate_category(category)?;
    settings.validate()?;
    if !game_dir.is_dir() {
        return Err(format!("{} is not a folder.", game_dir.display()));
    }
    let (version, loader) = detect_installation(game_dir, versions)?;
    Ok(Instance {
        name: name.to_owned(),
        folder: folder_for(name),
        version: version.id,
        version_url: version.url,
        version_sha1: version.sha1,
        kind: version.kind,
        category: category.to_owned(),
        loader,
        icon: None,
        game_dir: game_dir.to_path_buf(),
        installed: None,
        settings,
    })
}

/// True only when `game_dir` is a direct child of `base`, so removing an
/// instance can never delete an unrelated directory through a tampered config.
pub fn inside_base(game_dir: &Path, folder: &str, base: &Path) -> bool {
    if game_dir.file_name().and_then(|name| name.to_str()) != Some(folder) {
        return false;
    }
    let (Some(parent), Ok(base)) = (game_dir.parent(), base.canonicalize()) else {
        return false;
    };
    parent.canonicalize().is_ok_and(|parent| parent == base)
}

pub fn remove_instance_files(game_dir: &Path, folder: &str, base: &Path) -> Result<(), String> {
    if !inside_base(game_dir, folder, base) {
        return Err(format!(
            "Refusing to delete {} because it is not inside the current instance folder.",
            game_dir.display()
        ));
    }
    match std::fs::remove_dir_all(game_dir) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!(
            "Delete instance files {}: {error}",
            game_dir.display()
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_dir(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("cleopatra-instance-{name}-{}", std::process::id()))
    }

    fn version() -> crate::minecraft::VersionEntry {
        crate::minecraft::VersionEntry {
            id: "1.20.4".into(),
            url: "https://piston-meta.mojang.com/v1/1.20.4.json".into(),
            sha1: "0".repeat(40),
            kind: "release".into(),
        }
    }

    #[test]
    fn validates_names_and_derives_folders() {
        assert!(validate_name("Vanilla 1.20.4").is_ok());
        assert!(validate_name("").is_err());
        assert!(validate_name(" padded").is_err());
        assert!(validate_name("../escape").is_err());
        assert!(validate_name("a".repeat(33).as_str()).is_err());
        assert_eq!(folder_for("My Pack_1"), "my-pack-1");
        assert!(validate_category("Modded packs").is_ok());
        assert!(validate_category("../outside").is_err());
    }

    #[test]
    fn validates_launch_settings() {
        let mut settings = InstanceSettings::default();
        assert!(settings.validate().is_ok());
        settings.memory_min_mb = 4096;
        settings.memory_max_mb = 2048;
        assert!(settings.validate().is_err());
        settings.memory_min_mb = 1024;
        settings.width = 1280;
        settings.height = 0;
        assert!(settings.validate().is_err());
        settings.width = 0;
        settings.height = 0;
        settings.jvm_args = "-XX:+UseG1GC".into();
        assert!(settings.validate().is_ok());
    }

    #[test]
    fn creates_isolated_folders_and_adopts_existing_ones() {
        let root = test_dir("create");
        let first = create(
            "Vanilla 1.20.4",
            version(),
            &root,
            Loader::default(),
            "Vanilla",
            InstanceSettings::default(),
        )
        .expect("create");
        assert_eq!(first.folder, "vanilla-1-20-4");
        assert!(first.game_dir.is_dir());
        assert_eq!(
            first.version_entry().url,
            "https://piston-meta.mojang.com/v1/1.20.4.json"
        );
        create(
            "Vanilla 1.20.4",
            version(),
            &root,
            Loader::default(),
            "Vanilla",
            InstanceSettings::default(),
        )
        .expect("adopt existing folder");
        std::fs::remove_dir_all(root).expect("remove test dir");
    }

    #[test]
    fn renames_and_duplicates_without_copying_game_files() {
        let root = test_dir("duplicate");
        let mut first = create(
            "First",
            version(),
            &root,
            Loader::default(),
            "Testing",
            InstanceSettings::default(),
        )
        .expect("create");
        rename(&mut first, "Second").expect("rename");
        assert_eq!(first.name, "Second");
        assert_eq!(first.folder, "first");
        let copy = duplicate(&first, "Copy", &root, &[first.folder.clone()]).expect("duplicate");
        assert_eq!(copy.folder, "copy");
        assert!(copy.game_dir.is_dir());
        assert!(copy.installed.is_none());
        assert!(duplicate(&first, "First", &root, &[first.folder.clone()]).is_err());
        std::fs::remove_dir_all(root).expect("remove test dir");
    }

    #[test]
    fn detects_vanilla_and_loader_installations() {
        let root = test_dir("import");
        let version = version();
        let vanilla = root.join("versions/1.20.4");
        std::fs::create_dir_all(&vanilla).expect("version dir");
        std::fs::write(vanilla.join("1.20.4.json"), b"{}").expect("json");
        std::fs::write(vanilla.join("1.20.4.jar"), b"jar").expect("jar");
        let (detected, loader) =
            detect_installation(&root, std::slice::from_ref(&version)).expect("detect vanilla");
        assert_eq!(detected.id, "1.20.4");
        assert_eq!(loader.kind, LoaderKind::Vanilla);

        let fabric = root.join("versions/fabric-loader-0.15-1.20.4");
        std::fs::create_dir_all(&fabric).expect("loader dir");
        std::fs::write(
            fabric.join("fabric-loader-0.15-1.20.4.json"),
            br#"{"inheritsFrom":"1.20.4"}"#,
        )
        .expect("loader json");
        let (_, loader) =
            detect_installation(&root, std::slice::from_ref(&version)).expect("detect fabric");
        assert_eq!(loader.kind, LoaderKind::Fabric);
        assert_eq!(loader.version, "0.15");
        std::fs::remove_dir_all(root).expect("remove test dir");
    }

    #[test]
    fn only_deletes_direct_children_of_the_base_folder() {
        let root = test_dir("delete");
        let base = root.join("base");
        let inside = base.join("test");
        std::fs::create_dir_all(inside.join("saves")).expect("instance dir");
        assert!(inside_base(&inside, "test", &base));
        assert!(!inside_base(&inside, "other", &base));
        assert!(!inside_base(&root, "base", &base));
        remove_instance_files(&inside, "test", &base).expect("remove instance files");
        assert!(!inside.exists());
        assert!(base.exists());
        std::fs::remove_dir_all(root).expect("remove test dir");
    }
}
