#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

mod accounts;
mod app;
mod instances;
pub mod minecraft;
mod mods;
mod storage;
mod system;
mod ui;

use accounts::{microsoft, Account, AccountKind};
use app::{Command, Event, GameState, ImageSource};
use instances::Instance;
use std::{
    io::{BufRead, BufReader},
    process::Child,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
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
        let _ = event_tx.send(Event::SettingsLoaded(result));
        let mut sign_in_cancel: Option<Arc<AtomicBool>> = None;
        while let Some(command) = command_rx.recv().await {
            match command {
                Command::SaveSettings(settings) => {
                    let dirs = dirs.clone();
                    let result = tokio::task::spawn_blocking(move || {
                        storage::save_settings(dirs.as_ref(), &settings)
                            .map_err(|error| error.to_string())
                    })
                    .await
                    .unwrap_or_else(|error| Err(format!("Settings save task failed: {error}")));
                    let _ = event_tx.send(Event::SettingsSaved(result));
                }
                Command::OpenLogs => {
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
                        let _ = event_tx.send(Event::SettingsSaved(Err(error)));
                    }
                }
                Command::PickGameDirectory => {
                    let result = pick_folder().await;
                    let _ = event_tx.send(Event::GameDirectoryPicked(result));
                }
                Command::PickImportFolder => {
                    let result = pick_folder().await.map(std::path::PathBuf::from);
                    let _ = event_tx.send(Event::ImportFolderPicked(result));
                }
                Command::PickInstanceDirectory => {
                    let result = pick_folder().await;
                    let _ = event_tx.send(Event::InstanceDirectoryPicked(result));
                }
                Command::PickInstanceIcon => {
                    let result = tokio::task::spawn_blocking(|| {
                        rfd::FileDialog::new()
                            .add_filter("Images", &["png", "jpg", "jpeg", "webp"])
                            .pick_file()
                    })
                    .await
                    .unwrap_or(None);
                    let _ = event_tx.send(Event::InstanceIconPicked(result));
                }
                Command::LoadVersions => {
                    let cache = dirs
                        .as_ref()
                        .map(|d| d.cache_dir().join("minecraft").join("metadata"));
                    if let Some(cache) = cache {
                        let events = event_tx.clone();
                        tokio::spawn(async move {
                            let result = minecraft::load_versions(cache).await;
                            let _ = events.send(Event::VersionsLoaded(result));
                        });
                    } else {
                        let _ = event_tx.send(Event::VersionsLoaded(Err(
                            "The launcher cache directory is unavailable".into(),
                        )));
                    }
                }
                Command::LoadLoaderVersions { kind, game_version } => {
                    let events = event_tx.clone();
                    tokio::spawn(async move {
                        let result = minecraft::loaders::versions(kind, &game_version).await;
                        let _ = events.send(Event::LoaderVersionsLoaded {
                            kind,
                            game_version,
                            result,
                        });
                    });
                }
                Command::LoadSystemMemory => {
                    let memory = tokio::task::spawn_blocking(system::total_memory_mb)
                        .await
                        .unwrap_or(None);
                    let _ = event_tx.send(Event::SystemMemoryLoaded(memory));
                }
                Command::LoadJavaRuntimes => {
                    let result = tokio::task::spawn_blocking(minecraft::java::installed)
                        .await
                        .map_err(|error| format!("Java detection task failed: {error}"));
                    let _ = event_tx.send(Event::JavaRuntimesLoaded(result));
                }
                Command::OpenInstanceFolder(path) => {
                    let result = tokio::task::spawn_blocking(move || {
                        system::NativePathOpener
                            .open_path(&path)
                            .map_err(|error| error.to_string())
                    })
                    .await
                    .unwrap_or_else(|error| {
                        Err(format!("Open instance folder task failed: {error}"))
                    });
                    let _ = event_tx.send(Event::InstanceFolderOpened(result));
                }
                Command::LoadInstances => {
                    let dirs = dirs.clone();
                    let result =
                        tokio::task::spawn_blocking(move || storage::load_instances(dirs.as_ref()))
                            .await
                            .unwrap_or_else(|error| {
                                Err(format!("Load instances task failed: {error}"))
                            });
                    let _ = event_tx.send(Event::InstancesLoaded(result));
                }
                Command::SaveInstances(list) => {
                    let dirs = dirs.clone();
                    let result = tokio::task::spawn_blocking(move || {
                        storage::save_instances(dirs.as_ref(), &list)
                    })
                    .await
                    .unwrap_or_else(|error| Err(format!("Save instances task failed: {error}")));
                    let _ = event_tx.send(Event::InstancesSaved(result));
                }
                Command::CreateInstance {
                    name,
                    version,
                    loader,
                    category,
                    settings,
                    base_dir,
                } => {
                    let base = instance_base(dirs.as_ref(), base_dir);
                    let result = match base {
                        Ok(base) => tokio::task::spawn_blocking(move || {
                            instances::create(&name, version, &base, loader, &category, settings)
                        })
                        .await
                        .unwrap_or_else(|error| {
                            Err(format!("Create instance task failed: {error}"))
                        }),
                        Err(error) => Err(error),
                    };
                    let _ = event_tx.send(Event::InstanceCreated(result));
                }
                Command::DuplicateInstance {
                    instance,
                    name,
                    existing_folders,
                    base_dir,
                } => {
                    let result = match instance_base(dirs.as_ref(), base_dir) {
                        Ok(base) => tokio::task::spawn_blocking(move || {
                            instances::duplicate(&instance, &name, &base, &existing_folders)
                        })
                        .await
                        .unwrap_or_else(|error| {
                            Err(format!("Duplicate instance task failed: {error}"))
                        }),
                        Err(error) => Err(error),
                    };
                    let _ = event_tx.send(Event::InstanceAdded(result));
                }
                Command::ImportInstance {
                    name,
                    path,
                    category,
                    settings,
                    versions,
                } => {
                    let result = tokio::task::spawn_blocking(move || {
                        instances::import(&name, &path, &versions, &category, settings)
                    })
                    .await
                    .unwrap_or_else(|error| Err(format!("Import instance task failed: {error}")));
                    let _ = event_tx.send(Event::InstanceAdded(result));
                }
                Command::DeleteInstance {
                    instance,
                    remove_files,
                    base_dir,
                } => {
                    let base = instance_base(dirs.as_ref(), base_dir);
                    let result = match (remove_files, base) {
                        (false, _) => Ok(instance.folder),
                        (true, Ok(base)) => tokio::task::spawn_blocking(move || {
                            instances::remove_instance_files(
                                &instance.game_dir,
                                &instance.folder,
                                &base,
                            )
                            .map(|()| instance.folder)
                        })
                        .await
                        .unwrap_or_else(|error| {
                            Err(format!("Delete instance task failed: {error}"))
                        }),
                        (true, Err(error)) => Err(error),
                    };
                    let _ = event_tx.send(Event::InstanceRemoved(result));
                }
                Command::InstallInstance {
                    instance,
                    concurrency,
                } => {
                    let progress_tx = event_tx.clone();
                    let finished_tx = event_tx.clone();
                    tokio::spawn(async move {
                        let progress = move |done, total, path: &str| {
                            let _ = progress_tx.try_send(Event::InstallProgress(
                                done,
                                total,
                                path.to_owned(),
                            ));
                        };
                        let result = minecraft::installer::install(
                            &instance.version_entry(),
                            &instance.game_dir,
                            &instance.loader,
                            concurrency,
                            progress,
                        )
                        .await;
                        let _ = finished_tx.send(Event::InstallationFinished(
                            result.map(|report| (instance.folder.clone(), report)),
                        ));
                    });
                }
                Command::LaunchGame {
                    report,
                    instance,
                    account,
                } => {
                    let events = event_tx.clone();
                    tokio::spawn(async move {
                        let launch_account = match prepare_launch_account(&account).await {
                            Ok(account) => account,
                            Err(error) => {
                                tracing::error!(%error, "Could not prepare account for launch");
                                let _ =
                                    events.send(Event::GameLog(format!("Launch failed: {error}")));
                                let _ = events.send(Event::GameState(GameState::Crashed));
                                return;
                            }
                        };
                        launch_game(*report, instance, launch_account, events);
                    });
                }
                Command::LoadAccounts => {
                    let dirs = dirs.clone();
                    let result =
                        tokio::task::spawn_blocking(move || accounts::load_store(dirs.as_ref()))
                            .await
                            .unwrap_or_else(|error| {
                                Err(format!("Load accounts task failed: {error}"))
                            });
                    let _ = event_tx.send(Event::AccountsLoaded(result));
                }
                Command::SaveAccounts(store) => {
                    let dirs = dirs.clone();
                    let result = tokio::task::spawn_blocking(move || {
                        accounts::save_store(dirs.as_ref(), &store)
                    })
                    .await
                    .unwrap_or_else(|error| Err(format!("Save accounts task failed: {error}")));
                    let _ = event_tx.send(Event::AccountsSaved(result));
                }
                Command::MicrosoftSignIn { client_id } => {
                    if let Some(flag) = &sign_in_cancel {
                        flag.store(true, Ordering::Relaxed);
                    }
                    let cancel = Arc::new(AtomicBool::new(false));
                    sign_in_cancel = Some(cancel.clone());
                    let events = event_tx.clone();
                    tokio::spawn(async move {
                        let result = async {
                            let code = microsoft::request_device_code(&client_id).await?;
                            let _ = events.send(Event::MicrosoftDeviceCode(code.clone()));
                            let tokens = microsoft::wait_for_tokens(&client_id, &code, || {
                                cancel.load(Ordering::Relaxed)
                            })
                            .await?;
                            let profile = microsoft::profile_for(&tokens.access_token).await?;
                            microsoft::save_tokens(&profile.id, &tokens)?;
                            Ok::<Account, String>(Account {
                                id: profile.id.clone(),
                                username: profile.name,
                                uuid: profile.id,
                                kind: AccountKind::Microsoft,
                                skin_url: profile.skin_url,
                            })
                        }
                        .await;
                        let _ = events.send(Event::MicrosoftSignedIn(result));
                    });
                }
                Command::CancelMicrosoftSignIn => {
                    if let Some(flag) = &sign_in_cancel {
                        flag.store(true, Ordering::Relaxed);
                    }
                }
                Command::RemoveAccount {
                    mut store,
                    id,
                    kind,
                } => {
                    let dirs = dirs.clone();
                    let result = tokio::task::spawn_blocking(move || {
                        if kind == AccountKind::Microsoft {
                            microsoft::delete_tokens(&id)?;
                        }
                        store.remove(&id);
                        accounts::save_store(dirs.as_ref(), &store)?;
                        Ok::<String, String>(id)
                    })
                    .await
                    .unwrap_or_else(|error| Err(format!("Remove account task failed: {error}")));
                    let _ = event_tx.send(Event::AccountRemoved(result));
                }
                Command::ModrinthSearch {
                    request_id,
                    request,
                } => {
                    let events = event_tx.clone();
                    tokio::spawn(async move {
                        let result = mods::modrinth::search(&request).await;
                        let _ = events.send(Event::SearchLoaded { request_id, result });
                    });
                }
                Command::ModrinthProject { key, id } => {
                    let events = event_tx.clone();
                    tokio::spawn(async move {
                        let result = mods::modrinth::project(&id).await;
                        let _ = events.send(Event::ProjectLoaded { key, result });
                    });
                }
                Command::ModrinthVersions {
                    key,
                    instance,
                    kind,
                    project_id,
                } => {
                    let events = event_tx.clone();
                    tokio::spawn(async move {
                        let loader = mods::content::loader_filter(&instance, kind);
                        let result = mods::modrinth::project_versions(
                            &project_id,
                            Some(&instance.version),
                            loader,
                        )
                        .await;
                        let _ = events.send(Event::ProjectVersionsLoaded { key, result });
                    });
                }
                Command::PlanContent {
                    request_id,
                    instance,
                    kind,
                    project_id,
                    version_id,
                } => {
                    let events = event_tx.clone();
                    tokio::spawn(async move {
                        let result = mods::content::plan(
                            &instance,
                            kind,
                            &project_id,
                            version_id.as_deref(),
                        )
                        .await;
                        let _ = events.send(Event::ContentPlanReady { request_id, result });
                    });
                }
                Command::InstallContent {
                    instance,
                    plan,
                    concurrency,
                } => {
                    let plan = *plan;
                    let events = event_tx.clone();
                    let progress_events = event_tx.clone();
                    tokio::spawn(async move {
                        let folder = instance.folder.clone();
                        let kind = plan.files.first().map(|file| file.kind);
                        let progress = move |done, total, path: &str| {
                            let _ = progress_events.try_send(Event::ContentProgress {
                                folder: folder.clone(),
                                done,
                                total,
                                path: path.to_owned(),
                            });
                        };
                        let result =
                            mods::content::install(&instance, &plan, concurrency, progress)
                                .await
                                .map(|count| format!("Installed {count} file(s)."));
                        if let Some(kind) = kind {
                            let _ = events.send(Event::ContentInstalled {
                                folder: instance.folder,
                                kind,
                                result,
                            });
                        } else {
                            let _ = events.send(Event::ContentInstalled {
                                folder: instance.folder,
                                kind: mods::ContentType::Mod,
                                result,
                            });
                        }
                    });
                }
                Command::LoadInstalled {
                    request_id,
                    instance,
                    kind,
                } => {
                    let events = event_tx.clone();
                    tokio::spawn(async move {
                        let folder = instance.folder.clone();
                        let result = tokio::task::spawn_blocking(move || {
                            mods::content::installed(&instance, kind)
                        })
                        .await
                        .unwrap_or_else(|error| {
                            Err(format!("List installed content task failed: {error}"))
                        });
                        let _ = events.send(Event::ContentListLoaded {
                            request_id,
                            folder,
                            kind,
                            result,
                        });
                    });
                }
                Command::SetContentEnabled {
                    instance,
                    kind,
                    filename,
                    enabled,
                } => {
                    let events = event_tx.clone();
                    tokio::spawn(async move {
                        let name = filename.clone();
                        let result = tokio::task::spawn_blocking(move || {
                            mods::content::set_enabled(&instance, kind, &filename, enabled)
                        })
                        .await
                        .unwrap_or_else(|error| {
                            Err(format!("Toggle content task failed: {error}"))
                        });
                        let _ = events.send(Event::ContentToggled(result.map(|()| {
                            format!("{} {name}", if enabled { "Enabled" } else { "Disabled" })
                        })));
                    });
                }
                Command::RemoveContent {
                    instance,
                    kind,
                    filename,
                } => {
                    let events = event_tx.clone();
                    tokio::spawn(async move {
                        let name = filename.clone();
                        let result = tokio::task::spawn_blocking(move || {
                            mods::content::remove(&instance, kind, &filename)
                        })
                        .await
                        .unwrap_or_else(|error| {
                            Err(format!("Remove content task failed: {error}"))
                        });
                        let _ = events.send(Event::ContentToggled(
                            result.map(|()| format!("Removed {name}")),
                        ));
                    });
                }
                Command::CheckUpdates { instance, kind } => {
                    let events = event_tx.clone();
                    tokio::spawn(async move {
                        let folder = instance.folder.clone();
                        let result = mods::content::updates(&instance, kind).await;
                        let _ = events.send(Event::UpdatesLoaded {
                            folder,
                            kind,
                            result,
                        });
                    });
                }
                Command::LoadImage { key, source } => {
                    let events = event_tx.clone();
                    tokio::spawn(async move {
                        let result = load_image(source).await;
                        let _ = events.send(Event::ImageLoaded { key, result });
                    });
                }
                Command::OpenUrl(url) => {
                    let result = tokio::task::spawn_blocking(move || {
                        let parsed = reqwest::Url::parse(&url)
                            .map_err(|error| format!("Invalid link: {error}"))?;
                        if parsed.scheme() != "https" {
                            return Err("Only HTTPS links can be opened.".to_owned());
                        }
                        system::open_url(parsed.as_str())
                            .map_err(|error| format!("Open link: {error}"))
                    })
                    .await
                    .unwrap_or_else(|error| Err(format!("Open link task failed: {error}")));
                    let _ = event_tx.send(Event::UrlOpened(result));
                }
            }
        }
    });
    let _runtime_guard = runtime.enter();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Cleopatra Launcher")
        .with_app_id("cleopatra-launcher")
        .with_inner_size([1120.0, 760.0])
        .with_min_inner_size([480.0, 320.0])
        .with_transparent(true);
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let result = eframe::run_native(
        "Cleopatra Launcher",
        options,
        Box::new(move |cc| {
            ui::theme::apply_fonts(&cc.egui_ctx);
            ui::theme::apply(&cc.egui_ctx, ui::theme::ACCENT, 1.0, false);
            let logo =
                match egui_extras::image::load_svg_bytes(include_bytes!("../assets/logo.svg")) {
                    Ok(image) => Some(cc.egui_ctx.load_texture(
                        "cleopatra-logo",
                        image,
                        egui::TextureOptions::NEAREST,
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

fn window_icon() -> Option<egui::IconData> {
    let image = image::load_from_memory(include_bytes!("../assets/icon-256.png"))
        .ok()?
        .into_rgba8();
    let (width, height) = image.dimensions();
    Some(egui::IconData {
        rgba: image.into_raw(),
        width,
        height,
    })
}

async fn pick_folder() -> Option<String> {
    tokio::task::spawn_blocking(|| {
        rfd::FileDialog::new()
            .pick_folder()
            .map(|path| path.display().to_string())
    })
    .await
    .unwrap_or(None)
}

fn instance_base(
    dirs: Option<&directories::ProjectDirs>,
    configured: Option<String>,
) -> Result<std::path::PathBuf, String> {
    if let Some(configured) = configured {
        if !configured.trim().is_empty() {
            return Ok(std::path::PathBuf::from(configured));
        }
    }
    dirs.map(|d| d.data_dir().join("instances"))
        .ok_or_else(|| "The launcher data directory is unavailable".to_owned())
}

async fn prepare_launch_account(
    account: &Account,
) -> Result<minecraft::launch::LaunchAccount, String> {
    match account.kind {
        AccountKind::Offline => Ok(minecraft::launch::LaunchAccount::offline(&account.username)),
        AccountKind::Microsoft => {
            let mut tokens = microsoft::load_tokens(&account.id)?;
            if !tokens.is_fresh() {
                tokens =
                    microsoft::refresh_tokens(&tokens.client_id, &tokens.refresh_token).await?;
                microsoft::save_tokens(&account.id, &tokens)?;
            }
            let uuid = uuid::Uuid::parse_str(&account.uuid)
                .map_err(|error| format!("Account UUID is invalid: {error}"))?;
            Ok(minecraft::launch::LaunchAccount {
                username: account.username.clone(),
                uuid,
                access_token: Some(tokens.access_token),
            })
        }
    }
}

fn launch_game(
    report: minecraft::installer::InstallReport,
    instance: Instance,
    account: minecraft::launch::LaunchAccount,
    events: std::sync::mpsc::SyncSender<Event>,
) {
    let _ = events.send(Event::GameState(GameState::Starting));
    std::thread::spawn(move || {
        let launch = (|| -> Result<Child, String> {
            if !report.client.is_file() {
                return Err(format!(
                    "Minecraft client is missing at {}. Run Verify / repair.",
                    report.client.display()
                ));
            }
            let java = match instance
                .settings
                .java_path
                .as_deref()
                .map(str::trim)
                .filter(|path| !path.is_empty())
            {
                Some(path) => {
                    let path = std::path::PathBuf::from(path);
                    if !path.is_file() {
                        return Err(format!(
                            "The selected Java executable does not exist: {}",
                            path.display()
                        ));
                    }
                    match minecraft::java::version_of(&path) {
                        Some(major) if major >= report.java_major => path,
                        Some(major) => {
                            return Err(format!(
                                "Minecraft {} requires Java {} or newer, but {} reports Java {}.",
                                report.version,
                                report.java_major,
                                path.display(),
                                major
                            ))
                        }
                        None => {
                            return Err(format!(
                                "Could not determine the Java version of {}.",
                                path.display()
                            ))
                        }
                    }
                }
                None => minecraft::java::detect(report.java_major)?,
            };
            let metadata_path = match &report.metadata_path {
                Some(path) => path.clone(),
                None => report
                    .game_dir
                    .join("versions")
                    .join(&report.version)
                    .join(format!("{}.json", report.version)),
            };
            let metadata_bytes = std::fs::read(&metadata_path)
                .map_err(|e| format!("Read version metadata {}: {e}", metadata_path.display()))?;
            let metadata: serde_json::Value = serde_json::from_slice(&metadata_bytes)
                .map_err(|e| format!("Parse version metadata: {e}"))?;
            let logging = metadata.pointer("/logging/client");
            let logging_path = report.logging_config.clone();
            if let Some(total) = system::total_memory_mb() {
                if instance.settings.memory_max_mb as u64 > total {
                    return Err(format!(
                        "The maximum memory setting ({} MiB) is larger than this system's physical memory ({total} MiB).",
                        instance.settings.memory_max_mb
                    ));
                }
            }
            let game_dir = instance.effective_game_dir();
            std::fs::create_dir_all(&game_dir)
                .map_err(|error| format!("Create game folder {}: {error}", game_dir.display()))?;
            let launch_version = if report.launch_version.is_empty() {
                report.version.clone()
            } else {
                report.launch_version.clone()
            };
            let mut game_args = minecraft::launch::split_arguments(&instance.settings.game_args)?;
            if !instance.settings.server.trim().is_empty() {
                game_args.extend(minecraft::launch::join_server_args(
                    &instance.settings.server,
                    &instance.version,
                )?);
            }
            let spec = minecraft::LaunchSpec {
                java,
                account,
                game_dir,
                install_dir: report.game_dir.clone(),
                version: launch_version,
                assets_dir: report.game_dir.join("assets"),
                asset_index: report.asset_index.clone(),
                libraries: report.libraries.clone(),
                natives: report.natives.clone(),
                logging_path,
                logging_argument: logging
                    .and_then(|v| v["argument"].as_str())
                    .map(str::to_owned),
                memory_min_mb: instance.settings.memory_min_mb,
                memory_max_mb: instance.settings.memory_max_mb,
                jvm_args: minecraft::launch::split_arguments(&instance.settings.jvm_args)?,
                game_args,
                width: instance.settings.width,
                height: instance.settings.height,
                fullscreen: instance.settings.fullscreen,
            };
            minecraft::build_command(&spec, &metadata, &report.client)?
                .spawn()
                .map_err(|e| format!("Start Minecraft {}: {e}", report.version))
        })();
        let mut child = match launch {
            Ok(child) => child,
            Err(error) => {
                tracing::error!(%error, "Minecraft launch failed");
                let _ = events.send(Event::GameLog(format!("Launch failed: {error}")));
                let _ = events.send(Event::GameState(GameState::Crashed));
                return;
            }
        };
        let _ = events.send(Event::GameState(GameState::Running));
        if let Some(stdout) = child.stdout.take() {
            read_game_log(stdout, events.clone(), "stdout");
        }
        if let Some(stderr) = child.stderr.take() {
            read_game_log(stderr, events.clone(), "stderr");
        }
        match child.wait() {
            Ok(status) if status.success() => {
                let _ = events.send(Event::GameState(GameState::Exited));
            }
            Ok(status) => {
                let code = status
                    .code()
                    .map(|n| n.to_string())
                    .unwrap_or_else(|| "terminated by signal".into());
                let _ = events.send(Event::GameLog(format!(
                    "Minecraft exited with status {code}."
                )));
                let _ = events.send(Event::GameState(GameState::Crashed));
            }
            Err(error) => {
                let _ = events.send(Event::GameLog(format!(
                    "Could not wait for Minecraft process: {error}"
                )));
                let _ = events.send(Event::GameState(GameState::Crashed));
            }
        }
    });
}

fn read_game_log<R: std::io::Read + Send + 'static>(
    reader: R,
    events: std::sync::mpsc::SyncSender<Event>,
    stream: &'static str,
) {
    std::thread::spawn(move || {
        for line in BufReader::new(reader).lines() {
            match line {
                Ok(line) => {
                    let _ = events.try_send(Event::GameLog(line));
                }
                Err(error) => {
                    tracing::error!(%error, stream, "Could not read Minecraft output");
                    let _ = events.try_send(Event::GameLog(format!(
                        "Could not read Minecraft {stream}: {error}"
                    )));
                    break;
                }
            }
        }
    });
}

async fn load_image(source: ImageSource) -> Result<(u32, u32, Vec<u8>), String> {
    let bytes = match source {
        ImageSource::Path(path) => tokio::fs::read(&path)
            .await
            .map_err(|error| format!("Read {}: {error}", path.display()))?,
        ImageSource::Url(url) => {
            let parsed =
                reqwest::Url::parse(&url).map_err(|error| format!("Invalid image URL: {error}"))?;
            if parsed.scheme() != "https"
                || !matches!(
                    parsed.host_str().unwrap_or_default(),
                    "cdn.modrinth.com" | "cdn-raw.modrinth.com" | "textures.minecraft.net"
                )
            {
                return Err("Refusing to load an image from an unexpected host.".into());
            }
            let response = reqwest::Client::builder()
                .user_agent("CleopatraLauncher/0.1.0 (Minecraft Java launcher)")
                .build()
                .map_err(|error| format!("Create image client: {error}"))?
                .get(parsed)
                .send()
                .await
                .map_err(|error| format!("Fetch image: {error}"))?;
            if !response.status().is_success() {
                return Err(format!("Image request failed ({})", response.status()));
            }
            if response
                .content_length()
                .is_some_and(|size| size > 20 * 1024 * 1024)
            {
                return Err("Image is larger than the 20 MiB limit.".into());
            }
            let bytes = response
                .bytes()
                .await
                .map_err(|error| format!("Read image: {error}"))?;
            if bytes.len() > 20 * 1024 * 1024 {
                return Err("Image is larger than the 20 MiB limit.".into());
            }
            bytes.to_vec()
        }
    };
    tokio::task::spawn_blocking(move || {
        let image =
            image::load_from_memory(&bytes).map_err(|error| format!("Decode image: {error}"))?;
        let image = image.to_rgba8();
        let (width, height) = image.dimensions();
        Ok((width, height, image.into_raw()))
    })
    .await
    .map_err(|error| format!("Image decode task failed: {error}"))?
}
