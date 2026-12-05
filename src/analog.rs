//! Virtual analog stick untuk geser kamera editor di HP.
//!
//! Stick muncul hanya saat bukan Play mode, dan hanya di Android / layar
//! sentuh. Posisinya di kanan Toolbox, agak di bawah tengah viewport (60%
//! dari atas). Ukurannya 60 pt — cukup besar untuk jempol, tidak terlalu besar.
//!
//! Cara kerja:
//! - Jempol menyentuh area stick → knob muncul di titik sentuh.
//! - Knob digeser → kamera bergerak proporsional dengan jarak dari tengah.
//! - Lepas → knob kembali ke tengah dengan ease.
//! - Kamera digerakkan lewat `cam.pan()` (bukan look/rotate), jadi arahnya
//!   konsisten dengan gerakan map, bukan rotasi kamera.
//! - Juga bisa dipakai saat editing (bukan hanya Play mode).

use egui::{Color32, Id, Painter, Pos2, Rect, Sense, Stroke, Vec2};

const BASE_R: f32 = 30.0;   // radius lingkaran luar (lebih kecil dari 36)
const KNOB_R: f32 = 14.0;   // radius knob tengah
const MAX_D:  f32 = 18.0;   // jarak maksimum knob dari tengah
const SPEED:  f32 = 90.0;   // studs per detik pada defleksi penuh

/// State persistent per-frame (disimpan di egui temp storage).
#[derive(Clone, Default)]
struct AnalogState {
    /// Posisi knob relatif dari tengah (0,0 = idle).
    knob: Vec2,
    /// True jika jempol sedang menekan.
    active: bool,
    /// True jika baru saja pertama kali muncul (untuk animasi fade-in).
    appeared: bool,
    /// Alpha animasi (0.0 = invisible → 1.0 = visible).
    alpha_anim: f32,
}

fn lerp2(a: Vec2, b: Vec2, t: f32) -> Vec2 {
    a + (b - a) * t
}

/// Gambar dan proses analog stick.
/// Kembalikan delta kamera (dalam "studs equivalent") yang harus diumpankan
/// ke `cam.pan(dx, dy, prefs)` atau sejenisnya.
/// `rect` adalah Rect viewport editor.
/// `toolbox_right` adalah koordinat x kanan panel Toolbox.
/// `playing` menentukan apakah dalam Play mode (stick tetap tampil di edit mode).
pub fn editor_analog(
    ui: &mut egui::Ui,
    rect: Rect,
    toolbox_right: f32,
    playing: bool,
) -> Vec2 {
    // Sembunyikan saat Play mode (game punya kontrol sendiri).
    if playing {
        return Vec2::ZERO;
    }

    // Posisi: x = tepat di kanan toolbox + margin kecil.
    // y = 60% dari atas viewport (agak bawah tengah, mudah dijangkau jempol).
    let cx = (toolbox_right + BASE_R + 10.0).min(rect.max.x - BASE_R - 8.0);
    let cy = rect.min.y + rect.height() * 0.62; // 62% dari atas = agak bawah
    let cy = cy.min(rect.max.y - BASE_R - 20.0).max(rect.min.y + BASE_R + 20.0);
    let center = Pos2::new(cx, cy);
    let touch_zone = Rect::from_center_size(center, Vec2::splat(BASE_R * 2.8));

    let id = Id::new("editor_analog");
    let ctx = ui.ctx().clone();
    let dt = ctx.input(|i| i.stable_dt).clamp(0.0, 0.05);

    let mut state: AnalogState = ctx.data_mut(|d| d.get_temp(id).unwrap_or_default());

    // Animasi alpha fade-in saat pertama kali tampil.
    if !state.appeared {
        state.appeared = true;
        state.alpha_anim = 0.0;
    }
    if state.alpha_anim < 1.0 {
        state.alpha_anim = (state.alpha_anim + dt * 3.5).min(1.0);
        ctx.request_repaint();
    }

    // Interaksi touch / mouse di zona stick.
    let resp = ui.interact(touch_zone, id.with("touch"), Sense::drag());

    if resp.drag_started() {
        state.active = true;
        // Reset knob ke tengah saat baru ditekan.
        state.knob = Vec2::ZERO;
    }
    if resp.drag_stopped() {
        state.active = false;
    }

    if state.active && resp.dragged() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let raw = pos - center;
            // Batasi knob dalam MAX_D.
            let clamped = if raw.length() > MAX_D {
                raw.normalized() * MAX_D
            } else {
                raw
            };
            state.knob = clamped;
        }
    } else if !state.active {
        // Ease balik ke tengah dengan spring yang lebih smooth.
        let ease_rate = if state.knob.length() > 2.0 { 22.0 } else { 30.0 };
        state.knob = lerp2(state.knob, Vec2::ZERO, 1.0 - (-ease_rate * dt).exp());
        if state.knob.length() < 0.3 {
            state.knob = Vec2::ZERO;
        }
    }

    // Hitung delta kamera.
    let delta = if state.active && state.knob.length() > 1.0 {
        let norm = state.knob / MAX_D; // -1..1
        // Sumbu Y dibalik: geser knob ke atas → kamera naik.
        Vec2::new(norm.x, -norm.y) * SPEED * dt
    } else {
        Vec2::ZERO
    };
    if delta != Vec2::ZERO || state.active {
        ctx.request_repaint();
    }

    // Simpan state.
    ctx.data_mut(|d| d.insert_temp(id, state.clone()));

    // Gambar stick di atas konten viewport.
    let painter = ui.painter_at(rect);
    draw_stick(&painter, center, state.knob, state.active, state.alpha_anim);

    delta
}

