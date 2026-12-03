use crate::app::{App, Command, Page, ProjectView};
use crate::instances::LoaderKind;
use crate::mods::content::UpdateInfo;
use crate::mods::modrinth::SearchIndex;
use crate::mods::ContentType;
use crate::ui::theme;

pub(crate) fn modrinth_page(app: &mut App, ui: &mut egui::Ui, busy: bool) {
    let mut tab_changed = false;
    ui.horizontal_wrapped(|ui| {
        for kind in ContentType::ALL {
            if ui
                .selectable_label(app.content_tab == kind, kind.label())
                .clicked()
                && app.content_tab != kind
            {
                app.content_tab = kind;
                tab_changed = true;
            }
        }
    });
    if tab_changed {
        app.project_view = None;
        app.search_ran_for = None;
        app.search_offset = 0;
        app.search_results.clear();
        app.search_total = 0;
    }
    if let Some(view) = app.project_view.clone() {
        project_detail(app, ui, &view, busy);
        return;
    }

    if let Some(instance) = app.selected().cloned() {
        ui.label(
            egui::RichText::new(format!(
                "{} · Minecraft {} · {}",
                instance.name,
                instance.version,
                instance.loader_label()
            ))
            .size(12.0)
            .color(theme::text_dim()),
        );
    } else {
        ui.label(
            egui::RichText::new(
                "No instance selected. You can browse Modrinth, but select an instance to install anything.",
            )
            .color(theme::WARNING),
        );
    }
    if app.content_tab == ContentType::Mod
        && app
            .selected()
            .is_some_and(|instance| instance.loader.kind == LoaderKind::Vanilla)
    {
        ui.label(
            egui::RichText::new(
                "This instance has no mod loader, so mods cannot be installed into it. Use the Mods tab to browse, or create a Fabric/Quilt instance.",
            )
            .size(12.0)
            .color(theme::WARNING),
        );
    }

    ui.add_space(12.0);
    content_manager(app, ui, app.content_tab, false);
    ui.add_space(16.0);
    ui.separator();
    ui.add_space(8.0);
    ui.label(egui::RichText::new("Discover").size(15.0).strong());
    ui.horizontal_wrapped(|ui| {
        let response = ui.add(
            egui::TextEdit::singleline(&mut app.search_query)
                .hint_text("Search Modrinth")
                .desired_width(260.0),
        );
        let submitted =
            response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
        if ui.button("Search").clicked() || submitted {
            app.search_offset = 0;
            app.run_search();
        }
        ui.label("Sort");
        egui::ComboBox::from_id_salt("modrinth-index")
            .selected_text(app.search_index.label())
            .show_ui(ui, |ui| {
                for index in [
                    SearchIndex::Relevance,
                    SearchIndex::Downloads,
                    SearchIndex::Follows,
                    SearchIndex::Newest,
                    SearchIndex::Updated,
                ] {
                    ui.selectable_value(&mut app.search_index, index, index.label());
                }
            });
        ui.label("Category");
        ui.add(
            egui::TextEdit::singleline(&mut app.search_category)
                .hint_text("e.g. optimization")
                .desired_width(130.0),
        );
    });
    if app.search_loading {
        ui.label("Searching Modrinth…");
    }
    if let Some(error) = &app.search_error {
        ui.label(egui::RichText::new(error).color(theme::ERROR));
    }
    if !app.search_loading && app.search_results.is_empty() && app.search_error.is_none() {
        ui.label("No projects matched this search.");
    }

    let hits = app.search_results.clone();
    let mut open = None;
    let mut install = None;
    for hit in &hits {
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if let Some(icon) = app.texture_id(&format!("project:{}:icon", hit.project_id)) {
                ui.add(egui::Image::new((icon, egui::vec2(40.0, 40.0))));
            }
            ui.vertical(|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(&hit.title).strong());
                    ui.label(
                        egui::RichText::new(format!("by {}", hit.author))
                            .size(12.0)
                            .color(theme::text_faint()),
                    );
                    ui.label(
                        egui::RichText::new(format!("{} downloads", format_count(hit.downloads)))
                            .size(12.0)
                            .color(theme::text_faint()),
                    );
                });
                ui.label(
                    egui::RichText::new(truncate(&hit.description, 220))
                        .size(12.0)
                        .color(theme::text_dim()),
                );
                if !hit.categories.is_empty() {
                    ui.label(
                        egui::RichText::new(hit.categories.join(" · "))
                            .size(12.0)
                            .color(theme::text_faint()),
                    );
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_enabled(
                        app.selected().is_some() && !busy,
                        egui::Button::new("Install"),
                    )
                    .clicked()
                {
                    install = Some(hit.project_id.clone());
                }
                if ui.button("View").clicked() {
                    open = Some(hit.project_id.clone());
                }
            });
        });
        ui.separator();
    }
    if let Some(project_id) = open {
        open_project(app, project_id);
    }
    if let Some(project_id) = install {
        app.plan_content(app.content_tab, project_id, None);
    }
    if app.search_total > 0 {
        ui.horizontal_wrapped(|ui| {
            if app.search_offset > 0 && ui.button("Previous").clicked() {
                app.search_offset = app.search_offset.saturating_sub(20);
                app.run_search();
            }
            ui.label(format!(
                "{}-{} of {}",
                app.search_offset + 1,
                (app.search_offset + 20).min(app.search_total as usize),
                app.search_total
            ));
            if app.search_offset + 20 < app.search_total as usize && ui.button("Next").clicked() {
                app.search_offset += 20;
                app.run_search();
            }
        });
    }
}

