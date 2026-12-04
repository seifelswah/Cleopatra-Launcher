//! macOS-specific platform integration.
//!
//! GUI applications launched from Finder do not inherit the shell `PATH`, so
//! Java is looked up in the standard macOS JVM locations, Homebrew prefixes and
//! the runtime bundled with the official Minecraft launcher. Keychain token
//! storage is configured in `Cargo.toml`.

use std::{
    path::{Path, PathBuf},
    process::Command,
};

use super::{collect_java_under, command};

pub(super) fn extra_java_candidates() -> Vec<PathBuf> {
    let mut paths = Vec::new();

    // The system JDK registry: `/usr/libexec/java_home -V` lists every runtime
    // registered with macOS. Its human-readable output ends each entry with an
    // absolute home path.
    if let Ok(output) = command("/usr/libexec/java_home").arg("-V").output() {
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        for line in text.lines() {
            if let Some(home) = line.split_whitespace().last() {
                if home.starts_with('/') {
                    paths.push(PathBuf::from(home).join("bin/java"));
                }
            }
        }
    }
    if let Ok(output) = command("/usr/libexec/java_home").output() {
        let home = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if home.starts_with('/') {
            paths.push(PathBuf::from(home).join("bin/java"));
        }
    }

    for root in [
        PathBuf::from("/Library/Java/JavaVirtualMachines"),
        PathBuf::from("/System/Volumes/Data/Library/Java/JavaVirtualMachines"),
    ] {
        if let Ok(entries) = std::fs::read_dir(&root) {
            for entry in entries.flatten() {
                paths.push(entry.path().join("Contents/Home/bin/java"));
            }
        }
    }
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        for root in [
            home.join("Library/Java/JavaVirtualMachines"),
            home.join(".jdks"),
        ] {
            if let Ok(entries) = std::fs::read_dir(root) {
                for entry in entries.flatten() {
                    paths.push(entry.path().join("Contents/Home/bin/java"));
                    paths.push(entry.path().join("bin/java"));
                }
            }
        }
        // Homebrew's versioned JDKs are not linked into `bin`.
        for prefix in ["/opt/homebrew/opt", "/usr/local/opt"] {
            if let Ok(entries) = std::fs::read_dir(prefix) {
                for entry in entries.flatten() {
                    paths.push(entry.path().join("bin/java"));
                }
            }
        }
        // JetBrains IDEs ship a runtime inside their bundle.
        if let Ok(entries) = std::fs::read_dir("/Applications") {
            for entry in entries.flatten() {
                let bundle = entry.path();
                if bundle.extension().is_some_and(|ext| ext == "app") {
                    paths.push(bundle.join("Contents/jbr/Contents/Home/bin/java"));
                    paths.push(bundle.join("Contents/Home/bin/java"));
                }
            }
        }
        collect_java_under(
            &home.join("Library/Application Support/minecraft/runtime"),
            4,
            &mut paths,
        );
    }
    paths
}

pub(super) fn total_memory_mb() -> Option<u64> {
    let output = command("sysctl").args(["-n", "hw.memsize"]).output().ok()?;
    let bytes = String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse::<u64>()
        .ok()?;
    Some(bytes / (1024 * 1024))
}

pub(super) fn open_url(url: &str) -> Result<(), std::io::Error> {
    Command::new("open").arg(url).spawn().map(|_| ())
}

pub(super) fn open_path(path: &Path) -> Result<(), std::io::Error> {
    Command::new("open").arg(path).spawn().map(|_| ())
}
