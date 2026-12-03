use crate::app::{App, Command, InstanceTab};
use crate::instances::{
    folder_for, validate_category, validate_name, Instance, InstanceSettings, Loader, LoaderKind,
};
use crate::ui::theme;
use std::collections::BTreeMap;

pub(crate) fn instances_page(app: &mut App, ui: &mut egui::Ui, busy: bool) {
    create_form(app, ui, busy);
    ui.add_space(16.0);
    ui.separator();
    ui.add_space(8.0);
    import_form(app, ui, busy);
    ui.add_space(16.0);
    ui.separator();
    ui.add_space(8.0);
    instance_list(app, ui, busy);
    delete_confirmation(app, ui, busy);
    ui.add_space(16.0);
    ui.separator();
    ui.add_space(8.0);
    instance_detail(app, ui, busy);
}

fn create_form(app: &mut App, ui: &mut egui::Ui, busy: bool) {
    ui.label(egui::RichText::new("New instance").size(15.0).strong());
    ui.add_space(8.0);
    app.maybe_load_loader_versions();
    let mut name_error = None;
    ui.horizontal_wrapped(|ui| {
        ui.label("Name");
        ui.add(
            egui::TextEdit::singleline(&mut app.new_instance_name)
                .hint_text("Vanilla 1.20.4")
                .desired_width(180.0),
        );
        ui.label("Category");
        ui.add(
            egui::TextEdit::singleline(&mut app.new_category)
                .hint_text("Optional")
                .desired_width(140.0),
        );
        let trimmed = app.new_instance_name.trim();
        if !trimmed.is_empty() {
            if let Err(error) = validate_name(trimmed) {
                name_error = Some(error);
            } else if app
                .instances
                .iter()
                .any(|instance| instance.folder == folder_for(trimmed))
            {
                name_error = Some("An instance already uses this name.".into());
            }
        }
        if let Err(error) = validate_category(app.new_category.trim()) {
            name_error = Some(error);
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("Version");
        egui::ComboBox::from_id_salt("new-instance-version")
            .selected_text(if app.new_instance_version.is_empty() {
                "Loading…".to_owned()
            } else {
                app.new_instance_version.clone()
            })
            .show_ui(ui, |ui| {
                for version in &app.versions {
                    ui.selectable_value(
                        &mut app.new_instance_version,
                        version.id.clone(),
                        &version.id,
                    );
                }
            });
        ui.label("Loader");
        egui::ComboBox::from_id_salt("new-instance-loader")
            .selected_text(app.new_loader_kind.label())
            .show_ui(ui, |ui| {
                for kind in LoaderKind::ALL {
                    ui.selectable_value(&mut app.new_loader_kind, kind, kind.label());
                }
            });
        if matches!(
            app.new_loader_kind,
            LoaderKind::Fabric | LoaderKind::Quilt | LoaderKind::Forge | LoaderKind::NeoForge
        ) {
            ui.label("Loader version");
            if app.loader_versions_loading {
                ui.label("Loading…");
            } else if app.loader_versions.is_empty() {
                ui.label("Unavailable");
            } else {
                egui::ComboBox::from_id_salt("new-loader-version")
                    .selected_text(if app.new_loader_version.is_empty() {
                        "Select…"
                    } else {
                        app.new_loader_version.as_str()
                    })
                    .show_ui(ui, |ui| {
                        for version in &app.loader_versions {
                            ui.selectable_value(
                                &mut app.new_loader_version,
                                version.clone(),
                                version,
                            );
                        }
                    });
            }
        }
    });
    let supported_loader = matches!(
        app.new_loader_kind,
        LoaderKind::Vanilla | LoaderKind::Fabric | LoaderKind::Quilt
    );
    if let Some(error) = &app.loader_versions_error {
        ui.label(egui::RichText::new(error).color(theme::ERROR));
    }
    if let Some(error) = name_error {
        ui.label(egui::RichText::new(error).color(theme::WARNING));
    }
    let can_create = supported_loader
        && !app.new_instance_name.trim().is_empty()
        && !app.new_instance_version.is_empty()
        && app.instances_loaded
        && !app.versions_load_failed
        && (app.new_loader_kind == LoaderKind::Vanilla || !app.new_loader_version.is_empty())
        && name_error_is_none(app);
    if ui
        .add_enabled(can_create && !busy, egui::Button::new("Create"))
        .clicked()
    {
        let version = app
            .versions
            .iter()
            .find(|version| version.id == app.new_instance_version)
            .cloned();
        match version {
            Some(version) => {
                let settings = InstanceSettings {
                    memory_min_mb: app.settings.default_memory_min_mb,
                    memory_max_mb: app.settings.default_memory_max_mb,
                    ..InstanceSettings::default()
                };
                if app
                    .commands
                    .send(Command::CreateInstance {
                        name: app.new_instance_name.trim().to_owned(),
                        version,
                        loader: Loader {
                            kind: app.new_loader_kind,
                            version: if app.new_loader_kind == LoaderKind::Vanilla {
                                String::new()
                            } else {
                                app.new_loader_version.clone()
                            },
                        },
                        category: app.new_category.trim().to_owned(),
                        settings,
                        base_dir: app.settings.game_directory.clone(),
                    })
                    .is_err()
                {
                    app.error = Some("Could not queue instance creation.".into());
                } else {
                    app.error = None;
                }
            }
            None => {
                app.error =
                    Some("The selected Minecraft version is no longer in the version list.".into());
            }
        }
    }
    if app.versions_load_failed {
        ui.horizontal_wrapped(|ui| {
            ui.label("Could not load Mojang's version list.");
            if ui.button("Retry").clicked() {
                app.versions_load_failed = false;
                app.error = None;
                if app.commands.send(Command::LoadVersions).is_err() {
                    app.error = Some("Could not queue version list request.".into());
                }
            }
        });
    }
}

fn name_error_is_none(app: &App) -> bool {
    let trimmed = app.new_instance_name.trim();
    validate_name(trimmed).is_ok()
        && validate_category(app.new_category.trim()).is_ok()
        && !app
            .instances
            .iter()
            .any(|instance| instance.folder == folder_for(trimmed))
}

fn import_form(app: &mut App, ui: &mut egui::Ui, busy: bool) {
    ui.label(
        egui::RichText::new("Import existing installation")
            .size(15.0)
            .strong(),
    );
    ui.label(
        egui::RichText::new(
            "Select a game folder that already contains a Minecraft version. Files are reused, not copied.",
        )
        .size(12.0)
        .color(theme::text_dim()),
    );
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(!busy, egui::Button::new("Choose folder"))
            .clicked()
            && app.commands.send(Command::PickImportFolder).is_err()
        {
            app.error = Some("Could not queue the import folder picker.".into());
        }
        ui.add(
            egui::Label::new(
                app.import_path
                    .as_ref()
                    .map(|path| path.display().to_string())
                    .unwrap_or_else(|| "No folder selected".into()),
            )
            .wrap(),
        );
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("Name");
        ui.add(
            egui::TextEdit::singleline(&mut app.import_name)
                .desired_width(180.0)
                .hint_text("Imported instance"),
        );
        ui.label("Folder");
        ui.add(
            egui::TextEdit::singleline(&mut app.import_category)
                .desired_width(140.0)
                .hint_text("Optional"),
        );
        let name_ok = validate_name(app.import_name.trim()).is_ok()
            && validate_category(app.import_category.trim()).is_ok()
            && !app
                .instances
                .iter()
                .any(|instance| instance.folder == folder_for(app.import_name.trim()));
        if ui
            .add_enabled(
                app.import_path.is_some() && name_ok && !app.versions.is_empty() && !busy,
                egui::Button::new("Import"),
            )
            .clicked()
        {
            if let Some(path) = app.import_path.clone() {
                if app
                    .commands
                    .send(Command::ImportInstance {
                        name: app.import_name.trim().to_owned(),
                        path,
                        category: app.import_category.trim().to_owned(),
                        settings: InstanceSettings {
                            memory_min_mb: app.settings.default_memory_min_mb,
                            memory_max_mb: app.settings.default_memory_max_mb,
                            ..InstanceSettings::default()
                        },
                        versions: app.versions.clone(),
                    })
                    .is_err()
                {
                    app.error = Some("Could not queue the instance import.".into());
                }
            }
        }
    });
}

