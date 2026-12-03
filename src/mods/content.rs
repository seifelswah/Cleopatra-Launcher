use super::modrinth::{self, ContentType, Version};
use crate::instances::{Instance, LoaderKind};
use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use sha2::Sha512;
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};
use tokio::io::AsyncWriteExt;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContentEntry {
    pub project_id: String,
    pub version_id: String,
    pub title: String,
    pub filename: String,
    pub kind: ContentType,
    pub enabled: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ContentManifest {
    pub entries: Vec<ContentEntry>,
}

#[derive(Clone, Debug)]
pub struct InstalledItem {
    pub filename: String,
    pub enabled: bool,
    pub title: String,
    pub project_id: Option<String>,
    pub version_id: Option<String>,
    pub tracked: bool,
}

#[derive(Clone, Debug)]
pub struct PlannedFile {
    pub project_id: String,
    pub version_id: String,
    pub title: String,
    pub filename: String,
    pub url: String,
    pub sha1: Option<String>,
    pub sha512: Option<String>,
    pub size: u64,
    pub kind: ContentType,
}

#[derive(Clone, Debug, Default)]
pub struct InstallPlan {
    pub requested_title: String,
    pub version_name: String,
    pub files: Vec<PlannedFile>,
    pub warnings: Vec<String>,
}

pub fn directory(instance: &Instance, kind: ContentType) -> PathBuf {
    let name = match kind {
        ContentType::Mod => "mods",
        ContentType::ResourcePack => "resourcepacks",
        ContentType::Shader => "shaderpacks",
    };
    instance.effective_game_dir().join(name)
}

fn manifest_path(instance: &Instance) -> PathBuf {
    instance.game_dir.join(".cleopatra").join("content.toml")
}

pub fn load_manifest(instance: &Instance) -> Result<ContentManifest, String> {
    let path = manifest_path(instance);
    match std::fs::read_to_string(&path) {
        Ok(content) => toml::from_str(&content)
            .map_err(|error| format!("Parse installed content list {}: {error}", path.display())),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(ContentManifest::default())
        }
        Err(error) => Err(format!("Read {}: {error}", path.display())),
    }
}

fn save_manifest(instance: &Instance, manifest: &ContentManifest) -> Result<(), String> {
    let path = manifest_path(instance);
    let parent = path
        .parent()
        .ok_or_else(|| "Content manifest has no parent folder".to_owned())?;
    std::fs::create_dir_all(parent)
        .map_err(|error| format!("Create {}: {error}", parent.display()))?;
    let bytes = toml::to_string_pretty(manifest)
        .map_err(|error| format!("Serialize installed content list: {error}"))?;
    let temp = path.with_extension("toml.tmp");
    std::fs::write(&temp, bytes).map_err(|error| format!("Write {}: {error}", temp.display()))?;
    std::fs::rename(&temp, &path)
        .map_err(|error| format!("Replace {}: {error}", path.display()))?;
    Ok(())
}

fn enabled_filename(filename: &str) -> &str {
    filename.strip_suffix(".disabled").unwrap_or(filename)
}

fn is_content_file(kind: ContentType, filename: &str) -> bool {
    let name = enabled_filename(filename).to_ascii_lowercase();
    match kind {
        ContentType::Mod => name.ends_with(".jar"),
        ContentType::ResourcePack | ContentType::Shader => name.ends_with(".zip"),
    }
}

pub fn installed(instance: &Instance, kind: ContentType) -> Result<Vec<InstalledItem>, String> {
    let manifest = load_manifest(instance)?;
    let dir = directory(instance, kind);
    let mut items: Vec<InstalledItem> = manifest
        .entries
        .iter()
        .filter(|entry| entry.kind == kind)
        .map(|entry| InstalledItem {
            filename: entry.filename.clone(),
            enabled: entry.enabled,
            title: entry.title.clone(),
            project_id: Some(entry.project_id.clone()),
            version_id: Some(entry.version_id.clone()),
            tracked: true,
        })
        .collect();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let Some(filename) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            if !entry.path().is_file() || !is_content_file(kind, &filename) {
                continue;
            }
            let canonical = enabled_filename(&filename);
            if items
                .iter()
                .any(|item| item.filename.eq_ignore_ascii_case(canonical))
            {
                continue;
            }
            items.push(InstalledItem {
                enabled: filename == canonical,
                title: canonical
                    .trim_end_matches(".jar")
                    .trim_end_matches(".zip")
                    .to_owned(),
                filename: canonical.to_owned(),
                project_id: None,
                version_id: None,
                tracked: false,
            });
        }
    }
    items.sort_by_key(|item| item.title.to_lowercase());
    Ok(items)
}

