//! Controles táctiles virtuales en formato horizontal (Frutiger Aero Glass).
//!
//! - En **Android**: visibles por defecto; si se detecta un teclado físico
//!   (al pulsar cualquier tecla), se ocultan automáticamente y el teclado
//!   funciona con normalidad. Al tocar la pantalla reaparecen.
//! - En **PC**: ocultos por defecto; solo se activan si se detecta una pantalla
//!   táctil (evento táctil real). Si luego se usa teclado físico, se ocultan
//!   hasta el siguiente toque.

use macroquad::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

static TOUCH_DETECTED: AtomicBool = AtomicBool::new(cfg!(target_os = "android"));
static KEYBOARD_ACTIVE: AtomicBool = AtomicBool::new(false);

static T_UP_DOWN: AtomicBool = AtomicBool::new(false);
static T_DOWN_DOWN: AtomicBool = AtomicBool::new(false);
static T_LEFT_DOWN: AtomicBool = AtomicBool::new(false);
static T_RIGHT_DOWN: AtomicBool = AtomicBool::new(false);
static T_CONFIRM_DOWN: AtomicBool = AtomicBool::new(false);
static T_CANCEL_DOWN: AtomicBool = AtomicBool::new(false);
static T_ALT_DOWN: AtomicBool = AtomicBool::new(false);
static T_TOP_DOWN: AtomicBool = AtomicBool::new(false);
static T_PAUSE_DOWN: AtomicBool = AtomicBool::new(false);

static T_UP_PRESSED: AtomicBool = AtomicBool::new(false);
static T_DOWN_PRESSED: AtomicBool = AtomicBool::new(false);
static T_LEFT_PRESSED: AtomicBool = AtomicBool::new(false);
static T_RIGHT_PRESSED: AtomicBool = AtomicBool::new(false);
static T_CONFIRM_PRESSED: AtomicBool = AtomicBool::new(false);
static T_CONFIRM_RELEASED: AtomicBool = AtomicBool::new(false);
static T_CANCEL_PRESSED: AtomicBool = AtomicBool::new(false);
static T_ALT_PRESSED: AtomicBool = AtomicBool::new(false);
static T_TOP_PRESSED: AtomicBool = AtomicBool::new(false);
static T_PAUSE_PRESSED: AtomicBool = AtomicBool::new(false);

static T_MOVE_X: AtomicU32 = AtomicU32::new(0.0f32.to_bits());
static T_MOVE_Y: AtomicU32 = AtomicU32::new(0.0f32.to_bits());

pub fn is_overlay_visible() -> bool {
    TOUCH_DETECTED.load(Ordering::Relaxed) && !KEYBOARD_ACTIVE.load(Ordering::Relaxed)
}

pub fn up_pressed() -> bool { T_UP_PRESSED.load(Ordering::Relaxed) }
pub fn down_pressed() -> bool { T_DOWN_PRESSED.load(Ordering::Relaxed) }
pub fn left_pressed() -> bool { T_LEFT_PRESSED.load(Ordering::Relaxed) }
pub fn right_pressed() -> bool { T_RIGHT_PRESSED.load(Ordering::Relaxed) }

pub fn confirm_pressed() -> bool { T_CONFIRM_PRESSED.load(Ordering::Relaxed) }
pub fn confirm_down() -> bool { T_CONFIRM_DOWN.load(Ordering::Relaxed) }
pub fn confirm_released() -> bool { T_CONFIRM_RELEASED.load(Ordering::Relaxed) }
pub fn cancel_pressed() -> bool { T_CANCEL_PRESSED.load(Ordering::Relaxed) }
pub fn cancel_down() -> bool { T_CANCEL_DOWN.load(Ordering::Relaxed) }
pub fn alt_pressed() -> bool { T_ALT_PRESSED.load(Ordering::Relaxed) }
pub fn alt_down() -> bool { T_ALT_DOWN.load(Ordering::Relaxed) }
pub fn top_pressed() -> bool { T_TOP_PRESSED.load(Ordering::Relaxed) }
pub fn pause_pressed() -> bool { T_PAUSE_PRESSED.load(Ordering::Relaxed) }

