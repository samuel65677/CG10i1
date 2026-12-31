use crate::audio::{Sfx, SoundBank};
use crate::ui::{
    draw_button, draw_centered_text, draw_panel, view_height, view_width, ACCENT, AERO_LIME,
    PANEL_BORDER, TEXT_DIM, TEXT_MAIN,
};
use macroquad::prelude::*;

const ARENA_W: f32 = 740.0;
const ARENA_H: f32 = 430.0;
const PAD_W: f32 = 14.0;
const PAD_H: f32 = 84.0;
const BALL_R: f32 = 9.0;
const WIN_SCORE: u32 = 11;

pub struct PongGame {
    left_y: f32,
    right_y: f32,
    ball_x: f32,
    ball_y: f32,
    ball_vx: f32,
    ball_vy: f32,
    left_score: u32,
    right_score: u32,
    two_player: bool,
    winner: Option<bool>, // Some(true) = left won, Some(false) = right won
    serve_dir: f32,
    serve_timer: f32,
}

impl PongGame {
    pub fn new() -> Self {
        let mut g = Self {
            left_y: ARENA_H * 0.5 - PAD_H * 0.5,
            right_y: ARENA_H * 0.5 - PAD_H * 0.5,
            ball_x: ARENA_W * 0.5,
            ball_y: ARENA_H * 0.5,
            ball_vx: 320.0,
            ball_vy: 140.0,
            left_score: 0,
            right_score: 0,
            two_player: false,
            winner: None,
            serve_dir: 1.0,
            serve_timer: 0.6,
        };
        g.reset_ball(1.0);
        g
    }

    pub fn left_score(&self) -> u32 {
        self.left_score
    }

    pub fn won(&self) -> bool {
        self.winner == Some(true)
    }

    pub fn two_player(&self) -> bool {
        self.two_player
    }

    pub fn set_two_player(&mut self, v: bool) {
        if self.two_player != v {
            self.two_player = v;
            self.reset();
        }
    }

    pub fn reset(&mut self) {
        let two = self.two_player;
        *self = Self::new();
        self.two_player = two;
    }

    fn reset_ball(&mut self, dir: f32) {
        self.ball_x = ARENA_W * 0.5;
        self.ball_y = ARENA_H * 0.5;
        self.serve_dir = dir;
        self.ball_vx = dir * 320.0;
        self.ball_vy = if (get_time() as i32) % 2 == 0 { 150.0 } else { -150.0 };
        self.serve_timer = 0.55;
    }

    pub fn update(&mut self, dt: f32, sfx: &SoundBank) {
        if self.winner.is_some() {
            if is_key_pressed(KeyCode::Enter)
                || is_key_pressed(KeyCode::R)
                || crate::gamepad::confirm_pressed()
            {
                sfx.play(Sfx::UiClick);
                self.reset();
            }
            return;
        }

        let speed = 380.0;
        // Left paddle (W/S, Arrows in 1P, or Left Stick / D-Pad)
        let gy = crate::gamepad::move_y();
        if gy.abs() > 0.0 {
            self.left_y += gy * speed * dt;
        }
        let up_l = is_key_down(KeyCode::W) || (!self.two_player && is_key_down(KeyCode::Up));
        let dn_l = is_key_down(KeyCode::S) || (!self.two_player && is_key_down(KeyCode::Down));
        if up_l {
            self.left_y -= speed * dt;
        }
        if dn_l {
            self.left_y += speed * dt;
        }
        self.left_y = self.left_y.clamp(0.0, ARENA_H - PAD_H);

        // Right paddle (Arrows or Right Stick in 2P, smart AI in 1P)
        if self.two_player {
            let ry = crate::gamepad::right_y();
            if ry.abs() > 0.0 {
                self.right_y += ry * speed * dt;
            }
            if is_key_down(KeyCode::Up) {
                self.right_y -= speed * dt;
            }
            if is_key_down(KeyCode::Down) {
                self.right_y += speed * dt;
            }
        } else {
            let center = self.right_y + PAD_H * 0.5;
            let diff = self.ball_y - center;
            let ai_speed: f32 = 290.0;
            if diff.abs() > 10.0 {
                self.right_y += diff.signum() * ai_speed.min(diff.abs() * 6.0) * dt;
            }
        }
        self.right_y = self.right_y.clamp(0.0, ARENA_H - PAD_H);

        if self.serve_timer > 0.0 {
            self.serve_timer -= dt;
            return;
        }

        self.ball_x += self.ball_vx * dt;
        self.ball_y += self.ball_vy * dt;

        // Top / bottom bounce
        if self.ball_y - BALL_R < 0.0 {
            self.ball_y = BALL_R;
            self.ball_vy = self.ball_vy.abs();
            sfx.play(Sfx::Move);
        } else if self.ball_y + BALL_R > ARENA_H {
            self.ball_y = ARENA_H - BALL_R;
            self.ball_vy = -self.ball_vy.abs();
            sfx.play(Sfx::Move);
        }

        // Left paddle collision
        let lx = 26.0;
        if self.ball_vx < 0.0
            && self.ball_x - BALL_R <= lx + PAD_W
            && self.ball_x >= lx - 6.0
            && self.ball_y >= self.left_y - BALL_R
            && self.ball_y <= self.left_y + PAD_H + BALL_R
        {
            let hit = ((self.ball_y - (self.left_y + PAD_H * 0.5)) / (PAD_H * 0.5)).clamp(-1.0, 1.0);
            let next_spd = (self.ball_vx.abs() * 1.06).min(640.0);
            self.ball_vx = next_spd;
            self.ball_vy = hit * 340.0;
            self.ball_x = lx + PAD_W + BALL_R;
            sfx.play(Sfx::Drop);
        }

        // Right paddle collision
        let rx = ARENA_W - 26.0 - PAD_W;
        if self.ball_vx > 0.0
            && self.ball_x + BALL_R >= rx
            && self.ball_x <= rx + PAD_W + 6.0
            && self.ball_y >= self.right_y - BALL_R
            && self.ball_y <= self.right_y + PAD_H + BALL_R
        {
            let hit = ((self.ball_y - (self.right_y + PAD_H * 0.5)) / (PAD_H * 0.5)).clamp(-1.0, 1.0);
            let next_spd = (self.ball_vx.abs() * 1.06).min(640.0);
            self.ball_vx = -next_spd;
            self.ball_vy = hit * 340.0;
            self.ball_x = rx - BALL_R;
            sfx.play(Sfx::Drop);
        }

        // Scoring
        if self.ball_x < -BALL_R {
            self.right_score += 1;
            sfx.play(Sfx::Explosion);
            if self.right_score >= WIN_SCORE {
                self.winner = Some(false);
                sfx.play(Sfx::GameOver);
            } else {
                self.reset_ball(1.0);
            }
        } else if self.ball_x > ARENA_W + BALL_R {
            self.left_score += 1;
            sfx.play(Sfx::LineClear);
            if self.left_score >= WIN_SCORE {
                self.winner = Some(true);
                sfx.play(Sfx::Victory);
            } else {
                self.reset_ball(-1.0);
            }
        }
    }