pub fn loader_filter(instance: &Instance, kind: ContentType) -> Option<&'static str> {
    match kind {
        ContentType::Mod => match instance.loader.kind {
            LoaderKind::Vanilla => None,
            kind => Some(kind.modrinth_name()),
        },
        // Shaders run through Iris (or OptiFine/Canvas). Search and version
        // filters accept a comma-separated list of loader names.
        ContentType::Shader => Some("iris,optifine,canvas"),
        ContentType::ResourcePack => None,
    }
}

fn version_compatible(version: &Version, kind: ContentType, instance: &Instance) -> bool {
    if !version
        .game_versions
        .iter()
        .any(|game| game == &instance.version)
    {
        return false;
    }
    match kind {
        ContentType::Mod => {
            let loader = instance.loader.kind.modrinth_name();
            version.loaders.iter().any(|item| item == loader)
        }
        ContentType::Shader => version
            .loaders
            .iter()
            .any(|item| matches!(item.as_str(), "iris" | "optifine" | "canvas")),
        ContentType::ResourcePack => true,
    }
}

pub fn safe_filename(value: &str) -> Result<String, String> {
    if value.is_empty() || value.len() > 200 || value.contains(['/', '\\', '\0']) {
        return Err("Modrinth returned an unsafe file name".into());
    }
    if value == "." || value == ".." || value.starts_with('.') {
        return Err("Modrinth returned an unsafe file name".into());
    }
    if Path::new(value).file_name().and_then(|name| name.to_str()) != Some(value) {
        return Err("Modrinth returned an unsafe file name".into());
    }
    Ok(value.to_owned())
}

fn planned_file(
    project_id: &str,
    version: &Version,
    title: &str,
    kind: ContentType,
) -> Result<PlannedFile, String> {
    let file = version
        .primary_file()
        .ok_or_else(|| format!("{title} has no downloadable file for this version"))?;
    if !modrinth::allowed_download(&file.url) {
        return Err(format!("{title} points at a file outside Modrinth's CDN"));
    }
    Ok(PlannedFile {
        project_id: project_id.to_owned(),
        version_id: version.id.clone(),
        title: title.to_owned(),
        filename: safe_filename(&file.filename)?,
        url: file.url.clone(),
        sha1: file.hashes.sha1.clone(),
        sha512: file.hashes.sha512.clone(),
        size: file.size,
        kind,
    })
}