fn instance_list(app: &mut App, ui: &mut egui::Ui, busy: bool) {
    ui.label(
        egui::RichText::new(format!("Instances ({})", app.instances.len()))
            .size(15.0)
            .strong(),
    );
    ui.horizontal_wrapped(|ui| {
        ui.label("Sort by");
        egui::ComboBox::from_id_salt("instance-sort")
            .selected_text(match app.instance_sort {
                1 => "Version",
                2 => "Installed first",
                3 => "Loader",
                4 => "Category",
                _ => "Name",
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut app.instance_sort, 0, "Name");
                ui.selectable_value(&mut app.instance_sort, 1, "Version");
                ui.selectable_value(&mut app.instance_sort, 2, "Installed first");
                ui.selectable_value(&mut app.instance_sort, 3, "Loader");
                ui.selectable_value(&mut app.instance_sort, 4, "Category");
            });
    });
    if app.instances.is_empty() {
        ui.label(if app.instances_loaded {
            "No instances yet. Create or import one above."
        } else {
            "Loading instances…"
        });
        return;
    }
    let mut sorted: Vec<Instance> = app.instances.clone();
    match app.instance_sort {
        1 => sorted.sort_by_key(|i| i.version.clone()),
        2 => sorted.sort_by_key(|i| !i.installed.is_some()),
        3 => sorted.sort_by_key(|i| i.loader_label()),
        4 => sorted.sort_by_key(|i| i.category.clone()),
        _ => sorted.sort_by_key(|i| i.name.to_lowercase()),
    }
    let mut groups: BTreeMap<String, Vec<Instance>> = BTreeMap::new();
    for instance in &sorted {
        groups
            .entry(instance.category_or_uncategorized().to_owned())
            .or_default()
            .push(instance.clone());
    }
    let selected = app.selected_instance.clone();
    let mut select = None;
    let mut open_folder = None;
    let mut ask_delete = None;
    for (category, instances) in groups {
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(category.to_uppercase())
                .size(12.0)
                .color(theme::text_faint())
                .extra_letter_spacing(0.8),
        );
        for instance in instances {
            let is_selected = selected.as_deref() == Some(instance.folder.as_str());
            ui.horizontal(|ui| {
                if let Some(icon) = instance.icon.as_ref().and_then(|icon| {
                    app.texture_id(&format!("icon:{}:{}", instance.folder, icon.display()))
                }) {
                    ui.add(egui::Image::new((icon, egui::vec2(24.0, 24.0))));
                }
                if ui
                    .selectable_label(is_selected, egui::RichText::new(&instance.name).strong())
                    .clicked()
                {
                    select = Some(instance.folder.clone());
                }
                ui.label(
                    egui::RichText::new(format!(
                        "{} · {}",
                        instance.version,
                        instance.loader_label()
                    ))
                    .color(theme::text_dim()),
                );
                if instance.installed.is_some() {
                    ui.label(egui::RichText::new("Installed").color(theme::SUCCESS));
                } else {
                    ui.label(egui::RichText::new("Not installed").color(theme::text_faint()));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add_enabled(!busy, egui::Button::new("Delete")).clicked() {
                        ask_delete = Some(instance.folder.clone());
                    }
                    if ui
                        .add_enabled(instance.game_dir.is_dir(), egui::Button::new("Open folder"))
                        .clicked()
                    {
                        open_folder = Some(instance.game_dir.clone());
                    }
                });
            });
            ui.separator();
        }
    }
    if let Some(folder) = open_folder {
        if app
            .commands
            .send(Command::OpenInstanceFolder(folder))
            .is_err()
        {
            app.error = Some("Could not queue opening the instance folder.".into());
        }
    }
    if let Some(folder) = ask_delete {
        app.pending_delete = Some(folder);
        app.delete_files = false;
    }
    if let Some(folder) = select {
        app.select(folder);
    }
}

