use crate::app::{App, Command};
use crate::storage::Settings;
use crate::ui::theme;

pub(crate) fn downloads_page(app: &mut App, ui: &mut egui::Ui) {
    let accent = app.settings.accent_color();
    if let Some((folder, done, total, path)) = &app.content_progress {
        ui.label(
            egui::RichText::new(format!("Content installation in {folder}"))
                .size(15.0)
                .strong(),
        );
        ui.add(
            egui::ProgressBar::new(if *total == 0 {
                0.0
            } else {
                *done as f32 / *total as f32
            })
            .fill(accent)
            .show_percentage(),
        );
        ui.label(format!("{done}/{total}: {path}"));
        return;
    }
    if let Some((done, total, path)) = &app.install_progress {
        ui.label(
            egui::RichText::new("Minecraft installation")
                .size(15.0)
                .strong(),
        );
        ui.add(
            egui::ProgressBar::new(if *total == 0 {
                0.0
            } else {
                *done as f32 / *total as f32
            })
            .fill(accent)
            .show_percentage(),
        );
        ui.label(format!("{done}/{total}: {path}"));
        return;
    }
    ui.label("No active downloads.");
    ui.label(
        egui::RichText::new(
            "Mod, resource-pack and shader downloads run in the background; this page shows their live progress.",
        )
        .size(12.0)
        .color(theme::text_dim()),
    );
}

fn accent_swatches(app: &mut App, ui: &mut egui::Ui) {
    let current = app.settings.accent_color();
    for (name, color) in theme::ACCENT_PRESETS {
        let (rect, response) = ui.allocate_exact_size(egui::vec2(20.0, 20.0), egui::Sense::click());
        let stroke = if current == *color {
            egui::Stroke::new(2.0_f32, theme::text())
        } else if response.hovered() {
            egui::Stroke::new(1.0_f32, theme::text_dim())
        } else {
            egui::Stroke::new(1.0_f32, theme::border())
        };
        ui.painter()
            .rect(rect, 4.0, *color, stroke, egui::StrokeKind::Inside);
        if response.on_hover_text(*name).clicked() {
            app.settings.accent_hex =
                format!("#{:02X}{:02X}{:02X}", color.r(), color.g(), color.b());
            app.accent_edit = app.settings.accent_hex.clone();
            app.persist();
        }
        ui.add_space(2.0);
    }
}

