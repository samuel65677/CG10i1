use macroquad::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static BUTTONS_ENABLED: AtomicBool = AtomicBool::new(true);
static VIEW_W: AtomicU32 = AtomicU32::new(1280.0f32.to_bits());
static VIEW_H: AtomicU32 = AtomicU32::new(720.0f32.to_bits());
static VP_X: AtomicU32 = AtomicU32::new(0.0f32.to_bits());
static VP_Y: AtomicU32 = AtomicU32::new(0.0f32.to_bits());
static VP_W: AtomicU32 = AtomicU32::new(1280.0f32.to_bits());
static VP_H: AtomicU32 = AtomicU32::new(720.0f32.to_bits());

pub fn set_buttons_enabled(enabled: bool) {
    BUTTONS_ENABLED.store(enabled, Ordering::Relaxed);
}

pub fn buttons_enabled() -> bool {
    BUTTONS_ENABLED.load(Ordering::Relaxed)
}

pub fn set_viewport(vw: f32, vh: f32, dst_x: f32, dst_y: f32, dst_w: f32, dst_h: f32) {
    VIEW_W.store(vw.to_bits(), Ordering::Relaxed);
    VIEW_H.store(vh.to_bits(), Ordering::Relaxed);
    VP_X.store(dst_x.to_bits(), Ordering::Relaxed);
    VP_Y.store(dst_y.to_bits(), Ordering::Relaxed);
    VP_W.store(dst_w.max(1.0).to_bits(), Ordering::Relaxed);
    VP_H.store(dst_h.max(1.0).to_bits(), Ordering::Relaxed);
}

pub fn view_width() -> f32 {
    f32::from_bits(VIEW_W.load(Ordering::Relaxed))
}

pub fn view_height() -> f32 {
    f32::from_bits(VIEW_H.load(Ordering::Relaxed))
}

/// Crisp Frutiger Aero focus highlight for direct menu / grid selection.
pub fn draw_focus_ring(x: f32, y: f32, w: f32, h: f32, accent: Color) {
    draw_rectangle_lines(x - 2.5, y - 2.5, w + 5.0, h + 5.0, 2.5, accent);
    draw_rectangle_lines(x - 0.5, y - 0.5, w + 1.0, h + 1.0, 1.5, WHITE);
}

pub fn view_mouse() -> (f32, f32) {
    let (mx, my) = mouse_position();
    let vx = f32::from_bits(VP_X.load(Ordering::Relaxed));
    let vy = f32::from_bits(VP_Y.load(Ordering::Relaxed));
    let vw_dst = f32::from_bits(VP_W.load(Ordering::Relaxed));
    let vh_dst = f32::from_bits(VP_H.load(Ordering::Relaxed));
    let x = (mx - vx) * view_width() / vw_dst;
    let y = (my - vy) * view_height() / vh_dst;
    (x, y)
}

pub fn ui_mouse_pressed(btn: MouseButton) -> bool {
    if is_mouse_button_pressed(btn) {
        return true;
    }
    match btn {
        MouseButton::Left => crate::gamepad::confirm_pressed(),
        MouseButton::Right => crate::gamepad::alt_pressed(),
        _ => false,
    }
}

pub fn ui_mouse_down(btn: MouseButton) -> bool {
    if is_mouse_button_down(btn) {
        return true;
    }
    match btn {
        MouseButton::Left => crate::gamepad::confirm_down(),
        MouseButton::Right => crate::gamepad::alt_down(),
        _ => false,
    }
}

pub fn ui_mouse_released(btn: MouseButton) -> bool {
    if is_mouse_button_released(btn) {
        return true;
    }
    match btn {
        MouseButton::Left => crate::gamepad::confirm_released(),
        _ => false,
    }
}

// Paleta Frutiger Aero (Aero Glass, cielo aqua, verde eco y brillos blancos)
pub const BG_DARK: Color = Color::new(0.06, 0.28, 0.48, 1.0);
pub const PANEL_BG: Color = Color::new(0.08, 0.26, 0.44, 0.68);
pub const PANEL_BORDER: Color = Color::new(0.76, 0.93, 1.0, 0.72);
pub const ACCENT: Color = Color::new(0.24, 0.80, 1.0, 1.0);
pub const AERO_LIME: Color = Color::new(0.36, 0.88, 0.42, 1.0);
pub const TEXT_MAIN: Color = Color::new(0.97, 0.99, 1.0, 1.0);
pub const TEXT_DIM: Color = Color::new(0.80, 0.92, 0.99, 1.0);

pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn from_time() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        Self {
            state: nanos.max(1) ^ 0xA5A5_5A5A_1234_5678,
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    pub fn gen_range(&mut self, max: usize) -> usize {
        if max == 0 {
            return 0;
        }
        (self.next_u64() as usize) % max
    }

    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        if slice.len() <= 1 {
            return;
        }
        for i in (1..slice.len()).rev() {
            let j = self.gen_range(i + 1);
            slice.swap(i, j);
        }
    }
}

/// Panel translúcido con estética Frutiger Aero Glass (doble sombra, gradiente aqua, cristal y doble brillo)
pub fn draw_panel(x: f32, y: f32, w: f32, h: f32, bg: Color, border: Color) {
    // Doble sombra exterior suave para sensación flotante
    draw_rectangle(
        x + 3.0,
        y + 6.0,
        w,
        h,
        Color::new(0.01, 0.06, 0.14, 0.22),
    );
    draw_rectangle(
        x + 1.5,
        y + 3.0,
        w,
        h,
        Color::new(0.01, 0.08, 0.18, 0.28),
    );

    // Cuerpo de cristal con gradiente vertical (más luminoso arriba, aqua profundo abajo)
    let a = bg.a.clamp(0.48, 0.92);
    let top_col = Color::new(
        (bg.r + 0.08).min(1.0),
        (bg.g + 0.14).min(1.0),
        (bg.b + 0.18).min(1.0),
        a,
    );
    let bot_col = Color::new(
        (bg.r * 0.78).max(0.0),
        (bg.g * 0.84).max(0.0),
        (bg.b * 0.92).max(0.0),
        (a + 0.08).min(0.95),
    );
    let mid_h = h * 0.5;
    draw_rectangle(x, y, w, mid_h, top_col);
    draw_rectangle(x, y + mid_h, w, h - mid_h, bot_col);

    // Doble reflejo superior de vidrio (efecto Aero Glass)
    let sheen_h = (h * 0.44).clamp(6.0, 74.0);
    draw_rectangle(x + 1.0, y + 1.0, w - 2.0, sheen_h, Color::new(1.0, 1.0, 1.0, 0.13));
    draw_rectangle(
        x + 2.0,
        y + 2.0,
        (w - 4.0).max(0.0),
        (sheen_h * 0.34).max(2.0),
        Color::new(1.0, 1.0, 1.0, 0.14),
    );

    // Línea especular superior y reflejo aqua inferior
    draw_line(
        x + 2.0,
        y + 2.0,
        x + w - 2.0,
        y + 2.0,
        1.6,
        Color::new(1.0, 1.0, 1.0, 0.70),
    );
    draw_line(
        x + 2.0,
        y + h - 2.0,
        x + w - 2.0,
        y + h - 2.0,
        1.4,
        Color::new(0.42, 0.88, 1.0, 0.36),
    );

    // Borde exterior de cristal biselado
    draw_rectangle_lines(x, y, w, h, 2.0, border);
    draw_rectangle_lines(
        x + 1.5,
        y + 1.5,
        (w - 3.0).max(0.0),
        (h - 3.0).max(0.0),
        1.0,
        Color::new(1.0, 1.0, 1.0, 0.22),
    );
}

/// Dibuja burbujas/orbes cristalinos típicos de Frutiger Aero
pub fn draw_aero_bubble(cx: f32, cy: f32, r: f32, tint: Color) {
    draw_circle(cx, cy, r, Color::new(tint.r, tint.g, tint.b, 0.14));
    draw_circle_lines(cx, cy, r, 1.6, Color::new(0.90, 0.98, 1.0, 0.44));
    draw_circle(
        cx - r * 0.30,
        cy - r * 0.32,
        r * 0.30,
        Color::new(1.0, 1.0, 1.0, 0.50),
    );
    draw_circle(
        cx + r * 0.28,
        cy + r * 0.30,
        r * 0.16,
        Color::new(0.55, 0.95, 1.0, 0.30),
    );
}

pub fn draw_centered_text(text: &str, cx: f32, y: f32, font_size: f32, color: Color) {
    let dims = measure_text(text, None, font_size as u16, 1.0);
    let tx = cx - dims.width * 0.5;
    draw_text(
        text,
        tx + 1.5,
        y + 1.8,
        font_size,
        Color::new(0.01, 0.07, 0.15, 0.60),
    );
    draw_text(text, tx, y, font_size, color);
}

