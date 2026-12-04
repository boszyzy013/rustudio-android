//! The editor's colours: iOS-inspired liquid glass dark theme.
//! Panel #191a1f, headers #202227, menu bar #272930, fields #2c2d33,
//! active tab #33343a, dividers #353741, accent #335fff.
//! Semua widget pakai corner radius besar ala iOS, animasi smooth.

use egui::{Color32, CornerRadius, Stroke};

pub const BG: Color32 = Color32::from_rgb(18, 18, 22);
pub const PANEL: Color32 = Color32::from_rgb(22, 23, 28);
pub const PANEL_ALT: Color32 = Color32::from_rgb(40, 42, 50);
pub const PANEL_DARK: Color32 = Color32::from_rgb(28, 30, 36);
/// The menu bar.
pub const MENU_BAR: Color32 = Color32::from_rgb(32, 34, 42);
/// The selected ribbon tab / toggled tool.
pub const ACTIVE_TAB: Color32 = Color32::from_rgb(48, 50, 62);
pub const DIVIDER: Color32 = Color32::from_rgb(55, 58, 72);
pub const TEXT: Color32 = Color32::from_rgb(220, 222, 228);
pub const TEXT_DIM: Color32 = Color32::from_rgb(118, 120, 130);
pub const ACCENT: Color32 = Color32::from_rgb(51, 95, 255);
pub const SELECT: Color32 = Color32::from_rgb(25, 153, 255);
pub const SELECT_BG: Color32 = Color32::from_rgb(32, 56, 115);
pub const HOVER_BG: Color32 = Color32::from_rgba_unmultiplied(255, 255, 255, 14);
/// 3D hover outline (Studio's "Hover Over Color").
pub const HOVER_3D: Color32 = Color32::from_rgb(179, 230, 255);
pub const WARN: Color32 = Color32::from_rgb(240, 200, 90);
pub const ERROR: Color32 = Color32::from_rgb(240, 96, 86);

/// Corner radius default panel (iOS-style bulat).
pub const PANEL_RADIUS: u8 = 10;
/// Corner radius widget kecil (tombol, field).
pub const WIDGET_RADIUS: u8 = 8;
/// Corner radius popup / window.
pub const WINDOW_RADIUS: u8 = 14;

pub fn apply(ctx: &egui::Context) {
    let mut style = (*ctx.global_style()).clone();
    let v = &mut style.visuals;
    *v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = Color32::from_rgba_unmultiplied(28, 30, 38, 240);
    v.extreme_bg_color = PANEL_DARK;
    v.faint_bg_color = Color32::from_rgb(26, 28, 34);
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = SELECT_BG;
    v.selection.stroke = Stroke::new(1.0, SELECT);
    v.hyperlink_color = ACCENT;

    // iOS-style corner radius.
    v.window_corner_radius = CornerRadius::same(WINDOW_RADIUS);
    v.menu_corner_radius = CornerRadius::same(WINDOW_RADIUS);

    // Window shadow lebih lembut.
    v.window_shadow = egui::epaint::Shadow {
        offset: egui::Vec2::new(0.0, 4.0),
        blur: 20.0,
        spread: 0.0,
        color: Color32::from_black_alpha(80),
    };
    v.popup_shadow = egui::epaint::Shadow {
        offset: egui::Vec2::new(0.0, 2.0),
        blur: 12.0,
        spread: 0.0,
        color: Color32::from_black_alpha(60),
    };

    v.widgets.noninteractive.bg_stroke = Stroke::new(0.5, DIVIDER);
    v.widgets.noninteractive.bg_fill = PANEL;
    v.widgets.noninteractive.weak_bg_fill = PANEL;

    v.widgets.inactive.weak_bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 10);
    v.widgets.inactive.bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 10);
    v.widgets.inactive.bg_stroke = Stroke::new(0.5, Color32::from_white_alpha(20));

    v.widgets.hovered.weak_bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 20);
    v.widgets.hovered.bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 20);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_white_alpha(40));

    v.widgets.active.weak_bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 30);
    v.widgets.active.bg_fill = SELECT_BG;
    v.widgets.active.bg_stroke = Stroke::new(1.0, Color32::from_white_alpha(60));

    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = CornerRadius::same(WIDGET_RADIUS);
    }

    style.spacing.item_spacing = egui::vec2(6.0, 4.0);
    // Smooth animation (bukan 0.0 seperti Studio default).
    style.animation_time = 0.12;
    style.spacing.button_padding = egui::vec2(8.0, 4.0);
    ctx.set_global_style(style);
}

pub fn dock_style(style: &egui::Style) -> egui_dock::Style {
    let mut s = egui_dock::Style::from_egui(style);
    s.tab_bar.bg_fill = PANEL_DARK;
    s.tab_bar.hline_color = Color32::from_rgba_unmultiplied(255, 255, 255, 12);
    s.tab_bar.height = 26.0;
    // Studio's panels have a full-width title bar with the name centred.
    s.tab_bar.fill_tab_bar = true;
    s.tab.active.bg_fill = PANEL;
    s.tab.active.text_color = TEXT;
    s.tab.focused.bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 18);
    s.tab.focused.text_color = TEXT;
    s.tab.inactive.bg_fill = PANEL_DARK;
    s.tab.inactive.text_color = TEXT_DIM;
    s.tab.hovered.bg_fill = Color32::from_rgba_unmultiplied(255, 255, 255, 14);
    s.tab.tab_body.bg_fill = PANEL;
    s.tab.tab_body.inner_margin = egui::Margin::same(4);
    s.separator.width = 2.0;
    s.separator.color_idle = DIVIDER;
    s.separator.color_hovered = ACCENT;
    s.separator.color_dragged = SELECT;
    s.overlay.selection_color = ACCENT.gamma_multiply(0.4);
    s
}
