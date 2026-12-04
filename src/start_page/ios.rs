//! An iOS-style "liquid glass" look for the Start Page: black and grey, round
//! corners everywhere (no square edges), and motion that eases instead of
//! snapping.
//!
//! egui has no backdrop blur, so the glass is painted: a dark tint, a soft
//! sheen from the top, a thin bright rim and a faint shadow, laid over a dark
//! backdrop with slowly drifting grey glows for the glass to sit on.
//!
//! Motion is driven by [`smooth`], an exponential ease toward a target that
//! can be interrupted at any moment (hover that ends half-way turns around
//! without a jump), which is how UIKit's springs feel.

use egui::{Align2, Color32, CornerRadius, FontId, Id, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

pub const TEXT: Color32 = Color32::from_rgb(245, 245, 247);
pub const TEXT_DIM: Color32 = Color32::from_rgb(142, 142, 147);
/// The bright button: iOS's light grey "filled" button.
pub const SILVER: Color32 = Color32::from_rgb(232, 232, 237);
/// Text on the bright button.
pub const INK: Color32 = Color32::from_rgb(12, 12, 14);

/// A corner radius in points (the tessellator clamps it to half the shortest
/// side, so a large value on a short rect is a capsule).
pub fn radius(r: f32) -> CornerRadius {
    CornerRadius::same(r.round().clamp(0.0, 255.0) as u8)
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Cubic ease-out: fast start, soft landing.
pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(3)
}

fn on(b: bool) -> f32 {
    if b {
        1.0
    } else {
        0.0
    }
}

/// Blends two opaque colours.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

/// Eases a stored value toward `target` (`rate` ~ 10 slow … 30 snappy, per
/// second). The first call returns `target` at once. Keeps the frame loop
/// going until it has arrived.
pub fn smooth(ctx: &egui::Context, id: Id, target: f32, rate: f32) -> f32 {
    let dt = ctx.input(|i| i.stable_dt).clamp(0.0, 0.05);
    let cur: f32 = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(id, || target));
    let mut next = cur + (target - cur) * (1.0 - (-rate * dt).exp());
    if (target - next).abs() < 0.002 {
        next = target;
    }
    ctx.data_mut(|d| d.insert_temp(id, next));
    if next != target {
        ctx.request_repaint();
    }
    next
}

/// 0 → 1 over ~0.35s, `delay` seconds after the thing was first
/// drawn (fade-and-rise-in; stagger neighbours with the delay).
/// Pakai ease_out cubic untuk feel iOS yang natural.
pub fn appear(ctx: &egui::Context, id: Id, delay: f32) -> f32 {
    let now = ctx.input(|i| i.time);
    let t0: f64 = ctx.data_mut(|d| *d.get_temp_mut_or_insert_with(id, || now));
    let t = ((now - t0) as f32 - delay) / 0.35; // Lebih cepat dari 0.5
    if t < 1.0 {
        ctx.request_repaint();
    }
    ease_out(t)
}

pub fn text_width(ui: &Ui, text: &str, font: &FontId) -> f32 {
    ui.painter().layout_no_wrap(text.to_string(), font.clone(), Color32::WHITE).size().x
}

/// The Start Page's widget style: round, grey, thin floating scroll bars.
pub fn style(ui: &mut Ui) {
    {
        let s = ui.spacing_mut();
        s.button_padding = Vec2::new(16.0, 8.0);
        s.item_spacing = Vec2::new(10.0, 8.0);
        s.interact_size.y = 34.0;
        s.scroll = egui::style::ScrollStyle::floating();
    }
    let v = ui.visuals_mut();
    v.override_text_color = Some(TEXT);
    v.extreme_bg_color = Color32::from_rgba_unmultiplied(0, 0, 0, 120);
    v.window_fill = Color32::from_rgb(34, 34, 38);
    v.window_corner_radius = radius(22.0);
    v.menu_corner_radius = radius(18.0);
    v.selection.bg_fill = Color32::from_white_alpha(60);
    v.selection.stroke = Stroke::new(1.0, TEXT);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = radius(15.0);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, Color32::from_white_alpha(20));
    v.widgets.inactive.bg_fill = Color32::from_white_alpha(18);
    v.widgets.inactive.weak_bg_fill = Color32::from_white_alpha(18);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, Color32::from_white_alpha(30));
    v.widgets.hovered.bg_fill = Color32::from_white_alpha(32);
    v.widgets.hovered.weak_bg_fill = Color32::from_white_alpha(32);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_white_alpha(60));
    v.widgets.active.bg_fill = Color32::from_white_alpha(44);
    v.widgets.active.weak_bg_fill = Color32::from_white_alpha(44);
    v.widgets.active.bg_stroke = Stroke::new(1.0, Color32::from_white_alpha(80));
}

