use std::{path::PathBuf, process::Command};

pub fn detect(required_major: u32) -> Result<PathBuf, String> {
    let mut compatible = None;
    for candidate in crate::system::java_candidates() {
        if !candidate.is_file() {
            continue;
        }
        let Ok(output) = Command::new(&candidate).arg("-version").output() else {
            continue;
        };
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        if let Some(major) = parse_major(&text) {
            if major == required_major {
                return Ok(candidate);
            }
            if major > required_major && compatible.is_none() {
                compatible = Some(candidate);
            }
        }
    }
    if let Some(candidate) = compatible {
        return Ok(candidate);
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