pub fn move_x() -> f32 { f32::from_bits(T_MOVE_X.load(Ordering::Relaxed)) }
pub fn move_y() -> f32 { f32::from_bits(T_MOVE_Y.load(Ordering::Relaxed)) }

struct TouchLayout {
    scale: f32,
    dpad_cx: f32,
    dpad_cy: f32,
    dpad_offset: f32,
    dpad_r: f32,
    a_pos: Vec2,
    b_pos: Vec2,
    x_pos: Vec2,
    y_pos: Vec2,
    btn_r: f32,
    pause_rect: Rect,
}

impl TouchLayout {
    fn compute(sw: f32, sh: f32) -> Self {
        let base = sw.min(sh);
        let scale = (base / 720.0).clamp(0.65, 1.35);
        let margin_x = (sw * 0.045).max(24.0 * scale);
        let margin_b = (sh * 0.065).max(22.0 * scale);

        let dpad_r = 34.0 * scale;
        let dpad_offset = 54.0 * scale;
        let dpad_cx = margin_x + dpad_offset + dpad_r;
        let dpad_cy = sh - margin_b - dpad_offset - dpad_r;

        let btn_r = 33.0 * scale;
        let abxy_offset = 54.0 * scale;
        let abxy_cx = sw - margin_x - abxy_offset - btn_r;
        let abxy_cy = sh - margin_b - abxy_offset - btn_r;

        let pause_w = 68.0 * scale;
        let pause_h = 34.0 * scale;
        let pause_rect = Rect::new(
            sw - margin_x - pause_w,
            (sh * 0.035).max(16.0 * scale),
            pause_w,
            pause_h,
        );

        Self {
            scale,
            dpad_cx,
            dpad_cy,
            dpad_offset,
            dpad_r,
            a_pos: vec2(abxy_cx, abxy_cy + abxy_offset),
            b_pos: vec2(abxy_cx + abxy_offset, abxy_cy),
            x_pos: vec2(abxy_cx - abxy_offset, abxy_cy),
            y_pos: vec2(abxy_cx, abxy_cy - abxy_offset),
            btn_r,
            pause_rect,
        }
    }
}

fn any_keyboard_activity() -> bool {
    get_last_key_pressed().is_some()
        || is_key_pressed(KeyCode::Up)
        || is_key_pressed(KeyCode::Down)
        || is_key_pressed(KeyCode::Left)
        || is_key_pressed(KeyCode::Right)
        || is_key_pressed(KeyCode::W)
        || is_key_pressed(KeyCode::A)
        || is_key_pressed(KeyCode::S)
        || is_key_pressed(KeyCode::D)
        || is_key_pressed(KeyCode::Enter)
        || is_key_pressed(KeyCode::Escape)
        || is_key_pressed(KeyCode::Space)
}

fn hit_circle(pos: Vec2, center: Vec2, radius: f32) -> bool {
    pos.distance_squared(center) <= radius * radius
}