/// Style ringan untuk panel editor: corner bulat, warna konsisten, animasi smooth.
/// Dipanggil per-panel, tidak mengganti style global.
pub fn panel_style(ctx: &mut egui::Context) {
    let theme = ctx.theme();
    let mut s = (*ctx.style_of(theme)).clone();
    for w in [&mut s.visuals.widgets.noninteractive, &mut s.visuals.widgets.inactive,
              &mut s.visuals.widgets.hovered, &mut s.visuals.widgets.active,
              &mut s.visuals.widgets.open] {
        w.corner_radius = radius(10.0);
        w.bg_stroke = Stroke::new(0.5, Color32::from_white_alpha(16));
    }
    s.visuals.window_corner_radius = radius(16.0);
    s.visuals.menu_corner_radius = radius(14.0);
    // Smooth animation untuk panel editor juga.
    s.animation_time = 0.10;
    ctx.set_style_of(theme, s);
}

/// Context menu iOS-style: glass, bulat, tanpa border kotak.
pub fn context_menu_style(ui: &mut egui::Ui) {
    ui.spacing_mut().button_padding = Vec2::new(14.0, 10.0);
    ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);
    let v = ui.visuals_mut();
    v.window_fill = Color32::from_rgba_unmultiplied(28, 28, 32, 230);
    v.window_corner_radius = radius(18.0);
    v.window_shadow = egui::epaint::Shadow::NONE;
    v.popup_shadow = egui::epaint::Shadow::NONE;
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive,
              &mut v.widgets.hovered, &mut v.widgets.active] {
        w.corner_radius = radius(12.0);
        w.bg_stroke = Stroke::new(0.0, Color32::TRANSPARENT);
    }
    v.widgets.hovered.bg_fill = Color32::from_white_alpha(28);
    v.widgets.active.bg_fill = Color32::from_white_alpha(44);
}

/// A soft radial glow: stacked circles, each adding a little light.
fn glow(p: &Painter, c: Pos2, r: f32, rings: u32, alpha: u8) {
    for i in 0..rings {
        let k = i as f32 / rings as f32;
        p.circle_filled(c, r * (1.0 - k * 0.92), Color32::from_white_alpha(alpha));
    }
}

/// The page's background: black falling to dark grey, with three grey glows
/// drifting slowly (the glass has something to sit on, and it moves).
pub fn backdrop(ui: &Ui, rect: Rect) {
    let p = ui.painter();
    let top = Color32::from_rgb(6, 6, 8);
    let bottom = Color32::from_rgb(28, 28, 32);
    let mut m = egui::Mesh::default();
    m.colored_vertex(rect.left_top(), top);
    m.colored_vertex(rect.right_top(), top);
    m.colored_vertex(rect.right_bottom(), bottom);
    m.colored_vertex(rect.left_bottom(), bottom);
    m.add_triangle(0, 1, 2);
    m.add_triangle(0, 2, 3);
    p.add(egui::Shape::mesh(m));

    let t = ui.input(|i| i.time) as f32;
    let (w, h) = (rect.width(), rect.height());
    let big = w.max(h);
    let orbs = [(0.20, 0.28, 0.0, 0.34), (0.82, 0.16, 2.1, 0.28), (0.62, 0.95, 4.2, 0.38)];
    let p = p.with_clip_rect(rect);
    for (fx, fy, ph, size) in orbs {
        let c = Pos2::new(
            rect.min.x + w * (fx + 0.06 * (t * 0.17 + ph).sin()),
            rect.min.y + h * (fy + 0.06 * (t * 0.13 + ph * 1.3).cos()),
        );
        glow(&p, c, big * size, 14, 2);
    }
    // Slow drift: ~30 fps is plenty and spares the battery.
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
}

fn shadow(p: &Painter, r: Rect, rad: f32, strength: f32) {
    // Shadow halus: hanya di bawah, tidak bocor keluar dan tidak bikin kotak tebal.
    // Pakai opacity rendah per layer supaya natural.
    let clip = p.clip_rect();
    let p2 = p.with_clip_rect(clip.expand(24.0));
    for i in 0..5u8 {
        let k = i as f32;
        let expand = k * 1.8;
        let offset_y = 2.0 + strength * 3.0 + k * 1.5;
        let alpha = 4u8 + (strength * 6.0) as u8;
        p2.rect_filled(
            r.expand(expand).translate(Vec2::new(0.0, offset_y)),
            radius((rad + expand).min(255.0)),
            Color32::from_black_alpha(alpha),
        );
    }
}

