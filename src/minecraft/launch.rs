use md5::{Digest, Md5};
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct LaunchSpec {
    pub java: PathBuf,
    pub username: String,
    pub game_dir: PathBuf,
    pub version: String,
    pub assets_dir: PathBuf,
    pub asset_index: String,
}

pub fn offline_uuid(username: &str) -> Uuid {
    let mut digest = Md5::digest(format!("OfflinePlayer:{username}").as_bytes());
    digest[6] = (digest[6] & 0x0f) | 0x30;
    digest[8] = (digest[8] & 0x3f) | 0x80;
    Uuid::from_bytes(digest.into())
}

pub fn build_command(
    spec: &LaunchSpec,
    metadata: &serde_json::Value,
    client: &Path,
) -> Result<Command, String> {
    let mut command = Command::new(&spec.java);
    let main = metadata["mainClass"]
        .as_str()
        .ok_or("Version metadata has no mainClass")?;
    let mut args = Vec::new();
    if let Some(jvm) = metadata["arguments"]["jvm"].as_array() {
        args.extend(values(jvm, spec, metadata)?);
    }
    args.push("-cp".into());
    args.push(client.display().to_string());
    args.push(main.into());
    if let Some(game) = metadata["arguments"]["game"].as_array() {
        args.extend(values(game, spec, metadata)?);
    } else if let Some(legacy) = metadata["minecraftArguments"].as_str() {
        args.extend(legacy.split_whitespace().map(str::to_owned));
    }
    for arg in &mut args {
        *arg = substitute(arg, spec, metadata);
    }
    command
        .args(args)
        .current_dir(&spec.game_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    Ok(command)
}

fn values(
    items: &[serde_json::Value],
    spec: &LaunchSpec,
    metadata: &serde_json::Value,
) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for item in items {
        if let Some(s) = item.as_str() {
            out.push(s.to_owned());
            continue;
        }
        if let Some(value) = item.get("value") {
            let allowed = item["rules"]
                .as_array()
                .map(|rules| {
                    rules.iter().fold(false, |allow, rule| {
                        let os = rule["os"]["name"].as_str();
                        let matches = os.is_none_or(|name| {
                            name == std::env::consts::OS
                                || (name == "osx" && std::env::consts::OS == "macos")
                        });
                        if matches {
                            rule["action"].as_str() == Some("allow")
                        } else {
                            allow
                        }
                    })
                })
                .unwrap_or(true);
            if allowed {
                if let Some(s) = value.as_str() {
                    out.push(s.to_owned());
                } else if let Some(a) = value.as_array() {
                    out.extend(a.iter().filter_map(|v| v.as_str().map(str::to_owned)));
                }
            }
        }
    }
    let _ = (spec, metadata);
    Ok(out)
}
fn substitute(s: &str, spec: &LaunchSpec, metadata: &serde_json::Value) -> String {
    s.replace("${auth_player_name}", &spec.username)
        .replace("${version_name}", &spec.version)
        .replace("${game_directory}", &spec.game_dir.display().to_string())
        .replace("${assets_root}", &spec.assets_dir.display().to_string())
        .replace("${assets_index_name}", &spec.asset_index)
        .replace(
            "${auth_uuid}",
            &offline_uuid(&spec.username).simple().to_string(),
        )
        .replace("${auth_access_token}", "0")
        .replace("${user_type}", "legacy")
        .replace(
            "${version_type}",
            metadata["type"].as_str().unwrap_or("release"),
        )
        .replace("${user_properties}", "{}")
        .replace("${clientid}", "")
        .replace("${auth_xuid}", "")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn offline_uuid_matches_offline_scheme() {
        assert_eq!(
            offline_uuid("Steve").to_string(),
            "5627dd98-e6be-3c21-b8a8-e92344183641"
        );
    }
    #[test]
    fn parses_legacy_and_modern_arguments() {
        let spec = LaunchSpec {
            java: "java".into(),
            username: "Steve".into(),
            game_dir: "/tmp/game".into(),
            version: "1.20.4".into(),
            assets_dir: "/tmp/assets".into(),
            asset_index: "1".into(),
        };
        for bytes in [
            include_bytes!("../../tests/fixtures/versions/1.8.9.json").as_slice(),
            include_bytes!("../../tests/fixtures/versions/1.12.2.json").as_slice(),
            include_bytes!("../../tests/fixtures/versions/1.17.1.json").as_slice(),
            include_bytes!("../../tests/fixtures/versions/1.20.4.json").as_slice(),
        ] {
            let meta: serde_json::Value = serde_json::from_slice(bytes).expect("fixture JSON");
            let cmd = build_command(&spec, &meta, Path::new("client.jar")).expect("command");
            assert!(cmd.get_args().any(|a| a == "Steve"));
        }
    }
}
