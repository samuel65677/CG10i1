#![allow(dead_code)]

use crate::settings::GlyphStyle;
use macroquad::prelude::*;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU8, Ordering};

/// Activa (`true`) o desactiva (`false`) por completo la compatibilidad con mando.
pub const ENABLED: bool = false;

/// Muestra (`true`) u oculta (`false`) la opción de elegir glifos de botones en Ajustes.
pub const SHOW_GLYPH_SELECTOR: bool = false;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControllerKind {
    Keyboard,
    Xbox,
    PlayStation,
    Nintendo,
    Generic,
}

impl ControllerKind {
    pub fn label(self) -> &'static str {
        match self {
            ControllerKind::Keyboard => "Keyboard",
            ControllerKind::Xbox => "Xbox Controller",
            ControllerKind::PlayStation => "PlayStation Controller",
            ControllerKind::Nintendo => "Nintendo Controller",
            ControllerKind::Generic => "Gamepad",
        }
    }

    /// Resolves which button glyphs to display.
    /// In `Auto` mode it switches dynamically based on the last pressed key/button.
    pub fn resolve(style: GlyphStyle, detected: Option<ControllerKind>) -> ControllerKind {
        match style {
            GlyphStyle::Auto => {
                if ENABLED && last_input_is_gamepad() {
                    detected.unwrap_or(ControllerKind::Xbox)
                } else {
                    ControllerKind::Keyboard
                }
            }
            GlyphStyle::Keyboard => ControllerKind::Keyboard,
            GlyphStyle::Xbox => ControllerKind::Xbox,
            GlyphStyle::PlayStation => ControllerKind::PlayStation,
            GlyphStyle::Nintendo => ControllerKind::Nintendo,
            GlyphStyle::Generic => ControllerKind::Generic,
        }
    }

    pub fn confirm_glyph(self) -> &'static str {
        match self {
            ControllerKind::Keyboard => "Enter",
            ControllerKind::Xbox => "A",
            ControllerKind::PlayStation => "X",
            ControllerKind::Nintendo => "B",
            ControllerKind::Generic => "1",
        }
    }

    pub fn cancel_glyph(self) -> &'static str {
        match self {
            ControllerKind::Keyboard => "Esc",
            ControllerKind::Xbox => "B",
            ControllerKind::PlayStation => "O",
            ControllerKind::Nintendo => "A",
            ControllerKind::Generic => "2",
        }
    }

    pub fn alt_glyph(self) -> &'static str {
        match self {
            ControllerKind::Keyboard => "Space",
            ControllerKind::Xbox => "X",
            ControllerKind::PlayStation => "[]",
            ControllerKind::Nintendo => "Y",
            ControllerKind::Generic => "3",
        }
    }

    pub fn top_glyph(self) -> &'static str {
        match self {
            ControllerKind::Keyboard => "Z",
            ControllerKind::Xbox => "Y",
            ControllerKind::PlayStation => "/\\",
            ControllerKind::Nintendo => "X",
            ControllerKind::Generic => "4",
        }
    }

    pub fn pause_glyph(self) -> &'static str {
        match self {
            ControllerKind::Keyboard => "Esc",
            ControllerKind::Xbox => "Start",
            ControllerKind::PlayStation => "Opt",
            ControllerKind::Nintendo => "+",
            ControllerKind::Generic => "St",
        }
    }

    pub fn lb_glyph(self) -> &'static str {
        match self {
            ControllerKind::Keyboard => "Q",
            ControllerKind::Xbox => "LB",
            ControllerKind::PlayStation => "L1",
            ControllerKind::Nintendo => "L",
            ControllerKind::Generic => "LB",
        }
    }

    pub fn rb_glyph(self) -> &'static str {
        match self {
            ControllerKind::Keyboard => "E",
            ControllerKind::Xbox => "RB",
            ControllerKind::PlayStation => "R1",
            ControllerKind::Nintendo => "R",
            ControllerKind::Generic => "RB",
        }
    }

    pub fn lt_glyph(self) -> &'static str {
        match self {
            ControllerKind::Keyboard => "[",
            ControllerKind::Xbox => "LT",
            ControllerKind::PlayStation => "L2",
            ControllerKind::Nintendo => "ZL",
            ControllerKind::Generic => "LT",
        }
    }

    pub fn rt_glyph(self) -> &'static str {
        match self {
            ControllerKind::Keyboard => "]",
            ControllerKind::Xbox => "RT",
            ControllerKind::PlayStation => "R2",
            ControllerKind::Nintendo => "ZR",
            ControllerKind::Generic => "RT",
        }
    }

    pub fn select_glyph(self) -> &'static str {
        match self {
            ControllerKind::Keyboard => "Tab",
            ControllerKind::Xbox => "View",
            ControllerKind::PlayStation => "Share",
            ControllerKind::Nintendo => "-",
            ControllerKind::Generic => "Sel",
        }
    }

    pub fn confirm_color(self) -> Color {
        match self {
            ControllerKind::Keyboard => Color::new(0.18, 0.56, 0.86, 1.0),
            ControllerKind::Xbox => Color::new(0.24, 0.80, 0.38, 1.0),
            ControllerKind::PlayStation => Color::new(0.32, 0.62, 1.0, 1.0),
            ControllerKind::Nintendo => Color::new(0.92, 0.78, 0.22, 1.0),
            ControllerKind::Generic => Color::new(0.28, 0.80, 0.96, 1.0),
        }
    }

    pub fn cancel_color(self) -> Color {
        match self {
            ControllerKind::Keyboard => Color::new(0.36, 0.48, 0.64, 1.0),
            ControllerKind::Xbox => Color::new(0.92, 0.28, 0.30, 1.0),
            ControllerKind::PlayStation => Color::new(0.96, 0.36, 0.44, 1.0),
            ControllerKind::Nintendo => Color::new(0.92, 0.28, 0.32, 1.0),
            ControllerKind::Generic => Color::new(0.92, 0.48, 0.28, 1.0),
        }
    }

    pub fn alt_color(self) -> Color {
        match self {
            ControllerKind::Keyboard => Color::new(0.22, 0.66, 0.74, 1.0),
            ControllerKind::Xbox => Color::new(0.24, 0.62, 0.98, 1.0),
            ControllerKind::PlayStation => Color::new(0.92, 0.46, 0.78, 1.0),
            ControllerKind::Nintendo => Color::new(0.28, 0.82, 0.48, 1.0),
            ControllerKind::Generic => Color::new(0.54, 0.66, 0.96, 1.0),
        }
    }
}