fn delete_confirmation(app: &mut App, ui: &mut egui::Ui, busy: bool) {
    let Some(folder) = app.pending_delete.clone() else {
        return;
    };
    let Some(instance) = app
        .instances
        .iter()
        .find(|instance| instance.folder == folder)
        .cloned()
    else {
        app.pending_delete = None;
        return;
    };
    ui.add_space(8.0);
    ui.label(
        egui::RichText::new(format!("Remove {}?", instance.name))
            .strong()
            .color(theme::WARNING),
    );
    if app.installing.as_deref() == Some(instance.folder.as_str()) {
        ui.label("Wait for the installation to finish before removing this instance.");
    }
    ui.checkbox(
        &mut app.delete_files,
        "Also delete the instance folder and all game files",
    );
    if !app.delete_files {
        ui.label(
            egui::RichText::new(format!(
                "Game files stay in {}",
                instance.game_dir.display()
            ))
            .size(12.0)
            .color(theme::text_dim()),
        );
    }
    ui.horizontal(|ui| {
        if ui
            .add_enabled(!busy, egui::Button::new("Remove instance"))
            .clicked()
        {
            if app
                .commands
                .send(Command::DeleteInstance {
                    instance: instance.clone(),
                    remove_files: app.delete_files,
                    base_dir: app.settings.game_directory.clone(),
                })
                .is_err()
            {
                app.error = Some("Could not queue instance removal.".into());
            } else {
                app.error = None;
            }
        }
        if ui.button("Cancel").clicked() {
            app.pending_delete = None;
        }
    });
}

