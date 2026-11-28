use std::{
    path::{Path, PathBuf},
    process::Command,
};

pub fn log_dir(dirs: Option<&directories::ProjectDirs>) -> Option<PathBuf> {
    dirs.map(|d| d.data_dir().to_path_buf())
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
