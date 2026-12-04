use std::path::PathBuf;

pub fn detect(required_major: u32) -> Result<PathBuf, String> {
    let mut compatible = None;
    for candidate in crate::system::java_candidates() {
        if !candidate.is_file() {
            continue;
        }
        let Ok(output) = crate::system::command(&candidate).arg("-version").output() else {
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
    Err(format!(
        "No Java {required_major} or newer runtime was found. Install a JDK or pick a Java executable in the instance settings (searched JAVA_HOME, PATH, ~/.jdks, the official launcher's runtimes and the system JDK folders)."
    ))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JavaRuntime {
    pub path: PathBuf,
    pub major: u32,
    pub version: String,
}

/// Inspect every runtime the platform module can find. This runs on a worker
/// thread because it starts each candidate JVM once.
pub fn installed() -> Vec<JavaRuntime> {
    let mut runtimes: Vec<JavaRuntime> = Vec::new();
    for candidate in crate::system::java_candidates() {
        if !candidate.is_file() {
            continue;
        }
        let Ok(output) = crate::system::command(&candidate).arg("-version").output() else {
            continue;
        };
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        let Some(major) = parse_major(&text) else {
            continue;
        };
        let version = text.lines().next().unwrap_or_default().trim().to_owned();
        if runtimes.iter().any(|runtime| runtime.path == candidate) {
            continue;
        }
        runtimes.push(JavaRuntime {
            path: candidate,
            major,
            version,
        });
    }
    runtimes.sort_by_key(|runtime| std::cmp::Reverse(runtime.major));
    runtimes
}

/// Major version of a specific executable, or `None` when it cannot be run.
pub fn version_of(path: &PathBuf) -> Option<u32> {
    let output = crate::system::command(path).arg("-version").output().ok()?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    parse_major(&text)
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
