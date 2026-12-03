use std::{
    path::{Path, PathBuf},
    process::Command,
};

pub fn java_candidates() -> Vec<PathBuf> {
    let executable = if cfg!(windows) { "java.exe" } else { "java" };
    let mut paths = Vec::new();
    if let Some(home) = std::env::var_os("JAVA_HOME") {
        paths.push(PathBuf::from(home).join("bin").join(executable));
    }
    if let Some(path) = std::env::var_os("PATH") {
        paths.extend(std::env::split_paths(&path).map(|p| p.join(executable)));
    }
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    if let Some(home) = home {
        for root in [home.join(".sdkman/candidates/java"), home.join(".jdks")] {
            if let Ok(entries) = std::fs::read_dir(root) {
                for entry in entries.flatten() {
                    paths.push(entry.path().join("bin").join(executable));
                }
            }
        }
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
    #[cfg(target_os = "linux")]
    if let Ok(entries) = std::fs::read_dir("/usr/lib/jvm") {
        for entry in entries.flatten() {
            paths.push(entry.path().join("bin").join(executable));
        }
    }
    #[cfg(target_os = "macos")]
    if let Ok(entries) = std::fs::read_dir("/Library/Java/JavaVirtualMachines") {
        for entry in entries.flatten() {
            paths.push(entry.path().join("Contents/Home/bin/java"));
        }
    }
    #[cfg(target_os = "windows")]
    if let Some(program_files) = std::env::var_os("ProgramFiles") {
        if let Ok(entries) = std::fs::read_dir(PathBuf::from(program_files).join("Java")) {
            for entry in entries.flatten() {
                paths.push(entry.path().join("bin/java.exe"));
            }
        }
    }
    paths.sort();
    paths.dedup();
    paths
}

pub fn log_dir(dirs: Option<&directories::ProjectDirs>) -> Option<PathBuf> {
    dirs.map(|d| d.data_dir().to_path_buf())
}
/// Total physical memory in MiB, when the platform exposes it without a new
/// dependency.
pub fn total_memory_mb() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let info = std::fs::read_to_string("/proc/meminfo").ok()?;
        let line = info.lines().find(|line| line.starts_with("MemTotal:"))?;
        let kib = line.split_whitespace().nth(1)?.parse::<u64>().ok()?;
        return Some(kib / 1024);
    }
    #[cfg(target_os = "macos")]
    {
        let output = Command::new("sysctl")
            .args(["-n", "hw.memsize"])
            .output()
            .ok()?;
        let bytes = String::from_utf8_lossy(&output.stdout)
            .trim()
            .parse::<u64>()
            .ok()?;
        return Some(bytes / (1024 * 1024));
    }
    #[cfg(target_os = "windows")]
    {
        let output = Command::new("wmic")
            .args(["ComputerSystem", "get", "TotalPhysicalMemory", "/value"])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&output.stdout);
        let line = text
            .lines()
            .find(|line| line.starts_with("TotalPhysicalMemory="))?;
        let bytes = line.split('=').nth(1)?.trim().parse::<u64>().ok()?;
        return Some(bytes / (1024 * 1024));
    }
    #[allow(unreachable_code)]
    None
}

pub fn open_url(url: &str) -> Result<(), std::io::Error> {
    #[cfg(target_os = "linux")]
    let mut command = Command::new("xdg-open");
    #[cfg(target_os = "windows")]
    let mut command = Command::new("rundll32");
    #[cfg(target_os = "macos")]
    let mut command = Command::new("open");
    #[cfg(target_os = "windows")]
    command.arg("url.dll,FileProtocolHandler");
    command.arg(url).spawn().map(|_| ())
}

pub trait PathOpener {
    fn open_path(&self, path: &Path) -> Result<(), std::io::Error>;
}

pub struct NativePathOpener;

impl PathOpener for NativePathOpener {
    fn open_path(&self, path: &Path) -> Result<(), std::io::Error> {
        #[cfg(target_os = "linux")]
        let mut command = Command::new("xdg-open");
        #[cfg(target_os = "windows")]
        let mut command = Command::new("explorer");
        #[cfg(target_os = "macos")]
        let mut command = Command::new("open");
        command.arg(path).spawn().map(|_| ())
    }
}
