use serde_json::Value;
use sha1::{Digest, Sha1};
use std::{
    collections::HashSet,
    io::Read,
    path::{Component, Path, PathBuf},
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
static TEMP_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct InstallReport {
    pub version: String,
    pub game_dir: PathBuf,
    pub client: PathBuf,
    pub libraries: Vec<PathBuf>,
    pub natives: PathBuf,
    pub asset_index: String,
    pub logging_config: Option<PathBuf>,
    pub java_major: u32,
    pub total_files: usize,
    pub processed_files: usize,
    /// Merged version metadata when a mod loader is installed. Older reports
    /// fall back to `versions/<version>/<version>.json`.
    #[serde(default)]
    pub metadata_path: Option<PathBuf>,
    #[serde(default)]
    pub launch_version: String,
}

pub async fn install(
    version: &super::VersionEntry,
    game_dir: &Path,
    loader: &crate::instances::Loader,
    concurrency: usize,
    progress: impl Fn(usize, usize, &str) + Send + Sync,
) -> Result<InstallReport, String> {
    if version.id.is_empty()
        || version.id.contains("..")
        || !version
            .id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-')
    {
        return Err("Mojang metadata contains an unsafe version id".into());
    }
    let http = super::network::client()?;
    tokio::fs::create_dir_all(game_dir)
        .await
        .map_err(|e| format!("Create game directory: {e}"))?;
    let metadata_dir = game_dir.join("versions").join(&version.id);
    tokio::fs::create_dir_all(&metadata_dir)
        .await
        .map_err(|e| format!("Create version directory: {e}"))?;
    let metadata_path = metadata_dir.join(format!("{}.json", version.id));
    download(
        &http,
        &version.url,
        &metadata_path,
        Some(&version.sha1),
        None,
    )
    .await?;
    let metadata_bytes = tokio::fs::read(&metadata_path)
        .await
        .map_err(|e| format!("Read version metadata: {e}"))?;
    let mut metadata: Value = serde_json::from_slice(&metadata_bytes)
        .map_err(|e| format!("Parse {} metadata: {e}", version.id))?;
    let mut jobs: Vec<(String, PathBuf, Option<String>, Option<u64>)> = Vec::new();
    let client = metadata["downloads"]["client"].clone();
    jobs.push((
        required_str(&client, "url")?,
        game_dir
            .join("versions")
            .join(&version.id)
            .join(format!("{}.jar", version.id)),
        client["sha1"].as_str().map(str::to_owned),
        client["size"].as_u64(),
    ));

    let mut libraries = Vec::new();
    let os = os_name();
    let arch = if cfg!(target_pointer_width = "64") {
        "64"
    } else {
        "32"
    };
    let mut native_archives = Vec::new();
    if let Some(items) = metadata["libraries"].as_array() {
        for library in items {
            if !allowed(library.get("rules"), os, process_arch()) {
                continue;
            }
            if let Some(artifact) = library.pointer("/downloads/artifact") {
                if let (Some(url), Some(rel)) =
                    (artifact["url"].as_str(), artifact["path"].as_str())
                {
                    let library_name = library["name"].as_str().unwrap_or_default();
                    let is_native = is_native_classifier(library_name, os, process_arch());
                    let rel_path = safe_relative(rel)?;
                    let path = game_dir.join("libraries").join(rel_path);
                    jobs.push((
                        url.to_owned(),
                        path.clone(),
                        artifact["sha1"].as_str().map(str::to_owned),
                        artifact["size"].as_u64(),
                    ));
                    if is_native {
                        native_archives.push((
                            path,
                            library["extract"]["exclude"]
                                .as_array()
                                .cloned()
                                .unwrap_or_default(),
                        ));
                    } else {
                        libraries.push(path);
                    }
                }
            }
            let classifier = library["natives"][&os]
                .as_str()
                .map(|n| n.replace("${arch}", arch));
            if let Some(classifier) = classifier {
                if let Some(native) = library
                    .pointer("/downloads/classifiers")
                    .and_then(|v| v.get(&classifier))
                {
                    if let (Some(url), Some(rel)) =
                        (native["url"].as_str(), native["path"].as_str())
                    {
                        let path = game_dir.join("libraries").join(safe_relative(rel)?);
                        jobs.push((
                            url.to_owned(),
                            path.clone(),
                            native["sha1"].as_str().map(str::to_owned),
                            native["size"].as_u64(),
                        ));
                        native_archives.push((
                            path,
                            library["extract"]["exclude"]
                                .as_array()
                                .cloned()
                                .unwrap_or_default(),
                        ));
                    }
                }
            }
        }
    }
    let asset_index = metadata["assetIndex"]["id"]
        .as_str()
        .or_else(|| metadata["assets"].as_str())
        .unwrap_or_default()
        .to_owned();
    let (index_path, indexes) = if let (Some(id), Some(url)) = (
        metadata["assetIndex"]["id"].as_str(),
        metadata["assetIndex"]["url"].as_str(),
    ) {
        let path = game_dir
            .join("assets/indexes")
            .join(format!("{}.json", safe_relative(id)?.display()));
        download(
            &http,
            url,
            &path,
            metadata["assetIndex"]["sha1"].as_str(),
            metadata["assetIndex"]["size"].as_u64(),
        )
        .await?;
        let bytes = tokio::fs::read(&path)
            .await
            .map_err(|e| format!("Read asset index: {e}"))?;
        let index =
            serde_json::from_slice(&bytes).map_err(|e| format!("Parse asset index: {e}"))?;
        (Some(path), index)
    } else {
        (
            None,
            serde_json::json!({"objects": {}, "virtual": false, "map_to_resources": false}),
        )
    };
    let mut logging_config = None;
    if let Some(log) = metadata.pointer("/logging/client/file") {
        if let (Some(url), Some(id)) = (log["url"].as_str(), log["id"].as_str()) {
            let path = game_dir.join("assets/log_configs").join(safe_relative(id)?);
            jobs.push((
                url.to_owned(),
                path.clone(),
                log["sha1"].as_str().map(str::to_owned),
                log["size"].as_u64(),
            ));
            logging_config = Some(path);
        }
    }
    let mut seen = HashSet::new();
    if let Some(objects) = indexes["objects"].as_object() {
        for object in objects.values() {
            let hash = required_str(object, "hash")?;
            if hash.len() != 40 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err("Asset index contains an invalid SHA-1 hash".into());
            }
            if !seen.insert(hash.clone()) {
                continue;
            }
            let rel = format!("{}/{}", &hash[..2], hash);
            jobs.push((
                format!("https://resources.download.minecraft.net/{rel}"),
                game_dir.join("assets/objects").join(rel),
                Some(hash),
                object["size"].as_u64(),
            ));
        }
    }
    let mut destinations = HashSet::new();
    jobs.retain(|(_, path, _, _)| destinations.insert(path.clone()));
    let total = jobs.len() + usize::from(index_path.is_some());
    let progress = std::sync::Arc::new(progress);
    let mut processed = 0;
    if let Some(path) = &index_path {
        processed += 1;
        progress(processed, total, &path.display().to_string());
    }
    let semaphore = std::sync::Arc::new(tokio::sync::Semaphore::new(concurrency.clamp(1, 16)));
    let mut tasks = tokio::task::JoinSet::new();
    for (url, path, sha, size) in jobs {
        let semaphore = semaphore.clone();
        let http = http.clone();
        let path_for_task = path.clone();
        tasks.spawn(async move {
            let _permit = semaphore.acquire_owned().await.map_err(|e| e.to_string())?;
            download(&http, &url, &path_for_task, sha.as_deref(), size).await?;
            Ok::<_, String>(path_for_task)
        });
    }
    let mut downloaded = 0;
    let mut first_error = None;
    while let Some(result) = tasks.join_next().await {
        match result {
            Ok(Ok(path)) => {
                downloaded += 1;
                processed += 1;
                progress(processed, total, &path.display().to_string());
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
    if indexes["virtual"].as_bool() == Some(true) {
        let objects = indexes["objects"]
            .as_object()
            .ok_or("Virtual asset index has no objects")?
            .clone();
        let dir = game_dir.to_path_buf();
        let destination = dir.join("assets/virtual/legacy");
        tokio::task::spawn_blocking(move || materialize_assets(&dir, &objects, &destination))
            .await
            .map_err(|e| format!("Build virtual assets: {e}"))??;
    }
    if indexes["map_to_resources"].as_bool() == Some(true) {
        let objects = indexes["objects"]
            .as_object()
            .ok_or("Resource asset index has no objects")?
            .clone();
        let dir = game_dir.to_path_buf();
        let destination = dir.join("resources");
        tokio::task::spawn_blocking(move || materialize_assets(&dir, &objects, &destination))
            .await
            .map_err(|e| format!("Build legacy resources: {e}"))??;
    }
    let natives = game_dir.join("versions").join(&version.id).join("natives");
    let nested = nested_natives(&metadata);
    let extraction_dir = if nested {
        natives.join("java")
    } else {
        natives.clone()
    };
    tokio::fs::create_dir_all(&extraction_dir)
        .await
        .map_err(|e| format!("Create natives directory: {e}"))?;
    if nested {
        for sub in ["jna", "lwjgl", "netty"] {
            tokio::fs::create_dir_all(natives.join(sub))
                .await
                .map_err(|e| format!("Create natives directory: {e}"))?;
        }
    }
    let mut extracted_archives = HashSet::new();
    for (archive, excludes) in native_archives {
        if extracted_archives.insert(archive.clone()) {
            extract_natives(archive, &extraction_dir, &excludes).await?;
        }
    }
    let java_major = metadata["javaVersion"]["majorVersion"]
        .as_u64()
        .ok_or("Version metadata has no required Java major version")? as u32;
    let mut launch_version = version.id.clone();
    let mut merged_metadata_path = None;
    if loader.kind != crate::instances::LoaderKind::Vanilla {
        let installed = if matches!(
            loader.kind,
            crate::instances::LoaderKind::Forge | crate::instances::LoaderKind::NeoForge
        ) {
            super::loaders::adopt_existing(game_dir, &version.id, loader.kind, &loader.version)
                .await?
        } else {
            super::loaders::install(
                game_dir,
                &version.id,
                loader.kind,
                Some(loader.version.as_str()),
            )
            .await?
        };
        launch_version = installed.launch_version.clone();
        libraries.extend(installed.libraries);
        let merged = merge_loader_metadata(&metadata, &installed.profile);
        metadata = merged;
        let directory = game_dir.join("versions").join(&launch_version);
        tokio::fs::create_dir_all(&directory)
            .await
            .map_err(|e| format!("Create loader version directory: {e}"))?;
        let path = directory.join(format!("{launch_version}.json"));
        let bytes = serde_json::to_vec_pretty(&metadata)
            .map_err(|e| format!("Serialize merged loader metadata: {e}"))?;
        tokio::fs::write(&path, bytes)
            .await
            .map_err(|e| format!("Write merged loader metadata: {e}"))?;
        merged_metadata_path = Some(path);
    }
    Ok(InstallReport {
        version: version.id.clone(),
        game_dir: game_dir.to_path_buf(),
        client: game_dir
            .join("versions")
            .join(&version.id)
            .join(format!("{}.jar", version.id)),
        libraries,
        natives,
        asset_index,
        logging_config,
        java_major,
        total_files: total,
        processed_files: downloaded + usize::from(index_path.is_some()),
        metadata_path: merged_metadata_path,
        launch_version,
    })
}

/// Combine vanilla metadata with a loader profile. The loader supplies its main
/// class and extra JVM libraries/arguments; Minecraft still supplies assets,
/// natives and the client jar.
fn merge_loader_metadata(vanilla: &Value, profile: &Value) -> Value {
    let mut merged = vanilla.clone();
    if let Some(id) = profile.get("id") {
        merged["id"] = id.clone();
    }
    if let Some(main_class) = profile.get("mainClass") {
        merged["mainClass"] = main_class.clone();
    }
    if let Some(object) = merged.as_object_mut() {
        object.remove("inheritsFrom");
    }
    if let (Some(base), Some(extra)) = (
        merged["libraries"].as_array_mut(),
        profile["libraries"].as_array(),
    ) {
        base.extend(extra.iter().cloned());
    }
    for side in ["jvm", "game"] {
        let mut arguments = merged["arguments"][side]
            .as_array()
            .cloned()
            .unwrap_or_default();
        if let Some(extra) = profile["arguments"][side].as_array() {
            arguments.extend(extra.iter().cloned());
        }
        if !arguments.is_empty() {
            merged["arguments"][side] = Value::Array(arguments);
        }
    }
    merged
}

pub(super) async fn download_file(
    url: &str,
    dest: &Path,
    sha1: Option<&str>,
    size: Option<u64>,
) -> Result<(), String> {
    let http = super::network::client()?;
    download(&http, url, dest, sha1, size).await
}

async fn download(
    http: &reqwest::Client,
    url: &str,
    dest: &Path,
    sha1: Option<&str>,
    size: Option<u64>,
) -> Result<(), String> {
    if verified(dest, sha1, size).await {
        return Ok(());
    }
    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| format!("Create {}: {e}", parent.display()))?;
    }
    let suffix = TEMP_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = dest.with_extension(format!("part-{}-{suffix}", std::process::id()));
    let result = async {
        let mut response = authorized_response(http, url).await?;
        if let (Some(expected), Some(actual)) = (size, response.content_length()) {
            if expected != actual {
                return Err(format!("Content-Length mismatch for {url}"));
            }
        }
        let limit = size.unwrap_or(64 * 1024 * 1024);
        let mut file = tokio::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)
            .await
            .map_err(|e| format!("Create temporary download: {e}"))?;
        let mut hasher = Sha1::new();
        let mut received = 0u64;
        loop {
            let chunk = response
                .chunk()
                .await
                .map_err(|e| format!("Read {url}: {e}"))?;
            let Some(chunk) = chunk else {
                break;
            };
            received = received.saturating_add(chunk.len() as u64);
            if received > limit {
                return Err(format!("Download exceeds the declared size limit: {url}"));
            }
            hasher.update(&chunk);
            file.write_all(&chunk)
                .await
                .map_err(|e| format!("Write temporary download: {e}"))?;
        }
        if size.is_some_and(|expected| received != expected) {
            return Err(format!(
                "Size mismatch for {url}: expected {}, received {received}",
                size.unwrap_or_default()
            ));
        }
        if let Some(expected) = sha1 {
            let actual = format!("{:x}", hasher.finalize());
            if !actual.eq_ignore_ascii_case(expected) {
                return Err(format!(
                    "SHA-1 mismatch for {url}: expected {expected}, got {actual}"
                ));
            }
        }
        file.sync_all()
            .await
            .map_err(|e| format!("Flush verified download: {e}"))?;
        Ok::<(), String>(())
    }
    .await;
    if let Err(error) = result {
        let _ = tokio::fs::remove_file(&tmp).await;
        return Err(error);
    }
    if let Err(error) = tokio::fs::rename(&tmp, dest).await {
        let _ = tokio::fs::remove_file(&tmp).await;
        return Err(format!("Move verified file into place: {error}"));
    }
    Ok(())
}
async fn authorized_response(
    http: &reqwest::Client,
    url: &str,
) -> Result<reqwest::Response, String> {
    if !reqwest::Url::parse(url).is_ok_and(|url| super::network::allowed_download(&url)) {
        let host = reqwest::Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(str::to_owned))
            .unwrap_or_else(|| "invalid URL".into());
        return Err(format!("Refusing unauthorised download host: {host}"));
    }
    let response = http
        .get(url)
        .send()
        .await
        .map_err(|e| format!("Download {url}: {e}"))?;
    if !super::network::allowed_download(response.url()) {
        return Err(format!(
            "Refusing redirect to non-Mojang host: {}",
            response.url().host_str().unwrap_or("unknown")
        ));
    }
    response
        .error_for_status()
        .map_err(|e| format!("Download {url}: {e}"))
}
async fn verified(path: &Path, sha: Option<&str>, size: Option<u64>) -> bool {
    if sha.is_none() && size.is_none() {
        return false;
    }
    let Ok(metadata) = tokio::fs::metadata(path).await else {
        return false;
    };
    if size.is_some_and(|expected| expected != metadata.len()) {
        return false;
    }
    let Ok(mut file) = tokio::fs::File::open(path).await else {
        return false;
    };
    let mut hasher = Sha1::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let Ok(read) = file.read(&mut buffer).await else {
            return false;
        };
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    sha.is_none_or(|expected| format!("{:x}", hasher.finalize()).eq_ignore_ascii_case(expected))
}
fn materialize_assets(
    game_dir: &Path,
    objects: &serde_json::Map<String, Value>,
    destination_root: &Path,
) -> Result<(), String> {
    for (name, object) in objects {
        let hash = required_str(object, "hash")?;
        if hash.len() != 40 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("Asset index contains an invalid hash".into());
        }
        let relative = safe_relative(name)?;
        let source = game_dir.join("assets/objects").join(&hash[..2]).join(&hash);
        let target = destination_root.join(relative);
        if verified_sync(&target, &hash, object["size"].as_u64()) {
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Create {}: {e}", parent.display()))?;
        }
        if target.exists() {
            std::fs::remove_file(&target)
                .map_err(|e| format!("Remove invalid asset {}: {e}", target.display()))?;
        }
        std::fs::hard_link(&source, &target)
            .or_else(|_| std::fs::copy(&source, &target).map(|_| ()))
            .map_err(|e| format!("Create legacy asset {}: {e}", target.display()))?;
    }
    Ok(())
}
pub(super) fn verified_sync(path: &Path, sha: &str, size: Option<u64>) -> bool {
    let Ok(bytes) = std::fs::read(path) else {
        return false;
    };
    if size.is_some_and(|expected| expected != bytes.len() as u64) {
        return false;
    }
    format!("{:x}", Sha1::digest(bytes)).eq_ignore_ascii_case(sha)
}
fn required_str(value: &Value, field: &str) -> Result<String, String> {
    value[field]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("Metadata is missing {field}"))
}
fn os_name() -> &'static str {
    match std::env::consts::OS {
        "macos" => "osx",
        other => other,
    }
}
fn allowed(rules: Option<&Value>, os: &str, arch: &str) -> bool {
    let Some(rules) = rules.and_then(Value::as_array) else {
        return true;
    };
    let mut allow = false;
    for rule in rules {
        let matches = rule["os"]["name"].as_str().is_none_or(|name| name == os)
            && rule["os"]["arch"].as_str().is_none_or(|name| name == arch);
        if matches {
            allow = rule["action"].as_str() == Some("allow");
        }
    }
    allow
}
fn process_arch() -> &'static str {
    match std::env::consts::ARCH {
        "x86" | "i386" | "i586" | "i686" => "x86",
        "aarch64" => "aarch64",
        _ => "x86_64",
    }
}
/// Versions since 26.x point `java.library.path` at `${natives_directory}/java`
/// and expect every native archive extracted there with its archive layout kept
/// (LWJGL 3.4 ships `linux/x64/org/lwjgl/liblwjgl.so` inside its natives jar).
/// Older versions use the natives directory itself as a flat library folder.
fn nested_natives(metadata: &Value) -> bool {
    fn contains(value: &Value, needle: &str) -> bool {
        match value {
            Value::String(text) => text.contains(needle),
            Value::Array(items) => items.iter().any(|item| contains(item, needle)),
            Value::Object(map) => map.values().any(|item| contains(item, needle)),
            _ => false,
        }
    }
    contains(&metadata["arguments"], "${natives_directory}/java")
}
fn is_native_classifier(name: &str, os: &str, arch: &str) -> bool {
    let Some(classifier) = name.rsplit(':').next() else {
        return false;
    };
    let native_os = if os == "osx" { "macos" } else { os };
    if !classifier.starts_with(&format!("natives-{native_os}")) {
        return false;
    }
    if classifier.ends_with("-arm64") {
        return arch == "aarch64";
    }
    if classifier.ends_with("-x86") {
        return arch == "x86";
    }
    !matches!(arch, "aarch64" | "x86")
}
fn safe_relative(value: &str) -> Result<PathBuf, String> {
    if value.contains('\\') || value.contains('\0') {
        return Err(format!("Unsafe path in Mojang metadata: {value}"));
    }
    let path = Path::new(value);
    if path
        .components()
        .any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err(format!("Unsafe path in Mojang metadata: {value}"));
    }
    Ok(path.to_path_buf())
}
async fn extract_natives(archive: PathBuf, dest: &Path, excludes: &[Value]) -> Result<(), String> {
    let dest = dest.to_path_buf();
    let excludes = excludes.to_vec();
    tokio::task::spawn_blocking(move || -> Result<(), String> {
        let file = std::fs::File::open(&archive).map_err(|e| e.to_string())?;
        let mut zip =
            zip::ZipArchive::new(file).map_err(|e| format!("Open native archive: {e}"))?;
        if zip.len() > 20_000 {
            return Err("Native archive has too many entries".into());
        }
        let mut expanded = 0u64;
        for i in 0..zip.len() {
            let entry = zip.by_index(i).map_err(|e| e.to_string())?;
            if entry.is_dir() {
                continue;
            }
            if entry
                .unix_mode()
                .is_some_and(|mode| mode & 0o170000 == 0o120000)
            {
                return Err("Native archive contains a symbolic link".into());
            }
            expanded = expanded.saturating_add(entry.size());
            if expanded > 256 * 1024 * 1024 {
                return Err("Native archive exceeds the 256 MiB extraction limit".into());
            }
            let Some(rel) = entry.enclosed_name() else {
                return Err("Native archive contains an unsafe path".into());
            };
            let rel_text = rel.to_string_lossy();
            if excludes
                .iter()
                .filter_map(Value::as_str)
                .any(|s| rel_text.starts_with(s))
            {
                continue;
            }
            let out = dest.join(rel);
            if let Some(parent) = out.parent() {
                std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
            }
            let mut target = std::fs::File::create(out).map_err(|e| e.to_string())?;
            let expected = entry.size();
            let copied = std::io::copy(&mut entry.take(expected.saturating_add(1)), &mut target)
                .map_err(|e| e.to_string())?;
            if copied != expected {
                return Err("Native archive entry exceeded its declared size".into());
            }
        }
        Ok(())
    })
    .await
    .map_err(|e| format!("Native extraction task: {e}"))?
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn test_dir(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("cleopatra-{name}-{}", std::process::id()))
    }

    #[test]
    fn rejects_paths_that_escape_install_root() {
        assert!(safe_relative("../outside").is_err());
        assert!(safe_relative("/outside").is_err());
        assert!(safe_relative("C:\\outside").is_err());
        assert_eq!(
            safe_relative("org/example/lib.jar").ok(),
            Some(PathBuf::from("org/example/lib.jar"))
        );
    }

    #[test]
    fn detects_nested_native_layout() {
        let modern = serde_json::json!({
            "arguments": {"jvm": ["-Djava.library.path=${natives_directory}/java"]}
        });
        assert!(nested_natives(&modern));
        let legacy = serde_json::json!({
            "arguments": {"jvm": ["-Djava.library.path=${natives_directory}"]}
        });
        assert!(!nested_natives(&legacy));
        assert!(!nested_natives(&serde_json::json!({})));
    }

    #[test]
    fn selects_native_classifier_for_current_architecture() {
        assert!(is_native_classifier(
            "org.lwjgl:lwjgl:3.3.2:natives-linux",
            "linux",
            "x86_64"
        ));
        assert!(!is_native_classifier(
            "org.lwjgl:lwjgl:3.3.2:natives-windows",
            "linux",
            "x86_64"
        ));
        assert!(is_native_classifier(
            "org.lwjgl:lwjgl:3.3.2:natives-macos-arm64",
            "osx",
            "aarch64"
        ));
        assert!(!is_native_classifier(
            "org.lwjgl:lwjgl:3.3.2:natives-macos-arm64",
            "osx",
            "x86_64"
        ));
    }

    #[tokio::test]
    async fn verifies_sha1_and_size_of_existing_files() {
        let root = test_dir("sha1");
        tokio::fs::create_dir_all(&root).await.expect("test dir");
        let path = root.join("known.bin");
        tokio::fs::write(&path, b"abc").await.expect("test bytes");
        assert!(
            verified(
                &path,
                Some("a9993e364706816aba3e25717850c26c9cd0d89d"),
                Some(3)
            )
            .await
        );
        assert!(!verified(&path, Some("bad"), Some(3)).await);
        assert!(!verified(&path, None, Some(4)).await);
        tokio::fs::remove_dir_all(root)
            .await
            .expect("remove test dir");
    }

    #[test]
    fn merges_loader_profile_into_a_launchable_command() {
        let vanilla = serde_json::json!({
            "id": "1.20.1",
            "type": "release",
            "mainClass": "net.minecraft.client.main.Main",
            "arguments": {
                "jvm": ["-Djava.library.path=${natives_directory}", "-cp", "${classpath}"],
                "game": ["--username", "${auth_player_name}"]
            },
            "libraries": [{"name": "vanilla:library:1"}],
            "downloads": {"client": {"url": "https://piston-data.mojang.com/client.jar"}},
            "assetIndex": {"id": "5"}
        });
        let profile = serde_json::json!({
            "id": "fabric-loader-0.15.11-1.20.1",
            "inheritsFrom": "1.20.1",
            "mainClass": "net.fabricmc.loader.impl.launch.knot.KnotClient",
            "arguments": {"jvm": ["-DFabricMcEmu=net.minecraft.client.main.Main"], "game": []},
            "libraries": [{"name": "net.fabricmc:fabric-loader:0.15.11"}]
        });
        let merged = merge_loader_metadata(&vanilla, &profile);
        assert_eq!(
            merged["mainClass"].as_str(),
            Some("net.fabricmc.loader.impl.launch.knot.KnotClient")
        );
        assert!(merged.get("inheritsFrom").is_none());
        assert_eq!(merged["libraries"].as_array().map(Vec::len), Some(2));
        assert_eq!(merged["arguments"]["jvm"].as_array().map(Vec::len), Some(4));
        let spec = crate::minecraft::launch::LaunchSpec {
            java: "java".into(),
            account: crate::minecraft::launch::LaunchAccount::offline("Steve"),
            game_dir: "/tmp/game".into(),
            install_dir: "/tmp/game".into(),
            version: "fabric-loader-0.15.11-1.20.1".into(),
            assets_dir: "/tmp/assets".into(),
            asset_index: "5".into(),
            libraries: vec![PathBuf::from("/tmp/library.jar")],
            natives: "/tmp/natives".into(),
            logging_path: None,
            logging_argument: None,
            memory_min_mb: 1024,
            memory_max_mb: 2048,
            jvm_args: vec![],
            game_args: vec![],
            width: 0,
            height: 0,
            fullscreen: false,
        };
        let command =
            crate::minecraft::launch::build_command(&spec, &merged, Path::new("client.jar"))
                .expect("loader command");
        let args: Vec<String> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert!(args.iter().any(|arg| arg.contains("KnotClient")));
        assert!(args.iter().any(|arg| arg.contains("FabricMcEmu")));
        assert!(!args.iter().any(|arg| arg.contains("${")));
    }

    #[test]
    fn builds_legacy_asset_paths_from_hashed_objects() {
        let root = test_dir("legacy-assets");
        let hash = "a9993e364706816aba3e25717850c26c9cd0d89d";
        let source = root.join("assets/objects/a9").join(hash);
        std::fs::create_dir_all(source.parent().expect("object parent")).expect("object dir");
        std::fs::write(&source, b"abc").expect("object contents");
        let objects = serde_json::from_value(serde_json::json!({
            "minecraft/sounds/test.ogg": {"hash": hash, "size": 3}
        }))
        .expect("asset map");
        let target = root.join("assets/virtual/legacy");
        materialize_assets(&root, &objects, &target).expect("materialize");
        assert_eq!(
            std::fs::read(target.join("minecraft/sounds/test.ogg")).expect("legacy asset"),
            b"abc"
        );
        std::fs::remove_dir_all(root).expect("remove test dir");
    }

    #[tokio::test]
    async fn native_extraction_rejects_zip_slip_entries() {
        let root = test_dir("zip-slip");
        tokio::fs::create_dir_all(&root).await.expect("test dir");
        let archive = root.join("native.zip");
        let file = std::fs::File::create(&archive).expect("archive");
        let mut zip = zip::ZipWriter::new(file);
        zip.start_file("../escaped.so", zip::write::SimpleFileOptions::default())
            .expect("entry");
        zip.write_all(b"untrusted").expect("zip contents");
        zip.finish().expect("finish archive");
        let output = root.join("natives");
        assert!(extract_natives(archive, &output, &[]).await.is_err());
        assert!(!root.join("escaped.so").exists());
        tokio::fs::remove_dir_all(root)
            .await
            .expect("remove test dir");
    }
}
