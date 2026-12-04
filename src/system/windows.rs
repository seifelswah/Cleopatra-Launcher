//! Windows-specific platform integration.
//!
//! Standard JDK install roots, runtimes bundled by the Microsoft Store and
//! legacy game launchers, Credential Manager token storage (configured in
//! `Cargo.toml`) and the shell handlers used to reveal folders and open links.

use std::{
    path::{Path, PathBuf},
    process::Command,
};

use super::{collect_java_under, command};

/// Vendor folders under `Program Files` that ship a JDK/JRE.
const VENDORS: &[&str] = &[
    "Java",
    "Eclipse Adoptium",
    "Eclipse Foundation",
    "Microsoft",
    "Zulu",
    "BellSoft",
    "Amazon Corretto",
    "Semeru",
    "GraalVM",
    "RedHat",
    "ojdkbuild",
];

pub(super) fn extra_java_candidates() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for variable in ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432"] {
        let Some(root) = std::env::var_os(variable).map(PathBuf::from) else {
            continue;
        };
        for vendor in VENDORS {
            if let Ok(entries) = std::fs::read_dir(root.join(vendor)) {
                for entry in entries.flatten() {
                    paths.push(entry.path().join("bin/java.exe"));
                }
            }
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        if let Ok(entries) = std::fs::read_dir(local.join("Programs/Eclipse Adoptium")) {
            for entry in entries.flatten() {
                paths.push(entry.path().join("bin/java.exe"));
            }
        }
        // Microsoft Store build of the official launcher.
        collect_java_under(
            &local.join("Packages/Microsoft.4297127D64EC6_8wekyb3d8bbwe/LocalCache/Local/runtime"),
            4,
            &mut paths,
        );
    }
    if let Some(roaming) = std::env::var_os("APPDATA").map(PathBuf::from) {
        collect_java_under(&roaming.join(".minecraft/runtime"), 4, &mut paths);
    }
    paths
}

pub(super) fn total_memory_mb() -> Option<u64> {
    // `wmic` is removed from current Windows 11 installs, so the CIM query is
    // tried first and the legacy command only as a fallback.
    let script = "(Get-CimInstance -ClassName Win32_ComputerSystem).TotalPhysicalMemory";
    let output = command("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    if let Ok(bytes) = text.trim().parse::<u64>() {
        return Some(bytes / (1024 * 1024));
    }
    let output = command("wmic")
        .args(["ComputerSystem", "get", "TotalPhysicalMemory", "/value"])
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text
        .lines()
        .find(|line| line.starts_with("TotalPhysicalMemory="))?;
    let bytes = line.split('=').nth(1)?.trim().parse::<u64>().ok()?;
    Some(bytes / (1024 * 1024))
}

pub(super) fn open_url(url: &str) -> Result<(), std::io::Error> {
    Command::new("rundll32")
        .arg("url.dll,FileProtocolHandler")
        .arg(url)
        .spawn()
        .map(|_| ())
}

pub(super) fn open_path(path: &Path) -> Result<(), std::io::Error> {
    Command::new("explorer").arg(path).spawn().map(|_| ())
}
