//! Colours and fonts.

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Visuals};
use std::sync::Arc;

pub const STAGE: Color32 = Color32::from_rgb(18, 23, 26);
pub const PANEL: Color32 = Color32::from_rgb(28, 35, 39);
pub const RAISED: Color32 = Color32::from_rgb(42, 51, 56);
pub const LINE: Color32 = Color32::from_rgb(52, 62, 67);
pub const TEXT: Color32 = Color32::from_rgb(232, 228, 218);
pub const MUTED: Color32 = Color32::from_rgb(158, 168, 170);
pub const RIGHT_HAND: Color32 = Color32::from_rgb(233, 168, 66);
pub const LEFT_HAND: Color32 = Color32::from_rgb(92, 168, 214);
pub const GOOD: Color32 = Color32::from_rgb(112, 196, 128);
pub const BAD: Color32 = Color32::from_rgb(232, 104, 86);
pub const WHITE_KEY: Color32 = Color32::from_rgb(238, 234, 224);
pub const BLACK_KEY: Color32 = Color32::from_rgb(30, 32, 34);
pub const INK: Color32 = Color32::from_rgb(24, 26, 28);
/// Sheet music background and the darker status colours used on it.
pub const PAPER: Color32 = Color32::from_rgb(246, 242, 232);
pub const STAFF_LINE: Color32 = Color32::from_rgb(112, 108, 100);
pub const GOOD_INK: Color32 = Color32::from_rgb(30, 130, 62);
pub const BAD_INK: Color32 = Color32::from_rgb(190, 48, 34);
pub const NEXT_INK: Color32 = Color32::from_rgb(178, 98, 0);

/// Font family with clefs, rests and accidentals.
pub fn music() -> FontFamily {
    FontFamily::Name("music".into())
}

pub fn apply(ctx: &egui::Context) {
    // Both fonts ship with Windows. Elsewhere the egui default fonts are used.
    let mut fonts = FontDefinitions::default();
    let defaults = fonts.families.get(&FontFamily::Proportional);
    let mut music_fonts = defaults.cloned().unwrap_or_default();
    if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/seguisym.ttf") {
        let data = Arc::new(FontData::from_owned(bytes));
        fonts.font_data.insert("symbols".to_owned(), data);
        music_fonts.insert(0, "symbols".to_owned());
    }
    fonts.families.insert(music(), music_fonts);
    if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/segoeui.ttf") {
        let data = Arc::new(FontData::from_owned(bytes));
        fonts.font_data.insert("segoe".to_owned(), data);
        if let Some(family) = fonts.families.get_mut(&FontFamily::Proportional) {
            family.insert(0, "segoe".to_owned());
        }
    }
    ctx.set_fonts(fonts);

    let mut visuals = Visuals::dark();
    visuals.panel_fill = PANEL;
    visuals.window_fill = PANEL;
    visuals.extreme_bg_color = STAGE;
    visuals.override_text_color = Some(TEXT);
    visuals.selection.bg_fill = Color32::from_rgb(92, 70, 32);
    visuals.selection.stroke = Stroke::new(1.0_f32, RIGHT_HAND);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, LINE);
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = CornerRadius::same(4);
    }
    visuals.widgets.inactive.weak_bg_fill = RAISED;
    visuals.widgets.inactive.bg_fill = RAISED;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, Color32::from_rgb(78, 92, 98));
    ctx.set_theme(egui::Theme::Dark);
    ctx.set_visuals(visuals);
    ctx.style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        // One height for all controls keeps rows aligned.
        style.spacing.interact_size.y = 30.0;
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        for (text_style, font) in &mut style.text_styles {
            font.size = match text_style {
                egui::TextStyle::Heading => 24.0,
                egui::TextStyle::Small => 12.0,
                _ => 15.0,
            };
        }
    });
}
