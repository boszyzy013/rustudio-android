//! Virtual analog stick untuk geser kamera editor di HP.
//!
//! Stick muncul hanya saat bukan Play mode, dan hanya di Android / layar
//! sentuh. Posisinya di kanan Toolbox, vertikal tengah. Ukurannya 72 pt
//! (cukup besar untuk jempol, tidak terlalu besar).
//!
//! Cara kerja:
//! - Jempol menyentuh area stick → knob muncul di titik sentuh.
//! - Knob digeser → kamera bergerak proporsional dengan jarak dari tengah.
//! - Lepas → knob kembali ke tengah dengan ease.
//! - Kamera digerakkan lewat `cam.pan()` (bukan look/rotate), jadi arahnya
//!   konsisten dengan gerakan map, bukan rotasi kamera.

use egui::{Color32, Id, Painter, Pos2, Rect, Sense, Stroke, Vec2};

const BASE_R: f32 = 36.0;   // radius lingkaran luar
const KNOB_R: f32 = 18.0;   // radius knob tengah
const MAX_D:  f32 = 20.0;   // jarak maksimum knob dari tengah
const SPEED:  f32 = 80.0;   // studs per detik pada defleksi penuh

/// State persistent per-frame (disimpan di egui temp storage).
#[derive(Clone, Default)]
struct AnalogState {
    /// Posisi knob relatif dari tengah (0,0 = idle).
    knob: Vec2,
    /// True jika jempol sedang menekan.
    active: bool,
}

fn lerp2(a: Vec2, b: Vec2, t: f32) -> Vec2 {
    a + (b - a) * t
}

/// Gambar dan proses analog stick.
/// Kembalikan delta kamera (dalam "studs equivalent") yang harus diumpankan
/// ke `cam.pan(dx, dy, prefs)` atau sejenisnya.
/// `rect` adalah Rect viewport editor.
/// `toolbox_right` adalah koordinat x kanan panel Toolbox.
pub fn editor_analog(
    ui: &mut egui::Ui,
    rect: Rect,
    toolbox_right: f32,
    playing: bool,
) -> Vec2 {
    // Hanya tampil di luar Play mode.
    if playing {
        return Vec2::ZERO;
    }
    // Posisi: x = tepat di kanan toolbox + margin, y = vertikal tengah viewport.
    let cx = (toolbox_right + BASE_R + 12.0).min(rect.max.x - BASE_R - 8.0);
    let cy = rect.center().y;
    let center = Pos2::new(cx, cy);
    let touch_zone = Rect::from_center_size(center, Vec2::splat(BASE_R * 2.5));

    let id = Id::new("editor_analog");
    let ctx = ui.ctx().clone();
    let dt = ctx.input(|i| i.stable_dt).clamp(0.0, 0.05);

    let mut state: AnalogState = ctx.data_mut(|d| d.get_temp(id).unwrap_or_default());

    // Interaksi touch / mouse di zona stick.
    let resp = ui.interact(touch_zone, id.with("touch"), Sense::drag());

    if resp.drag_started() {
        state.active = true;
    }
    if resp.drag_stopped() || !resp.dragged() {
        state.active = false;
    }

    if state.active {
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
    } else {
        // Ease balik ke tengah.
        state.knob = lerp2(state.knob, Vec2::ZERO, 1.0 - (-20.0 * dt).exp());
        if state.knob.length() < 0.5 {
            state.knob = Vec2::ZERO;
        }
    }

    // Hitung delta kamera.
    let delta = if state.active && state.knob.length() > 1.0 {
        let norm = state.knob / MAX_D; // -1..1
        // Sumbu Y dibalik: geser knob ke atas → kamera naik.
        Vec2::new(norm.x, -norm.y) * SPEED * dt
        // request repaint supaya kamera terus bergerak selama ditekan.
    } else {
        Vec2::ZERO
    };
    if delta != Vec2::ZERO {
        ctx.request_repaint();
    }

    // Simpan state.
    ctx.data_mut(|d| d.insert_temp(id, state.clone()));

    // Gambar stick di atas konten viewport.
    let painter = ui.painter_at(rect);
    draw_stick(&painter, center, state.knob, state.active);

    delta
}

fn draw_stick(p: &Painter, center: Pos2, knob: Vec2, active: bool) {
    let alpha = if active { 0.72 } else { 0.42 };

    // Bayangan luar.
    p.circle_filled(
        center + Vec2::new(0.0, 3.0),
        BASE_R + 2.0,
        Color32::from_black_alpha(40),
    );

    // Lingkaran luar: glass gelap.
    p.circle_filled(
        center,
        BASE_R,
        Color32::from_rgba_unmultiplied(20, 20, 26, (alpha * 180.0) as u8),
    );
    p.circle_stroke(
        center,
        BASE_R,
        Stroke::new(1.0, Color32::from_white_alpha((alpha * 60.0) as u8)),
    );

    // Garis silang tipis (orientasi).
    let dim = Color32::from_white_alpha((alpha * 30.0) as u8);
    p.line_segment(
        [center - Vec2::new(BASE_R * 0.6, 0.0), center + Vec2::new(BASE_R * 0.6, 0.0)],
        Stroke::new(1.0, dim),
    );
    p.line_segment(
        [center - Vec2::new(0.0, BASE_R * 0.6), center + Vec2::new(0.0, BASE_R * 0.6)],
        Stroke::new(1.0, dim),
    );

    // Knob.
    let kc = center + knob;
    let knob_alpha = if active { 0.9 } else { 0.55 };
    // Bayangan knob.
    p.circle_filled(kc + Vec2::new(0.0, 2.0), KNOB_R + 1.0, Color32::from_black_alpha(30));
    // Isi knob.
    p.circle_filled(
        kc,
        KNOB_R,
        Color32::from_rgba_unmultiplied(220, 220, 228, (knob_alpha * 200.0) as u8),
    );
    // Kilau atas knob.
    p.circle_filled(
        kc - Vec2::new(0.0, KNOB_R * 0.25),
        KNOB_R * 0.55,
        Color32::from_white_alpha((knob_alpha * 50.0) as u8),
    );
    // Rim.
    p.circle_stroke(
        kc,
        KNOB_R,
        Stroke::new(1.0, Color32::from_white_alpha((knob_alpha * 100.0) as u8)),
    );
}
