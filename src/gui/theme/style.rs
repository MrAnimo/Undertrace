
use eframe::egui;

use super::palette::ThemePalette;

#[derive(Debug, Clone, Copy)]
pub struct StyleConfig {
    pub corner_radius: f32,
    pub spacing: f32,
    pub item_spacing: f32,
    pub window_margin: f32,
}

impl Default for StyleConfig {
    fn default() -> Self {
        Self {
            corner_radius: 12.0,
            spacing: 12.0,
            item_spacing: 8.0,
            window_margin: 16.0,
        }
    }
}


pub fn apply_style(
    ctx: &egui::Context,
    config: &StyleConfig,
    palette: &ThemePalette,
) {
    ctx.global_style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(
            config.item_spacing,
            config.item_spacing,
        );

        style.spacing.window_margin = egui::Margin::same(
            config.window_margin as i8,
        );

        style.spacing.button_padding = egui::vec2(
            config.spacing,
            config.spacing / 2.0,
        );

        style.visuals.window_fill = palette.background;
        style.visuals.panel_fill = palette.background;
        style.visuals.extreme_bg_color = palette.surface;
        style.visuals.faint_bg_color = palette.surface_hover;
        style.visuals.override_text_color = Some(palette.foreground);

        style.visuals.widgets.noninteractive.bg_fill = palette.surface;
        style.visuals.widgets.noninteractive.fg_stroke.color =
            palette.foreground;

        style.visuals.widgets.inactive.bg_fill = palette.surface;
        style.visuals.widgets.inactive.fg_stroke.color =
            palette.foreground;

        style.visuals.widgets.hovered.bg_fill = palette.surface_hover;
        style.visuals.widgets.hovered.fg_stroke.color =
            palette.accent;

        style.visuals.widgets.active.bg_fill = palette.accent;
        style.visuals.widgets.active.fg_stroke.color =
            palette.background;

        style.visuals.widgets.open.bg_fill = palette.surface_hover;
        style.visuals.widgets.open.fg_stroke.color =
            palette.accent;

        let radius = egui::CornerRadius::same(
            config.corner_radius as u8,
        );

        style.visuals.window_corner_radius = radius;

        style.visuals.widgets.noninteractive.corner_radius = radius;
        style.visuals.widgets.inactive.corner_radius = radius;
        style.visuals.widgets.hovered.corner_radius = radius;
        style.visuals.widgets.active.corner_radius = radius;
        style.visuals.widgets.open.corner_radius = radius;
    });
}