/// Resolve the project and every required dependency to concrete, compatible
/// files. Nothing is downloaded until the user confirms this plan.
pub async fn plan(
    instance: &Instance,
    kind: ContentType,
    project_id: &str,
    version_id: Option<&str>,
) -> Result<InstallPlan, String> {
    if kind == ContentType::Mod && instance.loader.kind == LoaderKind::Vanilla {
        return Err(
            "This instance has no mod loader. Create or import a Fabric, Quilt, Forge or NeoForge instance to install mods."
                .into(),
        );
    }
    let loader = loader_filter(instance, kind);
    let project = modrinth::project(project_id).await?;
    if !project.project_type.is_empty() && project.project_type != kind.project_type() {
        return Err(format!(
            "{} is a {}, not a {}.",
            project.title,
            project.project_type,
            kind.project_type()
        ));
    }
    let versions = modrinth::project_versions(&project.id, Some(&instance.version), loader).await?;
    let selected: &Version = if let Some(wanted) = version_id {
        let version = versions
            .iter()
            .find(|version| version.id == wanted)
            .ok_or_else(|| {
                format!(
                    "Version {wanted} of {} is not compatible with Minecraft {} on this loader.",
                    project.title, instance.version
                )
            })?;
        if !version_compatible(version, kind, instance) {
            return Err(format!(
                "Version {} of {} is not compatible with Minecraft {} on this loader.",
                version.name, project.title, instance.version
            ));
        }
        version
    } else {
        versions.first().ok_or_else(|| {
            format!(
                "{} has no files compatible with Minecraft {}{}.",
                project.title,
                instance.version,
                loader
                    .map(|loader| format!(" and {loader}"))
                    .unwrap_or_default()
            )
        })?
    };

    let mut queue: Vec<Version> = vec![selected.clone()];
    let mut index = 0;
    let mut warnings = Vec::new();
    let manifest = load_manifest(instance)?;
    while index < queue.len() {
        if index > 32 {
            return Err("Dependency graph is too large to resolve safely.".into());
        }
        let version = queue[index].clone();
        let project_title = if version.project_id == project.id {
            project.title.clone()
        } else {
            modrinth::project(&version.project_id)
                .await
                .map(|project| project.title)
                .unwrap_or_else(|_| version.project_id.clone())
        };
        for dependency in &version.dependencies {
            match dependency.dependency_type.as_str() {
                "required" => {
                    let Some(dep_project) = dependency.project_id.as_deref() else {
                        warnings.push(format!(
                            "{project_title} requires an external dependency that must be installed manually."
                        ));
                        continue;
                    };
                    let dep_title = modrinth::project(dep_project)
                        .await
                        .map(|project| project.title)
                        .unwrap_or_else(|_| dep_project.to_owned());
                    let dep_version = if let Some(dep_id) = dependency.version_id.as_deref() {
                        match modrinth::version(dep_id).await {
                            Ok(version) if version_compatible(&version, kind, instance) => version,
                            Ok(_) => {
                                return Err(format!(
                                    "{project_title} requires {dep_title} {dep_id}, which is not compatible with Minecraft {} on this loader.",
                                    instance.version
                                ))
                            }
                            Err(error) => return Err(error),
                        }
                    } else {
                        modrinth::project_versions(dep_project, Some(&instance.version), loader)
                            .await?
                            .into_iter()
                            .next()
                            .ok_or_else(|| {
                                format!(
                                    "{project_title} requires {dep_title}, but no compatible version was found."
                                )
                            })?
                    };
                    if let Some(existing) = queue
                        .iter()
                        .find(|item| item.project_id == dep_version.project_id)
                    {
                        if existing.id != dep_version.id {
                            return Err(format!(
                                "{project_title} requires two different versions of {dep_title}. Resolve the conflict manually."
                            ));
                        }
                        continue;
                    }
                    queue.push(dep_version);
                }
                "incompatible" => {
                    if let Some(dep_project) = dependency.project_id.as_deref() {
                        if manifest
                            .entries
                            .iter()
                            .any(|entry| entry.kind == kind && entry.project_id == dep_project)
                        {
                            return Err(format!(
                                "{project_title} declares an incompatibility with an installed project."
                            ));
                        }
                    }
                }
                "optional" => {
                    if let Some(name) = &dependency.file_name {
                        warnings.push(format!(
                            "{project_title} has an optional dependency: {name}"
                        ));
                    }
                }
                _ => {}
            }
        }
        index += 1;
    }

    let mut files = Vec::new();
    let mut filenames = HashSet::new();
    for version in &queue {
        let title = if version.project_id == project.id {
            project.title.clone()
        } else {
            modrinth::project(&version.project_id)
                .await
                .map(|project| project.title)
                .unwrap_or_else(|_| version.project_id.clone())
        };
        let file = planned_file(&version.project_id, version, &title, kind)?;
        if !filenames.insert(file.filename.to_ascii_lowercase()) {
            return Err(format!(
                "Two files in this installation use the name {}. Choose different versions.",
                file.filename
            ));
        }
        if let Some(entry) = manifest.entries.iter().find(|entry| {
            entry.kind == kind
                && entry.filename.eq_ignore_ascii_case(&file.filename)
                && entry.project_id != file.project_id
        }) {
            return Err(format!(
                "{} already owns the file {} in this instance.",
                entry.title, file.filename
            ));
        }
        files.push(file);
    }
    Ok(InstallPlan {
        requested_title: project.title,
        version_name: selected.version_number.clone(),
        files,
        warnings,
    })
}

