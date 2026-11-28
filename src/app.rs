use crate::storage::Settings;
use std::sync::mpsc::Receiver;
use tokio::sync::mpsc::UnboundedSender;

#[derive(Debug)]
pub enum Command {
    SaveSettings(Settings),
    OpenLogs,
    PickGameDirectory,
    LoadVersions,
}
#[derive(Debug)]
pub enum Event {
    SettingsLoaded(Result<Settings, String>),
    SettingsSaved(Result<(), String>),
    GameDirectoryPicked(Option<String>),
    VersionsLoaded(Result<Vec<crate::minecraft::VersionEntry>, String>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    Instances,
    Mods,
    Accounts,
    Downloads,
    Settings,
}
impl Page {
    pub const ALL: [(Self, &'static str, &'static str); 6] = [
        (Self::Home, "Home", "Home"),
        (Self::Instances, "Instances", "Instances"),
        (Self::Mods, "Mods", "Mods"),
        (Self::Accounts, "Accounts", "Accounts"),
        (Self::Downloads, "Downloads", "Downloads"),
        (Self::Settings, "Settings", "Settings"),
    ];
}

pub struct App {
    pub page: Page,
    pub settings: Settings,
    accent_edit: String,
    pub error: Option<String>,
    commands: UnboundedSender<Command>,
    events: Receiver<Event>,
    logo: Option<egui::TextureHandle>,
    loaded: bool,
    versions: Vec<crate::minecraft::VersionEntry>,
    versions_requested: bool,
    selected_version: String,
}
impl App {
    pub fn new(
        commands: UnboundedSender<Command>,
        events: Receiver<Event>,
        logo: Option<egui::TextureHandle>,
    ) -> Self {
        Self {
            page: Page::Home,
            settings: Settings::default(),
            accent_edit: Settings::default().accent_hex,
            error: None,
            commands,
            events,
            logo,
            loaded: false,
            versions: Vec::new(),
            versions_requested: false,
            selected_version: String::new(),
        }
    }
    fn handle_events(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.events.try_recv() {
            match event {
                Event::SettingsLoaded(Ok(settings)) => {
                    self.accent_edit = settings.accent_hex.clone();
                    self.settings = settings;
                    self.loaded = true;
                }
                Event::SettingsLoaded(Err(error)) | Event::SettingsSaved(Err(error)) => {
                    tracing::error!(%error, "Launcher background operation failed");
                    self.error = Some(error);
                    self.loaded = true;
                }
                Event::SettingsSaved(Ok(())) => {}
                Event::GameDirectoryPicked(Some(path)) => {
                    self.settings.game_directory = Some(path);
                    self.persist();
                }
                Event::GameDirectoryPicked(None) => {}
                Event::VersionsLoaded(Ok(versions)) => {
                    self.selected_version =
                        versions.first().map(|v| v.id.clone()).unwrap_or_default();
                    self.versions = versions;
                }
                Event::VersionsLoaded(Err(error)) => self.error = Some(error),
            }
            ctx.request_repaint();
        }
    }
    fn persist(&mut self) {
        if self
            .commands
            .send(Command::SaveSettings(self.settings.clone()))
            .is_err()
        {
            self.error = Some("Settings could not be queued for saving.".into());
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.handle_events(ctx);
        crate::ui::theme::apply(ctx, self.settings.accent_color(), self.settings.ui_scale);
        let compact = ctx.input(|input| input.screen_rect.width()) < 760.0;
        egui::SidePanel::left("sidebar")
            .exact_width(if compact { 56.0 } else { 220.0 })
            .resizable(false)
            .show(ctx, |ui| {
                ui.add_space(12.0);
                if !compact {
                    ui.horizontal_wrapped(|ui| {
                        if let Some(logo) = &self.logo {
                            ui.image((logo.id(), egui::vec2(26.0, 26.0)));
                        } else {
                            crate::ui::icons::mark(ui, 26.0);
                        }
                        ui.label(
                            egui::RichText::new("CLEOPATRA")
                                .size(16.0)
                                .strong()
                                .extra_letter_spacing(1.4),
                        );
                    });
                    ui.add_space(20.0);
                } else {
                    ui.vertical_centered(|ui| {
                        if let Some(logo) = &self.logo {
                            ui.image((logo.id(), egui::vec2(26.0, 26.0)));
                        } else {
                            crate::ui::icons::mark(ui, 26.0);
                        }
                    });
                    ui.add_space(16.0);
                }
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if compact {
                            ui.spacing_mut().item_spacing.y = 4.0;
                        }
                        let nav_top = ui.cursor().min.y;
                        let selected_index = Page::ALL
                            .iter()
                            .position(|(page, _, _)| *page == self.page)
                            .unwrap_or(0) as f32;
                        let marker_index = if self.settings.animations {
                            ctx.animate_value_with_time(
                                egui::Id::new("sidebar-selected-marker"),
                                selected_index,
                                0.12,
                            )
                        } else {
                            selected_index
                        };
                        let mut marker_left = ui.min_rect().left();
                        for (page, label, icon) in Page::ALL {
                            let selected = self.page == page;
                            let response = if compact {
                                ui.add_sized([32.0, 32.0], egui::SelectableLabel::new(selected, ""))
                            } else {
                                ui.add_sized(
                                    [ui.available_width(), 36.0],
                                    egui::SelectableLabel::new(selected, format!("       {label}")),
                                )
                            }
                            .on_hover_text(label);
                            let icon_rect = egui::Rect::from_center_size(
                                response.rect.center(),
                                egui::vec2(14.0, 14.0),
                            );
                            marker_left = response.rect.left();
                            crate::ui::icons::draw(
                                ui,
                                icon,
                                icon_rect,
                                if selected {
                                    self.settings.accent_color()
                                } else {
                                    crate::ui::theme::TEXT_DIM
                                },
                            );
                            if response.clicked() {
                                self.page = page;
                            }
                        }
                        if !compact {
                            ui.painter().rect_filled(
                                egui::Rect::from_min_size(
                                    egui::pos2(marker_left, nav_top + marker_index * 44.0),
                                    egui::vec2(2.0, 36.0),
                                ),
                                egui::CornerRadius::ZERO,
                                self.settings.accent_color(),
                            );
                        }
                    });
                if !compact {
                    ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                        ui.separator();
                        ui.label(
                            egui::RichText::new("0.1.0 · Offline")
                                .size(12.0)
                                .color(crate::ui::theme::WARNING),
                        );
                        ui.label(
                            egui::RichText::new("No account selected")
                                .color(crate::ui::theme::TEXT_FAINT),
                        );
                        ui.add_space(12.0);
                    });
                }
            });
        egui::TopBottomPanel::bottom("status")
            .exact_height((28.0 * self.settings.ui_scale).max(28.0))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    if !compact {
                        ui.label("No instance selected");
                        ui.separator();
                    }
                    let (dot_rect, _) =
                        ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                    ui.painter()
                        .circle_filled(dot_rect.center(), 3.0, crate::ui::theme::SUCCESS);
                    ui.label("Idle");
                    if !compact {
                        ui.separator();
                        ui.label("0 downloads");
                    }
                    if let Some(error) = &self.error {
                        ui.separator();
                        ui.colored_label(crate::ui::theme::ERROR, error);
                    }
                });
            });
        egui::CentralPanel::default().show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(16.0);
                    ui.heading(
                        egui::RichText::new(match self.page {
                            Page::Home => "Home",
                            Page::Instances => "Instances",
                            Page::Mods => "Mods",
                            Page::Accounts => "Accounts",
                            Page::Downloads => "Downloads",
                            Page::Settings => "Settings",
                        })
                        .size(20.0),
                    );
                    ui.add_space(24.0);
                    match self.page {
                        Page::Settings => {
                            ui.label(egui::RichText::new("Appearance").size(15.0).strong());
                            ui.add_space(8.0);
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Theme");
                                ui.add_space(24.0);
                                ui.add_enabled(false, egui::Button::new("Dark"));
                                ui.label("Fixed in this version");
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.label("UI scale");
                                let old = self.settings.ui_scale;
                                ui.add(
                                    egui::Slider::new(&mut self.settings.ui_scale, 0.8..=2.0)
                                        .step_by(0.1),
                                );
                                if old != self.settings.ui_scale {
                                    self.persist();
                                }
                            });
                            ui.horizontal(|ui| {
                                ui.label("Accent color");
                                if ui.text_edit_singleline(&mut self.accent_edit).changed()
                                    && Settings::parse_color(&self.accent_edit).is_some()
                                {
                                    self.settings.accent_hex = self.accent_edit.clone();
                                    self.persist();
                                }
                                if Settings::parse_color(&self.accent_edit).is_none() {
                                    ui.colored_label(crate::ui::theme::ERROR, "Use #RRGGBB");
                                } else {
                                    ui.label("#RRGGBB");
                                }
                            });
                            if ui
                                .checkbox(&mut self.settings.animations, "Enable animations")
                                .changed()
                            {
                                self.persist();
                            }
                            ui.separator();
                            ui.add_space(8.0);
                            ui.label(egui::RichText::new("Game").size(15.0).strong());
                            ui.horizontal_wrapped(|ui| {
                                ui.add(
                                    egui::Label::new(
                                        self.settings
                                            .game_directory
                                            .as_deref()
                                            .unwrap_or("Game directory not selected"),
                                    )
                                    .wrap(),
                                );
                                if ui.button("Choose folder").clicked()
                                    && self.commands.send(Command::PickGameDirectory).is_err()
                                {
                                    self.error = Some("Could not queue the folder picker.".into());
                                }
                            });
                            ui.horizontal_wrapped(|ui| {
                                ui.label("Download concurrency");
                                let old = self.settings.download_concurrency;
                                ui.add(egui::Slider::new(
                                    &mut self.settings.download_concurrency,
                                    1..=16,
                                ));
                                if old != self.settings.download_concurrency {
                                    self.persist();
                                }
                            });
                            ui.separator();
                            ui.label(egui::RichText::new("Advanced").size(15.0).strong());
                            if ui.button("Open log folder").clicked()
                                && self.commands.send(Command::OpenLogs).is_err()
                            {
                                self.error = Some("Could not queue opening the log folder.".into());
                            }
                            if !self.loaded {
                                ui.label("Loading settings…");
                            }
                        }
                        Page::Home => {
                            ui.label("Vanilla versions from Mojang");
                            ui.add_space(8.0);
                            if self.versions.is_empty() {
                                ui.label("Loading version list…");
                                if !self.versions_requested {
                                    self.versions_requested = true;
                                    if self.commands.send(Command::LoadVersions).is_err() {
                                        self.error =
                                            Some("Could not queue version list request.".into());
                                    }
                                }
                            } else {
                                egui::ComboBox::from_id_salt("vanilla-version")
                                    .selected_text(&self.selected_version)
                                    .show_ui(ui, |ui| {
                                        for version in &self.versions {
                                            ui.selectable_value(
                                                &mut self.selected_version,
                                                version.id.clone(),
                                                &version.id,
                                            )
                                            .on_hover_text(format!(
                                                "Official metadata SHA-1: {}",
                                                version.sha1
                                            ));
                                        }
                                    });
                                if let Some(selected) =
                                    self.versions.iter().find(|v| v.id == self.selected_version)
                                {
                                    ui.label(format!("{} metadata selected", selected.kind))
                                        .on_hover_text(&selected.url);
                                }
                                ui.label("Installation and launch are being prepared.");
                            }
                            ui.add_enabled(false, egui::Button::new("PLAY"))
                                .on_hover_text(
                                    "Installation and Java detection are not implemented yet",
                                );
                        }
                        _ => {
                            ui.label(match self.page {
                                Page::Instances => "No instances yet.",
                                Page::Mods => "Select an instance to manage mods.",
                                Page::Accounts => "No account selected.",
                                Page::Downloads => "No active downloads.",
                                _ => "",
                            });
                            match self.page {
                                Page::Instances => {
                                    let _ = ui
                                        .add_enabled(false, egui::Button::new("Create instance"))
                                        .on_hover_text("Not implemented yet");
                                }
                                Page::Mods => {
                                    let _ = ui
                                        .add_enabled(false, egui::Button::new("Browse mods"))
                                        .on_hover_text("Not implemented yet");
                                }
                                Page::Accounts => {
                                    let _ = ui
                                        .add_enabled(false, egui::Button::new("Add account"))
                                        .on_hover_text("Not implemented yet");
                                }
                                Page::Downloads => {
                                    let _ = ui
                                        .add_enabled(false, egui::Button::new("Download manager"))
                                        .on_hover_text("Not implemented yet");
                                }
                                _ => {}
                            }
                        }
                    }
                    if let Some(error) = &self.error {
                        crate::ui::components::error_banner(ui, error);
                    }
                });
        });
    }
}
