mod app;
pub mod minecraft;
mod storage;
mod system;
mod ui;

use std::{
    io::{BufRead, BufReader},
    process::Child,
};
use system::PathOpener;
use tokio::sync::mpsc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

fn main() -> eframe::Result {
    let dirs = directories::ProjectDirs::from("org", "Cleopatra", "cleopatra-launcher");
    let mut log_guard = None;
    if let Some(ref dirs) = dirs {
        if let Err(error) = std::fs::create_dir_all(dirs.data_dir()) {
            eprintln!(
                "Could not create log directory {}: {error}",
                dirs.data_dir().display()
            );
        } else {
            let appender = tracing_appender::rolling::daily(dirs.data_dir(), "cleopatra.log");
            let (writer, guard) = tracing_appender::non_blocking(appender);
            let filter =
                EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
            let file_layer = tracing_subscriber::fmt::layer().with_writer(writer);
            #[cfg(debug_assertions)]
            let init_result = tracing_subscriber::registry()
                .with(filter)
                .with(file_layer)
                .with(tracing_subscriber::fmt::layer().with_writer(std::io::stderr))
                .try_init();
            #[cfg(not(debug_assertions))]
            let init_result = tracing_subscriber::registry()
                .with(filter)
                .with(file_layer)
                .try_init();
            if let Err(error) = init_result {
                eprintln!("Could not initialize tracing: {error}");
            }
            log_guard = Some(guard);
        }
    }
    let (commands, mut command_rx) = mpsc::unbounded_channel();
    let (event_tx, events) = std::sync::mpsc::sync_channel(4096);
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|error| eframe::Error::AppCreation(Box::new(error)))?;
    let dirs_for_worker = dirs.clone();
    runtime.spawn(async move {
        let result =
            tokio::task::spawn_blocking(move || storage::load_settings(dirs_for_worker.as_ref()))
                .await
                .map_err(|error| format!("Settings task failed: {error}"))
                .and_then(|result| result.map_err(|error| error.to_string()));
        let _ = event_tx.send(app::Event::SettingsLoaded(result));
        while let Some(command) = command_rx.recv().await {
            match command {
                app::Command::SaveSettings(settings) => {
                    let dirs = dirs.clone();
                    let result = tokio::task::spawn_blocking(move || {
                        storage::save_settings(dirs.as_ref(), &settings)
                            .map_err(|error| error.to_string())
                    })
                    .await
                    .unwrap_or_else(|error| Err(format!("Settings save task failed: {error}")));
                    let _ = event_tx.send(app::Event::SettingsSaved(result));
                }
                app::Command::OpenLogs => {
                    let log_dir = system::log_dir(dirs.as_ref());
                    let result = tokio::task::spawn_blocking(move || {
                        log_dir.map_or_else(
                            || Err("Log directory is unavailable".to_owned()),
                            |path| {
                                system::NativePathOpener
                                    .open_path(&path)
                                    .map_err(|error| error.to_string())
                            },
                        )
                    })
                    .await
                    .unwrap_or_else(|error| Err(format!("Open log folder task failed: {error}")));
                    if let Err(error) = result {
                        let _ = event_tx.send(app::Event::SettingsSaved(Err(error)));
                    }
                }
                app::Command::PickGameDirectory => {
                    let result = tokio::task::spawn_blocking(|| {
                        rfd::FileDialog::new()
                            .pick_folder()
                            .map(|path| path.display().to_string())
                    })
                    .await
                    .unwrap_or_else(|error| {
                        let _ = event_tx.send(app::Event::SettingsSaved(Err(format!(
                            "Folder picker failed: {error}"
                        ))));
                        None
                    });
                    let _ = event_tx.send(app::Event::GameDirectoryPicked(result));
                }
                app::Command::LoadVersions => {
                    let cache = dirs
                        .as_ref()
                        .map(|d| d.cache_dir().join("minecraft").join("metadata"));
                    if let Some(cache) = cache {
                        let events = event_tx.clone();
                        tokio::spawn(async move {
                            let result = minecraft::load_versions(cache).await;
                            let _ = events.send(app::Event::VersionsLoaded(result));
                        });
                    } else {
                        let _ = event_tx.send(app::Event::VersionsLoaded(Err(
                            "XDG cache directory is unavailable".into(),
                        )));
                    }
                }
                app::Command::InstallVersion(version, configured_dir, concurrency) => {
                    let Some(base) = dirs.as_ref().map(|d| d.data_dir().to_path_buf()) else {
                        let _ = event_tx.send(app::Event::InstallationFinished(Err(
                            "XDG data directory is unavailable".into(),
                        )));
                        continue;
                    };
                    let game_dir = configured_dir
                        .map(std::path::PathBuf::from)
                        .unwrap_or_else(|| base.join("game"));
                    let progress_tx = event_tx.clone();
                    let finished_tx = event_tx.clone();
                    tokio::spawn(async move {
                        let progress = move |done, total, path: &str| {
                            let _ = progress_tx.send(app::Event::InstallProgress(
                                done,
                                total,
                                path.to_owned(),
                            ));
                        };
                        let result = minecraft::installer::install(
                            &version,
                            &game_dir,
                            concurrency,
                            progress,
                        )
                        .await;
                        let _ = finished_tx.send(app::Event::InstallationFinished(result));
                    });
                }
                app::Command::LaunchGame(report, username) => {
                    start_game(report, username, event_tx.clone());
                }
            }
        }
    });
    let _runtime_guard = runtime.enter();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Cleopatra Launcher")
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([480.0, 320.0]),
        ..Default::default()
    };
    let result = eframe::run_native(
        "Cleopatra Launcher",
        options,
        Box::new(move |cc| {
            ui::theme::apply_fonts(&cc.egui_ctx);
            ui::theme::apply(&cc.egui_ctx, ui::theme::ACCENT, 1.0);
            let logo =
                match egui_extras::image::load_svg_bytes(include_bytes!("../assets/logo.svg")) {
                    Ok(image) => Some(cc.egui_ctx.load_texture(
                        "cleopatra-logo",
                        image,
                        egui::TextureOptions::LINEAR,
                    )),
                    Err(error) => {
                        tracing::error!(%error, "Could not render embedded Cleopatra logo");
                        None
                    }
                };
            Ok(Box::new(app::App::new(commands, events, logo)))
        }),
    );
    drop(log_guard);
    result
}