async fn download_verified(
    http: &reqwest::Client,
    file: &PlannedFile,
    destination: &Path,
) -> Result<(), String> {
    if destination.is_file() {
        if let Ok(bytes) = tokio::fs::read(destination).await {
            if matches_hashes(file, &bytes) {
                return Ok(());
            }
        }
    }
    if let Some(parent) = destination.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|error| format!("Create {}: {error}", parent.display()))?;
    }
    let temp = destination.with_extension(format!("modrinth-part-{}", std::process::id()));
    let result = async {
        let response = http
            .get(&file.url)
            .send()
            .await
            .map_err(|error| format!("Download {}: {error}", file.filename))?;
        if !modrinth::allowed_download(response.url().as_str()) {
            return Err("Modrinth download redirected to an unexpected host".into());
        }
        let response = response
            .error_for_status()
            .map_err(|error| format!("Download {}: {error}", file.filename))?;
        let mut sink = tokio::fs::File::create(&temp)
            .await
            .map_err(|error| format!("Create temporary download: {error}"))?;
        let mut bytes = Vec::with_capacity(file.size.min(64 * 1024 * 1024) as usize);
        let mut received = 0u64;
        let limit = file.size.saturating_add(1024).max(4 * 1024 * 1024);
        let mut stream_error = None;
        let mut stream = response;
        loop {
            match stream.chunk().await {
                Ok(Some(chunk)) => {
                    received = received.saturating_add(chunk.len() as u64);
                    if received > limit {
                        return Err(format!(
                            "Download of {} exceeded the declared size.",
                            file.filename
                        ));
                    }
                    bytes.extend_from_slice(&chunk);
                    sink.write_all(&chunk)
                        .await
                        .map_err(|error| format!("Write download: {error}"))?;
                }
                Ok(None) => break,
                Err(error) => {
                    stream_error = Some(error.to_string());
                    break;
                }
            }
        }
        if let Some(error) = stream_error {
            return Err(format!("Download {}: {error}", file.filename));
        }
        if file.size > 0 && received != file.size {
            return Err(format!(
                "Download of {} ended early ({} of {} bytes).",
                file.filename, received, file.size
            ));
        }
        if !matches_hashes(file, &bytes) {
            return Err(format!(
                "{} failed its published hash check. The download was discarded.",
                file.filename
            ));
        }
        sink.sync_all()
            .await
            .map_err(|error| format!("Flush download: {error}"))?;
        Ok::<(), String>(())
    }
    .await;
    if let Err(error) = result {
        let _ = tokio::fs::remove_file(&temp).await;
        return Err(error);
    }
    if tokio::fs::try_exists(destination).await.unwrap_or(false) {
        tokio::fs::remove_file(destination)
            .await
            .map_err(|error| format!("Replace existing {}: {error}", destination.display()))?;
    }
    if let Err(error) = tokio::fs::rename(&temp, destination).await {
        let _ = tokio::fs::remove_file(&temp).await;
        return Err(format!("Move downloaded file into place: {error}"));
    }
    Ok(())
}

fn matches_hashes(file: &PlannedFile, bytes: &[u8]) -> bool {
    if let Some(expected) = file.sha512.as_deref() {
        return format!("{:x}", Sha512::digest(bytes)).eq_ignore_ascii_case(expected);
    }
    if let Some(expected) = file.sha1.as_deref() {
        return format!("{:x}", Sha1::digest(bytes)).eq_ignore_ascii_case(expected);
    }
    false
}

fn remove_file_variants(dir: &Path, filename: &str) -> Result<(), String> {
    for name in [filename.to_owned(), format!("{filename}.disabled")] {
        let path = dir.join(&name);
        match std::fs::remove_file(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("Remove {}: {error}", path.display())),
        }
    }
    Ok(())
}

