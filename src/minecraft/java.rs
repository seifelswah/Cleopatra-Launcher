use std::{path::PathBuf, process::Command};

pub fn candidates() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if let Some(home) = std::env::var_os("JAVA_HOME") {
        paths.push(PathBuf::from(home).join("bin/java"));
    }
    if let Some(path) = std::env::var_os("PATH") {
        paths.extend(std::env::split_paths(&path).map(|p| p.join("java")));
    }
    if let Some(home) = std::env::var_os("HOME") {
        let home = PathBuf::from(home);
        for root in [
            home.join(".sdkman/candidates/java"),
            home.join(".jdks"),
            home.join(".var/app/com.valvesoftware.Steam"),
        ] {
            if let Ok(entries) = std::fs::read_dir(root) {
                for e in entries.flatten() {
                    paths.push(e.path().join("bin/java"));
                }
            }
        }
    }
    #[cfg(target_os = "linux")]
    if let Ok(entries) = std::fs::read_dir("/usr/lib/jvm") {
        for e in entries.flatten() {
            paths.push(e.path().join("bin/java"));
        }
    }
    paths.sort();
    paths.dedup();
    paths
}

pub fn detect(required_major: u32) -> Result<PathBuf, String> {
    for candidate in candidates() {
        if !candidate.is_file() {
            continue;
        }
        let output = Command::new(&candidate)
            .arg("-version")
            .output()
            .map_err(|e| format!("Run {} -version: {e}", candidate.display()))?;
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        if parse_major(&text).is_some_and(|major| major >= required_major) {
            return Ok(candidate);
        }
    }
    Err(format!("No Java {required_major} or newer runtime was found in JAVA_HOME, PATH, SDKMAN, ~/.jdks, /usr/lib/jvm, or Steam Flatpak."))
}

pub fn parse_major(text: &str) -> Option<u32> {
    let marker = text.split_once("version ")?.1.trim_start_matches('"');
    let first = marker
        .split(['.', '"', '+', '-'])
        .next()?
        .parse::<u32>()
        .ok()?;
    if first == 1 {
        marker.split('.').nth(1)?.parse().ok()
    } else {
        Some(first)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_java_version_forms() {
        assert_eq!(parse_major("java version \"1.8.0_402\""), Some(8));
        assert_eq!(parse_major("openjdk version \"21.0.2\" 2024"), Some(21));
        assert_eq!(parse_major("garbage"), None);
    }
}