fn draw_stick(p: &Painter, center: Pos2, knob: Vec2, active: bool, alpha_mult: f32) {
    let base_alpha = if active { 0.78 } else { 0.46 };
    let alpha = base_alpha * alpha_mult;

    // Bayangan luar (subtle).
    p.circle_filled(
        center + Vec2::new(0.0, 2.5),
        BASE_R + 2.0,
        Color32::from_black_alpha((alpha * 35.0) as u8),
    );

    // Ring glow saat aktif.
    if active {
        for i in 0..3u8 {
            let r = BASE_R + 4.0 + i as f32 * 3.0;
            let a = (alpha * 18.0 * (1.0 - i as f32 / 3.0)) as u8;
            p.circle_stroke(center, r, Stroke::new(1.0, Color32::from_white_alpha(a)));
        }
    }

    // Lingkaran luar: glass gelap dengan gradien subtle.
    // Lapisan base.
    p.circle_filled(
        center,
        BASE_R,
        Color32::from_rgba_unmultiplied(18, 18, 24, (alpha * 170.0) as u8),
    );
    // Lapisan glass sheen (atas lebih terang).
    let sheen_rect = Rect::from_center_size(
        center - Vec2::new(0.0, BASE_R * 0.2),
        Vec2::splat(BASE_R * 1.3),
    );
    p.circle_filled(
        sheen_rect.center(),
        BASE_R * 0.65,
        Color32::from_white_alpha((alpha * 8.0) as u8),
    );
    // Border rim.
    p.circle_stroke(
        center,
        BASE_R,
        Stroke::new(1.0, Color32::from_white_alpha((alpha * 55.0) as u8)),
    );
    // Inner rim dark.
    p.circle_stroke(
        center,
        BASE_R - 1.0,
        Stroke::new(0.5, Color32::from_black_alpha((alpha * 30.0) as u8)),
    );

    // Garis silang tipis (orientasi).
    let dim = Color32::from_white_alpha((alpha * 22.0) as u8);
    p.line_segment(
        [center - Vec2::new(BASE_R * 0.55, 0.0), center + Vec2::new(BASE_R * 0.55, 0.0)],
        Stroke::new(0.75, dim),
    );
    p.line_segment(
        [center - Vec2::new(0.0, BASE_R * 0.55), center + Vec2::new(0.0, BASE_R * 0.55)],
        Stroke::new(0.75, dim),
    );

    // Panah arah kecil.
    let arrow_col = Color32::from_white_alpha((alpha * 28.0) as u8);
    let ad = BASE_R * 0.72;
    for (dx, dy) in [(-ad, 0.0), (ad, 0.0), (0.0, -ad), (0.0, ad)] {
        let tip = center + Vec2::new(dx, dy);
        let perp = if dx.abs() > 0.1 {
            Vec2::new(0.0, 3.5)
        } else {
            Vec2::new(3.5, 0.0)
        };
        let dir = Vec2::new(dx, dy).normalized() * 4.0;
        p.line_segment([tip - dir, tip], Stroke::new(1.0, arrow_col));
        p.line_segment([tip - dir + perp, tip], Stroke::new(1.0, arrow_col));
        p.line_segment([tip - dir - perp, tip], Stroke::new(1.0, arrow_col));
    }

    // Knob.
    let kc = center + knob;
    let knob_alpha = if active { 0.95 } else { 0.60 };
    let ka = knob_alpha * alpha_mult;

    // Bayangan knob.
    p.circle_filled(kc + Vec2::new(0.0, 2.0), KNOB_R + 1.5, Color32::from_black_alpha((ka * 35.0) as u8));

    // Isi knob: putih susu dengan sedikit biru dingin.
    p.circle_filled(
        kc,
        KNOB_R,
        Color32::from_rgba_unmultiplied(215, 218, 230, (ka * 210.0) as u8),
    );
    // Gradien knob bawah (lebih gelap).
    p.circle_filled(
        kc + Vec2::new(0.0, KNOB_R * 0.3),
        KNOB_R * 0.7,
        Color32::from_rgba_unmultiplied(0, 0, 0, (ka * 20.0) as u8),
    );
    // Kilau atas knob (liquid glass).
    p.circle_filled(
        kc - Vec2::new(0.0, KNOB_R * 0.28),
        KNOB_R * 0.52,
        Color32::from_white_alpha((ka * 65.0) as u8),
    );
    // Specular dot kecil.
    p.circle_filled(
        kc - Vec2::new(KNOB_R * 0.15, KNOB_R * 0.35),
        KNOB_R * 0.2,
        Color32::from_white_alpha((ka * 90.0) as u8),
    );
    // Rim knob.
    p.circle_stroke(
        kc,
        KNOB_R,
        Stroke::new(1.0, Color32::from_white_alpha((ka * 90.0) as u8)),
    );
}
