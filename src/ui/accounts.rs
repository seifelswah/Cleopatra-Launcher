use crate::accounts::{Account, AccountKind};
use crate::app::{App, Command, SignInState};
use crate::ui::theme;

pub(crate) fn accounts_page(app: &mut App, ui: &mut egui::Ui) {
    ui.label(egui::RichText::new("Microsoft account").size(15.0).strong());
    ui.label(
        egui::RichText::new(
            "Sign-in uses Microsoft's device-code flow. Cleopatra never sees your Microsoft password, and refresh tokens are kept only in the operating system credential store.",
        )
        .size(12.0)
        .color(theme::text_dim()),
    );
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        ui.label("Application (client) ID");
        ui.add(
            egui::TextEdit::singleline(&mut app.client_id_edit)
                .hint_text("Registered public client UUID")
                .desired_width(330.0),
        );
        if ui.button("Save ID").clicked() {
            app.settings.microsoft_client_id = app.client_id_edit.trim().to_owned();
            app.persist();
            app.notice = Some("Microsoft application ID saved.".into());
        }
    });
    ui.label(
        egui::RichText::new(
            "A public client with \"Allow public client flows\" enabled is required. See docs/requirements.md; this ID is not a secret.",
        )
        .size(12.0)
        .color(theme::text_faint()),
    );

    match app.sign_in_state.clone() {
        SignInState::Idle => {
            let can_start = !app.client_id_edit.trim().is_empty();
            if ui
                .add_enabled(can_start, egui::Button::new("Sign in with Microsoft"))
                .clicked()
            {
                let client_id = app.client_id_edit.trim().to_owned();
                app.settings.microsoft_client_id = client_id.clone();
                app.persist();
                app.sign_in_state = SignInState::Starting;
                app.error = None;
                if app
                    .commands
                    .send(Command::MicrosoftSignIn { client_id })
                    .is_err()
                {
                    app.sign_in_state = SignInState::Idle;
                    app.error = Some("Could not queue Microsoft sign-in.".into());
                }
            }
            if !can_start {
                ui.label(
                    egui::RichText::new("Enter a registered public client application ID first.")
                        .size(12.0)
                        .color(theme::WARNING),
                );
            }
        }
        SignInState::Starting => {
            ui.label("Requesting a Microsoft sign-in code…");
        }
        SignInState::Waiting(code) => {
            ui.add_space(8.0);
            ui.label("Open the Microsoft sign-in page and enter this code:");
            ui.label(
                egui::RichText::new(&code.user_code)
                    .monospace()
                    .size(24.0)
                    .strong()
                    .color(theme::ACCENT),
            );
            if ui
                .button(format!("Open {}", code.verification_uri))
                .clicked()
                && app
                    .commands
                    .send(Command::OpenUrl(code.verification_uri.clone()))
                    .is_err()
            {
                app.error = Some("Could not open the sign-in page.".into());
            }
            if !code.message.is_empty() {
                ui.label(
                    egui::RichText::new(&code.message)
                        .size(12.0)
                        .color(theme::text_dim()),
                );
            }
            if ui.button("Cancel sign-in").clicked() {
                if app.commands.send(Command::CancelMicrosoftSignIn).is_err() {
                    app.error = Some("Could not cancel sign-in.".into());
                }
                app.sign_in_state = SignInState::Idle;
            }
        }
    }

    ui.add_space(20.0);
    ui.separator();
    ui.add_space(8.0);
    ui.label(egui::RichText::new("Offline profile").size(15.0).strong());
    ui.label(
        egui::RichText::new(
            "Offline profiles are for offline-mode servers only. They are never presented as Microsoft-authenticated accounts.",
        )
        .size(12.0)
        .color(theme::text_dim()),
    );
    ui.horizontal_wrapped(|ui| {
        ui.add(
            egui::TextEdit::singleline(&mut app.new_offline_name)
                .hint_text("3–16 letters, numbers, or underscores")
                .desired_width(220.0),
        );
        let valid = crate::minecraft::launch::valid_username(&app.new_offline_name);
        if ui
            .add_enabled(valid, egui::Button::new("Add offline profile"))
            .clicked()
        {
            match Account::offline(&app.new_offline_name) {
                Ok(account) => {
                    app.accounts.add(account);
                    app.new_offline_name.clear();
                    app.save_accounts();
                    app.sync_offline_setting();
                    app.notice = Some("Offline profile added.".into());
                }
                Err(error) => app.error = Some(error),
            }
        }
        if !valid && !app.new_offline_name.is_empty() {
            ui.label(
                egui::RichText::new("Use 3–16 letters, numbers, or underscores.")
                    .color(theme::WARNING),
            );
        }
    });

    ui.add_space(20.0);
    ui.separator();
    ui.add_space(8.0);
    ui.label(
        egui::RichText::new(format!("Saved accounts ({})", app.accounts.accounts.len()))
            .size(15.0)
            .strong(),
    );
    ui.horizontal_wrapped(|ui| {
        ui.label("Sort by");
        egui::ComboBox::from_id_salt("account-sort")
            .selected_text(match app.account_sort {
                1 => "Type",
                2 => "Username (Z–A)",
                _ => "Username (A–Z)",
            })
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut app.account_sort, 0, "Username (A–Z)");
                ui.selectable_value(&mut app.account_sort, 1, "Type");
                ui.selectable_value(&mut app.account_sort, 2, "Username (Z–A)");
            });
    });
    if !app.accounts_loaded {
        ui.label("Loading accounts…");
        return;
    }
    if app.accounts.accounts.is_empty() {
        ui.label("No accounts saved. Add a Microsoft or offline account above.");
        return;
    }
    let mut accounts = app.accounts.accounts.clone();
    match app.account_sort {
        1 => accounts.sort_by_key(|a| match a.kind {
            crate::accounts::AccountKind::Offline => "Offline",
            crate::accounts::AccountKind::Microsoft => "Microsoft",
        }),
        2 => {
            accounts.sort_by_key(|a| a.username.to_lowercase());
            accounts.reverse();
        }
        _ => accounts.sort_by_key(|a| a.username.to_lowercase()),
    }
    let selected = app.accounts.selected.clone();
    let mut select_account = None;
    let mut ask_delete = None;
    for account in &accounts {
        let is_selected = selected.as_deref() == Some(account.id.as_str());
        ui.horizontal(|ui| {
            if let Some(skin) = account
                .skin_url
                .as_ref()
                .and_then(|url| app.texture_id(&format!("skin:{}:{url}", account.id)))
            {
                ui.add(egui::Image::new((skin, egui::vec2(32.0, 32.0))));
            } else {
                let initial = account
                    .username
                    .chars()
                    .next()
                    .unwrap_or('?')
                    .to_ascii_uppercase();
                let (rect, _) =
                    ui.allocate_exact_size(egui::vec2(32.0, 32.0), egui::Sense::hover());
                ui.painter()
                    .rect_filled(rect, egui::CornerRadius::same(2), theme::surface());
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    initial,
                    egui::FontId::proportional(16.0),
                    theme::text_dim(),
                );
            }
            if ui
                .selectable_label(is_selected, egui::RichText::new(&account.username).strong())
                .clicked()
            {
                select_account = Some((account.id.clone(), account.kind));
            }
            ui.label(
                egui::RichText::new(account.label()).color(match account.kind {
                    AccountKind::Offline => theme::WARNING,
                    AccountKind::Microsoft => theme::SUCCESS,
                }),
            );
            if is_selected {
                ui.label(
                    egui::RichText::new("Selected")
                        .size(12.0)
                        .color(theme::ACCENT),
                );
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Remove").clicked() {
                    ask_delete = Some(account.id.clone());
                }
            });
        });
        ui.separator();
    }
    if let Some((id, _kind)) = select_account {
        match app.accounts.select(&id) {
            Ok(()) => {
                app.save_accounts();
                app.sync_offline_setting();
                app.request_skin_for_selected();
                app.notice = Some("Account selected.".into());
            }
            Err(error) => app.error = Some(error),
        }
    }
    if let Some(id) = ask_delete {
        app.pending_account_delete = Some(id);
    }
    if let Some(id) = app.pending_account_delete.clone() {
        let Some(account) = app
            .accounts
            .accounts
            .iter()
            .find(|account| account.id == id)
            .cloned()
        else {
            app.pending_account_delete = None;
            return;
        };
        ui.add_space(8.0);
        ui.label(
            egui::RichText::new(format!("Remove {}?", account.username))
                .strong()
                .color(theme::WARNING),
        );
        if account.kind == AccountKind::Microsoft {
            ui.label(
                egui::RichText::new(
                    "Saved session tokens are removed from the OS credential store.",
                )
                .size(12.0)
                .color(theme::text_dim()),
            );
        }
        ui.horizontal(|ui| {
            if ui.button("Remove account").clicked()
                && app
                    .commands
                    .send(Command::RemoveAccount {
                        store: app.accounts.clone(),
                        id: account.id.clone(),
                        kind: account.kind,
                    })
                    .is_err()
            {
                app.error = Some("Could not queue account removal.".into());
            }
            if ui.button("Cancel").clicked() {
                app.pending_account_delete = None;
            }
        });
    }
}