/// Tracks whether the most recent input came from a gamepad (`true`) or keyboard/mouse (`false`).
static LAST_INPUT_IS_GAMEPAD: AtomicBool = AtomicBool::new(false);
static LAST_MOUSE_X: AtomicU32 = AtomicU32::new(0.0f32.to_bits());
static LAST_MOUSE_Y: AtomicU32 = AtomicU32::new(0.0f32.to_bits());

pub fn last_input_is_gamepad() -> bool {
    ENABLED && LAST_INPUT_IS_GAMEPAD.load(Ordering::Relaxed)
}

static ACTIVE_KIND: AtomicU8 = AtomicU8::new(4);

pub fn set_active_kind(kind: ControllerKind) {
    let v = match kind {
        ControllerKind::Keyboard => 0,
        ControllerKind::Xbox => 1,
        ControllerKind::PlayStation => 2,
        ControllerKind::Nintendo => 3,
        ControllerKind::Generic => 4,
    };
    ACTIVE_KIND.store(v, Ordering::Relaxed);
}

pub fn active_kind() -> ControllerKind {
    match ACTIVE_KIND.load(Ordering::Relaxed) {
        0 => ControllerKind::Keyboard,
        1 => ControllerKind::Xbox,
        2 => ControllerKind::PlayStation,
        3 => ControllerKind::Nintendo,
        _ => ControllerKind::Generic,
    }
}