/// A pane of dark glass. `lift` (0…1) brightens it, as when hovered.
/// Liquid glass: sedikit transparan, abu-abu gelap, hitam masih terlihat.
pub fn glass(p: &Painter, r: Rect, rad: f32, lift: f32) {
    let lift = lift.clamp(0.0, 1.0);
    shadow(p, r, rad, lift);

    // Base: abu-abu gelap dengan alpha cukup tinggi supaya warna hitam/abu masih terlihat.
    p.rect_filled(r, radius(rad), Color32::from_rgba_unmultiplied(28, 28, 36, 175));
    // Overlay putih tipis untuk efek glass (liquid glass lebih transparent dari biasa).
    p.rect_filled(r, radius(rad), Color32::from_white_alpha((8 + (lift * 10.0) as u8)));

    // Noise/texture halus dengan beberapa lapisan transparan.
    // Layer 1: bagian atas lebih terang (glass sheen dari atas).
    let top_h = (r.height() * 0.45).max(4.0);
    let top_rect = Rect::from_min_size(r.min, Vec2::new(r.width(), top_h));
    let top_cr = CornerRadius { nw: rad.round().min(255.0) as u8, ne: rad.round().min(255.0) as u8, sw: 0, se: 0 };
    // Gradient simulasi: beberapa lapisan makin gelap ke bawah.
    for i in 0..5u8 {
        let frac = 1.0 - i as f32 / 5.0;
        let h2 = (top_h * frac).max(1.0);
        let r2 = Rect::from_min_size(r.min, Vec2::new(r.width(), h2));
        p.rect_filled(r2, top_cr, Color32::from_white_alpha(3));
    }

    // Rim putih luar.
    p.rect_stroke(r, radius(rad), Stroke::new(0.75, Color32::from_white_alpha((30 + (lift * 28.0) as u8))), StrokeKind::Inside);
    // Rim hitam dalam (depth).
    p.rect_stroke(r.shrink(1.0), radius((rad - 1.0).max(0.0)), Stroke::new(0.5, Color32::from_black_alpha(30)), StrokeKind::Inside);

    // Specular highlight di tepi atas (liquid glass signature).
    let y = r.min.y + 0.75;
    p.line_segment(
        [Pos2::new(r.min.x + rad * 0.8, y), Pos2::new(r.max.x - rad * 0.8, y)],
        Stroke::new(1.0, Color32::from_white_alpha((65 + (lift * 45.0) as u8))),
    );
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// Bright silver capsule, dark text: the main action.
    Primary,
    /// Dark glass capsule.
    Glass,
    /// Nothing until hovered.
    Quiet,
}

/// A capsule button: grows a touch under the pointer, shrinks when pressed,
/// and eases back (never snaps).
pub fn button(ui: &mut Ui, text: &str, look: Look, size: Vec2, enabled: bool) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (r, resp) = ui.allocate_exact_size(size, sense);
    let ctx = ui.ctx().clone();
    // Hover lebih cepat (22), press sangat cepat (40).
    let hov = smooth(&ctx, resp.id.with("hov"), on(enabled && resp.hovered()), 22.0);
    let down = smooth(&ctx, resp.id.with("down"), on(enabled && resp.is_pointer_button_down_on()), 40.0);
    // Scale: sedikit membesar saat hover, mengecil saat ditekan (iOS haptic feel).
    let s = 1.0 + 0.022 * hov - 0.05 * down;
    let rr = Rect::from_center_size(r.center(), r.size() * s);
    let rad = rr.height() / 2.0;
    let mut p = ui.painter().with_clip_rect(r.expand(28.0));
    if !enabled {
        p.multiply_opacity(0.4);
    }
    let text_col = match look {
        Look::Primary => {
            shadow(&p, rr, rad, hov);
            p.rect_filled(rr, radius(rad), mix(SILVER, Color32::WHITE, hov));
            let low = Rect::from_min_max(Pos2::new(rr.min.x, rr.center().y), rr.max);
            p.rect_filled(low, CornerRadius { nw: 0, ne: 0, sw: rad.round() as u8, se: rad.round() as u8 }, Color32::from_black_alpha(14));
            p.rect_stroke(rr, radius(rad), Stroke::new(1.0, Color32::from_white_alpha(120)), StrokeKind::Inside);
            if down > 0.01 {
                p.rect_filled(rr, radius(rad), Color32::from_black_alpha((down * 28.0) as u8));
            }
            INK
        }
        Look::Glass => {
            glass(&p, rr, rad, hov);
            if down > 0.01 {
                p.rect_filled(rr, radius(rad), Color32::from_black_alpha((down * 40.0) as u8));
            }
            TEXT
        }
        Look::Quiet => {
            let a = hov * 22.0 + down * 14.0;
            if a > 0.5 {
                p.rect_filled(rr, radius(rad), Color32::from_white_alpha(a as u8));
            }
            TEXT
        }
    };
    p.text(rr.center(), Align2::CENTER_CENTER, text, FontId::proportional(14.5), text_col);
    if enabled && resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    resp
}

