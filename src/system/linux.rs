//! Linux-specific platform integration.

use std::{
    path::{Path, PathBuf},
    process::Command,
};

pub(super) fn extra_java_candidates() -> Vec<PathBuf> {
    let executable = "java";
    let mut paths = Vec::new();
    for root in ["/usr/lib/jvm", "/usr/java", "/opt/java", "/opt/jdk"] {
        if let Ok(entries) = std::fs::read_dir(root) {
            for entry in entries.flatten() {
                paths.push(entry.path().join("bin").join(executable));
                // Some distributions nest a JVM home one level deeper.
                if let Ok(nested) = std::fs::read_dir(entry.path()) {
                    for child in nested.flatten() {
                        paths.push(child.path().join("bin").join(executable));
                    }
                }
            }
        }
    }
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        for root in [
            home.join(".steam/steam/steamapps/common"),
            home.join(".local/share/Steam/steamapps/common"),
            home.join(".var/app"),
        ] {
            if let Ok(entries) = std::fs::read_dir(root) {
                for entry in entries.flatten() {
                    let dir = entry.path();
                    paths.extend([
                        dir.join("jre/bin").join(executable),
                        dir.join("runtime/bin").join(executable),
                        dir.join("data/java/bin").join(executable),
                    ]);
                    if let Ok(nested) = std::fs::read_dir(dir) {
                        for child in nested.flatten() {
                            paths.push(child.path().join("jre/bin").join(executable));
                        }
                    }
                }
            }
        }
    }
    paths
}

pub(super) fn total_memory_mb() -> Option<u64> {
    let info = std::fs::read_to_string("/proc/meminfo").ok()?;
    let line = info.lines().find(|line| line.starts_with("MemTotal:"))?;
    let kib = line.split_whitespace().nth(1)?.parse::<u64>().ok()?;
    Some(kib / 1024)
}

pub(super) fn open_url(url: &str) -> Result<(), std::io::Error> {
    Command::new("xdg-open").arg(url).spawn().map(|_| ())
}

pub(super) fn open_path(path: &Path) -> Result<(), std::io::Error> {
    Command::new("xdg-open").arg(path).spawn().map(|_| ())
}
