use serde::Deserialize;
use std::{
    path::PathBuf,
    time::{Duration, SystemTime},
};

const MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
#[derive(Clone, Debug, Deserialize)]
pub struct VersionEntry {
    pub id: String,
    pub url: String,
    pub sha1: String,
    #[serde(rename = "type")]
    pub kind: String,
}
#[derive(Deserialize)]
struct Manifest {
    versions: Vec<VersionEntry>,
}

pub async fn load_versions(cache_dir: PathBuf) -> Result<Vec<VersionEntry>, String> {
    tokio::fs::create_dir_all(&cache_dir)
        .await
        .map_err(|e| format!("Create metadata cache: {e}"))?;
    let path = cache_dir.join("version_manifest_v2.json");
    let fresh = tokio::fs::metadata(&path)
        .await
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| SystemTime::now().duration_since(t).ok())
        .is_some_and(|age| age < Duration::from_secs(6 * 60 * 60));
    let bytes = if fresh {
        tokio::fs::read(&path).await.map_err(|e| e.to_string())?
    } else {
        match reqwest::Client::new()
            .get(MANIFEST_URL)
            .send()
            .await
            .and_then(|r| r.error_for_status())
            .map_err(|e| e.to_string())?
            .bytes()
            .await
        {
            Ok(bytes) => {
                let bytes = bytes.to_vec();
                let tmp = path.with_extension("json.tmp");
                tokio::fs::write(&tmp, &bytes)
                    .await
                    .map_err(|e| e.to_string())?;
                tokio::fs::rename(tmp, &path)
                    .await
                    .map_err(|e| e.to_string())?;
                bytes
            }
            Err(error) => {
                if tokio::fs::try_exists(&path).await.unwrap_or(false) {
                    tokio::fs::read(&path).await.map_err(|e| e.to_string())?
                } else {
                    return Err(format!("Fetch Mojang version manifest: {error}"));
                }
            }
        }
    };
    let mut manifest: Manifest = serde_json::from_slice(&bytes)
        .map_err(|e| format!("Parse Mojang version manifest: {e}"))?;
    manifest
        .versions
        .retain(|v| v.kind == "release" || v.kind == "snapshot");
    Ok(manifest.versions)
}
