use md5::{Digest, Md5};
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct LaunchAccount {
    pub username: String,
    pub uuid: Uuid,
    /// `Some` for an authenticated Microsoft account, `None` for offline mode.
    pub access_token: Option<String>,
}

impl LaunchAccount {
    pub fn offline(username: &str) -> Self {
        Self {
            username: username.to_owned(),
            uuid: offline_uuid(username),
            access_token: None,
        }
    }

    pub fn is_offline(&self) -> bool {
        self.access_token.is_none()
    }
}

#[derive(Clone, Debug)]
pub struct LaunchSpec {
    pub java: PathBuf,
    pub account: LaunchAccount,
    /// Working directory Minecraft uses for saves and options.
    pub game_dir: PathBuf,
    /// Launcher-managed installation root with versions, libraries and assets.
    pub install_dir: PathBuf,
    pub version: String,
    pub assets_dir: PathBuf,
    pub asset_index: String,
    pub libraries: Vec<PathBuf>,
    pub natives: PathBuf,
    pub logging_path: Option<PathBuf>,
    pub logging_argument: Option<String>,
    pub memory_min_mb: u32,
    pub memory_max_mb: u32,
    pub jvm_args: Vec<String>,
    pub game_args: Vec<String>,
    pub width: u32,
    pub height: u32,
    pub fullscreen: bool,
}

/// Split a JVM or game argument string into separate arguments. Supports
/// single and double quotes so paths with spaces can be used, but never passes
/// anything through a shell.
pub fn split_arguments(input: &str) -> Result<Vec<String>, String> {
    let mut result = Vec::new();
    let mut current = String::new();
    let mut quote = None;
    let mut escaped = false;
    let mut started = false;
    for character in input.chars() {
        if escaped {
            current.push(character);
            escaped = false;
            started = true;
            continue;
        }
        match character {
            '\\' if quote != Some('\'') => {
                escaped = true;
                started = true;
            }
            '\'' | '"' if quote.is_none() => {
                quote = Some(character);
                started = true;
            }
            character if Some(character) == quote => {
                quote = None;
            }
            character if character.is_whitespace() && quote.is_none() => {
                if started {
                    result.push(std::mem::take(&mut current));
                    started = false;
                }
            }
            character => {
                current.push(character);
                started = true;
            }
        }
    }
    if escaped || quote.is_some() {
        return Err("Unbalanced quote or trailing backslash in extra arguments.".into());
    }
    if started {
        result.push(current);
    }
    Ok(result)
}

/// Parse `host`, `host:port` or `[ipv6]:port` into a host and port.
/// Rejects anything that could not be passed as a single argument safely.
pub fn parse_server_address(input: &str) -> Result<(String, u16), String> {
    let address = input.trim();
    if address.is_empty() {
        return Err("Enter a server address.".into());
    }
    if address.len() > 253 {
        return Err("Server address is too long.".into());
    }
    if address
        .chars()
        .any(|c| c.is_whitespace() || c == '"' || c == '\'')
    {
        return Err("Server address cannot contain spaces or quotes.".into());
    }
    let (host, port) = if let Some(rest) = address.strip_prefix('[') {
        let (host, tail) = rest
            .split_once(']')
            .ok_or("Close the IPv6 address with ]")?;
        let port = match tail {
            "" => 25565,
            tail => tail
                .strip_prefix(':')
                .and_then(|port| port.parse::<u16>().ok())
                .ok_or("Use [address]:port for IPv6 servers.")?,
        };
        (host, port)
    } else if let Some((host, port)) = address.rsplit_once(':') {
        let port = port
            .parse::<u16>()
            .map_err(|_| "The port after : must be a number below 65536.")?;
        if host.contains(':') {
            return Err("Put IPv6 addresses in brackets, like [::1]:25565.".into());
        }
        (host, port)
    } else {
        (address, 25565)
    };
    if host.is_empty() {
        return Err("Enter a server address.".into());
    }
    if port == 0 {
        return Err("The port must be between 1 and 65535.".into());
    }
    if !host
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':'))
    {
        return Err("Server host names may contain letters, digits, dots and hyphens.".into());
    }
    Ok((host.to_owned(), port))
}

/// Arguments that make Minecraft join a server on startup. Quick Play replaced
/// `--server`/`--port` in 1.20 (23w14a); older versions still need the old pair.
pub fn join_server_args(input: &str, game_version: &str) -> Result<Vec<String>, String> {
    let (host, port) = parse_server_address(input)?;
    if supports_quick_play(game_version) {
        Ok(vec![
            "--quickPlayMultiplayer".into(),
            format!("{host}:{port}"),
        ])
    } else {
        Ok(vec![
            "--server".into(),
            host,
            "--port".into(),
            port.to_string(),
        ])
    }
}

