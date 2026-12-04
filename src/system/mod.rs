//! Platform boundary.
//!
//! Everything the launcher needs from the operating system lives behind this
//! module: Java discovery locations, total physical memory, opening URLs and
//! folders, and process creation. Minecraft, accounts, instances, mods,
//! downloads and storage never call platform APIs directly.
//!
//! The shared scanning logic is here; only the genuinely platform-specific
//! pieces live in `linux.rs`, `windows.rs` and `macos.rs`.

use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
    process::Command,
};

#[cfg(target_os = "linux")]
#[path = "linux.rs"]
mod platform;
#[cfg(target_os = "windows")]
#[path = "windows.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod platform;

/// Build a process without ever showing a console window on Windows. Used for
/// Java probing, installers and the game itself; the game window is unaffected.
pub fn command(program: impl AsRef<OsStr>) -> Command {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        // `CREATE_NO_WINDOW` from the Windows process creation flags.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut command = Command::new(program);
        command.creation_flags(CREATE_NO_WINDOW);
        command
    }
    #[cfg(not(target_os = "windows"))]
    {
        Command::new(program)
    }
}

/// Every Java executable the launcher can reasonably find, in no particular
/// order. Callers are expected to run each candidate and inspect its version.
pub fn java_candidates() -> Vec<PathBuf> {
    let executable = if cfg!(windows) { "java.exe" } else { "java" };
    let mut paths = Vec::new();
    if let Some(home) = std::env::var_os("JAVA_HOME") {
        paths.push(PathBuf::from(home).join("bin").join(executable));
    }
    if let Some(path) = std::env::var_os("PATH") {
        paths.extend(std::env::split_paths(&path).map(|p| p.join(executable)));
    }
    if let Some(home) = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
    {
        for root in [
            home.join(".sdkman/candidates/java"),
            home.join(".jdks"),
            home.join(".gradle/jdks"),
        ] {
            if let Ok(entries) = std::fs::read_dir(root) {
                for entry in entries.flatten() {
                    paths.push(entry.path().join("bin").join(executable));
                }
            }
        }
        // Runtimes bundled by the official Minecraft launcher, which many
        // players have instead of a system-wide JDK.
        for root in [
            home.join(".minecraft").join("runtime"),
            home.join(".local/share/minecraft/runtime"),
        ] {
            collect_java_under(&root, 4, &mut paths);
        }
    }
    paths.extend(platform::extra_java_candidates());
    paths.sort();
    paths.dedup();
    paths
}

/// Collect `bin/java(.exe)` executables under `root` to a bounded depth. The
/// official launcher nests runtimes several directories down, so a plain
/// one-level scan misses them.
fn collect_java_under(root: &Path, depth: u8, paths: &mut Vec<PathBuf>) {
    if depth == 0 {
        return;
    }
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    let executable = if cfg!(windows) { "java.exe" } else { "java" };
    for entry in entries.flatten() {
        let dir = entry.path();
        if !dir.is_dir() {
            continue;
        }
        let candidate = dir.join("bin").join(executable);
        if candidate.is_file() {
            paths.push(candidate);
        }
        collect_java_under(&dir, depth - 1, paths);
    }
}

pub fn log_dir(dirs: Option<&directories::ProjectDirs>) -> Option<PathBuf> {
    dirs.map(|d| d.data_dir().to_path_buf())
}

/// Total physical memory in MiB, when the platform exposes it without a new
/// dependency.
pub fn total_memory_mb() -> Option<u64> {
    platform::total_memory_mb()
}

pub fn open_url(url: &str) -> Result<(), std::io::Error> {
    platform::open_url(url)
}

/// The platform boundary for revealing a file or folder in the file manager.
pub trait PathOpener {
    fn open_path(&self, path: &Path) -> Result<(), std::io::Error>;
}

pub struct NativePathOpener;

impl PathOpener for NativePathOpener {
    fn open_path(&self, path: &Path) -> Result<(), std::io::Error> {
        platform::open_path(path)
    }
}
