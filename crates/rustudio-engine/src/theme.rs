//! The editor's colours: Roblox Studio's dark theme, sampled from a
//! screenshot of Studio (offline Studio) — panel #191a1f, headers #202227, menu bar
//! #272930, fields #2c2d33, active tab #33343a, dividers #353741, accent
//! #335fff (the Play button) — and Studio's "Select Color" (0.1, 0.6, 1) /
//! "Hover Over Color" (0.7, 0.9, 1) settings. rustudio's name and icons stay
//! its own.

use egui::{Color32, CornerRadius, Stroke};

pub const BG: Color32 = Color32::from_rgb(25, 26, 31);
pub const PANEL: Color32 = Color32::from_rgb(25, 26, 31);
pub const PANEL_ALT: Color32 = Color32::from_rgb(44, 45, 51);
pub const PANEL_DARK: Color32 = Color32::from_rgb(32, 34, 39);
/// The menu bar.
pub const MENU_BAR: Color32 = Color32::from_rgb(39, 41, 48);
/// The selected ribbon tab / toggled tool.
pub const ACTIVE_TAB: Color32 = Color32::from_rgb(51, 52, 58);
pub const DIVIDER: Color32 = Color32::from_rgb(53, 55, 65);
pub const TEXT: Color32 = Color32::from_rgb(222, 223, 226);
pub const TEXT_DIM: Color32 = Color32::from_rgb(125, 127, 132);
pub const ACCENT: Color32 = Color32::from_rgb(51, 95, 255);
pub const SELECT: Color32 = Color32::from_rgb(25, 153, 255);
pub const SELECT_BG: Color32 = Color32::from_rgb(38, 62, 120);
pub const HOVER_BG: Color32 = Color32::from_rgb(44, 45, 51);
/// 3D hover outline (Studio's "Hover Over Color").
pub const HOVER_3D: Color32 = Color32::from_rgb(179, 230, 255);
/// The Device Simulator (sampled from Studio 0.748's captures): its bar,
/// the bar's pills (light while their menu is open), the device frame's
/// black and dark grey bodies, its side buttons and side frame, and the
/// speaker, camera and home button in older bezels.
pub const DEVICE_BAR_BG: Color32 = Color32::from_rgb(19, 18, 21);
pub const DEVICE_PILL_BG: Color32 = Color32::from_rgb(40, 42, 47);
pub const DEVICE_PILL_OPEN_BG: Color32 = Color32::from_rgb(237, 238, 241);
pub const DEVICE_FRAME_BODY: Color32 = Color32::from_rgb(0, 0, 0);
pub const DEVICE_FRAME_BODY_GREY: Color32 = Color32::from_rgb(11, 11, 11);
pub const DEVICE_SIDE_BUTTON: Color32 = Color32::from_rgb(42, 42, 42);
pub const DEVICE_BEZEL_FEATURE: Color32 = Color32::from_rgb(30, 30, 30);
/// The size chip in the device dropdown.
pub const DEVICE_CHIP_BG: Color32 = Color32::from_rgb(44, 46, 52);
pub const WARN: Color32 = Color32::from_rgb(240, 200, 90);
pub const ERROR: Color32 = Color32::from_rgb(240, 96, 86);

/// iOS liquid-glass palette used globally.
/// Only from_rgb() is const in this egui version; RGBA helpers are inline fns.
pub const IOS_BG: Color32 = Color32::from_rgb(10, 10, 14);
pub const IOS_TEXT: Color32 = Color32::from_rgb(245, 245, 247);
pub const IOS_TEXT_DIM: Color32 = Color32::from_rgb(142, 142, 147);
pub const IOS_R: u8 = 14;
/// Corner radius widget kecil (tombol, field) — matches src/theme.rs.
pub const WIDGET_RADIUS: u8 = 8;
/// Corner radius panel.
pub const PANEL_RADIUS: u8 = 10;
/// Corner radius popup / window.
pub const WINDOW_RADIUS: u8 = 14;
#[inline(always)] pub fn ios_glass()       -> Color32 { Color32::from_rgba_unmultiplied(34, 34, 42, 160) }
#[inline(always)] pub fn ios_glass_hover() -> Color32 { Color32::from_rgba_unmultiplied(52, 52, 62, 180) }
#[inline(always)] pub fn ios_border()      -> Color32 { Color32::from_white_alpha(32) }

pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut style = (*ctx.global_style()).clone();
    let v = &mut style.visuals;
    *v = egui::Visuals::dark();

    // --- Liquid Glass global palette ---
    // All surfaces: near-black, no hard white panel_fill.
    v.panel_fill        = IOS_BG;
    v.window_fill       = ios_glass();
    v.extreme_bg_color  = Color32::from_rgba_unmultiplied(0, 0, 0, 180);
    v.faint_bg_color    = Color32::from_rgb(18, 18, 22);
    v.override_text_color = Some(IOS_TEXT);
    v.selection.bg_fill = Color32::from_white_alpha(55);
    v.selection.stroke  = Stroke::new(1.0, IOS_TEXT);
    v.hyperlink_color   = ACCENT;

    // All windows/menus: rounded, glass.
    v.window_corner_radius = CornerRadius::same(IOS_R);
    v.menu_corner_radius   = CornerRadius::same(IOS_R);
    v.window_shadow        = egui::Shadow::NONE;
    v.popup_shadow         = egui::Shadow::NONE;

    // All widget corners: 10 pt (no more square edges anywhere).
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius  = CornerRadius::same(10);
        w.bg_stroke      = Stroke::new(1.0, ios_border());
    }
    v.widgets.noninteractive.bg_fill   = ios_glass();
    v.widgets.noninteractive.weak_bg_fill = ios_glass();
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, IOS_TEXT);
    v.widgets.inactive.bg_fill         = ios_glass();
    v.widgets.inactive.weak_bg_fill    = ios_glass();
    v.widgets.hovered.bg_fill          = ios_glass_hover();
    v.widgets.hovered.weak_bg_fill     = ios_glass_hover();
    v.widgets.hovered.bg_stroke        = Stroke::new(1.0, Color32::from_white_alpha(60));
    v.widgets.active.bg_fill           = Color32::from_white_alpha(44);
    v.widgets.active.weak_bg_fill      = Color32::from_white_alpha(44);
    v.widgets.active.bg_stroke         = Stroke::new(1.0, Color32::from_white_alpha(80));

    // Scroll bars: thin floating iOS style.
    style.spacing.scroll = egui::style::ScrollStyle::floating();
    style.spacing.scroll.bar_width = 3.0;
    style.spacing.item_spacing  = egui::vec2(6.0, 4.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    // Keep instant transitions so the editor never looks frozen.
    style.animation_time = 0.0;
    ctx.set_global_style(style);
}

pub fn dock_style(style: &egui::Style) -> egui_dock::Style {
    let mut s = egui_dock::Style::from_egui(style);
    // Tab bar: glass dark, no hard lines.
    let glass  = Color32::from_rgba_unmultiplied(18, 18, 24, 200);
    let glass2 = Color32::from_rgba_unmultiplied(30, 30, 38, 210);
    let border = Color32::from_white_alpha(22);
    s.tab_bar.bg_fill      = glass;
    s.tab_bar.hline_color  = border;
    s.tab_bar.height       = 28.0;
    s.tab_bar.fill_tab_bar = true;
    // Active / focused tab: slightly lighter glass, no box.
    s.tab.active.bg_fill    = glass2;
    s.tab.active.text_color = Color32::from_rgb(245, 245, 247);
    s.tab.focused.bg_fill   = glass2;
    s.tab.focused.text_color = Color32::from_rgb(245, 245, 247);
    s.tab.inactive.bg_fill  = glass;
    s.tab.inactive.text_color = Color32::from_rgb(142, 142, 147);
    s.tab.hovered.bg_fill   = Color32::from_rgba_unmultiplied(50, 50, 62, 220);
    s.tab.tab_body.bg_fill  = Color32::from_rgba_unmultiplied(10, 10, 14, 255);
    s.tab.tab_body.inner_margin = egui::Margin::same(4);
    // Separator: near-invisible, thin.
    s.separator.width          = 1.0;
    s.separator.color_idle     = border;
    s.separator.color_hovered  = ACCENT;
    s.separator.color_dragged  = SELECT;
    s.overlay.selection_color  = ACCENT.gamma_multiply(0.3);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn studio_style_survives_system_theme_changes() {
        let ctx = egui::Context::default();
        apply(&ctx);

        for system_theme in [egui::Theme::Light, egui::Theme::Dark, egui::Theme::Light] {
            let input = egui::RawInput {
                system_theme: Some(system_theme),
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                assert_eq!(ctx.theme(), egui::Theme::Dark);
                assert!(ui.visuals().dark_mode);
                assert_eq!(ui.visuals().widgets.inactive.bg_fill, PANEL_ALT);
                assert_eq!(ui.visuals().override_text_color, Some(TEXT));
            });
            output.textures_delta.clear();
        }
    }
}