pub async fn install(
    instance: &Instance,
    plan: &InstallPlan,
    concurrency: usize,
    progress: impl Fn(usize, usize, &str) + Send + Sync,
) -> Result<usize, String> {
    if plan.files.is_empty() {
        return Err("The installation plan has no files.".into());
    }
    let http = modrinth::client()?;
    let mut manifest = load_manifest(instance)?;
    let dir = directory(instance, plan.files[0].kind);
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|error| format!("Create {}: {error}", dir.display()))?;
    let semaphore = std::sync::Arc::new(tokio::sync::Semaphore::new(concurrency.clamp(1, 8)));
    let mut tasks = tokio::task::JoinSet::new();
    let total = plan.files.len();
    let progress = std::sync::Arc::new(progress);
    let mut processed = 0;
    progress(processed, total, "Preparing downloads");
    for file in &plan.files {
        let filename = file.filename.clone();
        let destination = dir.join(&filename);
        let progress_name = filename.clone();
        // Replace an older tracked file for the same project if its name changed.
        if let Some(existing) = manifest
            .entries
            .iter()
            .find(|entry| entry.kind == file.kind && entry.project_id == file.project_id)
        {
            if !existing.filename.eq_ignore_ascii_case(&filename) {
                remove_file_variants(&dir, &existing.filename)?;
            }
        }
        let http = http.clone();
        let file = file.clone();
        let semaphore = semaphore.clone();
        tasks.spawn(async move {
            let _permit = semaphore
                .acquire_owned()
                .await
                .map_err(|error| error.to_string())?;
            download_verified(&http, &file, &destination)
                .await
                .map(|()| progress_name)
        });
    }
    let mut first_error = None;
    while let Some(result) = tasks.join_next().await {
        match result {
            Ok(Ok(filename)) => {
                processed += 1;
                progress(processed, total, &filename);
            }
            Ok(Err(error)) => {
                if first_error.is_none() {
                    first_error = Some(error);
                }
            }
            Err(error) => {
                if first_error.is_none() {
                    first_error = Some(format!("Download worker failed: {error}"));
                }
            }
        }
    }
    if let Some(error) = first_error {
        return Err(error);
    }
    for file in &plan.files {
        manifest
            .entries
            .retain(|entry| !(entry.kind == file.kind && entry.project_id == file.project_id));
        manifest.entries.push(ContentEntry {
            project_id: file.project_id.clone(),
            version_id: file.version_id.clone(),
            title: file.title.clone(),
            filename: file.filename.clone(),
            kind: file.kind,
            enabled: true,
        });
    }
    manifest.entries.sort_by(|a, b| {
        a.kind
            .project_type()
            .cmp(b.kind.project_type())
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
    });
    save_manifest(instance, &manifest)?;
    Ok(plan.files.len())
}

pub fn set_enabled(
    instance: &Instance,
    kind: ContentType,
    filename: &str,
    enabled: bool,
) -> Result<(), String> {
    let filename = safe_filename(filename)?;
    let dir = directory(instance, kind);
    let (from, to) = if enabled {
        (format!("{filename}.disabled"), filename.clone())
    } else {
        (filename.clone(), format!("{filename}.disabled"))
    };
    let from_path = dir.join(&from);
    let to_path = dir.join(&to);
    if from_path.is_file() {
        std::fs::rename(&from_path, &to_path)
            .map_err(|error| format!("Rename {}: {error}", from_path.display()))?;
    } else if !to_path.is_file() {
        return Err(format!("{filename} is no longer installed."));
    }
    let mut manifest = load_manifest(instance)?;
    if let Some(entry) = manifest
        .entries
        .iter_mut()
        .find(|entry| entry.kind == kind && entry.filename.eq_ignore_ascii_case(&filename))
    {
        entry.enabled = enabled;
        save_manifest(instance, &manifest)?;
    }
    Ok(())
}

pub fn remove(instance: &Instance, kind: ContentType, filename: &str) -> Result<(), String> {
    let filename = safe_filename(filename)?;
    let dir = directory(instance, kind);
    remove_file_variants(&dir, &filename)?;
    let mut manifest = load_manifest(instance)?;
    let before = manifest.entries.len();
    manifest
        .entries
        .retain(|entry| !(entry.kind == kind && entry.filename.eq_ignore_ascii_case(&filename)));
    if manifest.entries.len() != before {
        save_manifest(instance, &manifest)?;
    }
    Ok(())
}