/// iOS segmented control: a glass thumb that glides to the chosen cell.
/// Returns the cell that was clicked.
pub fn segmented(ui: &mut Ui, id: Id, labels: &[&str], selected: usize) -> Option<usize> {
    if labels.is_empty() {
        return None;
    }
    let font = FontId::proportional(14.0);
    let h = 40.0;
    let widths: Vec<f32> = labels.iter().map(|l| text_width(ui, l, &font) + 40.0).collect();
    let total: f32 = widths.iter().sum::<f32>() + 8.0;
    let (r, _) = ui.allocate_exact_size(Vec2::new(total, h), Sense::hover());
    let ctx = ui.ctx().clone();
    let p = ui.painter().with_clip_rect(r.expand(14.0));
    p.rect_filled(r, radius(h / 2.0), Color32::from_black_alpha(110));
    p.rect_stroke(r, radius(h / 2.0), Stroke::new(1.0, Color32::from_white_alpha(26)), StrokeKind::Inside);
    let mut x = r.min.x + 4.0;
    let mut cells: Vec<Rect> = Vec::with_capacity(widths.len());
    for w in &widths {
        cells.push(Rect::from_min_size(Pos2::new(x, r.min.y + 4.0), Vec2::new(*w, h - 8.0)));
        x += *w;
    }
    let selected = selected.min(cells.len() - 1);
    let sel = cells[selected];
    let ix = smooth(&ctx, id.with("x"), sel.min.x, 16.0);
    let iw = smooth(&ctx, id.with("w"), sel.width(), 16.0);
    let thumb = Rect::from_min_size(Pos2::new(ix, sel.min.y), Vec2::new(iw, sel.height()));
    glass(&p, thumb, thumb.height() / 2.0, 0.6);
    let mut clicked = None;
    for (i, c) in cells.iter().enumerate() {
        let resp = ui.interact(*c, id.with(("seg", i)), Sense::click());
        let hov = smooth(&ctx, id.with(("seg_hov", i)), on(resp.hovered() && i != selected), 18.0);
        let sel_t = smooth(&ctx, id.with(("seg_sel", i)), on(i == selected), 16.0);
        let col = mix(mix(TEXT_DIM, Color32::from_rgb(205, 205, 210), hov), TEXT, sel_t);
        p.text(c.center(), Align2::CENTER_CENTER, labels[i], font.clone(), col);
        if resp.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() {
            clicked = Some(i);
        }
    }
    clicked
}

/// The soft rounded highlight behind a list row under the pointer.
pub fn row_hover(ui: &Ui, resp: &Response, r: Rect, rad: f32) {
    let ctx = ui.ctx();
    // Rate 24 → lebih responsif dari 20.
    let hov = smooth(ctx, resp.id.with("row"), on(resp.hovered()), 24.0);
    let down = smooth(ctx, resp.id.with("row_down"), on(resp.is_pointer_button_down_on()), 36.0);
    // Hover: putih subtle. Down: sedikit lebih gelap (press feedback).
    let hov_a = hov * 22.0;
    let down_a = down * 18.0;
    if hov_a > 0.5 {
        ui.painter().rect_filled(r, radius(rad), Color32::from_white_alpha(hov_a as u8));
    }
    if down_a > 0.5 {
        ui.painter().rect_filled(r, radius(rad), Color32::from_black_alpha(down_a as u8));
    }
    if resp.hovered() {
        ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

/// A chevron that turns from pointing right (`open` = 0) to down (1).
pub fn chevron(p: &Painter, c: Pos2, open: f32, col: Color32) {
    let a = open * std::f32::consts::FRAC_PI_2;
    let (s, co) = a.sin_cos();
    let rot = |v: Vec2| Vec2::new(v.x * co - v.y * s, v.x * s + v.y * co);
    let pts = [Vec2::new(-2.5, -5.0), Vec2::new(2.5, 0.0), Vec2::new(-2.5, 5.0)];
    let st = Stroke::new(2.0, col);
    p.line_segment([c + rot(pts[0]), c + rot(pts[1])], st);
    p.line_segment([c + rot(pts[1]), c + rot(pts[2])], st);
}
