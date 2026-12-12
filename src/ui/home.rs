use crate::accounts::{Account, AccountKind};
use crate::app::{App, Command, GameState, Page};
use crate::ui::theme;

pub(crate) fn home_page(app: &mut App, ui: &mut egui::Ui, busy: bool) {
    let accent = app.settings.accent_color();
    let Some(instance) = app.selected().cloned() else {
        ui.label("No instance selected.");
        ui.add_space(8.0);
        if ui.button("Open Instances").clicked() {
            app.page = Page::Instances;
        }
        if !app.instances_loaded {
            ui.label("Loading instances…");
        }
        game_log_section(app, ui);
        return;
    };

    ui.horizontal_wrapped(|ui| {
        if let Some(icon) = app.texture_id(&format!(
            "icon:{}:{}",
            instance.folder,
            instance
                .icon
                .as_ref()
                .map(|path| path.display().to_string())
                .unwrap_or_default()
        )) {
            ui.add(egui::Image::new((icon, egui::vec2(40.0, 40.0))));
        }
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new(&instance.name)
                    .size(15.0)
                    .strong()
                    .color(theme::text()),
            );
            ui.label(
                egui::RichText::new(format!(
                    "Minecraft {} · {} · {}",
                    instance.version,
                    instance.loader_label(),
                    instance.category_or_uncategorized()
                ))
                .color(theme::text_dim()),
            );
        });
    });
    ui.label(
        egui::RichText::new(instance.game_dir.display().to_string())
            .monospace()
            .size(12.0)
            .color(theme::text_faint()),
    );

    ui.add_space(16.0);
    let account = app
        .selected_account()
        .or_else(|| Account::offline(&app.settings.offline_username).ok());
    match &account {
        Some(account) => {
            ui.horizontal_wrapped(|ui| {
                ui.label("Account");
                ui.label(
                    egui::RichText::new(format!("{} · {}", account.username, account.label()))
                        .strong()
                        .color(if account.kind == AccountKind::Offline {
                            theme::WARNING
                        } else {
                            theme::SUCCESS
                        }),
                );
                if ui.button("Manage accounts").clicked() {
                    app.page = Page::Accounts;
                }
            });
        }
        None => {
            ui.label(
                egui::RichText::new("No account selected. Add an offline or Microsoft account.")
                    .color(theme::WARNING),
            );
            if ui.button("Open Accounts").clicked() {
                app.page = Page::Accounts;
            }
        }
    }
    if account
        .as_ref()
        .is_some_and(|account| account.kind == AccountKind::Offline)
    {
        ui.label(
            egui::RichText::new(
                "Offline accounts can only join offline-mode servers (online-mode=false). A LAN world opened by a signed-in host checks every guest, so Minecraft answers \"Invalid session (Try restarting your game and your launcher)\". The host has to allow offline players — two common ways:",
            )
            .size(12.0)
            .color(theme::text_dim()),
        );
        ui.horizontal_wrapped(|ui| {
            if ui.link("e4all (host mod)").clicked() {
                let _ = app.commands.send(Command::OpenUrl(
                    "https://modrinth.com/mod/e4all".to_owned(),
                ));
            }
            if ui.link("Lan Server Properties (host mod)").clicked() {
                let _ = app.commands.send(Command::OpenUrl(
                    "https://modrinth.com/mod/lan-server-properties".to_owned(),
                ));
            }
        });
        ui.label(
            egui::RichText::new(
                "Both go on the host's client; the host toggles online-mode off when opening the world to LAN. Or sign in with a Microsoft account that owns Java Edition.",
            )
            .size(12.0)
            .color(theme::text_faint()),
        );
    }

    ui.add_space(16.0);
    if let Some(report) = instance.installed.clone() {
        let can_launch = account.is_some()
            && !matches!(app.game_state, GameState::Starting | GameState::Running);
        ui.horizontal_wrapped(|ui| {
            let play =
                egui::Button::new(egui::RichText::new("PLAY").strong().color(if can_launch {
                    theme::bg()
                } else {
                    theme::text_faint()
                }))
                .fill(if can_launch { accent } else { theme::surface() })
                .corner_radius(egui::CornerRadius::same(4));
            if ui.add_enabled(can_launch, play).clicked() {
                if let Some(account) = account.clone() {
                    app.error = None;
                    app.notice = None;
                    app.game_state = GameState::Starting;
                    if app
                        .commands
                        .send(Command::LaunchGame {
                            report: Box::new(report.clone()),
                            instance: instance.clone(),
                            account,
                        })
                        .is_err()
                    {
                        app.game_state = GameState::Crashed;
                        app.error = Some("Could not queue game launch.".into());
                    }
                }
            }
            if ui
                .add_enabled(!busy, egui::Button::new("Verify / repair"))
                .on_hover_text("Re-check every installed file and download what is missing")
                .clicked()
            {
                app.start_install(&instance);
            }
            if ui.button("Instance settings").clicked() {
                app.page = Page::Instances;
                app.instance_tab = crate::app::InstanceTab::Settings;
            }
        });
        ui.label(
            egui::RichText::new(format!(
                "{} files verified at last install · Java {}",
                report.processed_files, report.java_major
            ))
            .size(12.0)
            .color(theme::text_faint()),
        );
    } else if ui
        .add_enabled(account.is_some() && !busy, egui::Button::new("Install"))
        .clicked()
    {
        app.start_install(&instance);
    } else {
        ui.label("This instance has no installed files yet.");
    }

    if app.installing.as_deref() == Some(instance.folder.as_str()) {
        if let Some((done, total, path)) = &app.install_progress {
            ui.add_space(12.0);
            ui.add(
                egui::ProgressBar::new(if *total == 0 {
                    0.0
                } else {
                    *done as f32 / *total as f32
                })
                .fill(accent)
                .show_percentage(),
            );
            ui.label(format!("Installing {done}/{total}: {path}"));
        }
    }

    ui.add_space(16.0);
    ui.separator();
    ui.label(egui::RichText::new("Launch settings").size(15.0).strong());
    let settings = &instance.settings;
    ui.label(format!(
        "Memory {}–{} MiB · {}",
        settings.memory_min_mb,
        settings.memory_max_mb,
        if settings.fullscreen {
            "fullscreen".to_owned()
        } else if settings.width > 0 {
            format!("{}×{}", settings.width, settings.height)
        } else {
            "default window".to_owned()
        }
    ));
    if !settings.server.trim().is_empty() {
        ui.label(format!("Joins {} on launch", settings.server.trim()));
    }
    if !settings.jvm_args.trim().is_empty() {
        ui.label(
            egui::RichText::new(&settings.jvm_args)
                .monospace()
                .size(12.0)
                .color(theme::text_faint()),
        );
    }
    game_log_section(app, ui);
}

fn game_log_section(app: &mut App, ui: &mut egui::Ui) {
    if app.game_logs.is_empty() {
        return;
    }
    ui.add_space(12.0);
    ui.label(egui::RichText::new("Game log").strong());
    egui::ScrollArea::vertical()
        .max_height(240.0)
        .stick_to_bottom(true)
        .show(ui, |ui| {
            for line in &app.game_logs {
                ui.label(egui::RichText::new(line).monospace().size(12.0));
            }
        });
}
