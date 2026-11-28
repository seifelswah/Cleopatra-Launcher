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
    pub libraries: Vec<PathBuf>,
    pub natives: PathBuf,
    pub logging_path: Option<PathBuf>,
    pub logging_argument: Option<String>,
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
        args.extend(values(jvm)?);
    }
    if let Some(logging_argument) = spec.logging_argument.as_deref() {
        args.push(logging_argument.to_owned());
    }
    if !args.iter().any(|arg| arg == "-cp" || arg == "-classpath") {
        args.push("-Djava.library.path=${natives_directory}".into());
        args.push("-cp".into());
        args.push("${classpath}".into());
    }
    args.push(main.into());
    if let Some(game) = metadata["arguments"]["game"].as_array() {
        args.extend(values(game)?);
    } else if let Some(legacy) = metadata["minecraftArguments"].as_str() {
        args.extend(legacy.split_whitespace().map(str::to_owned));
    }
    let mut classpath = vec![client.to_path_buf()];
    classpath.extend(spec.libraries.iter().cloned());
    let classpath = std::env::join_paths(classpath)
        .map_err(|e| format!("Build JVM classpath: {e}"))?
        .to_string_lossy()
        .into_owned();
    for arg in &mut args {
        *arg = substitute(arg, spec, metadata, &classpath);
    }
    command
        .args(args)
        .current_dir(&spec.game_dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    Ok(command)
}

fn values(items: &[serde_json::Value]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for item in items {
        if let Some(s) = item.as_str() {
            out.push(s.to_owned());
            continue;
        }
        if let Some(value) = item.get("value") {
            let allowed = rule_allows(item.get("rules"));
            if allowed {
                if let Some(s) = value.as_str() {
                    out.push(s.to_owned());
                } else if let Some(a) = value.as_array() {
                    out.extend(a.iter().filter_map(|v| v.as_str().map(str::to_owned)));
                }
            }
        }
    }
    Ok(out)
}
fn rule_allows(rules: Option<&serde_json::Value>) -> bool {
    let Some(rules) = rules.and_then(serde_json::Value::as_array) else {
        return true;
    };
    let mut allow = false;
    for rule in rules {
        let os_matches = rule["os"]["name"].as_str().is_none_or(|name| {
            name == std::env::consts::OS || (name == "osx" && std::env::consts::OS == "macos")
        });
        let arch_matches = rule["os"]["arch"]
            .as_str()
            .is_none_or(|arch| arch == current_arch());
        let features_match = rule["features"]
            .as_object()
            .is_none_or(|features| features.values().all(|value| value == false));
        if os_matches && arch_matches && features_match {
            allow = rule["action"].as_str() == Some("allow");
        }
    }
    allow
}
fn classpath_separator() -> &'static str {
    if cfg!(windows) {
        ";"
    } else {
        ":"
    }
}
fn current_arch() -> &'static str {
    match std::env::consts::ARCH {
        "x86" | "i386" | "i586" | "i686" => "x86",
        "aarch64" => "aarch64",
        _ => "x86_64",
    }
}
fn substitute(s: &str, spec: &LaunchSpec, metadata: &serde_json::Value, classpath: &str) -> String {
    s.replace("${auth_player_name}", &spec.username)
        .replace("${version_name}", &spec.version)
        .replace("${launcher_name}", "Cleopatra")
        .replace("${launcher_version}", env!("CARGO_PKG_VERSION"))
        .replace("${game_directory}", &spec.game_dir.display().to_string())
        .replace("${assets_root}", &spec.assets_dir.display().to_string())
        .replace("${assets_index_name}", &spec.asset_index)
        .replace("${natives_directory}", &spec.natives.display().to_string())
        .replace(
            "${library_directory}",
            &spec.game_dir.join("libraries").display().to_string(),
        )
        .replace("${classpath}", classpath)
        .replace("${classpath_separator}", classpath_separator())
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
        .replace(
            "${path}",
            &spec
                .logging_path
                .as_ref()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
        )
        .replace(
            "${argument}",
            spec.logging_argument.as_deref().unwrap_or(""),
        )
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
            libraries: vec![PathBuf::from("/tmp/library.jar")],
            natives: "/tmp/natives".into(),
            logging_path: None,
            logging_argument: None,
        };
        for bytes in [
            include_bytes!("../../tests/fixtures/versions/1.8.9.json").as_slice(),
            include_bytes!("../../tests/fixtures/versions/1.12.2.json").as_slice(),
            include_bytes!("../../tests/fixtures/versions/1.17.1.json").as_slice(),
            include_bytes!("../../tests/fixtures/versions/1.20.4.json").as_slice(),
        ] {
            let meta: serde_json::Value = serde_json::from_slice(bytes).expect("fixture JSON");
            let cmd = build_command(&spec, &meta, Path::new("client.jar")).expect("command");
            let args: Vec<String> = cmd
                .get_args()
                .map(|a| a.to_string_lossy().into_owned())
                .collect();
            assert!(args.iter().any(|a| a == "Steve"));
            assert!(args
                .iter()
                .any(|a| a.contains("client.jar") && a.contains("library.jar")));
            assert!(
                args.iter().all(|a| !a.contains("${")),
                "unresolved launch placeholder in {args:?}"
            );
            assert_eq!(
                meta["javaVersion"]["majorVersion"].as_u64(),
                Some(match meta["id"].as_str() {
                    Some("1.8.9" | "1.12.2") => 8,
                    Some("1.17.1") => 16,
                    _ => 17,
                })
            );
        }
    }
}
