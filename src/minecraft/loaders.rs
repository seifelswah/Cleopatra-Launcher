use crate::instances::LoaderKind;
use serde_json::Value;
use std::path::{Path, PathBuf};

const FABRIC_META: &str = "https://meta.fabricmc.net";
const QUILT_META: &str = "https://meta.quiltmc.org";

#[derive(Clone, Debug)]
pub struct InstalledLoader {
    /// The loader profile JSON (inheritsFrom the vanilla version).
    pub profile: Value,
    /// Every downloaded loader library, ready for the classpath.
    pub libraries: Vec<PathBuf>,
    /// Version id used for `${version_name}` and the metadata file.
    pub launch_version: String,
}

async fn fetch_text(url: &str) -> Result<String, String> {
    let http = super::network::client()?;
    let response = http
        .get(url)
        .send()
        .await
        .map_err(|error| format!("Fetch {url}: {error}"))?;
    if !super::network::allowed_download(response.url()) {
        return Err(format!(
            "Loader metadata redirected to an unexpected host: {url}"
        ));
    }
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|error| format!("Read {url}: {error}"))?;
    if !status.is_success() {
        return Err(format!("Loader metadata request failed ({status}): {url}"));
    }
    Ok(body)
}

fn parse_maven_versions(body: &str, game_version: &str) -> Vec<String> {
    // Extract <version>...</version> entries whose value starts with the game version.
    let mut out = Vec::new();
    for chunk in body.split("<version>").skip(1) {
        if let Some(end) = chunk.find("</version>") {
            let v = chunk[..end].trim();
            if v.starts_with(game_version) && !out.contains(&v.to_owned()) {
                out.push(v.to_owned());
            }
        }
    }
    // Sort descending by string (reasonable for these version schemes).
    out.sort();
    out.reverse();
    out
}

fn parse_neoforge_versions(body: &str, game_version: &str) -> Vec<String> {
    // NeoForge version strings look like "21.1.268" and map to MC 1.21.1:
    // strip the leading "1." from the game version to get the prefix.
    let prefix = game_version.strip_prefix("1.").unwrap_or(game_version);
    let mut out = Vec::new();
    for chunk in body.split("<version>").skip(1) {
        if let Some(end) = chunk.find("</version>") {
            let v = chunk[..end].trim();
            if v.is_empty() {
                continue;
            }
            if body.contains("net/neoforged/forge") {
                // Legacy artifact: versions embed the game version.
                if !v.starts_with(game_version) {
                    continue;
                }
            } else if !v.starts_with(prefix) {
                continue;
            }
            if !out.contains(&v.to_owned()) {
                out.push(v.to_owned());
            }
        }
    }
    out.sort();
    out.reverse();
    out.truncate(40);
    out
}

async fn fetch_json(url: &str) -> Result<Value, String> {
    let http = super::network::client()?;
    let response = http
        .get(url)
        .send()
        .await
        .map_err(|error| format!("Fetch {url}: {error}"))?;
    if !super::network::allowed_download(response.url()) {
        return Err(format!(
            "Loader metadata redirected to an unexpected host: {url}"
        ));
    }
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|error| format!("Read {url}: {error}"))?;
    if !status.is_success() {
        return Err(format!("Loader metadata request failed ({status}): {url}"));
    }
    serde_json::from_str(&body).map_err(|error| format!("Parse loader metadata: {error}"))
}

/// List installable loader versions for a Minecraft version.
pub async fn versions(kind: LoaderKind, game_version: &str) -> Result<Vec<String>, String> {
    match kind {
        LoaderKind::Fabric => {
            let url = format!("{FABRIC_META}/v2/versions/loader/{game_version}");
            let value = fetch_json(&url).await?;
            let versions = value
                .as_array()
                .ok_or("Fabric returned an unexpected loader list")?
                .iter()
                .filter(|entry| entry["loader"]["stable"].as_bool().unwrap_or(true))
                .filter_map(|entry| entry["loader"]["version"].as_str().map(str::to_owned))
                .collect::<Vec<_>>();
            if versions.is_empty() {
                return Err(format!(
                    "Fabric has no loader for Minecraft {game_version}."
                ));
            }
            Ok(versions)
        }
        LoaderKind::Quilt => {
            let url = format!("{QUILT_META}/v3/versions/loader/{game_version}");
            let value = fetch_json(&url).await?;
            let versions = value
                .as_array()
                .ok_or("Quilt returned an unexpected loader list")?
                .iter()
                .filter(|entry| entry["loader"]["stable"].as_bool().unwrap_or(true))
                .filter_map(|entry| entry["loader"]["version"].as_str().map(str::to_owned))
                .collect::<Vec<_>>();
            if versions.is_empty() {
                return Err(format!("Quilt has no loader for Minecraft {game_version}."));
            }
            Ok(versions)
        }
        LoaderKind::Forge => {
            let url =
                "https://maven.minecraftforge.net/net/minecraftforge/forge/maven-metadata.xml";
            let body = fetch_text(url).await?;
            let versions = parse_maven_versions(&body, game_version);
            if versions.is_empty() {
                return Err(format!("Forge has no loader for Minecraft {game_version}."));
            }
            Ok(versions)
        }
        LoaderKind::NeoForge => {
            // NeoForge publishes under net.neoforged:neoforge for MC 1.20.2+.
            let url =
                "https://maven.neoforged.net/releases/net/neoforged/neoforge/maven-metadata.xml";
            let body = match fetch_text(url).await {
                Ok(body) => body,
                Err(_) => {
                    // Fall back to the legacy forge artifact for MC 1.20.1.
                    fetch_text(
                        "https://maven.neoforged.net/releases/net/neoforged/forge/maven-metadata.xml",
                    )
                    .await?
                }
            };
            let versions = parse_neoforge_versions(&body, game_version);
            if versions.is_empty() {
                return Err(format!(
                    "NeoForge has no loader for Minecraft {game_version}."
                ));
            }
            Ok(versions)
        }
        LoaderKind::Vanilla => Ok(Vec::new()),
    }
}