/// Botón brillante estilo "Aqua Gel / Vista Glass"
pub fn draw_button(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    bg: Color,
    border: Color,
    text_color: Color,
) -> bool {
    let (mx, my) = view_mouse();
    let enabled = buttons_enabled();
    let using_gp = crate::gamepad::last_input_is_gamepad();
    let hovered = enabled && !using_gp && mx >= x && mx <= x + w && my >= y && my <= y + h;
    let pressed = hovered && is_mouse_button_down(MouseButton::Left);
    let dy = if pressed { 1.0 } else { 0.0 };
    let bx = x;
    let by = y + dy;

    // Sombra suave exterior
    draw_rectangle(
        bx + 1.0,
        by + 3.0,
        w,
        h,
        Color::new(0.01, 0.07, 0.15, if pressed { 0.20 } else { 0.36 }),
    );

    // Gradiente vertical del botón Aqua Gel
    let boost = if hovered { 0.14 } else { 0.0 };
    let top = Color::new(
        (bg.r + 0.12 + boost).min(1.0),
        (bg.g + 0.18 + boost).min(1.0),
        (bg.b + 0.22 + boost).min(1.0),
        (bg.a + if hovered { 0.14 } else { 0.0 }).clamp(0.64, 0.96),
    );
    let bot = Color::new(
        (bg.r * 0.80 + boost * 0.5).min(1.0),
        (bg.g * 0.86 + boost * 0.5).min(1.0),
        (bg.b * 0.94 + boost * 0.5).min(1.0),
        (bg.a + if hovered { 0.16 } else { 0.04 }).clamp(0.70, 0.98),
    );
    draw_rectangle(bx, by, w, h * 0.5, top);
    draw_rectangle(bx, by + h * 0.5, w, h * 0.5, bot);

    // Banda superior de gel brillante (efecto cápsula Frutiger Aero)
    let gloss_h = (h * 0.46).max(4.0);
    draw_rectangle(
        bx + 1.0,
        by + 1.0,
        (w - 2.0).max(0.0),
        gloss_h,
        Color::new(1.0, 1.0, 1.0, if hovered { 0.38 } else { 0.26 }),
    );
    // Reflejo luminoso fino en el borde superior
    draw_line(
        bx + 2.0,
        by + 2.0,
        bx + w - 2.0,
        by + 2.0,
        1.4,
        Color::new(1.0, 1.0, 1.0, if hovered { 0.86 } else { 0.62 }),
    );
    // Reflejo inferior aqua/cristal
    draw_rectangle(
        bx + 1.0,
        by + h * 0.68,
        (w - 2.0).max(0.0),
        h * 0.30,
        Color::new(0.0, 0.08, 0.20, 0.14),
    );
    draw_line(
        bx + 2.0,
        by + h - 2.0,
        bx + w - 2.0,
        by + h - 2.0,
        1.2,
        Color::new(0.55, 0.92, 1.0, if hovered { 0.64 } else { 0.30 }),
    );

    // Borde de cristal iluminado + halo al pasar el mouse
    let brd = if hovered { WHITE } else { border };
    draw_rectangle_lines(bx, by, w, h, if hovered { 2.0 } else { 1.6 }, brd);
    if hovered {
        draw_rectangle_lines(
            bx - 1.5,
            by - 1.5,
            w + 3.0,
            h + 3.0,
            1.6,
            Color::new(0.38, 0.90, 1.0, 0.62),
        );
    }

    if !label.is_empty() {
        let fs = (h * 0.48).clamp(13.0, 22.0);
        let dims = measure_text(label, None, fs as u16, 1.0);
        let tx = bx + (w - dims.width) * 0.5;
        let ty = by + (h + dims.height * 0.65) * 0.5;
        draw_text(label, tx + 1.0, ty + 1.2, fs, Color::new(0.01, 0.07, 0.14, 0.60));
        draw_text(label, tx, ty, fs, text_color);
    }
    hovered && is_mouse_button_pressed(MouseButton::Left)
}