/// Debe llamarse una vez por frame al inicio del bucle principal.
pub fn update() {
    let active_touches = touches();
    if !active_touches.is_empty() {
        TOUCH_DETECTED.store(true, Ordering::Relaxed);
        KEYBOARD_ACTIVE.store(false, Ordering::Relaxed);
    } else if any_keyboard_activity() {
        KEYBOARD_ACTIVE.store(true, Ordering::Relaxed);
    }

    let prev_up = T_UP_DOWN.load(Ordering::Relaxed);
    let prev_dn = T_DOWN_DOWN.load(Ordering::Relaxed);
    let prev_lt = T_LEFT_DOWN.load(Ordering::Relaxed);
    let prev_rt = T_RIGHT_DOWN.load(Ordering::Relaxed);
    let prev_cf = T_CONFIRM_DOWN.load(Ordering::Relaxed);
    let prev_cn = T_CANCEL_DOWN.load(Ordering::Relaxed);
    let prev_al = T_ALT_DOWN.load(Ordering::Relaxed);
    let prev_tp = T_TOP_DOWN.load(Ordering::Relaxed);
    let prev_ps = T_PAUSE_DOWN.load(Ordering::Relaxed);

    let mut up = false;
    let mut dn = false;
    let mut lt = false;
    let mut rt = false;
    let mut cf = false;
    let mut cn = false;
    let mut al = false;
    let mut tp = false;
    let mut ps = false;

    if is_overlay_visible() {
        let lay = TouchLayout::compute(screen_width(), screen_height());
        let d_hit = lay.dpad_r * 1.28;
        let b_hit = lay.btn_r * 1.25;

        for t in &active_touches {
            if matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled) {
                continue;
            }
            let p = t.position;
            if hit_circle(p, vec2(lay.dpad_cx, lay.dpad_cy - lay.dpad_offset), d_hit) {
                up = true;
            }
            if hit_circle(p, vec2(lay.dpad_cx, lay.dpad_cy + lay.dpad_offset), d_hit) {
                dn = true;
            }
            if hit_circle(p, vec2(lay.dpad_cx - lay.dpad_offset, lay.dpad_cy), d_hit) {
                lt = true;
            }
            if hit_circle(p, vec2(lay.dpad_cx + lay.dpad_offset, lay.dpad_cy), d_hit) {
                rt = true;
            }
            if hit_circle(p, lay.a_pos, b_hit) {
                cf = true;
            }
            if hit_circle(p, lay.b_pos, b_hit) {
                cn = true;
            }
            if hit_circle(p, lay.x_pos, b_hit) {
                al = true;
            }
            if hit_circle(p, lay.y_pos, b_hit) {
                tp = true;
            }
            if lay.pause_rect.contains(p) {
                ps = true;
            }
        }
    }

    let mx = if lt { -1.0f32 } else if rt { 1.0f32 } else { 0.0f32 };
    let my = if up { -1.0f32 } else if dn { 1.0f32 } else { 0.0f32 };

    T_UP_DOWN.store(up, Ordering::Relaxed);
    T_DOWN_DOWN.store(dn, Ordering::Relaxed);
    T_LEFT_DOWN.store(lt, Ordering::Relaxed);
    T_RIGHT_DOWN.store(rt, Ordering::Relaxed);
    T_CONFIRM_DOWN.store(cf, Ordering::Relaxed);
    T_CANCEL_DOWN.store(cn, Ordering::Relaxed);
    T_ALT_DOWN.store(al, Ordering::Relaxed);
    T_TOP_DOWN.store(tp, Ordering::Relaxed);
    T_PAUSE_DOWN.store(ps, Ordering::Relaxed);

    T_UP_PRESSED.store(up && !prev_up, Ordering::Relaxed);
    T_DOWN_PRESSED.store(dn && !prev_dn, Ordering::Relaxed);
    T_LEFT_PRESSED.store(lt && !prev_lt, Ordering::Relaxed);
    T_RIGHT_PRESSED.store(rt && !prev_rt, Ordering::Relaxed);
    T_CONFIRM_PRESSED.store(cf && !prev_cf, Ordering::Relaxed);
    T_CONFIRM_RELEASED.store(!cf && prev_cf, Ordering::Relaxed);
    T_CANCEL_PRESSED.store(cn && !prev_cn, Ordering::Relaxed);
    T_ALT_PRESSED.store(al && !prev_al, Ordering::Relaxed);
    T_TOP_PRESSED.store(tp && !prev_tp, Ordering::Relaxed);
    T_PAUSE_PRESSED.store(ps && !prev_ps, Ordering::Relaxed);

    T_MOVE_X.store(mx.to_bits(), Ordering::Relaxed);
    T_MOVE_Y.store(my.to_bits(), Ordering::Relaxed);
}