async fn profile(
    kind: LoaderKind,
    game_version: &str,
    loader_version: &str,
) -> Result<Value, String> {
    let url = match kind {
        LoaderKind::Fabric => {
            format!("{FABRIC_META}/v2/versions/loader/{game_version}/{loader_version}/profile/json")
        }
        LoaderKind::Quilt => {
            format!("{QUILT_META}/v3/versions/loader/{game_version}/{loader_version}/profile/json")
        }
        _ => return Err("That loader does not provide a launch profile.".into()),
    };
    let profile = fetch_json(&url).await?;
    let inherits = profile["inheritsFrom"].as_str().unwrap_or_default();
    if inherits != game_version {
        return Err(format!(
            "The loader profile inherits from {inherits} instead of {game_version}."
        ));
    }
    if profile["mainClass"].as_str().is_none() {
        return Err("The loader profile has no main class.".into());
    }
    Ok(profile)
}

fn maven_path(name: &str) -> Result<String, String> {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 || parts.iter().any(|part| part.is_empty()) {
        return Err(format!("Loader library has an invalid Maven name: {name}"));
    }
    let group = parts[0].replace('.', "/");
    let artifact = parts[1];
    let version = parts[2];
    let classifier = parts
        .get(3)
        .map(|value| format!("-{value}"))
        .unwrap_or_default();
    if parts
        .iter()
        .any(|part| part.contains("..") || part.contains('/'))
    {
        return Err(format!("Loader library has an unsafe Maven name: {name}"));
    }
    Ok(format!(
        "{group}/{artifact}/{version}/{artifact}-{version}{classifier}.jar"
    ))
}

async fn fetch_sha1(url: &str) -> Result<String, String> {
    let http = super::network::client()?;
    let response = http
        .get(url)
        .send()
        .await
        .map_err(|error| format!("Fetch loader checksum {url}: {error}"))?;
    if !response.status().is_success() {
        return Err(format!(
            "Loader library has no published checksum ({url}). Refusing to install it."
        ));
    }
    let body = response
        .text()
        .await
        .map_err(|error| format!("Read loader checksum: {error}"))?;
    let hash = body
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if hash.len() != 40 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("Loader checksum is invalid: {url}"));
    }
    Ok(hash)
}

async fn library_job(
    library: &Value,
) -> Result<Option<(String, PathBuf, String, Option<u64>)>, String> {
    if let Some(artifact) = library.pointer("/downloads/artifact") {
        if let (Some(url), Some(path)) = (artifact["url"].as_str(), artifact["path"].as_str()) {
            if !path.bytes().all(|byte| {
                byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'.' | b'-' | b'_')
            }) {
                return Err("Loader library has an unsafe download path".into());
            }
            let Some(sha1) = artifact["sha1"].as_str() else {
                return Err("Loader library has no published SHA-1".into());
            };
            return Ok(Some((
                url.to_owned(),
                PathBuf::from(path),
                sha1.to_owned(),
                artifact["size"].as_u64(),
            )));
        }
    }
    let Some(name) = library["name"].as_str() else {
        return Ok(None);
    };
    let Some(base) = library["url"].as_str() else {
        return Ok(None);
    };
    let path = maven_path(name)?;
    let url = format!("{}{path}", base.trim_end_matches('/').to_owned() + "/");
    let sha1 = match library["sha1"].as_str() {
        Some(sha1) => sha1.to_owned(),
        None => fetch_sha1(&format!("{url}.sha1")).await?,
    };
    if sha1.len() != 40 || !sha1.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("Loader library {name} has an invalid SHA-1"));
    }
    Ok(Some((
        url,
        PathBuf::from(path),
        sha1,
        library["size"].as_u64(),
    )))
}