/// Global per-frame snapshot so every game module can read gamepad state
/// cleanly without threading extra parameters through every `update()`.
static GP_CONFIRM_PRESSED: AtomicBool = AtomicBool::new(false);
static GP_CONFIRM_DOWN: AtomicBool = AtomicBool::new(false);
static GP_CONFIRM_RELEASED: AtomicBool = AtomicBool::new(false);
static GP_CANCEL_PRESSED: AtomicBool = AtomicBool::new(false);
static GP_CANCEL_DOWN: AtomicBool = AtomicBool::new(false);
static GP_ALT_PRESSED: AtomicBool = AtomicBool::new(false);
static GP_ALT_DOWN: AtomicBool = AtomicBool::new(false);
static GP_TOP_PRESSED: AtomicBool = AtomicBool::new(false);
static GP_LB_PRESSED: AtomicBool = AtomicBool::new(false);
static GP_RB_PRESSED: AtomicBool = AtomicBool::new(false);
static GP_RB_DOWN: AtomicBool = AtomicBool::new(false);
static GP_LT_PRESSED: AtomicBool = AtomicBool::new(false);
static GP_RT_PRESSED: AtomicBool = AtomicBool::new(false);
static GP_SELECT_PRESSED: AtomicBool = AtomicBool::new(false);
static GP_UP_PRESSED: AtomicBool = AtomicBool::new(false);
static GP_DOWN_PRESSED: AtomicBool = AtomicBool::new(false);
static GP_LEFT_PRESSED: AtomicBool = AtomicBool::new(false);
static GP_RIGHT_PRESSED: AtomicBool = AtomicBool::new(false);
static GP_MOVE_X: AtomicU32 = AtomicU32::new(0.0f32.to_bits());
static GP_MOVE_Y: AtomicU32 = AtomicU32::new(0.0f32.to_bits());
static GP_RIGHT_X: AtomicU32 = AtomicU32::new(0.0f32.to_bits());
static GP_RIGHT_Y: AtomicU32 = AtomicU32::new(0.0f32.to_bits());

pub fn confirm_pressed() -> bool { GP_CONFIRM_PRESSED.load(Ordering::Relaxed) || crate::touch::confirm_pressed() }
pub fn confirm_down() -> bool { GP_CONFIRM_DOWN.load(Ordering::Relaxed) || crate::touch::confirm_down() }
pub fn confirm_released() -> bool { GP_CONFIRM_RELEASED.load(Ordering::Relaxed) || crate::touch::confirm_released() }
pub fn cancel_pressed() -> bool { GP_CANCEL_PRESSED.load(Ordering::Relaxed) || crate::touch::cancel_pressed() }
pub fn cancel_down() -> bool { GP_CANCEL_DOWN.load(Ordering::Relaxed) || crate::touch::cancel_down() }
pub fn alt_pressed() -> bool { GP_ALT_PRESSED.load(Ordering::Relaxed) || crate::touch::alt_pressed() }
pub fn alt_down() -> bool { GP_ALT_DOWN.load(Ordering::Relaxed) || crate::touch::alt_down() }
pub fn top_pressed() -> bool { GP_TOP_PRESSED.load(Ordering::Relaxed) || crate::touch::top_pressed() }
pub fn lb_pressed() -> bool { GP_LB_PRESSED.load(Ordering::Relaxed) }
pub fn rb_pressed() -> bool { GP_RB_PRESSED.load(Ordering::Relaxed) }
pub fn rb_down() -> bool { GP_RB_DOWN.load(Ordering::Relaxed) }
pub fn lt_pressed() -> bool { GP_LT_PRESSED.load(Ordering::Relaxed) }
pub fn rt_pressed() -> bool { GP_RT_PRESSED.load(Ordering::Relaxed) }
pub fn select_pressed() -> bool { GP_SELECT_PRESSED.load(Ordering::Relaxed) }
pub fn up_pressed() -> bool { GP_UP_PRESSED.load(Ordering::Relaxed) || crate::touch::up_pressed() }
pub fn down_pressed() -> bool { GP_DOWN_PRESSED.load(Ordering::Relaxed) || crate::touch::down_pressed() }
pub fn left_pressed() -> bool { GP_LEFT_PRESSED.load(Ordering::Relaxed) || crate::touch::left_pressed() }
pub fn right_pressed() -> bool { GP_RIGHT_PRESSED.load(Ordering::Relaxed) || crate::touch::right_pressed() }
pub fn move_x() -> f32 {
    let t = crate::touch::move_x();
    if t != 0.0 { t } else { f32::from_bits(GP_MOVE_X.load(Ordering::Relaxed)) }
}
pub fn move_y() -> f32 {
    let t = crate::touch::move_y();
    if t != 0.0 { t } else { f32::from_bits(GP_MOVE_Y.load(Ordering::Relaxed)) }
}
pub fn right_x() -> f32 { f32::from_bits(GP_RIGHT_X.load(Ordering::Relaxed)) }
pub fn right_y() -> f32 { f32::from_bits(GP_RIGHT_Y.load(Ordering::Relaxed)) }

