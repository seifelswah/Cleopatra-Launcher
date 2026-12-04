//! Windows-only: embed the application icon and version metadata into the
//! executable. A failure is reported as a build warning instead of failing the
//! build, because the binary is still complete without a resource section and
//! the installer and shortcuts use the same `.ico` separately.

fn main() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rerun-if-changed=assets/platform/windows/cleopatra.ico");
        println!("cargo:rerun-if-changed=packaging/windows/installer.nsi");
        let mut resource = winresource::WindowsResource::new();
        resource.set_icon("assets/platform/windows/cleopatra.ico");
        resource.set("ProductName", "Cleopatra Launcher");
        resource.set(
            "FileDescription",
            "A lightweight Minecraft Java Edition launcher",
        );
        resource.set("LegalCopyright", "MIT licensed");
        resource.set("OriginalFilename", "cleopatra-launcher.exe");
        if let Err(error) = resource.compile() {
            println!(
                "cargo:warning=Could not embed the Windows icon and version metadata: {error}"
            );
        }
    }
}
