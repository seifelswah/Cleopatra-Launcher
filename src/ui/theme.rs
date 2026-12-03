use egui::{Color32, Context, CornerRadius, Stroke, Style, Visuals};
use std::sync::atomic::{AtomicBool, Ordering};

static DARK_MODE: AtomicBool = AtomicBool::new(true);

pub fn set_dark(dark: bool) {
    DARK_MODE.store(dark, Ordering::Relaxed);
}

pub fn is_dark() -> bool {
    DARK_MODE.load(Ordering::Relaxed)
}

// Dark palette (neutral black, no blue tint)
const BG_DARK: Color32 = Color32::from_rgb(8, 8, 10);
const BG_ALT_DARK: Color32 = Color32::from_rgb(16, 16, 18);
const SURFACE_DARK: Color32 = Color32::from_rgb(24, 24, 26);
const SURFACE_HOVER_DARK: Color32 = Color32::from_rgb(32, 32, 34);
const BORDER_DARK: Color32 = Color32::from_rgb(44, 44, 46);
const TEXT_DARK: Color32 = Color32::from_rgb(242, 242, 242);
const TEXT_DIM_DARK: Color32 = Color32::from_rgb(146, 152, 163);
const TEXT_FAINT_DARK: Color32 = Color32::from_rgb(107, 114, 128);

// Light (frosted) palette
const BG_LIGHT: Color32 = Color32::from_rgb(240, 241, 245);
const BG_ALT_LIGHT: Color32 = Color32::from_rgb(230, 231, 237);
const SURFACE_LIGHT: Color32 = Color32::from_rgb(255, 255, 255);
const SURFACE_HOVER_LIGHT: Color32 = Color32::from_rgb(245, 246, 248);
const BORDER_LIGHT: Color32 = Color32::from_rgb(216, 217, 224);
const TEXT_LIGHT: Color32 = Color32::from_rgb(17, 17, 17);
const TEXT_DIM_LIGHT: Color32 = Color32::from_rgb(90, 95, 107);
const TEXT_FAINT_LIGHT: Color32 = Color32::from_rgb(138, 143, 154);

pub fn bg() -> Color32 {
    if is_dark() {
        BG_DARK
    } else {
        BG_LIGHT
    }
}
pub fn bg_alt() -> Color32 {
    if is_dark() {
        BG_ALT_DARK
    } else {
        BG_ALT_LIGHT
    }
}

/// Background used by the navigation sidebar: lighter than the main canvas in
/// dark mode and darker in light mode so it reads as a distinct rail.
pub fn sidebar_bg() -> Color32 {
    if is_dark() {
        SURFACE_DARK
    } else {
        BG_ALT_LIGHT
    }
}
pub fn surface() -> Color32 {
    if is_dark() {
        SURFACE_DARK
    } else {
        SURFACE_LIGHT
    }
}
pub fn surface_hover() -> Color32 {
    if is_dark() {
        SURFACE_HOVER_DARK
    } else {
        SURFACE_HOVER_LIGHT
    }
}
pub fn border() -> Color32 {
    if is_dark() {
        BORDER_DARK
    } else {
        BORDER_LIGHT
    }
}
pub fn text() -> Color32 {
    if is_dark() {
        TEXT_DARK
    } else {
        TEXT_LIGHT
    }
}
pub fn text_dim() -> Color32 {
    if is_dark() {
        TEXT_DIM_DARK
    } else {
        TEXT_DIM_LIGHT
    }
}
pub fn text_faint() -> Color32 {
    if is_dark() {
        TEXT_FAINT_DARK
    } else {
        TEXT_FAINT_LIGHT
    }
}

pub const ACCENT: Color32 = Color32::from_rgb(122, 90, 248);
/// Deep tones offered as one-click replacements for the default accent.
pub const ACCENT_PRESETS: &[(&str, Color32)] = &[
    ("Violet", ACCENT),
    ("Indigo", Color32::from_rgb(78, 104, 208)),
    ("Teal", Color32::from_rgb(48, 138, 128)),
    ("Emerald", Color32::from_rgb(58, 140, 90)),
    ("Rose", Color32::from_rgb(176, 78, 108)),
    ("Amber", Color32::from_rgb(168, 126, 56)),
];
pub const SUCCESS: Color32 = Color32::from_rgb(94, 154, 107);
pub const ERROR: Color32 = Color32::from_rgb(181, 82, 74);
pub const WARNING: Color32 = Color32::from_rgb(179, 138, 62);

// Back-compat const aliases (light default) for any external reference; prefer functions.
// (kept for storage tests that reference theme constants via crate::ui::theme::bg()? none)

pub fn apply(ctx: &Context, accent: Color32, scale: f32, translucent: bool) {
    let alpha: u8 = if translucent { 210 } else { 255 };
    let bg = Color32::from_rgba_unmultiplied(bg().r(), bg().g(), bg().b(), alpha);
    let bg_alt = Color32::from_rgba_unmultiplied(bg_alt().r(), bg_alt().g(), bg_alt().b(), alpha);
    let surface =
        Color32::from_rgba_unmultiplied(surface().r(), surface().g(), surface().b(), alpha);
    let surface_hover = Color32::from_rgba_unmultiplied(
        surface_hover().r(),
        surface_hover().g(),
        surface_hover().b(),
        alpha,
    );
    let mut style = Style::default();
    let mut visuals = if is_dark() {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    visuals.dark_mode = is_dark();
    visuals.override_text_color = Some(text());
    visuals.panel_fill = bg;
    visuals.window_fill = surface;
    visuals.widgets.noninteractive.bg_fill = bg;
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(4);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, text());
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, border());
    visuals.widgets.inactive.bg_fill = surface;
    visuals.widgets.inactive.corner_radius = CornerRadius::same(4);
    visuals.widgets.inactive.weak_bg_fill = surface;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, border());
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, text());
    visuals.widgets.hovered.bg_fill = surface_hover;
    visuals.widgets.hovered.corner_radius = CornerRadius::same(4);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, border());
    visuals.widgets.hovered.expansion = 0.0;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, text());
    visuals.widgets.active.bg_fill = bg_alt;
    visuals.widgets.active.corner_radius = CornerRadius::same(4);
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, text());
    visuals.selection.bg_fill = accent.gamma_multiply(0.28);
    visuals.selection.stroke = Stroke::new(1.0_f32, text());
    visuals.hyperlink_color = accent;
    visuals.extreme_bg_color = bg_alt;
    visuals.faint_bg_color = bg_alt;
    visuals.window_stroke = Stroke::new(1.0_f32, border());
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
