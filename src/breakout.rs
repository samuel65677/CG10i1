use crate::audio::{Sfx, SoundBank};
use crate::ui::{
    draw_button, draw_centered_text, draw_panel, view_height, view_mouse, view_width, ACCENT,
    AERO_LIME, PANEL_BORDER, TEXT_DIM, TEXT_MAIN,
};
use macroquad::prelude::*;

const ARENA_W: f32 = 760.0;
const ARENA_H: f32 = 460.0;
const COLS: usize = 10;
const ROWS: usize = 6;
const PAD_W: f32 = 108.0;
const PAD_H: f32 = 14.0;
const BALL_R: f32 = 8.0;

pub struct BreakoutGame {
    bricks: [[bool; COLS]; ROWS],
    pad_x: f32,
    ball_x: f32,
    ball_y: f32,
    ball_vx: f32,
    ball_vy: f32,
    launched: bool,
    score: u32,
    lives: u32,
    level: u32,
    game_over: bool,
}

fn row_color(r: usize) -> Color {
    match r {
        0 => Color::new(1.0, 0.34, 0.46, 1.0),
        1 => Color::new(1.0, 0.62, 0.22, 1.0),
        2 => Color::new(1.0, 0.84, 0.24, 1.0),
        3 => AERO_LIME,
        4 => ACCENT,
        _ => Color::new(0.68, 0.46, 1.0, 1.0),
    }
}