fn instance_detail(app: &mut App, ui: &mut egui::Ui, busy: bool) {
    let Some(instance) = app.selected().cloned() else {
        return;
    };
    ui.horizontal_wrapped(|ui| {
        if let Some(icon) = instance.icon.as_ref().and_then(|icon| {
            app.texture_id(&format!("icon:{}:{}", instance.folder, icon.display()))
        }) {
            ui.add(egui::Image::new((icon, egui::vec2(36.0, 36.0))));
        }
        ui.label(egui::RichText::new(&instance.name).size(15.0).strong());
        ui.label(
            egui::RichText::new(format!(
                "{} · {}",
                instance.version,
                instance.loader_label()
            ))
            .color(theme::text_dim()),
        );
    });
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(&mut app.instance_tab, InstanceTab::Overview, "Overview");
        ui.selectable_value(&mut app.instance_tab, InstanceTab::Mods, "Mods");
        ui.selectable_value(
            &mut app.instance_tab,
            InstanceTab::ResourcePacks,
            "Resource Packs",
        );
        ui.selectable_value(&mut app.instance_tab, InstanceTab::Shaders, "Shaders");
        ui.selectable_value(&mut app.instance_tab, InstanceTab::Settings, "Settings");
        ui.selectable_value(&mut app.instance_tab, InstanceTab::Files, "Game Files");
    });
    ui.separator();
    ui.add_space(8.0);
    match app.instance_tab {
        InstanceTab::Overview => overview(app, ui, &instance, busy),
        InstanceTab::Settings => launch_settings(app, ui, &instance, busy),
        InstanceTab::Files => game_files(app, ui, &instance),
        InstanceTab::Mods => {
            crate::ui::modrinth::content_manager(app, ui, crate::mods::ContentType::Mod, true)
        }
        InstanceTab::ResourcePacks => crate::ui::modrinth::content_manager(
            app,
            ui,
            crate::mods::ContentType::ResourcePack,
            true,
        ),
        InstanceTab::Shaders => {
            crate::ui::modrinth::content_manager(app, ui, crate::mods::ContentType::Shader, true)
        }
    }
}