/// Download the loader profile and its libraries into the instance, verifying
/// every published hash. The returned profile is merged with vanilla metadata
/// by the installer.
/// Use a loader profile that the official installer or another launcher already
/// placed in the instance. Files are reused from the existing libraries folder;
/// missing libraries are downloaded with their published hashes.
pub async fn adopt_existing(
    game_dir: &Path,
    game_version: &str,
    kind: LoaderKind,
    requested_version: &str,
) -> Result<InstalledLoader, String> {
    let versions_dir = game_dir.join("versions");
    let entries = std::fs::read_dir(&versions_dir)
        .map_err(|error| format!("Read {}: {error}", versions_dir.display()))?;
    let mut candidates: Vec<(String, Value)> = Vec::new();
    for entry in entries.flatten() {
        if !entry.path().is_dir() {
            continue;
        }
        let Some(id) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let json = entry.path().join(format!("{id}.json"));
        let Ok(bytes) = std::fs::read(&json) else {
            continue;
        };
        let Ok(profile) = serde_json::from_slice::<Value>(&bytes) else {
            continue;
        };
        if profile["inheritsFrom"].as_str() != Some(game_version)
            || profile["mainClass"].as_str().is_none()
        {
            continue;
        }
        let lower = id.to_ascii_lowercase();
        let profile_kind = if lower.contains("neoforge") {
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
        if profile_kind == kind {
            candidates.push((id, profile));
        }
    }
    if candidates.is_empty() {
        return Err(format!(
            "No existing {} profile for Minecraft {game_version} was found in {}. Install it once with the official installer, then import the folder again.",
            kind.label(),
            versions_dir.display()
        ));
    }
    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    let (launch_version, profile) = if requested_version.trim().is_empty() {
        candidates.remove(0)
    } else {
        let requested = requested_version.trim();
        let index = candidates
            .iter()
            .position(|(id, _)| id == requested || id.contains(requested))
            .ok_or_else(|| {
                format!(
                    "The imported instance does not contain the requested {} {requested}.",
                    kind.label()
                )
            })?;
        candidates.remove(index)
    };
    let mut libraries = Vec::new();
    if let Some(items) = profile["libraries"].as_array() {
        for library in items {
            let Some((url, relative, sha1, size)) = library_job(library).await? else {
                continue;
            };
            let destination = game_dir.join("libraries").join(relative);
            if !super::installer::verified_sync(&destination, &sha1, size) {
                super::installer::download_file(&url, &destination, Some(&sha1), size).await?;
            }
            if !libraries.contains(&destination) {
                libraries.push(destination);
            }
        }
    }
    Ok(InstalledLoader {
        profile,
        libraries,
        launch_version,
    })
}

async fn install_forge_like(
    game_dir: &Path,
    game_version: &str,
    kind: LoaderKind,
    requested_version: Option<&str>,
) -> Result<InstalledLoader, String> {
    let available = versions(kind, game_version).await?;
    let loader_version = match requested_version.map(str::trim).filter(|v| !v.is_empty()) {
        Some(requested) => available
            .iter()
            .find(|v| v.as_str() == requested)
            .cloned()
            .ok_or_else(|| {
                format!(
                    "{} {requested} is not available for Minecraft {game_version}.",
                    kind.label()
                )
            })?,
        None => available
            .first()
            .cloned()
            .ok_or("No loader version is available")?,
    };

    // Build the installer jar URL.
    let (installer_url, sha1_url) = match kind {
        LoaderKind::Forge => {
            let url = format!(
                "https://maven.minecraftforge.net/net/minecraftforge/forge/{game_version}-{loader_version}/forge-{game_version}-{loader_version}-installer.jar"
            );
            (url.clone(), format!("{url}.sha1"))
        }
        LoaderKind::NeoForge => {
            let url = format!(
                "https://maven.neoforged.net/releases/net/neoforged/neoforge/{loader_version}/neoforge-{loader_version}-installer.jar"
            );
            (url.clone(), format!("{url}.sha1"))
        }
        _ => return Err("Unsupported loader".into()),
    };

    // Fetch the published SHA-1.
    let sha1 = match fetch_text(&sha1_url).await {
        Ok(body) => body.split_whitespace().next().map(str::to_owned),
        Err(_) => None,
    };
    if let Some(hash) = &sha1 {
        if hash.len() != 40 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("Forge installer checksum is invalid: {sha1_url}"));
        }
    }

    let installer_dir = game_dir.join("installer");
    std::fs::create_dir_all(&installer_dir)
        .map_err(|e| format!("Create {}: {e}", installer_dir.display()))?;
    let installer_name = installer_url.rsplit('/').next().unwrap_or("installer.jar");
    let installer_path = installer_dir.join(installer_name);
    super::installer::download_file(&installer_url, &installer_path, sha1.as_deref(), None).await?;

    // Run the installer in client mode.
    let java = crate::minecraft::java::detect(17)
        .or_else(|_| crate::minecraft::java::detect(8))
        .map_err(|e| format!("No Java runtime for the Forge installer: {e}"))?;
    let status = std::process::Command::new(&java)
        .arg("-jar")
        .arg(&installer_path)
        .arg("--installClient")
        .arg(game_dir)
        .status()
        .map_err(|e| format!("Run Forge installer: {e}"))?;
    if !status.success() {
        return Err(format!(
            "Forge installer exited with status {}.",
            status
                .code()
                .map(|c| c.to_string())
                .unwrap_or_else(|| "signal".into())
        ));
    }

    // The installer dropped a version profile; adopt it.
    adopt_existing(game_dir, game_version, kind, &loader_version).await
}