impl BreakoutGame {
    pub fn new() -> Self {
        let mut g = Self {
            bricks: [[true; COLS]; ROWS],
            pad_x: ARENA_W * 0.5 - PAD_W * 0.5,
            ball_x: ARENA_W * 0.5,
            ball_y: ARENA_H - 54.0,
            ball_vx: 220.0,
            ball_vy: -310.0,
            launched: false,
            score: 0,
            lives: 3,
            level: 1,
            game_over: false,
        };
        g.dock_ball();
        g
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    pub fn level(&self) -> u32 {
        self.level
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    pub fn is_danger(&self) -> bool {
        !self.game_over && self.lives == 1
    }

    fn dock_ball(&mut self) {
        self.launched = false;
        self.ball_x = self.pad_x + PAD_W * 0.5;
        self.ball_y = ARENA_H - 38.0 - BALL_R - 2.0;
    }

    fn next_level(&mut self, sfx: &SoundBank) {
        self.level += 1;
        self.bricks = [[true; COLS]; ROWS];
        self.dock_ball();
        sfx.play(Sfx::Victory);
    }

    fn brick_rect(r: usize, c: usize) -> (f32, f32, f32, f32) {
        let pad_x = 24.0;
        let gap = 6.0;
        let bw = (ARENA_W - pad_x * 2.0 - gap * (COLS as f32 - 1.0)) / COLS as f32;
        let bh = 22.0;
        let bx = pad_x + c as f32 * (bw + gap);
        let by = 58.0 + r as f32 * (bh + gap);
        (bx, by, bw, bh)
    }

    fn layout(&self) -> (f32, f32, f32) {
        let sw = view_width();
        let sh = view_height();
        let scale = ((sw - 48.0) / ARENA_W).min((sh - 140.0) / ARENA_H).min(1.25);
        let ax = (sw - ARENA_W * scale) * 0.5;
        let ay = 64.0 + ((sh - 116.0) - ARENA_H * scale) * 0.5;
        (ax, ay, scale)
    }

    pub fn update(&mut self, dt: f32, sfx: &SoundBank) {
        if self.game_over {
            if is_key_pressed(KeyCode::Enter)
                || is_key_pressed(KeyCode::R)
                || crate::gamepad::confirm_pressed()
            {
                sfx.play(Sfx::UiClick);
                self.reset();
            }
            return;
        }

        let (ax, _, scale) = self.layout();
        let speed = 460.0;
        let gx = crate::gamepad::move_x();
        if gx.abs() > 0.0 {
            self.pad_x += gx * speed * dt;
        }
        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
            self.pad_x -= speed * dt;
        }
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
            self.pad_x += speed * dt;
        }
        // Gentle mouse follow if moving inside arena
        let (mx, my) = view_mouse();
        if my > 60.0 && my < view_height() - 40.0 && is_mouse_button_down(MouseButton::Left) {
            self.pad_x = (mx - ax) / scale - PAD_W * 0.5;
        }
        self.pad_x = self.pad_x.clamp(0.0, ARENA_W - PAD_W);

        if !self.launched {
            self.dock_ball();
            if is_key_pressed(KeyCode::Space)
                || is_key_pressed(KeyCode::Enter)
                || is_mouse_button_pressed(MouseButton::Left)
                || crate::gamepad::confirm_pressed()
                || crate::gamepad::alt_pressed()
                || crate::gamepad::rb_pressed()
            {
                self.launched = true;
                let spd = 320.0 + (self.level.min(6) as f32 - 1.0) * 28.0;
                self.ball_vx = if self.pad_x + PAD_W * 0.5 < ARENA_W * 0.5 { 210.0 } else { -210.0 };
                self.ball_vy = -spd;
                sfx.play(Sfx::Move);
            }
            return;
        }

        self.ball_x += self.ball_vx * dt;
        self.ball_y += self.ball_vy * dt;

        // Walls
        if self.ball_x - BALL_R < 0.0 {
            self.ball_x = BALL_R;
            self.ball_vx = self.ball_vx.abs();
            sfx.play(Sfx::Move);
        } else if self.ball_x + BALL_R > ARENA_W {
            self.ball_x = ARENA_W - BALL_R;
            self.ball_vx = -self.ball_vx.abs();
            sfx.play(Sfx::Move);
        }
        if self.ball_y - BALL_R < 0.0 {
            self.ball_y = BALL_R;
            self.ball_vy = self.ball_vy.abs();
            sfx.play(Sfx::Move);
        }

        // Paddle bounce
        let py = ARENA_H - 38.0;
        if self.ball_vy > 0.0
            && self.ball_y + BALL_R >= py
            && self.ball_y - BALL_R <= py + PAD_H
            && self.ball_x >= self.pad_x - BALL_R
            && self.ball_x <= self.pad_x + PAD_W + BALL_R
        {
            let hit = ((self.ball_x - (self.pad_x + PAD_W * 0.5)) / (PAD_W * 0.5)).clamp(-1.0, 1.0);
            let spd = (self.ball_vx * self.ball_vx + self.ball_vy * self.ball_vy).sqrt().max(320.0);
            let angle = hit * 1.1;
            self.ball_vx = angle.sin() * spd;
            self.ball_vy = -(angle.cos() * spd).max(160.0);
            self.ball_y = py - BALL_R;
            sfx.play(Sfx::Drop);
        }

        // Brick collisions
        'outer: for r in 0..ROWS {
            for c in 0..COLS {
                if !self.bricks[r][c] {
                    continue;
                }
                let (bx, by, bw, bh) = Self::brick_rect(r, c);
                if self.ball_x + BALL_R >= bx
                    && self.ball_x - BALL_R <= bx + bw
                    && self.ball_y + BALL_R >= by
                    && self.ball_y - BALL_R <= by + bh
                {
                    self.bricks[r][c] = false;
                    self.score += (ROWS - r) as u32 * 20 * self.level;
                    let overlap_x = (self.ball_x + BALL_R - bx).min(bx + bw - (self.ball_x - BALL_R));
                    let overlap_y = (self.ball_y + BALL_R - by).min(by + bh - (self.ball_y - BALL_R));
                    if overlap_x < overlap_y {
                        self.ball_vx = -self.ball_vx;
                    } else {
                        self.ball_vy = -self.ball_vy;
                    }
                    sfx.play(Sfx::LineClear);
                    break 'outer;
                }
            }
        }

        if self.bricks.iter().all(|row| row.iter().all(|&b| !b)) {
            self.next_level(sfx);
            return;
        }