fn open_project(app: &mut App, project_id: String) {
    app.project_view = Some(ProjectView {
        id: project_id.clone(),
        ..ProjectView::default()
    });
    if app
        .commands
        .send(Command::ModrinthProject {
            key: project_id.clone(),
            id: project_id.clone(),
        })
        .is_err()
    {
        app.error = Some("Could not queue the project details.".into());
    }
    if let Some(instance) = app.selected().cloned() {
        if app
            .commands
            .send(Command::ModrinthVersions {
                key: project_id.clone(),
                instance,
                kind: app.content_tab,
                project_id,
            })
            .is_err()
        {
            app.error = Some("Could not queue the version list.".into());
        }
    }
}

fn project_detail(app: &mut App, ui: &mut egui::Ui, view: &ProjectView, busy: bool) {
    if ui.button("Back to results").clicked() {
        app.project_view = None;
        return;
    }
    ui.add_space(8.0);
    if let Some(error) = &view.error {
        ui.label(egui::RichText::new(error).color(theme::ERROR));
    }
    let Some(project) = view.project.clone() else {
        ui.label("Loading project…");
        return;
    };
    ui.horizontal_wrapped(|ui| {
        if let Some(icon) = app.texture_id(&format!("project:{}:icon", project.id)) {
            ui.add(egui::Image::new((icon, egui::vec2(64.0, 64.0))));
        }
        ui.vertical(|ui| {
            ui.label(egui::RichText::new(&project.title).size(20.0).strong());
            ui.label(
                egui::RichText::new(format!(
                    "{} · {} downloads · {} followers",
                    project.project_type,
                    format_count(project.downloads),
                    format_count(project.followers)
                ))
                .size(12.0)
                .color(theme::text_dim()),
            );
            if let Some(license) = &project.license {
                ui.label(
                    egui::RichText::new(format!(
                        "License: {}",
                        if license.name.is_empty() {
                            &license.id
                        } else {
                            &license.name
                        }
                    ))
                    .size(12.0)
                    .color(theme::text_faint()),
                );
            }
        });
    });
    ui.add_space(8.0);
    ui.label(&project.description);
    if !project.categories.is_empty() {
        ui.label(
            egui::RichText::new(project.categories.join(" · "))
                .size(12.0)
                .color(theme::text_faint()),
        );
    }
    ui.horizontal_wrapped(|ui| {
        for (label, url) in [
            ("Source", &project.source_url),
            ("Issues", &project.issues_url),
            ("Wiki", &project.wiki_url),
            ("Discord", &project.discord_url),
        ] {
            if let Some(url) = url {
                if ui.button(label).clicked()
                    && app.commands.send(Command::OpenUrl(url.clone())).is_err()
                {
                    app.error = Some("Could not queue opening the link.".into());
                }
            }
        }
    });
    if !project.gallery.is_empty() {
        ui.add_space(8.0);
        egui::ScrollArea::horizontal().show(ui, |ui| {
            ui.horizontal(|ui| {
                for index in 0..project.gallery.len().min(8) {
                    if let Some(texture) =
                        app.texture_id(&format!("project:{}:gallery:{index}", project.id))
                    {
                        ui.add(egui::Image::new((texture, egui::vec2(220.0, 124.0))));
                    }
                }
            });
        });
    }
    if !project.body.is_empty() {
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(truncate(&project.body, 1_500))
                .size(12.0)
                .color(theme::text_dim()),
        );
    }

    ui.add_space(12.0);
    ui.separator();
    ui.label(
        egui::RichText::new("Compatible versions")
            .size(15.0)
            .strong(),
    );
    if app.selected().is_none() {
        ui.label("Select an instance to see compatible versions and install.");
        return;
    }
    if let Some(error) = &view.versions_error {
        ui.label(egui::RichText::new(error).color(theme::ERROR));
        return;
    }
    let Some(versions) = view.versions.as_ref() else {
        ui.label("Loading compatible versions…");
        return;
    };
    if versions.is_empty() {
        ui.label(
            egui::RichText::new(format!(
                "No version of this project is compatible with the selected instance (Minecraft {}).",
                app.selected().map(|instance| instance.version.as_str()).unwrap_or("?")
            ))
            .color(theme::WARNING),
        );
        return;
    }
    let mut install = None;
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(
                !busy && !app.plan_loading,
                egui::Button::new("Install latest"),
            )
            .clicked()
        {
            install = Some(None);
        }
        if app.plan_loading {
            ui.label("Resolving dependencies…");
        }
    });
    for version in versions.iter().take(25) {
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(&version.version_number).strong());
            ui.label(
                egui::RichText::new(format!(
                    "{} · {}",
                    version.version_type,
                    version.date_published.as_deref().unwrap_or("unknown date")
                ))
                .size(12.0)
                .color(theme::text_faint()),
            );
            ui.label(
                egui::RichText::new(version.loaders.join(", "))
                    .size(12.0)
                    .color(theme::text_dim()),
            );
            if ui
                .add_enabled(!busy && !app.plan_loading, egui::Button::new("Install"))
                .clicked()
            {
                install = Some(Some(version.id.clone()));
            }
        });
    }
    if versions.len() > 25 {
        ui.label(
            egui::RichText::new(format!(
                "Showing the 25 newest of {} versions.",
                versions.len()
            ))
            .size(12.0)
            .color(theme::text_faint()),
        );
    }
    if let Some(version_id) = install {
        app.plan_content(app.content_tab, project.id.clone(), version_id);
    }
}

