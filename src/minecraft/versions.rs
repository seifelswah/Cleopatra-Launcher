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
    latest: Latest,
}
#[derive(Deserialize)]
struct Latest {
    release: String,
    snapshot: String,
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
        match async {
            let response = super::network::client()?
                .get(MANIFEST_URL)
                .send()
                .await
                .map_err(|e| e.to_string())?;
            if !super::network::official_url(response.url()) {
                return Err("Mojang manifest redirected to a non-Mojang host".to_owned());
            }
            response
                .error_for_status()
                .map_err(|e| e.to_string())?
                .bytes()
                .await
                .map_err(|e| e.to_string())
        }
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
    parse_manifest(&bytes)
}

fn parse_manifest(bytes: &[u8]) -> Result<Vec<VersionEntry>, String> {
    let mut manifest: Manifest =
        serde_json::from_slice(bytes).map_err(|e| format!("Parse Mojang version manifest: {e}"))?;
    manifest
        .versions
        .retain(|v| v.kind == "release" || v.kind == "snapshot");
    let release_id = manifest.latest.release;
    let snapshot_id = manifest.latest.snapshot;
    manifest.versions.sort_by_key(|v| {
        if v.id == release_id {
            0
        } else if v.id == snapshot_id {
            1
        } else {
            2
        }
    });
    Ok(manifest.versions)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uses_real_manifest_latest_release_and_keeps_snapshots_and_history() {
        let bytes = include_bytes!("../../tests/fixtures/version_manifest_v2.json");
        let versions = parse_manifest(bytes).expect("recorded Mojang manifest");
        assert_eq!(versions[0].kind, "release");
        assert!(versions.iter().any(|v| v.kind == "snapshot"));
        assert!(versions.iter().any(|v| v.id == "1.8.9"));
    }
}