fn draw_round_btn(center: Vec2, radius: f32, label: &str, base_col: Color, pressed: bool, font_size: f32) {
    let alpha = if pressed { 0.72 } else { 0.36 };
    let r = if pressed { radius * 0.94 } else { radius };
    let fill = Color::new(base_col.r, base_col.g, base_col.b, alpha);
    let border = Color::new(1.0, 1.0, 1.0, if pressed { 0.92 } else { 0.56 });

    draw_circle(center.x, center.y + 2.0, r, Color::new(0.0, 0.05, 0.14, 0.22));
    draw_circle(center.x, center.y, r, fill);
    draw_circle(
        center.x,
        center.y - r * 0.28,
        r * 0.62,
        Color::new(1.0, 1.0, 1.0, if pressed { 0.26 } else { 0.16 }),
    );
    draw_circle_lines(center.x, center.y, r, 2.0, border);

    let dims = measure_text(label, None, font_size as u16, 1.0);
    draw_text(
        label,
        center.x - dims.width * 0.5,
        center.y + dims.height * 0.34,
        font_size,
        Color::new(1.0, 1.0, 1.0, if pressed { 1.0 } else { 0.88 }),
    );
}

/// Dibuja los botones táctiles en coordenadas de pantalla reales (después de `set_default_camera()`).
pub fn draw() {
    if !is_overlay_visible() {
        return;
    }
    let lay = TouchLayout::compute(screen_width(), screen_height());
    let fs = 22.0 * lay.scale;
    let dpad_col = Color::new(0.10, 0.36, 0.62, 1.0);

    // D-Pad (izquierda)
    draw_round_btn(
        vec2(lay.dpad_cx, lay.dpad_cy - lay.dpad_offset),
        lay.dpad_r,
        "^",
        dpad_col,
        T_UP_DOWN.load(Ordering::Relaxed),
        fs,
    );
    draw_round_btn(
        vec2(lay.dpad_cx, lay.dpad_cy + lay.dpad_offset),
        lay.dpad_r,
        "v",
        dpad_col,
        T_DOWN_DOWN.load(Ordering::Relaxed),
        fs,
    );
    draw_round_btn(
        vec2(lay.dpad_cx - lay.dpad_offset, lay.dpad_cy),
        lay.dpad_r,
        "<",
        dpad_col,
        T_LEFT_DOWN.load(Ordering::Relaxed),
        fs,
    );
    draw_round_btn(
        vec2(lay.dpad_cx + lay.dpad_offset, lay.dpad_cy),
        lay.dpad_r,
        ">",
        dpad_col,
        T_RIGHT_DOWN.load(Ordering::Relaxed),
        fs,
    );

    // Botones de acción (derecha)
    draw_round_btn(
        lay.a_pos,
        lay.btn_r,
        "A",
        Color::new(0.16, 0.68, 0.36, 1.0),
        T_CONFIRM_DOWN.load(Ordering::Relaxed),
        fs,
    );
    draw_round_btn(
        lay.b_pos,
        lay.btn_r,
        "B",
        Color::new(0.76, 0.22, 0.28, 1.0),
        T_CANCEL_DOWN.load(Ordering::Relaxed),
        fs,
    );
    draw_round_btn(
        lay.x_pos,
        lay.btn_r,
        "X",
        Color::new(0.16, 0.48, 0.84, 1.0),
        T_ALT_DOWN.load(Ordering::Relaxed),
        fs,
    );
    draw_round_btn(
        lay.y_pos,
        lay.btn_r,
        "Y",
        Color::new(0.84, 0.66, 0.16, 1.0),
        T_TOP_DOWN.load(Ordering::Relaxed),
        fs,
    );

    // Botón de pausa / menú (arriba a la derecha)
    let pr = lay.pause_rect;
    let p_down = T_PAUSE_DOWN.load(Ordering::Relaxed);
    draw_rectangle(
        pr.x,
        pr.y,
        pr.w,
        pr.h,
        Color::new(0.08, 0.32, 0.56, if p_down { 0.78 } else { 0.42 }),
    );
    draw_rectangle_lines(
        pr.x,
        pr.y,
        pr.w,
        pr.h,
        1.5,
        Color::new(1.0, 1.0, 1.0, if p_down { 0.95 } else { 0.56 }),
    );
    let p_fs = 16.0 * lay.scale;
    let p_lbl = "MENU";
    let p_dims = measure_text(p_lbl, None, p_fs as u16, 1.0);
    draw_text(
        p_lbl,
        pr.x + (pr.w - p_dims.width) * 0.5,
        pr.y + (pr.h + p_dims.height) * 0.5 - 2.0,
        p_fs,
        WHITE,
    );
}
