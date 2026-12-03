pub fn draw(ui: &mut egui::Ui, name: &str, rect: egui::Rect, color: egui::Color32) {
    let p = ui.painter();
    let s = egui::Stroke::new(1.5_f32, color);
    let x = rect.center().x;
    let y = rect.center().y;
    let (l, r, t, b) = (rect.left(), rect.right(), rect.top(), rect.bottom());
    let line = |a, b| p.line_segment([a, b], s);
    let circle = |c, r| p.circle_stroke(c, r, s);
    match name {
        "Home" => {
            line(egui::pos2(l, y), egui::pos2(x, t));
            line(egui::pos2(x, t), egui::pos2(r, y));
            line(egui::pos2(l + 2.0, y - 1.0), egui::pos2(l + 2.0, b));
            line(egui::pos2(r - 2.0, y - 1.0), egui::pos2(r - 2.0, b));
            line(egui::pos2(l + 2.0, b), egui::pos2(r - 2.0, b));
            line(egui::pos2(x, b), egui::pos2(x, y + 2.0));
        }
        "Instances" => {
            let rr = egui::Rect::from_min_max(
                egui::pos2(l + 2.0, t + 1.0),
                egui::pos2(r - 2.0, b - 1.0),
            );
            p.rect_stroke(rr, egui::CornerRadius::same(2), s, egui::StrokeKind::Middle);
            for yy in [t + 4.0, y, b - 4.0] {
                line(egui::pos2(l + 4.0, yy), egui::pos2(r - 4.0, yy));
            }
        }
        "Mods" => {
            circle(egui::pos2(x, y), 5.0);
            circle(egui::pos2(x, y), 1.0);
        }
        "Accounts" => {
            circle(egui::pos2(x, y - 3.0), 3.0);
            let pts = (0..=12)
                .map(|i| {
                    let a = std::f32::consts::PI + std::f32::consts::PI * i as f32 / 12.0;
                    egui::pos2(x + 6.0 * a.cos(), y + 6.0 * a.sin())
                })
                .collect::<Vec<_>>();
            p.add(egui::Shape::line(pts, s));
        }
        "Downloads" => {
            line(egui::pos2(x, t + 1.0), egui::pos2(x, b - 4.0));
            line(egui::pos2(x - 4.0, y + 1.0), egui::pos2(x, y + 5.0));
            line(egui::pos2(x + 4.0, y + 1.0), egui::pos2(x, y + 5.0));
            line(egui::pos2(l + 2.0, b - 2.0), egui::pos2(r - 2.0, b - 2.0));
        }
        _ => {
            circle(egui::pos2(x, y), 4.0);
            circle(egui::pos2(x, y), 1.2);
            for i in 0..8 {
                let a = std::f32::consts::TAU * i as f32 / 8.0;
                line(
                    egui::pos2(x + 5.0 * a.cos(), y + 5.0 * a.sin()),
                    egui::pos2(x + 6.7 * a.cos(), y + 6.7 * a.sin()),
                );
            }
        }
    }
}
pub fn mark(ui: &mut egui::Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let p = ui.painter();
    let c = super::theme::text_dim();
    let s = egui::Stroke::new(1.5_f32, c);
    let x = rect.center().x;
    let y = rect.center().y;
    p.line_segment(
        [
            egui::pos2(x, y - size * 0.42),
            egui::pos2(x, y + size * 0.24),
        ],
        s,
    );
    p.line_segment(
        [
            egui::pos2(x - size * 0.18, y - size * 0.30),
            egui::pos2(x + size * 0.18, y - size * 0.30),
        ],
        s,
    );
    p.line_segment(
        [
            egui::pos2(x - size * 0.18, y + size * 0.24),
            egui::pos2(x + size * 0.18, y + size * 0.24),
        ],
        s,
    );
    let arc = (0..=12)
        .map(|i| {
            let a = std::f32::consts::PI + std::f32::consts::PI * i as f32 / 12.0;
            egui::pos2(
                x + size * 0.38 * a.cos(),
                y + size * 0.24 + size * 0.38 * a.sin(),
            )
        })
        .collect::<Vec<_>>();
    p.add(egui::Shape::line(arc, s));
    p.line_segment(
        [
            egui::pos2(x - size * 0.42, y + size * 0.36),
            egui::pos2(x + size * 0.42, y + size * 0.36),
        ],
        s,
    );
}
