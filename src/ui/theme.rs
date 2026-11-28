use egui::{Color32, Context, CornerRadius, Stroke, Style, Visuals};
pub const BG: Color32 = Color32::from_rgb(16, 17, 20);
pub const BG_ALT: Color32 = Color32::from_rgb(23, 25, 30);
pub const SURFACE: Color32 = Color32::from_rgb(29, 32, 39);
pub const SURFACE_HOVER: Color32 = Color32::from_rgb(35, 39, 48);
pub const BORDER: Color32 = Color32::from_rgb(42, 46, 55);
pub const TEXT: Color32 = Color32::from_rgb(242, 242, 242);
pub const TEXT_DIM: Color32 = Color32::from_rgb(146, 152, 163);
pub const TEXT_FAINT: Color32 = Color32::from_rgb(107, 114, 128);
pub const ACCENT: Color32 = Color32::from_rgb(200, 121, 67);
pub const SUCCESS: Color32 = Color32::from_rgb(94, 154, 107);
pub const ERROR: Color32 = Color32::from_rgb(181, 82, 74);
pub const WARNING: Color32 = Color32::from_rgb(179, 138, 62);
pub fn apply(ctx: &Context, accent: Color32, scale: f32) {
    let mut style = Style::default();
    let mut visuals = Visuals::dark();
    visuals.dark_mode = true;
    visuals.override_text_color = Some(TEXT);
    visuals.panel_fill = BG;
    visuals.window_fill = SURFACE;
    visuals.widgets.noninteractive.bg_fill = BG;
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(4);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.inactive.bg_fill = SURFACE;
    visuals.widgets.inactive.corner_radius = CornerRadius::same(4);
    visuals.widgets.inactive.weak_bg_fill = SURFACE;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.hovered.bg_fill = SURFACE_HOVER;
    visuals.widgets.hovered.corner_radius = CornerRadius::same(4);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, BORDER);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.widgets.active.bg_fill = BG_ALT;
    visuals.widgets.active.corner_radius = CornerRadius::same(4);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, TEXT);
    visuals.selection.bg_fill = BG_ALT;
    visuals.selection.stroke = Stroke::new(1.0_f32, TEXT);
    visuals.window_corner_radius = CornerRadius::same(6);
    visuals.menu_corner_radius = CornerRadius::same(4);
    visuals.window_shadow = egui::epaint::Shadow::NONE;
    visuals.popup_shadow = egui::epaint::Shadow::NONE;
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 8.0);
    style.spacing.window_margin = egui::Margin::same(16);
    style
        .text_styles
        .insert(egui::TextStyle::Body, egui::FontId::proportional(13.0));
    style
        .text_styles
        .insert(egui::TextStyle::Small, egui::FontId::proportional(12.0));
    style
        .text_styles
        .insert(egui::TextStyle::Heading, egui::FontId::proportional(20.0));
    style
        .text_styles
        .insert(egui::TextStyle::Button, egui::FontId::proportional(13.0));
    style.text_styles.insert(
        egui::TextStyle::Monospace,
        egui::FontId::new(12.0, egui::FontFamily::Name("JetBrains Mono".into())),
    );
    ctx.set_style(style);
    ctx.set_zoom_factor(scale.clamp(0.8, 2.0));
}

pub fn apply_fonts(ctx: &Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "inter".into(),
        egui::FontData::from_static(include_bytes!("../../assets/fonts/InterVariable.ttf")).into(),
    );
    fonts.font_data.insert(
        "jetbrains_mono".into(),
        egui::FontData::from_static(include_bytes!(
            "../../assets/fonts/JetBrainsMono-Regular.ttf"
        ))
        .into(),
    );
    if let Some(family) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
        family.insert(0, "inter".into());
    }
    fonts.families.insert(
        egui::FontFamily::Name("JetBrains Mono".into()),
        vec!["jetbrains_mono".into()],
    );
    ctx.set_fonts(fonts);
}