pub fn left_down() -> bool { move_x() < -0.35 }
pub fn right_down() -> bool { move_x() > 0.35 }
pub fn up_down() -> bool { move_y() < -0.35 }
pub fn down_down() -> bool { move_y() > 0.35 }

fn detect_keyboard_or_mouse() {
    let (mx, my) = mouse_position();
    let px = f32::from_bits(LAST_MOUSE_X.load(Ordering::Relaxed));
    let py = f32::from_bits(LAST_MOUSE_Y.load(Ordering::Relaxed));
    let mouse_moved = (mx - px).abs() > 12.0 || (my - py).abs() > 12.0;
    if mouse_moved {
        LAST_MOUSE_X.store(mx.to_bits(), Ordering::Relaxed);
        LAST_MOUSE_Y.store(my.to_bits(), Ordering::Relaxed);
    }

    let key_used = get_last_key_pressed().is_some()
        || is_key_pressed(KeyCode::Up)
        || is_key_pressed(KeyCode::Down)
        || is_key_pressed(KeyCode::Left)
        || is_key_pressed(KeyCode::Right)
        || is_key_pressed(KeyCode::Enter)
        || is_key_pressed(KeyCode::Escape)
        || is_key_pressed(KeyCode::Space);
    let mouse_btn = is_mouse_button_pressed(MouseButton::Left)
        || is_mouse_button_pressed(MouseButton::Right);

    if key_used || mouse_btn || mouse_moved {
        LAST_INPUT_IS_GAMEPAD.store(false, Ordering::Relaxed);
    }
}

/// Draws a glossy Frutiger Aero controller/keyboard button badge (glyph).
pub fn draw_glyph_badge(cx: f32, cy: f32, r: f32, label: &str, color: Color) {
    let w = (label.len() as f32 * r * 0.72 + r * 1.15).max(r * 2.0);
    let h = r * 2.0;
    let x = cx - w * 0.5;
    let y = cy - h * 0.5;
    draw_rectangle(x + 1.0, y + 2.0, w, h, Color::new(0.0, 0.06, 0.14, 0.45));
    draw_rectangle(x, y, w, h, color);
    draw_rectangle(
        x + 1.0,
        y + 1.0,
        (w - 2.0).max(0.0),
        h * 0.44,
        Color::new(1.0, 1.0, 1.0, 0.34),
    );
    draw_rectangle_lines(x, y, w, h, 1.5, WHITE);
    let fs = (r * 1.16).clamp(11.0, 15.0);
    let dims = measure_text(label, None, fs as u16, 1.0);
    let tx = cx - dims.width * 0.5;
    let ty = cy + dims.height * 0.34;
    draw_text(label, tx + 0.8, ty + 0.8, fs, Color::new(0.02, 0.08, 0.16, 0.72));
    draw_text(label, tx, ty, fs, WHITE);
}