        if self.ball_y - BALL_R > ARENA_H {
            sfx.play(Sfx::Explosion);
            if self.lives > 1 {
                self.lives -= 1;
                self.dock_ball();
            } else {
                self.lives = 0;
                self.game_over = true;
                sfx.play(Sfx::GameOver);
            }
        }
    }

    pub fn draw(&mut self, sfx: &SoundBank) -> bool {
        let (ax, ay, scale) = self.layout();
        let aw = ARENA_W * scale;
        let ah = ARENA_H * scale;

        draw_panel(
            ax - 8.0,
            ay - 8.0,
            aw + 16.0,
            ah + 16.0,
            Color::new(0.03, 0.16, 0.30, 0.86),
            PANEL_BORDER,
        );

        // HUD
        draw_text(
            &format!("SCORE: {}", self.score),
            ax + 16.0,
            ay + 28.0 * scale,
            18.0 * scale,
            WHITE,
        );
        draw_centered_text(
            &format!("LEVEL {}", self.level),
            ax + aw * 0.5,
            ay + 28.0 * scale,
            18.0 * scale,
            ACCENT,
        );
        draw_text(
            &format!("LIVES: {}", self.lives),
            ax + aw - 108.0 * scale,
            ay + 28.0 * scale,
            18.0 * scale,
            AERO_LIME,
        );

        // Bricks
        for r in 0..ROWS {
            let col = row_color(r);
            for c in 0..COLS {
                if !self.bricks[r][c] {
                    continue;
                }
                let (bx, by, bw, bh) = Self::brick_rect(r, c);
                let x = ax + bx * scale;
                let y = ay + by * scale;
                let w = bw * scale;
                let h = bh * scale;
                draw_rectangle(x, y, w, h, col);
                draw_rectangle(x, y, w, h * 0.42, Color::new(1.0, 1.0, 1.0, 0.32));
                draw_rectangle_lines(x, y, w, h, 1.0, Color::new(1.0, 1.0, 1.0, 0.5));
            }
        }

        // Paddle
        let px = ax + self.pad_x * scale;
        let py = ay + (ARENA_H - 38.0) * scale;
        draw_rectangle(px, py, PAD_W * scale, PAD_H * scale, ACCENT);
        draw_rectangle(px, py, PAD_W * scale, PAD_H * scale * 0.45, Color::new(1.0, 1.0, 1.0, 0.45));
        draw_rectangle_lines(px, py, PAD_W * scale, PAD_H * scale, 1.2, WHITE);

        // Ball
        let bx = ax + self.ball_x * scale;
        let by = ay + self.ball_y * scale;
        draw_circle(bx, by, BALL_R * scale, WHITE);
        draw_circle(bx - 2.0 * scale, by - 2.0 * scale, BALL_R * scale * 0.35, Color::new(0.8, 0.98, 1.0, 0.9));

        if !self.launched && !self.game_over && crate::gamepad::last_input_is_gamepad() {
            let g = crate::gamepad::active_kind().confirm_glyph();
            draw_centered_text(
                &format!("[{}] Launch", g),
                ax + aw * 0.5,
                ay + ah * 0.68,
                16.0,
                TEXT_MAIN,
            );
        }

        if self.game_over {
            let pw = 320.0;
            let ph = 164.0;
            let px = ax + (aw - pw) * 0.5;
            let py = ay + (ah - ph) * 0.5;
            draw_panel(px, py, pw, ph, Color::new(0.05, 0.22, 0.42, 0.94), WHITE);
            draw_centered_text("GAME OVER", px + pw * 0.5, py + 42.0, 28.0, ACCENT);
            draw_centered_text(
                &format!("Score: {}  |  Level: {}", self.score, self.level),
                px + pw * 0.5,
                py + 76.0,
                18.0,
                WHITE,
            );
            if draw_button(
                px + 18.0,
                py + 102.0,
                134.0,
                40.0,
                "Retry",
                Color::new(0.14, 0.58, 0.38, 0.92),
                Color::new(0.84, 1.0, 0.90, 0.90),
                WHITE,
            ) || crate::gamepad::confirm_pressed()
            {
                sfx.play(Sfx::UiClick);
                self.reset();
            }
            if draw_button(
                px + pw - 152.0,
                py + 102.0,
                134.0,
                40.0,
                "Back to Menu",
                Color::new(0.14, 0.44, 0.74, 0.92),
                PANEL_BORDER,
                WHITE,
            ) || crate::gamepad::cancel_pressed()
            {
                sfx.play(Sfx::UiClick);
                return true;
            }
        }
        false
    }
}
