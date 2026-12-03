pub fn error_banner(ui: &mut egui::Ui, message: &str) {
    egui::Frame::group(ui.style())
        .fill(super::theme::surface())
        .stroke(egui::Stroke::new(1.0_f32, super::theme::ERROR))
        .show(ui, |ui| {
            ui.colored_label(super::theme::ERROR, message);
        });
}