#[derive(Clone, Debug)]
pub struct UpdateInfo {
    pub project_id: String,
    pub title: String,
    pub filename: String,
    pub current_version_id: String,
    pub new_version_id: String,
    pub new_version_name: String,
}

pub async fn updates(instance: &Instance, kind: ContentType) -> Result<Vec<UpdateInfo>, String> {
    let manifest = load_manifest(instance)?;
    let loader = loader_filter(instance, kind);
    let mut result = Vec::new();
    for entry in manifest.entries.iter().filter(|entry| entry.kind == kind) {
        let versions =
            modrinth::project_versions(&entry.project_id, Some(&instance.version), loader).await?;
        if let Some(latest) = versions.first() {
            if latest.id != entry.version_id {
                result.push(UpdateInfo {
                    project_id: entry.project_id.clone(),
                    title: entry.title.clone(),
                    filename: entry.filename.clone(),
                    current_version_id: entry.version_id.clone(),
                    new_version_id: latest.id.clone(),
                    new_version_name: latest.version_number.clone(),
                });
            }
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instances::{InstanceSettings, Loader};

    fn instance(name: &str) -> Instance {
        Instance {
            name: name.into(),
            folder: name.to_lowercase(),
            version: "1.20.4".into(),
            version_url: String::new(),
            version_sha1: String::new(),
            kind: "release".into(),
            category: String::new(),
            loader: Loader {
                kind: LoaderKind::Fabric,
                version: "0.15".into(),
            },
            icon: None,
            game_dir: std::env::temp_dir()
                .join(format!("cleopatra-content-{name}-{}", std::process::id())),
            installed: None,
            settings: InstanceSettings::default(),
        }
    }

    #[test]
    fn rejects_unsafe_content_file_names() {
        assert_eq!(safe_filename("mod.jar").ok(), Some("mod.jar".into()));
        assert!(safe_filename("../mod.jar").is_err());
        assert!(safe_filename("a/b.jar").is_err());
        assert!(safe_filename("..").is_err());
        assert!(safe_filename(".hidden.jar").is_err());
    }

    #[test]
    fn maps_content_types_to_instance_folders() {
        let instance = instance("paths");
        assert!(directory(&instance, ContentType::Mod).ends_with("mods"));
        assert!(directory(&instance, ContentType::ResourcePack).ends_with("resourcepacks"));
        assert!(directory(&instance, ContentType::Shader).ends_with("shaderpacks"));
        assert!(is_content_file(ContentType::Mod, "example.jar"));
        assert!(is_content_file(ContentType::Mod, "example.jar.disabled"));
        assert!(!is_content_file(ContentType::Mod, "example.zip"));
        assert!(is_content_file(ContentType::Shader, "pack.zip.disabled"));
    }

    #[test]
    fn toggling_and_removing_tracked_content_is_reversible() {
        let instance = instance("toggle");
        let dir = directory(&instance, ContentType::Mod);
        std::fs::create_dir_all(&dir).expect("mods dir");
        std::fs::write(dir.join("example.jar"), b"jar").expect("mod");
        let manifest = ContentManifest {
            entries: vec![ContentEntry {
                project_id: "project".into(),
                version_id: "version".into(),
                title: "Example".into(),
                filename: "example.jar".into(),
                kind: ContentType::Mod,
                enabled: true,
            }],
        };
        save_manifest(&instance, &manifest).expect("save manifest");
        set_enabled(&instance, ContentType::Mod, "example.jar", false).expect("disable");
        assert!(dir.join("example.jar.disabled").is_file());
        assert!(!installed(&instance, ContentType::Mod).expect("list")[0].enabled);
        set_enabled(&instance, ContentType::Mod, "example.jar", true).expect("enable");
        assert!(dir.join("example.jar").is_file());
        remove(&instance, ContentType::Mod, "example.jar").expect("remove");
        assert!(!dir.join("example.jar").exists());
        assert!(load_manifest(&instance)
            .expect("manifest")
            .entries
            .is_empty());
        std::fs::remove_dir_all(&instance.game_dir).expect("remove test dir");
    }
}