fn overview(app: &mut App, ui: &mut egui::Ui, instance: &Instance, busy: bool) {
    ui.label(format!(
        "{} · {} · {}",
        instance.version,
        instance.loader_label(),
        instance.category_or_uncategorized()
    ));
    ui.label(
        egui::RichText::new(instance.game_dir.display().to_string())
            .monospace()
            .size(12.0)
            .color(theme::text_faint()),
    );
    if let Some(report) = &instance.installed {
        ui.label(
            egui::RichText::new(format!(
                "{} files verified · Java {} required",
                report.processed_files, report.java_major
            ))
            .color(theme::SUCCESS),
        );
    } else {
        ui.label(egui::RichText::new("Not installed").color(theme::text_faint()));
    }
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(!busy, egui::Button::new("Install / repair"))
            .clicked()
        {
            app.start_install(instance);
        }
        if ui
            .add_enabled(instance.game_dir.is_dir(), egui::Button::new("Open folder"))
            .clicked()
            && app
                .commands
                .send(Command::OpenInstanceFolder(instance.game_dir.clone()))
                .is_err()
        {
            app.error = Some("Could not queue opening the instance folder.".into());
        }
        if ui.button("Choose icon").clicked()
            && app.commands.send(Command::PickInstanceIcon).is_err()
        {
            app.error = Some("Could not queue the icon picker.".into());
        }
        if ui.button("Duplicate").clicked() {
            app.duplicate_target = Some(instance.folder.clone());
            app.duplicate_name = format!("{} copy", instance.name);
        }
        if ui.button("Delete").clicked() {
            app.pending_delete = Some(instance.folder.clone());
            app.delete_files = false;
        }
    });

    ui.add_space(12.0);
    ui.separator();
    ui.label(egui::RichText::new("Name and folder").size(15.0).strong());
    if app.rename_target.as_deref() == Some(instance.folder.as_str()) {
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut app.rename_name).desired_width(220.0));
            let valid = validate_name(app.rename_name.trim()).is_ok()
                && !app.instances.iter().any(|other| {
                    other.folder != instance.folder && other.name == app.rename_name.trim()
                });
            if ui
                .add_enabled(valid, egui::Button::new("Save name"))
                .clicked()
            {
                if let Some(target) = app
                    .instances
                    .iter_mut()
                    .find(|other| other.folder == instance.folder)
                {
                    match crate::instances::rename(target, app.rename_name.trim()) {
                        Ok(()) => {
                            app.persist_instances();
                            app.rename_target = None;
                            app.notice = Some("Instance renamed.".into());
                        }
                        Err(error) => app.error = Some(error),
                    }
                }
            }
            if ui.button("Cancel").clicked() {
                app.rename_target = None;
            }
        });
    } else {
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("Display name: {}", instance.name));
            if ui.button("Rename").clicked() {
                app.rename_target = Some(instance.folder.clone());
                app.rename_name = instance.name.clone();
            }
        });
    }
    if app.category_edit_for.as_deref() == Some(instance.folder.as_str()) {
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut app.category_edit).desired_width(220.0));
            let valid = validate_category(app.category_edit.trim()).is_ok();
            if ui
                .add_enabled(valid, egui::Button::new("Save folder"))
                .clicked()
            {
                if let Some(target) = app
                    .instances
                    .iter_mut()
                    .find(|other| other.folder == instance.folder)
                {
                    target.category = app.category_edit.trim().to_owned();
                    app.category_edit_for = None;
                    app.persist_instances();
                    app.notice = Some("Folder updated.".into());
                }
            }
            if ui.button("Cancel").clicked() {
                app.category_edit_for = None;
            }
        });
    } else {
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("Folder: {}", instance.category_or_uncategorized()));
            if ui.button("Change folder").clicked() {
                app.category_edit_for = Some(instance.folder.clone());
                app.category_edit = instance.category.clone();
            }
        });
    }
    if app.duplicate_target.as_deref() == Some(instance.folder.as_str()) {
        ui.add_space(8.0);
        ui.separator();
        ui.label(
            egui::RichText::new("Duplicate instance")
                .size(15.0)
                .strong(),
        );
        ui.label(
            egui::RichText::new(
                "The duplicate gets the same version, loader and launch settings but a fresh game folder.",
            )
            .size(12.0)
            .color(theme::text_dim()),
        );
        ui.horizontal_wrapped(|ui| {
            ui.add(egui::TextEdit::singleline(&mut app.duplicate_name).desired_width(220.0));
            let valid = validate_name(app.duplicate_name.trim()).is_ok()
                && !app
                    .instances
                    .iter()
                    .any(|other| other.folder == folder_for(app.duplicate_name.trim()));
            if ui
                .add_enabled(valid, egui::Button::new("Duplicate"))
                .clicked()
            {
                if app
                    .commands
                    .send(Command::DuplicateInstance {
                        instance: instance.clone(),
                        name: app.duplicate_name.trim().to_owned(),
                        existing_folders: app
                            .instances
                            .iter()
                            .map(|item| item.folder.clone())
                            .collect(),
                        base_dir: app.settings.game_directory.clone(),
                    })
                    .is_err()
                {
                    app.error = Some("Could not queue instance duplication.".into());
                } else {
                    app.duplicate_target = None;
                }
            }
            if ui.button("Cancel").clicked() {
                app.duplicate_target = None;
            }
        });
    }
}