#[cfg(not(target_os = "android"))]
mod imp {
    use super::*;
    use gilrs::ff::{BaseEffect, BaseEffectType, Effect, EffectBuilder, Repeat, Ticks};
    use gilrs::{Axis, Button, EventType, GamepadId, Gilrs};

    fn detect_kind(name: &str, vendor_id: Option<u16>) -> ControllerKind {
        match vendor_id {
            Some(0x045E) => return ControllerKind::Xbox,
            Some(0x054C) => return ControllerKind::PlayStation,
            Some(0x057E) => return ControllerKind::Nintendo,
            _ => {}
        }
        let lower = name.to_ascii_lowercase();
        if lower.contains("xbox") || lower.contains("xinput") || lower.contains("microsoft") {
            ControllerKind::Xbox
        } else if lower.contains("dualsense")
            || lower.contains("dualshock")
            || lower.contains("playstation")
            || lower.contains("ps4")
            || lower.contains("ps5")
            || lower.contains("sony")
        {
            ControllerKind::PlayStation
        } else if lower.contains("nintendo")
            || lower.contains("switch")
            || lower.contains("joy-con")
            || lower.contains("pro controller")
        {
            ControllerKind::Nintendo
        } else {
            ControllerKind::Generic
        }
    }

    pub struct GamepadManager {
        gilrs: Option<Gilrs>,
        active: Option<GamepadId>,
        kind: ControllerKind,
        last_effect: Option<Effect>,
        pause_pressed: bool,
        cancel_pressed: bool,
        confirm_pressed: bool,
        move_x: f32,
        move_y: f32,
        prev_up: bool,
        prev_down: bool,
        prev_left: bool,
        prev_right: bool,
        prev_confirm: bool,
        prev_lt: bool,
        prev_rt: bool,
    }

    impl GamepadManager {
        pub fn new() -> Self {
            let gilrs = if ENABLED { Gilrs::new().ok() } else { None };
            let mut active = None;
            let mut kind = if ENABLED { ControllerKind::Generic } else { ControllerKind::Keyboard };
            if let Some(ref g) = gilrs {
                for (id, gp) in g.gamepads() {
                    if gp.is_connected() {
                        active = Some(id);
                        kind = detect_kind(gp.name(), gp.vendor_id());
                        break;
                    }
                }
            }
            Self {
                gilrs,
                active,
                kind,
                last_effect: None,
                pause_pressed: false,
                cancel_pressed: false,
                confirm_pressed: false,
                move_x: 0.0,
                move_y: 0.0,
                prev_up: false,
                prev_down: false,
                prev_left: false,
                prev_right: false,
                prev_confirm: false,
                prev_lt: false,
                prev_rt: false,
            }
        }