/// Bloque brillante tipo gel/cristal Frutiger Aero para Tetris y Block Blast
pub fn draw_bevel_block(x: f32, y: f32, size: f32, color: Color) {
    let pad = 1.0;
    let s = (size - pad * 2.0).max(2.0);
    let bx = x + pad;
    let by = y + pad;

    // Sombra suave interior de celda
    draw_rectangle(bx + 0.5, by + 1.5, s, s, Color::new(0.0, 0.06, 0.14, 0.30));
    draw_rectangle(bx, by, s, s, color);

    let light = Color::new(
        (color.r + 0.42).min(1.0),
        (color.g + 0.44).min(1.0),
        (color.b + 0.44).min(1.0),
        1.0,
    );
    let core = Color::new(
        (color.r + 0.18).min(1.0),
        (color.g + 0.22).min(1.0),
        (color.b + 0.24).min(1.0),
        0.55,
    );
    let dark = Color::new(color.r * 0.46, color.g * 0.52, color.b * 0.62, 1.0);

    // Núcleo luminoso central
    let in_pad = (s * 0.20).max(2.0);
    if s > in_pad * 2.2 {
        draw_rectangle(bx + in_pad, by + in_pad, s - in_pad * 2.0, s - in_pad * 2.0, core);
    }

    // Reflejo de cristal en la mitad superior
    draw_rectangle(bx + 1.0, by + 1.0, s - 2.0, s * 0.46, Color::new(1.0, 1.0, 1.0, 0.34));

    // Biselado 3D tipo gema
    let b = (s * 0.14).max(1.8);
    draw_rectangle(bx, by, s, b, light);
    draw_rectangle(bx, by, b, s, light);
    draw_rectangle(bx, by + s - b, s, b, dark);
    draw_rectangle(bx + s - b, by, b, s, dark);

    // Destello tipo gota de vidrio en la esquina superior izquierda
    draw_circle(
        bx + s * 0.30,
        by + s * 0.28,
        (s * 0.14).max(1.8),
        Color::new(1.0, 1.0, 1.0, 0.72),
    );
    draw_circle(
        bx + s * 0.68,
        by + s * 0.72,
        (s * 0.08).max(1.1),
        Color::new(1.0, 1.0, 1.0, 0.28),
    );
    draw_rectangle_lines(bx, by, s, s, 1.0, Color::new(1.0, 1.0, 1.0, 0.54));
}

/// Control deslizable estilo barra brillante Windows Aero / Aqua
pub fn draw_slider(x: f32, y: f32, w: f32, h: f32, value: &mut f32, accent: Color) -> bool {
    let (mx, my) = view_mouse();
    let pad = 6.0;
    let hovered = mx >= x - pad && mx <= x + w + pad && my >= y - pad && my <= y + h + pad;
    let track_h = 11.0;
    let track_y = y + (h - track_h) * 0.5;

    // Pista de vidrio hundido con brillo inferior
    draw_rectangle(x, track_y + 1.0, w, track_h, Color::new(0.0, 0.06, 0.14, 0.40));
    draw_rectangle(x, track_y, w, track_h, Color::new(0.04, 0.16, 0.30, 0.84));
    draw_rectangle(x + 1.0, track_y + 1.0, (w - 2.0).max(0.0), track_h * 0.40, Color::new(1.0, 1.0, 1.0, 0.10));
    draw_rectangle_lines(x, track_y, w, track_h, 1.5, PANEL_BORDER);

    // Relleno brillante tipo gel luminoso
    let fill_w = (w * (*value).clamp(0.0, 1.0)).max(0.0);
    if fill_w > 1.0 {
        draw_rectangle(x, track_y, fill_w, track_h, accent);
        draw_rectangle(
            x,
            track_y,
            fill_w,
            track_h * 0.48,
            Color::new(1.0, 1.0, 1.0, 0.46),
        );
        draw_line(
            x + 1.0,
            track_y + 1.5,
            x + fill_w - 1.0,
            track_y + 1.5,
            1.2,
            Color::new(1.0, 1.0, 1.0, 0.72),
        );
    }

    // Perilla esférica de cristal 3D (orbe Aero)
    let knob_x = x + fill_w;
    let knob_y = y + h * 0.5;
    let knob_r = if hovered { 12.0 } else { 10.5 };
    draw_circle(knob_x, knob_y + 2.0, knob_r, Color::new(0.0, 0.07, 0.16, 0.40));
    draw_circle(knob_x, knob_y, knob_r, if hovered { WHITE } else { Color::new(0.88, 0.96, 1.0, 1.0) });
    draw_circle(knob_x, knob_y + knob_r * 0.18, knob_r * 0.65, Color::new(accent.r, accent.g, accent.b, 0.25));
    draw_circle_lines(knob_x, knob_y, knob_r, 2.2, accent);
    draw_circle_lines(knob_x, knob_y, knob_r - 1.8, 1.0, Color::new(1.0, 1.0, 1.0, 0.85));
    draw_circle(knob_x - 3.2, knob_y - 3.4, knob_r * 0.34, Color::new(1.0, 1.0, 1.0, 0.92));

    if hovered && ui_mouse_down(MouseButton::Left) {
        let new_val = ((mx - x) / w).clamp(0.0, 1.0);
        if (new_val - *value).abs() > 0.002 {
            *value = new_val;
            return true;
        }
    }
    false
}