pub(crate) fn content_manager(
    app: &mut App,
    ui: &mut egui::Ui,
    kind: ContentType,
    browse_button: bool,
) {
    let Some(instance) = app.selected().cloned() else {
        ui.label("Select an instance to manage its installed content.");
        return;
    };
    let key = (instance.folder.clone(), kind);
    ui.horizontal_wrapped(|ui| {
        ui.label(egui::RichText::new(kind.label()).size(15.0).strong());
        ui.label(
            egui::RichText::new(
                crate::mods::content::directory(&instance, kind)
                    .display()
                    .to_string(),
            )
            .monospace()
            .size(12.0)
            .color(theme::text_faint()),
        );
    });
    if kind == ContentType::Mod && instance.loader.kind == LoaderKind::Vanilla {
        ui.label(
            egui::RichText::new(
                "This instance has no mod loader. Mods installed here will not load.",
            )
            .size(12.0)
            .color(theme::WARNING),
        );
    }
    if kind == ContentType::Shader {
        ui.label(
            egui::RichText::new(
                "Shaders require Iris (a Fabric/Quilt mod) or OptiFine for this Minecraft version. Install Iris from the Mods tab first.",
            )
            .size(12.0)
            .color(theme::text_dim()),
        );
    }
    let mut items = app.installed.get(&key).cloned().unwrap_or_default();
    match app.content_sort {
        1 => items.sort_by_key(|i| !i.enabled),
        2 => items.sort_by_key(|i| i.filename.to_lowercase()),
        _ => items.sort_by_key(|i| i.title.to_lowercase()),
    }
    let updates = app.updates.get(&key).cloned().unwrap_or_default();
    let loading = app.installed_loading.contains(&key);
    ui.horizontal_wrapped(|ui| {
        if loading {
            ui.label("Loading installed content…");
        } else if items.is_empty() {
            ui.label("Nothing installed here yet.");
        } else {
            ui.label(format!("{} installed", items.len()));
            ui.label("Sort");
            egui::ComboBox::from_id_salt("content-sort")
                .selected_text(match app.content_sort {
                    1 => "Enabled first",
                    2 => "File name",
                    _ => "Name",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut app.content_sort, 0, "Name");
                    ui.selectable_value(&mut app.content_sort, 1, "Enabled first");
                    ui.selectable_value(&mut app.content_sort, 2, "File name");
                });
        }
        if app.updates_loading.contains(&key) {
            ui.label("Checking for updates…");
        } else if ui.button("Check for updates").clicked() {
            app.updates_loading.insert(key.clone());
            if app
                .commands
                .send(Command::CheckUpdates {
                    instance: instance.clone(),
                    kind,
                })
                .is_err()
            {
                app.updates_loading.remove(&key);
                app.error = Some("Could not queue the update check.".into());
            }
        }
        if browse_button && ui.button("Browse Modrinth").clicked() {
            app.page = Page::Modrinth;
            app.content_tab = kind;
            app.project_view = None;
            app.search_ran_for = None;
        }
    });
    if !updates.is_empty() {
        ui.label(egui::RichText::new("Updates available").color(theme::SUCCESS));
        for update in &updates {
            update_row(app, ui, kind, update);
        }
    }
    if !items.is_empty() {
        let mut toggle = None;
        let mut remove = None;
        for item in &items {
            ui.horizontal_wrapped(|ui| {
                let mut enabled = item.enabled;
                if ui
                    .checkbox(&mut enabled, "")
                    .on_hover_text("Enable or disable without deleting the file")
                    .changed()
                {
                    toggle = Some((item.filename.clone(), enabled));
                }
                if let (Some(project), Some(version)) = (&item.project_id, &item.version_id) {
                    ui.label(egui::RichText::new(&item.title).strong())
                        .on_hover_text(format!("Project {project}\nVersion {version}"));
                } else {
                    ui.label(egui::RichText::new(&item.title).strong());
                }
                ui.label(
                    egui::RichText::new(&item.filename)
                        .monospace()
                        .size(12.0)
                        .color(theme::text_faint()),
                );
                if !item.enabled {
                    ui.label(
                        egui::RichText::new("Disabled")
                            .size(12.0)
                            .color(theme::WARNING),
                    );
                }
                if !item.tracked {
                    ui.label(
                        egui::RichText::new("Untracked file")
                            .size(12.0)
                            .color(theme::text_faint()),
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(!loading, egui::Button::new("Remove"))
                        .clicked()
                    {
                        remove = Some(item.filename.clone());
                    }
                });
            });
            ui.separator();
        }
        if let Some((filename, enabled)) = toggle {
            if app
                .commands
                .send(Command::SetContentEnabled {
                    instance: instance.clone(),
                    kind,
                    filename,
                    enabled,
                })
                .is_err()
            {
                app.error = Some("Could not queue the content change.".into());
            }
        }
        if let Some(filename) = remove {
            app.pending_content_delete = Some((instance.folder.clone(), kind, filename));
        }
    }
    if let Some((folder, pending_kind, filename)) = app.pending_content_delete.clone() {
        if folder == instance.folder && pending_kind == kind {
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(format!("Remove {filename}?"))
                    .strong()
                    .color(theme::WARNING),
            );
            ui.horizontal(|ui| {
                if ui.button("Remove file").clicked()
                    && app
                        .commands
                        .send(Command::RemoveContent {
                            instance: instance.clone(),
                            kind,
                            filename: filename.clone(),
                        })
                        .is_err()
                {
                    app.error = Some("Could not queue removing the file.".into());
                }
                if ui.button("Cancel").clicked() {
                    app.pending_content_delete = None;
                }
            });
        }
    }
}