fn launch_settings(app: &mut App, ui: &mut egui::Ui, instance: &Instance, busy: bool) {
    if !app.java_requested {
        app.java_requested = true;
        let _ = app.commands.send(Command::LoadJavaRuntimes);
    }
    let mut draft = match &app.instance_settings_draft {
        Some((folder, settings)) if folder == &instance.folder => settings.clone(),
        _ => instance.settings.clone(),
    };
    ui.label(egui::RichText::new("Memory").size(15.0).strong());
    if let Some(total) = app.total_memory_mb {
        ui.label(
            egui::RichText::new(format!("System memory: about {total} MiB"))
                .size(12.0)
                .color(theme::text_faint()),
        );
    }
    ui.horizontal_wrapped(|ui| {
        ui.label("Minimum");
        ui.add(
            egui::DragValue::new(&mut draft.memory_min_mb)
                .range(256..=65_536)
                .speed(64)
                .suffix(" MiB"),
        );
        ui.label("Maximum");
        ui.add(
            egui::DragValue::new(&mut draft.memory_max_mb)
                .range(256..=65_536)
                .speed(64)
                .suffix(" MiB"),
        );
    });
    ui.label(
        egui::RichText::new(
            "Leave the minimum lower than the maximum. Values above the system's physical memory are rejected by the game.",
        )
        .size(12.0)
        .color(theme::text_dim()),
    );

    ui.add_space(12.0);
    ui.label(egui::RichText::new("Java").size(15.0).strong());
    ui.horizontal_wrapped(|ui| {
        ui.label("Runtime");
        egui::ComboBox::from_id_salt("instance-java")
            .selected_text(
                draft
                    .java_path
                    .as_deref()
                    .unwrap_or("Automatic (recommended)"),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut draft.java_path, None, "Automatic (recommended)");
                for runtime in &app.java_runtimes {
                    let label = format!("Java {} · {}", runtime.major, runtime.path.display());
                    ui.selectable_value(
                        &mut draft.java_path,
                        Some(runtime.path.display().to_string()),
                        label,
                    );
                }
            });
    });
    if let Some(required) = instance.installed.as_ref().map(|report| report.java_major) {
        if let Some(path) = draft.java_path.as_deref() {
            if let Some(runtime) = app
                .java_runtimes
                .iter()
                .find(|runtime| runtime.path.display().to_string() == path)
            {
                if runtime.major < required {
                    ui.label(
                        egui::RichText::new(format!(
                            "This Java {} is older than the Java {required} required by Minecraft {}.",
                            runtime.major, instance.version
                        ))
                        .size(12.0)
                        .color(theme::ERROR),
                    );
                }
            }
        }
    }
    if !app.java_runtimes_loaded {
        ui.label(
            egui::RichText::new("Detecting Java runtimes…")
                .size(12.0)
                .color(theme::text_faint()),
        );
    } else if app.java_runtimes_error.is_some() {
        ui.label(
            egui::RichText::new("Java detection is unavailable.")
                .size(12.0)
                .color(theme::WARNING),
        );
    } else if app.java_runtimes.is_empty() {
        ui.label(
            egui::RichText::new(
                "No Java runtime found. Install Java or set an executable path below.",
            )
            .size(12.0)
            .color(theme::WARNING),
        );
    }
    let mut java_path = draft.java_path.clone().unwrap_or_default();
    ui.horizontal_wrapped(|ui| {
        ui.label("Executable");
        if ui
            .add(
                egui::TextEdit::singleline(&mut java_path)
                    .hint_text("Automatic")
                    .desired_width(380.0),
            )
            .changed()
        {
            draft.java_path = Some(java_path.clone()).filter(|path| !path.trim().is_empty());
        }
    });

    ui.add_space(12.0);
    ui.label(egui::RichText::new("Arguments").size(15.0).strong());
    ui.label(
        egui::RichText::new("JVM arguments (quotes are supported; no shell is used)")
            .size(12.0)
            .color(theme::text_dim()),
    );
    ui.add(
        egui::TextEdit::multiline(&mut draft.jvm_args)
            .desired_rows(2)
            .desired_width(f32::INFINITY)
            .hint_text("-XX:+UseG1GC"),
    );
    ui.label(
        egui::RichText::new("Extra Minecraft arguments")
            .size(12.0)
            .color(theme::text_dim()),
    );
    ui.add(
        egui::TextEdit::multiline(&mut draft.game_args)
            .desired_rows(2)
            .desired_width(f32::INFINITY)
            .hint_text("--quickPlayMultiplayer example.org:25565"),
    );
    ui.label(
        egui::RichText::new("Join a server on launch (leave empty to open the Minecraft menu)")
            .size(12.0)
            .color(theme::text_dim()),
    );
    ui.add(
        egui::TextEdit::singleline(&mut draft.server)
            .desired_width(380.0)
            .hint_text("example.org or example.org:25565"),
    );
    ui.label(
        egui::RichText::new(
            "Works with offline accounts on offline-mode servers (online-mode=false).",
        )
        .size(12.0)
        .color(theme::text_faint()),
    );

    ui.add_space(12.0);
    ui.label(egui::RichText::new("Window").size(15.0).strong());
    ui.horizontal_wrapped(|ui| {
        ui.label("Width");
        ui.add(egui::DragValue::new(&mut draft.width).range(0..=16_384));
        ui.label("Height");
        ui.add(egui::DragValue::new(&mut draft.height).range(0..=16_384));
        ui.checkbox(&mut draft.fullscreen, "Launch fullscreen");
    });
    ui.label(
        egui::RichText::new("Set width and height to 0 to use Minecraft's default window size.")
            .size(12.0)
            .color(theme::text_faint()),
    );

    ui.add_space(12.0);
    ui.label(egui::RichText::new("Game directory").size(15.0).strong());
    ui.label(
        egui::RichText::new(
            "Saves, options and screenshots use this folder. Launcher-managed versions, libraries and assets stay in the instance folder.",
        )
        .size(12.0)
        .color(theme::text_dim()),
    );
    let mut game_directory = draft.game_directory.clone().unwrap_or_default();
    ui.horizontal_wrapped(|ui| {
        if ui
            .add(
                egui::TextEdit::singleline(&mut game_directory)
                    .hint_text("Instance folder")
                    .desired_width(380.0),
            )
            .changed()
        {
            draft.game_directory =
                Some(game_directory.clone()).filter(|path| !path.trim().is_empty());
        }
        if ui.button("Browse…").clicked() {
            app.directory_target = Some(instance.folder.clone());
            if app.commands.send(Command::PickInstanceDirectory).is_err() {
                app.error = Some("Could not queue the folder picker.".into());
            }
        }
    });

    let validation = draft.validate();
    if let Err(error) = &validation {
        ui.label(egui::RichText::new(error).color(theme::WARNING));
    }
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(
                validation.is_ok() && !busy,
                egui::Button::new("Save launch settings"),
            )
            .clicked()
        {
            if let Some(target) = app
                .instances
                .iter_mut()
                .find(|item| item.folder == instance.folder)
            {
                target.settings = draft.clone();
                app.instance_settings_draft = Some((instance.folder.clone(), draft.clone()));
                app.persist_instances();
                app.notice = Some("Launch settings saved.".into());
            }
        }
        if ui.button("Revert").clicked() {
            app.instance_settings_draft =
                Some((instance.folder.clone(), instance.settings.clone()));
        }
    });
    app.instance_settings_draft = Some((instance.folder.clone(), draft));
}

