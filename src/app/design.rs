//! Shared studio palette, typography and controls. No external assets or fonts.
use super::*;
pub const CANVAS: Color32 = Color32::from_rgb(22, 25, 24);
pub const PANEL: Color32 = Color32::from_rgb(30, 34, 32);
pub const SURFACE: Color32 = Color32::from_rgb(38, 43, 40);
pub const LINE: Color32 = Color32::from_rgb(53, 60, 55);
pub const TEXT: Color32 = Color32::from_rgb(229, 231, 221);
pub const MUTED: Color32 = Color32::from_rgb(151, 163, 153);
pub const ACCENT: Color32 = Color32::from_rgb(216, 190, 144);
pub const INK: Color32 = Color32::from_rgb(33, 37, 31);
pub const SUCCESS: Color32 = Color32::from_rgb(145, 178, 151);
pub fn apply(ctx: &egui::Context) {
    let mut style = (*ctx.style()).clone();
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = PANEL;
    style.visuals.window_fill = PANEL;
    style.visuals.extreme_bg_color = CANVAS;
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.selection.bg_fill = Color32::from_rgb(91, 79, 53);
    style.visuals.selection.stroke = Stroke::new(1., ACCENT);
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1., LINE);
    for v in [
        &mut style.visuals.widgets.inactive,
        &mut style.visuals.widgets.hovered,
        &mut style.visuals.widgets.active,
        &mut style.visuals.widgets.open,
    ] {
        v.corner_radius = egui::CornerRadius::same(6);
        v.bg_stroke = Stroke::new(1., LINE);
        v.fg_stroke = Stroke::new(1., TEXT);
    }
    style.visuals.widgets.inactive.bg_fill = SURFACE;
    style.visuals.widgets.inactive.weak_bg_fill = SURFACE;
    style.visuals.widgets.hovered.bg_fill = Color32::from_rgb(51, 59, 53);
    style.visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(51, 59, 53);
    style.visuals.widgets.hovered.bg_stroke = Stroke::new(1., Color32::from_rgb(99, 111, 95));
    style.visuals.widgets.active.bg_fill = Color32::from_rgb(75, 72, 53);
    style.visuals.widgets.active.weak_bg_fill = Color32::from_rgb(75, 72, 53);
    style.spacing.item_spacing = Vec2::new(7., 7.);
    style.spacing.button_padding = Vec2::new(10., 5.);
    style.spacing.interact_size.y = 26.;
    style.spacing.slider_width = 130.;
    style.spacing.window_margin = egui::Margin::same(16);
    for (kind, size) in [
        (egui::TextStyle::Body, 13.),
        (egui::TextStyle::Button, 12.),
        (egui::TextStyle::Small, 11.),
        (egui::TextStyle::Heading, 19.),
        (egui::TextStyle::Monospace, 12.),
    ] {
        style
            .text_styles
            .insert(kind, egui::FontId::proportional(size));
    }
    style.spacing.scroll = egui::style::ScrollStyle::solid();
    style.spacing.scroll.bar_width = 4.;
    ctx.set_style(style);
}
pub fn primary(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(text).strong().color(INK))
            .fill(ACCENT)
            .stroke(Stroke::NONE),
    )
}
pub fn quiet(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(egui::Button::new(text).frame(false))
}
pub fn eyebrow(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).size(10.).strong().color(MUTED));
}
pub fn section(ui: &mut egui::Ui, text: &str) {
    ui.add_space(8.);
    ui.add(egui::Separator::default().spacing(5.));
    eyebrow(ui, text);
}

pub fn group() -> egui::Frame {
    egui::Frame::new()
        .fill(PANEL)
        .stroke(Stroke::new(1., LINE))
        .corner_radius(8)
        .inner_margin(egui::Margin::symmetric(6, 4))
}
pub fn toggle(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    ui.add(
        egui::Button::new(egui::RichText::new(label).color(if active { ACCENT } else { TEXT }))
            .fill(if active {
                Color32::from_rgb(62, 57, 42)
            } else {
                SURFACE
            })
            .stroke(Stroke::new(1., if active { ACCENT } else { LINE })),
    )
}

/// Small, consistently placed per-control reset; defaults remain visible but disabled.
pub fn reset(ui: &mut egui::Ui, changed: bool, description: &str) -> egui::Response {
    ui.add_enabled(
        changed,
        egui::Button::new(egui::RichText::new("Reset").size(11.)).frame(false),
    )
    .on_hover_text(description)
}