pub(crate) fn settings_page(app: &mut App, ui: &mut egui::Ui, busy: bool) {
    ui.label(egui::RichText::new("Appearance").size(15.0).strong());
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        ui.label("Theme");
        let mut dark = app.settings.dark_mode;
        if ui.selectable_label(dark, "Dark").clicked() && !dark {
            dark = true;
        }
        if ui.selectable_label(!dark, "Light").clicked() && dark {
            dark = false;
        }
        if dark != app.settings.dark_mode {
            app.settings.dark_mode = dark;
            crate::ui::theme::set_dark(dark);
            app.persist();
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("UI scale");
        let old = app.settings.ui_scale;
        ui.add(egui::Slider::new(&mut app.settings.ui_scale, 0.8..=2.0).step_by(0.1));
        if old != app.settings.ui_scale {
            app.persist();
        }
    });
    ui.horizontal(|ui| {
        ui.label("Accent color");
        accent_swatches(app, ui);
        if ui.text_edit_singleline(&mut app.accent_edit).changed()
            && Settings::parse_color(&app.accent_edit).is_some()
        {
            app.settings.accent_hex = app.accent_edit.clone();
            app.persist();
        }
        if Settings::parse_color(&app.accent_edit).is_none() {
            ui.colored_label(theme::ERROR, "Use #RRGGBB");
        } else {
            ui.label("#RRGGBB");
        }
    });
    if ui
        .checkbox(&mut app.settings.animations, "Enable animations")
        .changed()
    {
        app.persist();
    }
    if ui
        .checkbox(&mut app.settings.translucent, "Translucent window")
        .changed()
    {
        app.persist();
    }
    if ui
        .checkbox(
            &mut app.settings.sidebar_collapsed,
            "Collapse sidebar to icons",
        )
        .changed()
    {
        app.persist();
    }
    ui.label(
        egui::RichText::new(
            "Lets the desktop show through the window. Blur depends on your compositor (KDE/GNOME blur effects); the launcher cannot force it.",
        )
        .size(12.0)
        .color(theme::text_dim()),
    );

    ui.add_space(16.0);
    ui.separator();
    ui.add_space(8.0);
    ui.label(
        egui::RichText::new("Default launch settings")
            .size(15.0)
            .strong(),
    );
    ui.label(
        egui::RichText::new(
            "New instances copy these memory limits. Each instance can still override them.",
        )
        .size(12.0)
        .color(theme::text_dim()),
    );
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.label("Minimum memory");
        changed |= ui
            .add(
                egui::DragValue::new(&mut app.settings.default_memory_min_mb)
                    .range(256..=65_536)
                    .speed(64)
                    .suffix(" MiB"),
            )
            .changed();
        ui.label("Maximum memory");
        changed |= ui
            .add(
                egui::DragValue::new(&mut app.settings.default_memory_max_mb)
                    .range(256..=65_536)
                    .speed(64)
                    .suffix(" MiB"),
            )
            .changed();
    });
    if app.settings.default_memory_min_mb > app.settings.default_memory_max_mb {
        app.settings.default_memory_max_mb = app.settings.default_memory_min_mb;
        changed = true;
    }
    if let Some(total) = app.total_memory_mb {
        ui.label(
            egui::RichText::new(format!("This system has about {total} MiB of memory."))
                .size(12.0)
                .color(theme::text_faint()),
        );
    }
    if changed {
        app.persist();
    }

    ui.add_space(16.0);
    ui.separator();
    ui.add_space(8.0);
    ui.label(egui::RichText::new("Microsoft sign-in").size(15.0).strong());
    ui.horizontal_wrapped(|ui| {
        ui.label("Application (client) ID");
        ui.add(
            egui::TextEdit::singleline(&mut app.client_id_edit)
                .hint_text("Registered public client UUID")
                .desired_width(330.0),
        );
        if ui.button("Save").clicked() {
            app.settings.microsoft_client_id = app.client_id_edit.trim().to_owned();
            app.persist();
            app.notice = Some("Microsoft application ID saved.".into());
        }
    });
    ui.label(
        egui::RichText::new(
            "Required before adding a Microsoft account. See Accounts and docs/requirements.md.",
        )
        .size(12.0)
        .color(theme::text_faint()),
    );

    ui.add_space(16.0);
    ui.separator();
    ui.add_space(8.0);
    ui.label(egui::RichText::new("Java runtimes").size(15.0).strong());
    if !app.java_requested {
        app.java_requested = true;
        let _ = app.commands.send(Command::LoadJavaRuntimes);
    }
    if !app.java_runtimes_loaded {
        ui.label("Detecting installed Java runtimes…");
    } else {
        if let Some(error) = &app.java_runtimes_error {
            ui.colored_label(theme::ERROR, error);
        }
        if app.java_runtimes.is_empty() {
            ui.label(
                "No Java runtime was found in JAVA_HOME, PATH, ~/.jdks or the platform JDK folders.",
            );
        }
        for runtime in &app.java_runtimes {
            ui.label(
                egui::RichText::new(format!(
                    "Java {} · {}",
                    runtime.major,
                    runtime.path.display()
                ))
                .monospace()
                .size(12.0),
            );
        }
    }
    if ui.button("Refresh Java detection").clicked() {
        app.java_runtimes_loaded = false;
        app.java_runtimes_error = None;
        let _ = app.commands.send(Command::LoadJavaRuntimes);
    }

    ui.add_space(16.0);
    ui.separator();
    ui.add_space(8.0);
    ui.label(
        egui::RichText::new("Instances and downloads")
            .size(15.0)
            .strong(),
    );
    ui.label(
        egui::RichText::new(
            "New instances are created in this folder. Imported instances keep their own folders.",
        )
        .color(theme::text_dim()),
    );
    ui.horizontal_wrapped(|ui| {
        ui.add(
            egui::Label::new(
                app.settings
                    .game_directory
                    .as_deref()
                    .unwrap_or("Default launcher data folder"),
            )
            .wrap(),
        );
        if ui
            .add_enabled(!busy, egui::Button::new("Choose folder"))
            .clicked()
            && app.commands.send(Command::PickGameDirectory).is_err()
        {
            app.error = Some("Could not queue the folder picker.".into());
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("Download concurrency");
        let old = app.settings.download_concurrency;
        ui.add(egui::Slider::new(
            &mut app.settings.download_concurrency,
            1..=16,
        ));
        if old != app.settings.download_concurrency {
            app.persist();
        }
    });

    ui.add_space(16.0);
    ui.separator();
    ui.label(egui::RichText::new("Advanced").size(15.0).strong());
    if ui.button("Open log folder").clicked() && app.commands.send(Command::OpenLogs).is_err() {
        app.error = Some("Could not queue opening the log folder.".into());
    }
    if !app.accounts_loaded {
        ui.label("Loading accounts…");
    }
    if !app.loaded {
        ui.label("Loading settings…");
    }
}
