use crate::audio::{Sfx, SoundBank};
use crate::ui::{
    draw_button, draw_centered_text, draw_panel, view_height, view_width, Rng, ACCENT, AERO_LIME,
    PANEL_BORDER, TEXT_DIM, TEXT_MAIN,
};
use macroquad::prelude::*;

const ARENA_W: f32 = 760.0;
const ARENA_H: f32 = 470.0;
const ALIEN_ROWS: usize = 5;
const ALIEN_COLS: usize = 10;

struct Bullet {
    x: f32,
    y: f32,
    vy: f32,
    from_player: bool,
}

struct Shield {
    x: f32,
    y: f32,
    hp: u32,
}

pub struct SpaceInvadersGame {
    player_x: f32,
    fire_cd: f32,
    aliens: [[bool; ALIEN_COLS]; ALIEN_ROWS],
    fleet_x: f32,
    fleet_y: f32,
    fleet_dir: f32,
    step_timer: f32,
    enemy_fire_timer: f32,
    bullets: Vec<Bullet>,
    shields: Vec<Shield>,
    score: u32,
    wave: u32,
    lives: u32,
    game_over: bool,
    rng: Rng,
}

impl SpaceInvadersGame {
    pub fn new() -> Self {
        let mut g = Self {
            player_x: ARENA_W * 0.5,
            fire_cd: 0.0,
            aliens: [[true; ALIEN_COLS]; ALIEN_ROWS],
            fleet_x: 110.0,
            fleet_y: 66.0,
            fleet_dir: 1.0,
            step_timer: 0.55,
            enemy_fire_timer: 0.9,
            bullets: Vec::new(),
            shields: Vec::new(),
            score: 0,
            wave: 1,
            lives: 3,
            game_over: false,
            rng: Rng::from_time(),
        };
        g.build_shields();
        g
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    pub fn wave(&self) -> u32 {
        self.wave
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    pub fn is_danger(&self) -> bool {
        !self.game_over && self.lives == 1
    }

    fn build_shields(&mut self) {
        self.shields.clear();
        for i in 0..4 {
            let sx = 120.0 + i as f32 * 165.0;
            for bx in 0..3 {
                self.shields.push(Shield {
                    x: sx + bx as f32 * 22.0,
                    y: ARENA_H - 102.0,
                    hp: 4,
                });
            }
        }
    }

    fn next_wave(&mut self, sfx: &SoundBank) {
        self.wave += 1;
        self.aliens = [[true; ALIEN_COLS]; ALIEN_ROWS];
        self.fleet_x = 110.0;
        self.fleet_y = 66.0;
        self.fleet_dir = 1.0;
        self.bullets.clear();
        self.build_shields();
        sfx.play(Sfx::Victory);
    }

    fn alien_pos(&self, r: usize, c: usize) -> (f32, f32) {
        (self.fleet_x + c as f32 * 54.0, self.fleet_y + r as f32 * 38.0)
    }

    fn alive_count(&self) -> usize {
        self.aliens.iter().flatten().filter(|&&a| a).count()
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

        let move_spd = 340.0;
        let gx = crate::gamepad::move_x();
        if gx.abs() > 0.0 {
            self.player_x += gx * move_spd * dt;
        }
        if is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) {
            self.player_x -= move_spd * dt;
        }
        if is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) {
            self.player_x += move_spd * dt;
        }
        self.player_x = self.player_x.clamp(28.0, ARENA_W - 28.0);

        self.fire_cd = (self.fire_cd - dt).max(0.0);
        if (is_key_down(KeyCode::Space)
            || is_key_down(KeyCode::Up)
            || is_key_down(KeyCode::W)
            || crate::gamepad::confirm_down()
            || crate::gamepad::alt_down()
            || crate::gamepad::rb_down())
            && self.fire_cd <= 0.0
        {
            self.bullets.push(Bullet {
                x: self.player_x,
                y: ARENA_H - 54.0,
                vy: -470.0,
                from_player: true,
            });
            self.fire_cd = 0.28;
            sfx.play(Sfx::Move);
        }

        // Alien march accelerates as fewer remain and waves rise
        let alive = self.alive_count();
        if alive == 0 {
            self.next_wave(sfx);
            return;
        }

        let speed_factor = 1.0 + (1.0 - alive as f32 / (ALIEN_ROWS * ALIEN_COLS) as f32) * 2.2;
        let wave_factor = 1.0 + (self.wave.min(6) as f32 - 1.0) * 0.14;
        self.step_timer -= dt * speed_factor * wave_factor;
        if self.step_timer <= 0.0 {
            self.step_timer = 0.45;
            let mut hit_edge = false;
            for r in 0..ALIEN_ROWS {
                for c in 0..ALIEN_COLS {
                    if !self.aliens[r][c] {
                        continue;
                    }
                    let (ax, _) = self.alien_pos(r, c);
                    let nx = ax + self.fleet_dir * 16.0;
                    if nx < 36.0 || nx > ARENA_W - 36.0 {
                        hit_edge = true;
                        break;
                    }
                }
            }
            if hit_edge {
                self.fleet_dir = -self.fleet_dir;
                self.fleet_y += 18.0;
            } else {
                self.fleet_x += self.fleet_dir * 16.0;
            }

            // Check breach
            for r in 0..ALIEN_ROWS {
                for c in 0..ALIEN_COLS {
                    if self.aliens[r][c] && self.alien_pos(r, c).1 >= ARENA_H - 112.0 {
                        self.game_over = true;
                        sfx.play(Sfx::GameOver);
                        return;
                    }
                }
            }
        }

        // Enemy firing
        self.enemy_fire_timer -= dt;
        if self.enemy_fire_timer <= 0.0 {
            self.enemy_fire_timer = (1.15 - (self.wave.min(6) as f32 * 0.1)).max(0.45);
            let mut shooters = Vec::new();
            for c in 0..ALIEN_COLS {
                for r in (0..ALIEN_ROWS).rev() {
                    if self.aliens[r][c] {
                        shooters.push(self.alien_pos(r, c));
                        break;
                    }
                }
            }
            if !shooters.is_empty() {
                let (sx, sy) = shooters[self.rng.gen_range(shooters.len())];
                self.bullets.push(Bullet {
                    x: sx,
                    y: sy + 14.0,
                    vy: 230.0 + self.wave.min(5) as f32 * 18.0,
                    from_player: false,
                });
            }
        }

        // Update bullets & collisions
        let mut i = 0;
        while i < self.bullets.len() {
            self.bullets[i].y += self.bullets[i].vy * dt;
            let bx = self.bullets[i].x;
            let by = self.bullets[i].y;
            let from_player = self.bullets[i].from_player;
            let mut remove = by < 10.0 || by > ARENA_H - 6.0;

            // Shield hit
            if !remove {
                for s in &mut self.shields {
                    if s.hp > 0 && bx >= s.x - 10.0 && bx <= s.x + 12.0 && by >= s.y - 10.0 && by <= s.y + 12.0 {
                        s.hp -= 1;
                        remove = true;
                        break;
                    }
                }
            }

            if !remove && from_player {
                'aliens: for r in 0..ALIEN_ROWS {
                    for c in 0..ALIEN_COLS {
                        if !self.aliens[r][c] {
                            continue;
                        }
                        let (ax, ay) = self.alien_pos(r, c);
                        if (bx - ax).abs() < 18.0 && (by - ay).abs() < 14.0 {
                            self.aliens[r][c] = false;
                            self.score += (ALIEN_ROWS - r) as u32 * 20;
                            sfx.play(Sfx::VirusPop);
                            remove = true;
                            break 'aliens;
                        }
                    }
                }
            } else if !remove && !from_player {
                let py = ARENA_H - 42.0;
                if (bx - self.player_x).abs() < 20.0 && (by - py).abs() < 14.0 {
                    remove = true;
                    sfx.play(Sfx::Explosion);
                    if self.lives > 1 {
                        self.lives -= 1;
                    } else {
                        self.lives = 0;
                        self.game_over = true;
                        sfx.play(Sfx::GameOver);
                    }
                }
            }

            if remove {
                self.bullets.swap_remove(i);
            } else {
                i += 1;
            }
        }
    }

    pub fn draw(&mut self, sfx: &SoundBank) -> bool {
        let sw = view_width();
        let sh = view_height();
        let scale = ((sw - 48.0) / ARENA_W).min((sh - 140.0) / ARENA_H).min(1.25);
        let ax0 = (sw - ARENA_W * scale) * 0.5;
        let ay0 = 64.0 + ((sh - 116.0) - ARENA_H * scale) * 0.5;
        let aw = ARENA_W * scale;
        let ah = ARENA_H * scale;

        draw_panel(
            ax0 - 8.0,
            ay0 - 8.0,
            aw + 16.0,
            ah + 16.0,
            Color::new(0.02, 0.12, 0.24, 0.88),
            PANEL_BORDER,
        );

        // HUD
        draw_text(&format!("SCORE: {}", self.score), ax0 + 16.0, ay0 + 28.0 * scale, 18.0 * scale, WHITE);
        draw_centered_text(&format!("WAVE {}", self.wave), ax0 + aw * 0.5, ay0 + 28.0 * scale, 18.0 * scale, ACCENT);
        draw_text(
            &format!("LIVES: {}", self.lives),
            ax0 + aw - 106.0 * scale,
            ay0 + 28.0 * scale,
            18.0 * scale,
            AERO_LIME,
        );

        // Aliens
        for r in 0..ALIEN_ROWS {
            let col = match r {
                0 => Color::new(1.0, 0.36, 0.52, 1.0),
                1 | 2 => ACCENT,
                _ => AERO_LIME,
            };
            for c in 0..ALIEN_COLS {
                if !self.aliens[r][c] {
                    continue;
                }
                let (ux, uy) = self.alien_pos(r, c);
                let x = ax0 + ux * scale;
                let y = ay0 + uy * scale;
                let s = 14.0 * scale;
                draw_rectangle(x - s, y - s * 0.6, s * 2.0, s * 1.1, col);
                draw_rectangle(x - s * 0.7, y - s * 0.9, s * 1.4, s * 0.4, col);
                draw_rectangle(x - s * 0.55, y - s * 0.25, s * 0.35, s * 0.35, Color::new(0.02, 0.10, 0.20, 1.0));
                draw_rectangle(x + s * 0.20, y - s * 0.25, s * 0.35, s * 0.35, Color::new(0.02, 0.10, 0.20, 1.0));
                draw_rectangle(x - s * 0.95, y + s * 0.45, s * 0.4, s * 0.35, col);
                draw_rectangle(x + s * 0.55, y + s * 0.45, s * 0.4, s * 0.35, col);
            }
        }

        // Shields
        for sh_b in &self.shields {
            if sh_b.hp == 0 {
                continue;
            }
            let a = (sh_b.hp as f32 / 4.0).clamp(0.25, 1.0);
            draw_rectangle(
                ax0 + (sh_b.x - 10.0) * scale,
                ay0 + (sh_b.y - 8.0) * scale,
                20.0 * scale,
                16.0 * scale,
                Color::new(0.36, 0.90, 0.54, a),
            );
        }

        // Player cannon
        let px = ax0 + self.player_x * scale;
        let py = ay0 + (ARENA_H - 42.0) * scale;
        draw_rectangle(px - 20.0 * scale, py - 4.0 * scale, 40.0 * scale, 14.0 * scale, ACCENT);
        draw_rectangle(px - 6.0 * scale, py - 14.0 * scale, 12.0 * scale, 12.0 * scale, WHITE);

        // Bullets
        for b in &self.bullets {
            let col = if b.from_player { WHITE } else { Color::new(1.0, 0.40, 0.44, 1.0) };
            draw_rectangle(
                ax0 + (b.x - 2.0) * scale,
                ay0 + (b.y - 8.0) * scale,
                4.0 * scale,
                14.0 * scale,
                col,
            );
        }

        if self.game_over {
            let pw = 320.0;
            let ph = 164.0;
            let px = ax0 + (aw - pw) * 0.5;
            let py = ay0 + (ah - ph) * 0.5;
            draw_panel(px, py, pw, ph, Color::new(0.05, 0.22, 0.42, 0.94), WHITE);
            draw_centered_text("GAME OVER", px + pw * 0.5, py + 42.0, 28.0, ACCENT);
            draw_centered_text(
                &format!("Score: {}  |  Wave: {}", self.score, self.wave),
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