    pub fn draw(&mut self, sfx: &SoundBank) {
        let sw = view_width();
        let sh = view_height();
        let scale = ((sw - 48.0) / ARENA_W).min((sh - 150.0) / ARENA_H).min(1.3);
        let aw = ARENA_W * scale;
        let ah = ARENA_H * scale;
        let ax = (sw - aw) * 0.5;
        let ay = 64.0 + ((sh - 120.0) - ah) * 0.5;

        draw_panel(
            ax - 8.0,
            ay - 8.0,
            aw + 16.0,
            ah + 16.0,
            Color::new(0.03, 0.16, 0.30, 0.86),
            PANEL_BORDER,
        );

        // Dashed center line
        let mid_x = ax + aw * 0.5;
        let mut cy = ay + 8.0;
        while cy < ay + ah - 8.0 {
            draw_rectangle(mid_x - 2.0, cy, 4.0, 14.0, Color::new(0.75, 0.94, 1.0, 0.40));
            cy += 26.0;
        }

        // Scores
        draw_centered_text(
            &self.left_score.to_string(),
            ax + aw * 0.35,
            ay + 52.0 * scale,
            46.0 * scale,
            ACCENT,
        );
        draw_centered_text(
            &self.right_score.to_string(),
            ax + aw * 0.65,
            ay + 52.0 * scale,
            46.0 * scale,
            AERO_LIME,
        );

        // Paddles
        let lx = ax + 26.0 * scale;
        let ly = ay + self.left_y * scale;
        draw_rectangle(lx, ly, PAD_W * scale, PAD_H * scale, ACCENT);
        draw_rectangle(lx, ly, PAD_W * scale * 0.4, PAD_H * scale, Color::new(1.0, 1.0, 1.0, 0.45));

        let rx = ax + (ARENA_W - 26.0 - PAD_W) * scale;
        let ry = ay + self.right_y * scale;
        draw_rectangle(rx, ry, PAD_W * scale, PAD_H * scale, AERO_LIME);
        draw_rectangle(rx, ry, PAD_W * scale * 0.4, PAD_H * scale, Color::new(1.0, 1.0, 1.0, 0.45));

        // Glowing Aero ball
        let bx = ax + self.ball_x * scale;
        let by = ay + self.ball_y * scale;
        draw_circle(bx, by, BALL_R * scale, WHITE);
        draw_circle(
            bx - 2.0 * scale,
            by - 2.0 * scale,
            BALL_R * scale * 0.35,
            Color::new(0.82, 0.98, 1.0, 0.9),
        );

        // Bottom info
        let btn_y = ay + ah + 16.0;
        draw_text(
            if self.two_player {
                "2 Players  |  First to 11"
            } else {
                "vs AI  |  First to 11"
            },
            ax + 306.0,
            btn_y + 21.0,
            14.0,
            TEXT_DIM,
        );

        if let Some(left_won) = self.winner {
            draw_panel(
                ax + aw * 0.5 - 150.0,
                ay + ah * 0.5 - 64.0,
                300.0,
                128.0,
                Color::new(0.05, 0.22, 0.42, 0.92),
                WHITE,
            );
            let title = if self.two_player {
                if left_won { "PLAYER 1 WINS!" } else { "PLAYER 2 WINS!" }
            } else if left_won {
                "YOU WIN!"
            } else {
                "AI WINS"
            };
            draw_centered_text(title, ax + aw * 0.5, ay + ah * 0.5 - 16.0, 28.0, if left_won { AERO_LIME } else { ACCENT });
            if crate::gamepad::last_input_is_gamepad() {
                let g = crate::gamepad::active_kind().confirm_glyph();
                draw_centered_text(&format!("[{}] Play again", g), ax + aw * 0.5, ay + ah * 0.5 + 28.0, 14.0, TEXT_MAIN);
            }
        }
    }
}