pub async fn install(
    game_dir: &Path,
    game_version: &str,
    kind: LoaderKind,
    requested_version: Option<&str>,
) -> Result<InstalledLoader, String> {
    if matches!(kind, LoaderKind::Forge | LoaderKind::NeoForge) {
        return install_forge_like(game_dir, game_version, kind, requested_version).await;
    }
    if !matches!(kind, LoaderKind::Fabric | LoaderKind::Quilt) {
        return Err(format!(
            "{} loader installation is not implemented.",
            kind.label()
        ));
    }
    let available = versions(kind, game_version).await?;
    let loader_version = match requested_version.map(str::trim).filter(|v| !v.is_empty()) {
        Some(requested) => available
            .iter()
            .find(|version| version.as_str() == requested)
            .cloned()
            .ok_or_else(|| {
                format!(
                    "{} {requested} is not available for Minecraft {game_version}.",
                    kind.label()
                )
            })?,
        None => available
            .first()
            .cloned()
            .ok_or("No loader version is available")?,
    };
    let profile = profile(kind, game_version, &loader_version).await?;
    let launch_version = profile["id"]
        .as_str()
        .ok_or("Loader profile has no id")?
        .to_owned();
    let mut libraries = Vec::new();
    if let Some(items) = profile["libraries"].as_array() {
        for library in items {
            let Some((url, relative, sha1, size)) = library_job(library).await? else {
                continue;
            };
            let destination = game_dir.join("libraries").join(relative);
            super::installer::download_file(&url, &destination, Some(&sha1), size).await?;
            if !libraries.contains(&destination) {
                libraries.push(destination);
            }
        }
    }
    Ok(InstalledLoader {
        profile,
        libraries,
        launch_version,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn adopts_an_existing_forge_profile_without_downloading() {
        let root =
            std::env::temp_dir().join(format!("cleopatra-adopt-forge-{}", std::process::id()));
        let version_dir = root.join("versions/forge-47.2.0-1.20.1");
        std::fs::create_dir_all(&version_dir).expect("version dir");
        let library = root.join("libraries/net/example/example.jar");
        std::fs::create_dir_all(library.parent().expect("library parent")).expect("library dir");
        std::fs::write(&library, b"abc").expect("library");
        std::fs::write(
            version_dir.join("forge-47.2.0-1.20.1.json"),
            serde_json::to_vec(&serde_json::json!({
                "id": "forge-47.2.0-1.20.1",
                "inheritsFrom": "1.20.1",
                "mainClass": "cpw.mods.bootstraplauncher.BootstrapLauncher",
                "libraries": [{
                    "name": "net.example:example:1",
                    "downloads": {"artifact": {
                        "path": "net/example/example.jar",
                        "url": "https://maven.minecraftforge.net/net/example/example.jar",
                        "sha1": "a9993e364706816aba3e25717850c26c9cd0d89d",
                        "size": 3
                    }}
                }]
            }))
            .expect("json"),
        )
        .expect("write profile");
        let adopted = adopt_existing(&root, "1.20.1", LoaderKind::Forge, "")
            .await
            .expect("adopt forge");
        assert_eq!(adopted.launch_version, "forge-47.2.0-1.20.1");
        assert_eq!(adopted.libraries, vec![library]);
        std::fs::remove_dir_all(root).expect("remove test dir");
    }

    #[test]
    fn derives_maven_paths_and_rejects_unsafe_names() {
        assert_eq!(
            maven_path("org.ow2.asm:asm:9.6").ok(),
            Some("org/ow2/asm/asm/9.6/asm-9.6.jar".into())
        );
        assert_eq!(
            maven_path("net.fabricmc:intermediary:1.20.4").ok(),
            Some("net/fabricmc/intermediary/1.20.4/intermediary-1.20.4.jar".into())
        );
        assert!(maven_path("../escape:artifact:1").is_err());
    }
}