fn update_row(app: &mut App, ui: &mut egui::Ui, kind: ContentType, update: &UpdateInfo) {
    ui.horizontal_wrapped(|ui| {
        ui.label(format!(
            "{}: {} → {}",
            update.title, update.current_version_id, update.new_version_name
        ));
        ui.label(
            egui::RichText::new(&update.filename)
                .monospace()
                .size(12.0)
                .color(theme::text_faint()),
        );
        if ui
            .add_enabled(!app.plan_loading, egui::Button::new("Update"))
            .clicked()
        {
            app.plan_content(
                kind,
                update.project_id.clone(),
                Some(update.new_version_id.clone()),
            );
        }
    });
}

pub(crate) fn plan_dialog(app: &mut App, ctx: &egui::Context) {
    let Some(pending) = app.pending_plan.clone() else {
        return;
    };
    let mut install = false;
    let mut cancel = false;
    egui::Window::new("Confirm installation")
        .collapsible(false)
        .resizable(true)
        .default_width(520.0)
        .show(ctx, |ui| {
            ui.label(
                egui::RichText::new(format!(
                    "{} {}",
                    pending.plan.requested_title, pending.plan.version_name
                ))
                .size(15.0)
                .strong(),
            );
            ui.label(format!(
                "{} file(s) will be installed into {}",
                pending.plan.files.len(),
                pending.kind.label().to_lowercase()
            ));
            ui.add_space(8.0);
            for file in &pending.plan.files {
                ui.horizontal_wrapped(|ui| {
                    ui.label(egui::RichText::new(&file.title).strong());
                    ui.label(
                        egui::RichText::new(&file.filename)
                            .monospace()
                            .size(12.0)
                            .color(theme::text_faint()),
                    );
                    ui.label(
                        egui::RichText::new(format_size(file.size))
                            .size(12.0)
                            .color(theme::text_dim()),
                    );
                });
            }
            if !pending.plan.warnings.is_empty() {
                ui.separator();
                for warning in &pending.plan.warnings {
                    ui.label(
                        egui::RichText::new(warning)
                            .size(12.0)
                            .color(theme::WARNING),
                    );
                }
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(app.content_progress.is_none(), egui::Button::new("Install"))
                    .clicked()
                {
                    install = true;
                }
                if ui.button("Cancel").clicked() {
                    cancel = true;
                }
            });
        });
    if cancel {
        app.pending_plan = None;
    }
    if install {
        let Some(instance) = app
            .instances
            .iter()
            .find(|instance| instance.folder == pending.folder)
            .cloned()
        else {
            app.error = Some("The instance for this plan no longer exists.".into());
            app.pending_plan = None;
            return;
        };
        app.content_progress = Some((pending.folder.clone(), 0, 1, "Preparing downloads".into()));
        if app
            .commands
            .send(Command::InstallContent {
                instance,
                plan: Box::new(pending.plan),
                concurrency: app.settings.download_concurrency as usize,
            })
            .is_err()
        {
            app.content_progress = None;
            app.error = Some("Could not queue the installation.".into());
        }
        app.pending_plan = None;
    }
}

fn truncate(text: &str, limit: usize) -> String {
    let mut result: String = text.chars().take(limit).collect();
    if text.chars().count() > limit {
        result.push('…');
    }
    result
}

fn format_count(value: u64) -> String {
    if value >= 1_000_000 {
        format!("{:.1}M", value as f64 / 1_000_000.0)
    } else if value >= 1_000 {
        format!("{:.1}K", value as f64 / 1_000.0)
    } else {
        value.to_string()
    }
}

fn format_size(bytes: u64) -> String {
    if bytes >= 1024 * 1024 {
        format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
    } else if bytes >= 1024 {
        format!("{:.0} KiB", bytes as f64 / 1024.0)
    } else {
        format!("{bytes} B")
    }
}