fn start_game(
    report: minecraft::installer::InstallReport,
    username: String,
    events: std::sync::mpsc::SyncSender<app::Event>,
) {
    let _ = events.send(app::Event::GameState(app::GameState::Starting));
    std::thread::spawn(move || {
        let launch = (|| -> Result<Child, String> {
            let java = minecraft::java::detect(report.java_major)?;
            let metadata_path = report
                .game_dir
                .join("versions")
                .join(&report.version)
                .join(format!("{}.json", report.version));
            let metadata_bytes = std::fs::read(&metadata_path)
                .map_err(|e| format!("Read version metadata {}: {e}", metadata_path.display()))?;
            let metadata: serde_json::Value = serde_json::from_slice(&metadata_bytes)
                .map_err(|e| format!("Parse version metadata: {e}"))?;
            let logging = metadata.pointer("/logging/client");
            let logging_path = report.logging_config.clone();
            let spec = minecraft::LaunchSpec {
                java,
                username,
                game_dir: report.game_dir.clone(),
                version: report.version.clone(),
                assets_dir: report.game_dir.join("assets"),
                asset_index: report.asset_index.clone(),
                libraries: report.libraries.clone(),
                natives: report.natives.clone(),
                logging_path,
                logging_argument: logging
                    .and_then(|v| v["argument"].as_str())
                    .map(str::to_owned),
            };
            minecraft::build_command(&spec, &metadata, &report.client)?
                .spawn()
                .map_err(|e| format!("Start Minecraft {}: {e}", report.version))
        })();
        let mut child = match launch {
            Ok(child) => child,
            Err(error) => {
                tracing::error!(%error, "Minecraft launch failed");
                let _ = events.send(app::Event::GameLog(format!("Launch failed: {error}")));
                let _ = events.send(app::Event::GameState(app::GameState::Crashed));
                return;
            }
        };
        let _ = events.send(app::Event::GameState(app::GameState::Running));
        if let Some(stdout) = child.stdout.take() {
            read_game_log(stdout, events.clone(), "stdout");
        }
        if let Some(stderr) = child.stderr.take() {
            read_game_log(stderr, events.clone(), "stderr");
        }
        match child.wait() {
            Ok(status) if status.success() => {
                let _ = events.send(app::Event::GameState(app::GameState::Exited));
            }
            Ok(status) => {
                let code = status
                    .code()
                    .map(|n| n.to_string())
                    .unwrap_or_else(|| "terminated by signal".into());
                let _ = events.send(app::Event::GameLog(format!(
                    "Minecraft exited with status {code}."
                )));
                let _ = events.send(app::Event::GameState(app::GameState::Crashed));
            }
            Err(error) => {
                let _ = events.send(app::Event::GameLog(format!(
                    "Could not wait for Minecraft process: {error}"
                )));
                let _ = events.send(app::Event::GameState(app::GameState::Crashed));
            }
        }
    });
}

fn read_game_log<R: std::io::Read + Send + 'static>(
    reader: R,
    events: std::sync::mpsc::SyncSender<app::Event>,
    stream: &'static str,
) {
    std::thread::spawn(move || {
        for line in BufReader::new(reader).lines() {
            match line {
                Ok(line) => {
                    let _ = events.try_send(app::Event::GameLog(line));
                }
                Err(error) => {
                    tracing::error!(%error, stream, "Could not read Minecraft output");
                    let _ = events.try_send(app::Event::GameLog(format!(
                        "Could not read Minecraft {stream}: {error}"
                    )));
                    break;
                }
            }
        }
    });
}