fn game_files(app: &mut App, ui: &mut egui::Ui, instance: &Instance) {
    ui.label(egui::RichText::new("Instance files").size(15.0).strong());
    for (label, path) in [
        ("Instance folder", instance.game_dir.clone()),
        ("Working directory", instance.effective_game_dir()),
        ("Versions", instance.game_dir.join("versions")),
        ("Libraries", instance.game_dir.join("libraries")),
        ("Assets", instance.game_dir.join("assets")),
        ("Mods", instance.effective_game_dir().join("mods")),
        (
            "Resource packs",
            instance.effective_game_dir().join("resourcepacks"),
        ),
        (
            "Shader packs",
            instance.effective_game_dir().join("shaderpacks"),
        ),
        (
            "Installed content manifest",
            instance.game_dir.join(".cleopatra/content.toml"),
        ),
    ] {
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(label).color(theme::text_dim()));
            ui.label(
                egui::RichText::new(path.display().to_string())
                    .monospace()
                    .size(12.0)
                    .color(theme::text_faint()),
            );
        });
    }
    ui.add_space(8.0);
    if ui.button("Open instance folder").clicked()
        && app
            .commands
            .send(Command::OpenInstanceFolder(instance.game_dir.clone()))
            .is_err()
    {
        app.error = Some("Could not queue opening the instance folder.".into());
    }
    if ui.button("Open log folder").clicked() && app.commands.send(Command::OpenLogs).is_err() {
        app.error = Some("Could not queue opening the log folder.".into());
    }
}