        pub fn poll(&mut self) {
            detect_keyboard_or_mouse();

            self.pause_pressed = false;
            self.cancel_pressed = false;
            self.confirm_pressed = false;
            let mut alt_p = false;
            let mut top_p = false;
            let mut lb_p = false;
            let mut rb_p = false;
            let mut lt_p = false;
            let mut rt_p = false;
            let mut sel_p = false;
            let mut d_up_p = false;
            let mut d_dn_p = false;
            let mut d_lt_p = false;
            let mut d_rt_p = false;
            let mut gamepad_used = false;

            let Some(ref mut gilrs) = (if ENABLED { self.gilrs.as_mut() } else { None }) else {
                LAST_INPUT_IS_GAMEPAD.store(false, Ordering::Relaxed);
                GP_CONFIRM_PRESSED.store(false, Ordering::Relaxed);
                GP_CONFIRM_DOWN.store(false, Ordering::Relaxed);
                GP_CONFIRM_RELEASED.store(false, Ordering::Relaxed);
                GP_CANCEL_PRESSED.store(false, Ordering::Relaxed);
                GP_CANCEL_DOWN.store(false, Ordering::Relaxed);
                GP_ALT_PRESSED.store(false, Ordering::Relaxed);
                GP_ALT_DOWN.store(false, Ordering::Relaxed);
                GP_TOP_PRESSED.store(false, Ordering::Relaxed);
                GP_LB_PRESSED.store(false, Ordering::Relaxed);
                GP_RB_PRESSED.store(false, Ordering::Relaxed);
                GP_RB_DOWN.store(false, Ordering::Relaxed);
                GP_LT_PRESSED.store(false, Ordering::Relaxed);
                GP_RT_PRESSED.store(false, Ordering::Relaxed);
                GP_SELECT_PRESSED.store(false, Ordering::Relaxed);
                GP_UP_PRESSED.store(false, Ordering::Relaxed);
                GP_DOWN_PRESSED.store(false, Ordering::Relaxed);
                GP_LEFT_PRESSED.store(false, Ordering::Relaxed);
                GP_RIGHT_PRESSED.store(false, Ordering::Relaxed);
                GP_MOVE_X.store(0.0f32.to_bits(), Ordering::Relaxed);
                GP_MOVE_Y.store(0.0f32.to_bits(), Ordering::Relaxed);
                GP_RIGHT_X.store(0.0f32.to_bits(), Ordering::Relaxed);
                GP_RIGHT_Y.store(0.0f32.to_bits(), Ordering::Relaxed);
                return;
            };

            while let Some(ev) = gilrs.next_event() {
                match ev.event {
                    EventType::Connected => {
                        self.active = Some(ev.id);
                        let gp = gilrs.gamepad(ev.id);
                        self.kind = detect_kind(gp.name(), gp.vendor_id());
                    }
                    EventType::Disconnected => {
                        if self.active == Some(ev.id) {
                            self.active = None;
                            for (id, gp) in gilrs.gamepads() {
                                if gp.is_connected() {
                                    self.active = Some(id);
                                    self.kind = detect_kind(gp.name(), gp.vendor_id());
                                    break;
                                }
                            }
                        }
                    }
                    EventType::ButtonPressed(btn, _) => {
                        self.active = Some(ev.id);
                        let gp = gilrs.gamepad(ev.id);
                        self.kind = detect_kind(gp.name(), gp.vendor_id());
                        gamepad_used = true;
                        match btn {
                            Button::Start => self.pause_pressed = true,
                            Button::Select | Button::Mode => sel_p = true,
                            Button::South => self.confirm_pressed = true,
                            Button::East => self.cancel_pressed = true,
                            Button::West => alt_p = true,
                            Button::North => top_p = true,
                            Button::LeftTrigger => lb_p = true,
                            Button::RightTrigger => rb_p = true,
                            Button::LeftTrigger2 => lt_p = true,
                            Button::RightTrigger2 => rt_p = true,
                            Button::DPadUp => d_up_p = true,
                            Button::DPadDown => d_dn_p = true,
                            Button::DPadLeft => d_lt_p = true,
                            Button::DPadRight => d_rt_p = true,
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }

            let mut confirm_d = false;
            let mut cancel_d = false;
            let mut alt_d = false;
            let mut rb_d = false;
            let mut lt_d = false;
            let mut rt_d = false;
            let mut rx = 0.0f32;
            let mut ry = 0.0f32;

            if let Some(id) = self.active {
                let gp = gilrs.gamepad(id);
                let mut x = gp.value(Axis::LeftStickX);
                let mut y = -gp.value(Axis::LeftStickY);
                if gp.is_pressed(Button::DPadLeft) {
                    x = -1.0;
                } else if gp.is_pressed(Button::DPadRight) {
                    x = 1.0;
                }
                if gp.is_pressed(Button::DPadUp) {
                    y = -1.0;
                } else if gp.is_pressed(Button::DPadDown) {
                    y = 1.0;
                }
                self.move_x = if x.abs() > 0.18 { x.clamp(-1.0, 1.0) } else { 0.0 };
                self.move_y = if y.abs() > 0.18 { y.clamp(-1.0, 1.0) } else { 0.0 };

                let r_raw_x = gp.value(Axis::RightStickX);
                let r_raw_y = -gp.value(Axis::RightStickY);
                rx = if r_raw_x.abs() > 0.18 { r_raw_x.clamp(-1.0, 1.0) } else { 0.0 };
                ry = if r_raw_y.abs() > 0.18 { r_raw_y.clamp(-1.0, 1.0) } else { 0.0 };

                if self.move_x.abs() > 0.35 || self.move_y.abs() > 0.35 || rx.abs() > 0.35 || ry.abs() > 0.35 {
                    gamepad_used = true;
                }

                confirm_d = gp.is_pressed(Button::South);
                cancel_d = gp.is_pressed(Button::East);
                alt_d = gp.is_pressed(Button::West);
                rb_d = gp.is_pressed(Button::RightTrigger) || gp.value(Axis::RightZ) > 0.35;
                lt_d = gp.is_pressed(Button::LeftTrigger2) || gp.value(Axis::LeftZ) > 0.45;
                rt_d = gp.is_pressed(Button::RightTrigger2) || gp.value(Axis::RightZ) > 0.45;
            } else {
                self.move_x = 0.0;
                self.move_y = 0.0;
            }

            if gamepad_used {
                LAST_INPUT_IS_GAMEPAD.store(true, Ordering::Relaxed);
            }

            let up_now = self.move_y < -0.55;
            let dn_now = self.move_y > 0.55;
            let lt_now = self.move_x < -0.55;
            let rt_now = self.move_x > 0.55;

            let up_edge = d_up_p || (up_now && !self.prev_up);
            let dn_edge = d_dn_p || (dn_now && !self.prev_down);
            let lt_edge = d_lt_p || (lt_now && !self.prev_left);
            let rt_edge = d_rt_p || (rt_now && !self.prev_right);
            let confirm_rel = self.prev_confirm && !confirm_d;
            let lt_trig_edge = lt_p || (lt_d && !self.prev_lt);
            let rt_trig_edge = rt_p || (rt_d && !self.prev_rt);

            self.prev_up = up_now;
            self.prev_down = dn_now;
            self.prev_left = lt_now;
            self.prev_right = rt_now;
            self.prev_confirm = confirm_d;
            self.prev_lt = lt_d;
            self.prev_rt = rt_d;

            GP_CONFIRM_PRESSED.store(self.confirm_pressed, Ordering::Relaxed);
            GP_CONFIRM_DOWN.store(confirm_d, Ordering::Relaxed);
            GP_CONFIRM_RELEASED.store(confirm_rel, Ordering::Relaxed);
            GP_CANCEL_PRESSED.store(self.cancel_pressed, Ordering::Relaxed);
            GP_CANCEL_DOWN.store(cancel_d, Ordering::Relaxed);
            GP_ALT_PRESSED.store(alt_p, Ordering::Relaxed);
            GP_ALT_DOWN.store(alt_d, Ordering::Relaxed);
            GP_TOP_PRESSED.store(top_p, Ordering::Relaxed);
            GP_LB_PRESSED.store(lb_p, Ordering::Relaxed);
            GP_RB_PRESSED.store(rb_p, Ordering::Relaxed);
            GP_RB_DOWN.store(rb_d, Ordering::Relaxed);
            GP_LT_PRESSED.store(lt_trig_edge, Ordering::Relaxed);
            GP_RT_PRESSED.store(rt_trig_edge, Ordering::Relaxed);
            GP_SELECT_PRESSED.store(sel_p, Ordering::Relaxed);
            GP_UP_PRESSED.store(up_edge, Ordering::Relaxed);
            GP_DOWN_PRESSED.store(dn_edge, Ordering::Relaxed);
            GP_LEFT_PRESSED.store(lt_edge, Ordering::Relaxed);
            GP_RIGHT_PRESSED.store(rt_edge, Ordering::Relaxed);
            GP_MOVE_X.store(self.move_x.to_bits(), Ordering::Relaxed);
            GP_MOVE_Y.store(self.move_y.to_bits(), Ordering::Relaxed);
            GP_RIGHT_X.store(rx.to_bits(), Ordering::Relaxed);
            GP_RIGHT_Y.store(ry.to_bits(), Ordering::Relaxed);
        }

        pub fn pause_pressed(&self) -> bool { self.pause_pressed || crate::touch::pause_pressed() }
        pub fn cancel_pressed(&self) -> bool { self.cancel_pressed || crate::touch::cancel_pressed() }
        pub fn confirm_pressed(&self) -> bool { self.confirm_pressed || crate::touch::confirm_pressed() }
        pub fn move_x(&self) -> f32 { self.move_x }
        pub fn move_y(&self) -> f32 { self.move_y }
        pub fn is_connected(&self) -> bool { self.active.is_some() }
        pub fn kind(&self) -> Option<ControllerKind> { self.active.map(|_| self.kind) }

        /// Triggers controller vibration (rumble) on Xbox, PlayStation, Nintendo, and generic FF pads.
        pub fn rumble(&mut self, strong: f32, weak: f32, duration_ms: u32) {
            if !ENABLED {
                return;
            }
            let Some(id) = self.active else {
                return;
            };
            let Some(ref mut gilrs) = self.gilrs else {
                return;
            };
            if !gilrs.gamepad(id).is_ff_supported() {
                return;
            }
            if let Some(prev) = self.last_effect.take() {
                let _ = prev.stop();
            }
            let s = (strong.clamp(0.0, 1.0) * u16::MAX as f32) as u16;
            let w = (weak.clamp(0.0, 1.0) * u16::MAX as f32) as u16;
            let dur = Ticks::from_ms(duration_ms.max(20));
            if let Ok(eff) = EffectBuilder::new()
                .add_effect(BaseEffect {
                    kind: BaseEffectType::Strong { magnitude: s },
                    scheduling: gilrs::ff::Replay {
                        after: Ticks::from_ms(0),
                        play_for: dur,
                        with_delay: Ticks::from_ms(0),
                    },
                    ..Default::default()
                })
                .add_effect(BaseEffect {
                    kind: BaseEffectType::Weak { magnitude: w },
                    scheduling: gilrs::ff::Replay {
                        after: Ticks::from_ms(0),
                        play_for: dur,
                        with_delay: Ticks::from_ms(0),
                    },
                    ..Default::default()
                })
                .repeat(Repeat::For(dur))
                .gamepads(&[id])
                .finish(gilrs)
            {
                let _ = eff.play();
                self.last_effect = Some(eff);
            }
        }
    }
}

#[cfg(target_os = "android")]
mod imp {
    use super::ControllerKind;

    pub struct GamepadManager;

    impl GamepadManager {
        pub fn new() -> Self { Self }
        pub fn poll(&mut self) { super::detect_keyboard_or_mouse(); }
        pub fn pause_pressed(&self) -> bool { crate::touch::pause_pressed() }
        pub fn cancel_pressed(&self) -> bool { crate::touch::cancel_pressed() }
        pub fn confirm_pressed(&self) -> bool { crate::touch::confirm_pressed() }
        pub fn move_x(&self) -> f32 { crate::touch::move_x() }
        pub fn move_y(&self) -> f32 { crate::touch::move_y() }
        pub fn is_connected(&self) -> bool { false }
        pub fn kind(&self) -> Option<ControllerKind> { None }
        pub fn rumble(&mut self, _strong: f32, _weak: f32, _duration_ms: u32) {}
    }
}

pub use imp::GamepadManager;