fn supports_quick_play(version: &str) -> bool {
    let version = version.trim();
    let mut parts = version.split('.');
    match (
        parts.next().and_then(|part| part.parse::<u32>().ok()),
        parts.next().and_then(|part| part.parse::<u32>().ok()),
    ) {
        (Some(1), Some(minor)) => minor >= 20,
        // Snapshots (23w14a and later) already use Quick Play.
        _ => true,
    }
}

pub fn valid_username(username: &str) -> bool {
    (3..=16).contains(&username.chars().count())
        && username
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

pub fn offline_uuid(username: &str) -> Uuid {
    let mut digest = Md5::digest(format!("OfflinePlayer:{username}").as_bytes());
    digest[6] = (digest[6] & 0x0f) | 0x30;
    digest[8] = (digest[8] & 0x3f) | 0x80;
    Uuid::from_bytes(digest.into())
}

/// JVM flags tuned for maximum Minecraft throughput and frame rate. Applied to
/// every launch in addition to (and without duplicating) the user's own flags.
const PERFORMANCE_JVM_ARGS: &[&str] = &[
    "-XX:+UnlockExperimentalVMOptions",
    "-XX:+UseG1GC",
    "-XX:G1NewSizePercent=20",
    "-XX:G1ReservePercent=20",
    "-XX:MaxGCPauseMillis=50",
    "-XX:G1HeapRegionSize=32M",
    "-XX:+DisableExplicitGC",
    "-XX:+AlwaysPreTouch",
    "-XX:+ParallelRefProcEnabled",
    "-XX:+UseStringDeduplication",
    "-Dfile.encoding=UTF-8",
];

pub fn build_command(
    spec: &LaunchSpec,
    metadata: &serde_json::Value,
    client: &Path,
) -> Result<Command, String> {
    let mut command = crate::system::command(&spec.java);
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
    if spec.memory_max_mb > 0 {
        args.push(format!("-Xms{}M", spec.memory_min_mb));
        args.push(format!("-Xmx{}M", spec.memory_max_mb));
    }
    args.extend(spec.jvm_args.iter().cloned());
    // Inject JVM flags tuned for maximum Minecraft throughput/FPS. These are
    // additive: any flag the user already supplies (in instance JVM args or
    // version metadata) is not duplicated.
    for flag in PERFORMANCE_JVM_ARGS {
        if !args.iter().any(|existing| existing == *flag) {
            args.push((*flag).to_owned());
        }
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
    args.extend(spec.game_args.iter().cloned());
    if spec.width > 0 && spec.height > 0 {
        args.push("--width".into());
        args.push(spec.width.to_string());
        args.push("--height".into());
        args.push(spec.height.to_string());
    }
    if spec.fullscreen {
        args.push("--fullscreen".into());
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
    s.replace("${auth_player_name}", &spec.account.username)
        .replace("${version_name}", &spec.version)
        .replace("${launcher_name}", "Cleopatra")
        .replace("${launcher_version}", env!("CARGO_PKG_VERSION"))
        .replace("${game_directory}", &spec.game_dir.display().to_string())
        .replace("${assets_root}", &spec.assets_dir.display().to_string())
        .replace("${assets_index_name}", &spec.asset_index)
        .replace("${natives_directory}", &spec.natives.display().to_string())
        .replace(
            "${library_directory}",
            &spec.install_dir.join("libraries").display().to_string(),
        )
        .replace("${classpath}", classpath)
        .replace("${classpath_separator}", classpath_separator())
        .replace("${auth_uuid}", &spec.account.uuid.simple().to_string())
        .replace(
            "${auth_access_token}",
            spec.account.access_token.as_deref().unwrap_or("0"),
        )
        .replace(
            "${user_type}",
            if spec.account.is_offline() {
                "legacy"
            } else {
                "msa"
            },
        )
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
    fn parses_server_addresses_with_default_and_explicit_ports() {
        assert_eq!(
            parse_server_address(" abc123.e4mc.link ").ok(),
            Some(("abc123.e4mc.link".to_owned(), 25565))
        );
        assert_eq!(
            parse_server_address("example.org:25566").ok(),
            Some(("example.org".to_owned(), 25566))
        );
        assert_eq!(
            parse_server_address("[::1]:25565").ok(),
            Some(("::1".to_owned(), 25565))
        );
        assert!(parse_server_address("").is_err());
        assert!(parse_server_address("has space.org").is_err());
        assert!(parse_server_address("example.org:0").is_err());
        assert!(parse_server_address("example.org:99999").is_err());
    }

    #[test]
    fn joins_servers_with_args_the_game_version_understands() {
        assert_eq!(
            join_server_args("example.org:25566", "1.21.4").ok(),
            Some(vec![
                "--quickPlayMultiplayer".into(),
                "example.org:25566".into()
            ])
        );
        assert_eq!(
            join_server_args("example.org", "1.19.4").ok(),
            Some(vec![
                "--server".into(),
                "example.org".into(),
                "--port".into(),
                "25565".into()
            ])
        );
        assert_eq!(
            join_server_args("example.org", "1.12.2").ok(),
            Some(vec![
                "--server".into(),
                "example.org".into(),
                "--port".into(),
                "25565".into()
            ])
        );
    }

    #[test]
    fn offline_accounts_get_the_offline_profile_without_a_microsoft_token() {
        let spec = LaunchSpec {
            java: "java".into(),
            account: LaunchAccount::offline("Steve"),
            game_dir: "/tmp/game".into(),
            install_dir: "/tmp/install".into(),
            version: "1.20.4".into(),
            assets_dir: "/tmp/assets".into(),
            asset_index: "1".into(),
            libraries: vec![],
            natives: "/tmp/natives".into(),
            logging_path: None,
            logging_argument: None,
            memory_min_mb: 512,
            memory_max_mb: 4096,
            jvm_args: vec![],
            game_args: vec![],
            width: 0,
            height: 0,
            fullscreen: false,
        };
        let metadata = serde_json::json!({
            "mainClass": "net.minecraft.client.main.Main",
            "arguments": {"game": ["--username", "${auth_player_name}", "--uuid", "${auth_uuid}", "--accessToken", "${auth_access_token}", "--userType", "${user_type}"], "jvm": []}
        });
        let command = build_command(&spec, &metadata, Path::new("client.jar")).expect("command");
        let args: Vec<String> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert!(args.contains(&"Steve".to_owned()));
        assert!(args.contains(&"0".to_owned()));
        assert!(args.contains(&"legacy".to_owned()));
        assert!(!args.contains(&"msa".to_owned()));
        assert!(args.contains(&offline_uuid("Steve").simple().to_string()));
    }

    #[test]
    fn offline_uuid_matches_offline_scheme() {
        assert_eq!(
            offline_uuid("Steve").to_string(),
            "5627dd98-e6be-3c21-b8a8-e92344183641"
        );
    }
    #[test]
    fn splits_quoted_arguments_without_a_shell() {
        assert_eq!(
            split_arguments("-XX:+UseG1GC --add-opens java.base/java.lang=ALL-UNNAMED").ok(),
            Some(vec![
                "-XX:+UseG1GC".into(),
                "--add-opens".into(),
                "java.base/java.lang=ALL-UNNAMED".into()
            ])
        );
        assert_eq!(
            split_arguments("--server \"My Server\"").ok(),
            Some(vec!["--server".into(), "My Server".into()])
        );
        assert!(split_arguments("--server \"unterminated").is_err());
    }

    #[test]
    fn applies_memory_and_authenticated_placeholders() {
        let mut account = LaunchAccount::offline("Steve");
        account.access_token = Some("secret-token".into());
        let spec = LaunchSpec {
            java: "java".into(),
            account,
            game_dir: "/tmp/game".into(),
            install_dir: "/tmp/install".into(),
            version: "1.20.4".into(),
            assets_dir: "/tmp/assets".into(),
            asset_index: "1".into(),
            libraries: vec![],
            natives: "/tmp/natives".into(),
            logging_path: None,
            logging_argument: None,
            memory_min_mb: 512,
            memory_max_mb: 4096,
            jvm_args: vec![],
            game_args: vec![],
            width: 0,
            height: 0,
            fullscreen: true,
        };
        let metadata = serde_json::json!({
            "mainClass": "net.minecraft.client.main.Main",
            "arguments": {"game": ["--username", "${auth_player_name}", "--accessToken", "${auth_access_token}", "--userType", "${user_type}"], "jvm": []}
        });
        let command = build_command(&spec, &metadata, Path::new("client.jar")).expect("command");
        let args: Vec<String> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert!(args.contains(&"-Xmx4096M".to_owned()));
        assert!(args.contains(&"-Xms512M".to_owned()));
        assert!(args.contains(&"secret-token".to_owned()));
        assert!(args.contains(&"msa".to_owned()));
        assert!(args.contains(&"--fullscreen".to_owned()));
    }

    #[test]
    fn parses_legacy_and_modern_arguments() {
        let spec = LaunchSpec {
            java: "java".into(),
            account: LaunchAccount::offline("Steve"),
            game_dir: "/tmp/game".into(),
            install_dir: "/tmp/game".into(),
            version: "1.20.4".into(),
            assets_dir: "/tmp/assets".into(),
            asset_index: "1".into(),
            libraries: vec![PathBuf::from("/tmp/library.jar")],
            natives: "/tmp/natives".into(),
            logging_path: None,
            logging_argument: None,
            memory_min_mb: 1024,
            memory_max_mb: 2048,
            jvm_args: vec!["-XX:+UseG1GC".into()],
            game_args: vec![],
            width: 1280,
            height: 720,
            fullscreen: false,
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
