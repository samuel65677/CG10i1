use crate::audio::{Sfx, SoundBank};
use crate::ui::{
    draw_bevel_block, draw_button, draw_centered_text, draw_panel, Rng, ACCENT, PANEL_BG,
    PANEL_BORDER, TEXT_DIM, TEXT_MAIN,
};
use macroquad::prelude::*;

const COLS: usize = 10;
const ROWS: usize = 20;
const CELL: f32 = 25.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PieceKind {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

impl PieceKind {
    const ALL: [PieceKind; 7] = [
        PieceKind::I,
        PieceKind::O,
        PieceKind::T,
        PieceKind::S,
        PieceKind::Z,
        PieceKind::J,
        PieceKind::L,
    ];

    fn color(self) -> Color {
        match self {
            PieceKind::I => Color::new(0.15, 0.85, 0.95, 1.0),
            PieceKind::O => Color::new(0.98, 0.84, 0.16, 1.0),
            PieceKind::T => Color::new(0.72, 0.30, 0.96, 1.0),
            PieceKind::S => Color::new(0.24, 0.86, 0.42, 1.0),
            PieceKind::Z => Color::new(0.95, 0.28, 0.34, 1.0),
            PieceKind::J => Color::new(0.24, 0.46, 0.96, 1.0),
            PieceKind::L => Color::new(0.98, 0.56, 0.16, 1.0),
        }
    }

    fn cells(self, rot: usize) -> [(i32, i32); 4] {
        let base = match self {
            PieceKind::I => [(0, 1), (1, 1), (2, 1), (3, 1)],
            PieceKind::O => [(1, 0), (2, 0), (1, 1), (2, 1)],
            PieceKind::T => [(1, 0), (0, 1), (1, 1), (2, 1)],
            PieceKind::S => [(1, 0), (2, 0), (0, 1), (1, 1)],
            PieceKind::Z => [(0, 0), (1, 0), (1, 1), (2, 1)],
            PieceKind::J => [(0, 0), (0, 1), (1, 1), (2, 1)],
            PieceKind::L => [(2, 0), (0, 1), (1, 1), (2, 1)],
        };
        if self == PieceKind::O {
            return base;
        }
        let mut out = base;
        let pivot_double = if self == PieceKind::I {
            (3, 3) // 1.5, 1.5 in 2x space
        } else {
            (2, 2) // 1.0, 1.0 in 2x space
        };
        for _ in 0..(rot % 4) {
            for p in out.iter_mut() {
                let dx = p.0 * 2 - pivot_double.0;
                let dy = p.1 * 2 - pivot_double.1;
                let ndx = -dy;
                let ndy = dx;
                p.0 = (ndx + pivot_double.0) / 2;
                p.1 = (ndy + pivot_double.1) / 2;
            }
        }
        out
    }
}

#[derive(Clone, Copy)]
struct ActivePiece {
    kind: PieceKind,
    rot: usize,
    x: i32,
    y: i32,
}

pub struct TetrisGame {
    board: [[Option<Color>; COLS]; ROWS],
    active: ActivePiece,
    bag: Vec<PieceKind>,
    queue: Vec<PieceKind>,
    hold: Option<PieceKind>,
    hold_used: bool,
    score: u32,
    lines: u32,
    level: u32,
    best_score: u32,
    fall_timer: f32,
    move_repeat_timer: f32,
    move_dir: i32,
    move_held_time: f32,
    paused: bool,
    game_over: bool,
    flash_rows: Vec<usize>,
    flash_timer: f32,
    hard_drop_enabled: bool,
    rng: Rng,
}

impl TetrisGame {
    pub fn new() -> Self {
        let mut game = Self {
            board: [[None; COLS]; ROWS],
            active: ActivePiece {
                kind: PieceKind::T,
                rot: 0,
                x: 3,
                y: 0,
            },
            bag: Vec::new(),
            queue: Vec::new(),
            hold: None,
            hold_used: false,
            score: 0,
            lines: 0,
            level: 1,
            best_score: 0,
            fall_timer: 0.0,
            move_repeat_timer: 0.0,
            move_dir: 0,
            move_held_time: 0.0,
            paused: false,
            game_over: false,
            flash_rows: Vec::new(),
            flash_timer: 0.0,
            hard_drop_enabled: true,
            rng: Rng::from_time(),
        };
        game.refill_queue();
        game.spawn_piece();
        game
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    pub fn lines(&self) -> u32 {
        self.lines
    }

    pub fn level(&self) -> u32 {
        self.level
    }

    pub fn hard_drop_enabled(&self) -> bool {
        self.hard_drop_enabled
    }

    pub fn set_hard_drop_enabled(&mut self, enabled: bool) {
        self.hard_drop_enabled = enabled;
    }

    pub fn reset(&mut self) {
        self.board = [[None; COLS]; ROWS];
        self.bag.clear();
        self.queue.clear();
        self.hold = None;
        self.hold_used = false;
        self.score = 0;
        self.lines = 0;
        self.level = 1;
        self.fall_timer = 0.0;
        self.move_repeat_timer = 0.0;
        self.move_dir = 0;
        self.move_held_time = 0.0;
        self.paused = false;
        self.game_over = false;
        self.flash_rows.clear();
        self.flash_timer = 0.0;
        self.refill_queue();
        self.spawn_piece();
    }

    fn next_from_bag(&mut self) -> PieceKind {
        if self.bag.is_empty() {
            let mut batch = PieceKind::ALL.to_vec();
            self.rng.shuffle(&mut batch);
            self.bag = batch;
        }
        self.bag.pop().unwrap_or(PieceKind::T)
    }

    fn refill_queue(&mut self) {
        while self.queue.len() < 4 {
            let k = self.next_from_bag();
            self.queue.push(k);
        }
    }

    fn spawn_piece(&mut self) {
        self.refill_queue();
        let kind = self.queue.remove(0);
        self.refill_queue();
        self.active = ActivePiece {
            kind,
            rot: 0,
            x: 3,
            y: 0,
        };
        self.hold_used = false;
        self.fall_timer = 0.0;
        if !self.fits(self.active) {
            self.game_over = true;
            if self.score > self.best_score {
                self.best_score = self.score;
            }
        }
    }

    fn fits(&self, piece: ActivePiece) -> bool {
        for (cx, cy) in piece.kind.cells(piece.rot) {
            let nx = piece.x + cx;
            let ny = piece.y + cy;
            if nx < 0 || nx >= COLS as i32 || ny >= ROWS as i32 {
                return false;
            }
            if ny >= 0 && self.board[ny as usize][nx as usize].is_some() {
                return false;
            }
        }
        true
    }

    pub fn is_danger(&self) -> bool {
        if self.game_over {
            return false;
        }
        for r in 0..5 {
            if self.board[r].iter().any(|c| c.is_some()) {
                return true;
            }
        }
        false
    }

    fn ghost_y(&self) -> i32 {
        let mut p = self.active;
        while self.fits(ActivePiece { y: p.y + 1, ..p }) {
            p.y += 1;
        }
        p.y
    }

    fn fall_interval(&self) -> f32 {
        (0.75 * (0.86f32).powi((self.level - 1) as i32)).max(0.07)
    }

    fn lock_piece(&mut self, sfx: &SoundBank) {
        let color = self.active.kind.color();
        for (cx, cy) in self.active.kind.cells(self.active.rot) {
            let nx = self.active.x + cx;
            let ny = self.active.y + cy;
            if ny >= 0 && ny < ROWS as i32 && nx >= 0 && nx < COLS as i32 {
                self.board[ny as usize][nx as usize] = Some(color);
            }
        }
        let full: Vec<usize> = (0..ROWS)
            .filter(|&r| self.board[r].iter().all(|c| c.is_some()))
            .collect();
        if !full.is_empty() {
            if full.len() >= 4 {
                sfx.play(Sfx::TetrisClear);
            } else {
                sfx.play(Sfx::LineClear);
            }
            self.flash_rows = full;
            self.flash_timer = 0.22;
        } else {
            self.spawn_piece();
            if self.game_over {
                sfx.play(Sfx::GameOver);
            }
        }
    }

    fn clear_flashed_rows(&mut self) {
        let cleared = self.flash_rows.len() as u32;
        let mut new_board = [[None; COLS]; ROWS];
        let mut dst = ROWS as i32 - 1;
        for r in (0..ROWS).rev() {
            if !self.flash_rows.contains(&r) {
                new_board[dst as usize] = self.board[r];
                dst -= 1;
            }
        }
        self.board = new_board;
        self.flash_rows.clear();

        let pts = match cleared {
            1 => 100,
            2 => 300,
            3 => 500,
            4 => 800,
            _ => cleared * 250,
        };
        self.score += pts * self.level;
        self.lines += cleared;
        self.level = 1 + self.lines / 10;
        if self.score > self.best_score {
            self.best_score = self.score;
        }
        self.spawn_piece();
    }

    fn try_rotate(&mut self, dir: i32, sfx: &SoundBank) {
        let next_rot = (self.active.rot as i32 + dir).rem_euclid(4) as usize;
        for kick in [0, -1, 1, -2, 2] {
            let cand = ActivePiece {
                rot: next_rot,
                x: self.active.x + kick,
                ..self.active
            };
            if self.fits(cand) {
                self.active = cand;
                sfx.play(Sfx::Rotate);
                return;
            }
        }
    }

    fn try_hold(&mut self, sfx: &SoundBank) {
        if self.hold_used {
            return;
        }
        let current = self.active.kind;
        if let Some(held) = self.hold {
            self.hold = Some(current);
            self.active = ActivePiece {
                kind: held,
                rot: 0,
                x: 3,
                y: 0,
            };
        } else {
            self.hold = Some(current);
            self.spawn_piece();
        }
        self.hold_used = true;
        sfx.play(Sfx::Rotate);
    }

    pub fn update(&mut self, dt: f32, sfx: &SoundBank) {
        if is_key_pressed(KeyCode::R) {
            sfx.play(Sfx::UiClick);
            self.reset();
            return;
        }
        if is_key_pressed(KeyCode::P) && !self.game_over {
            self.paused = !self.paused;
            sfx.play(Sfx::UiClick);
            return;
        }
        if self.paused || self.game_over {
            return;
        }

        if self.flash_timer > 0.0 {
            self.flash_timer -= dt;
            if self.flash_timer <= 0.0 {
                self.clear_flashed_rows();
                if self.game_over {
                    sfx.play(Sfx::GameOver);
                }
            }
            return;
        }

        // Hold piece
        if is_key_pressed(KeyCode::C)
            || is_key_pressed(KeyCode::LeftShift)
            || crate::gamepad::rb_pressed()
            || crate::gamepad::select_pressed()
        {
            self.try_hold(sfx);
        }

        // Rotation
        if is_key_pressed(KeyCode::W)
            || is_key_pressed(KeyCode::X)
            || crate::gamepad::confirm_pressed()
            || crate::gamepad::alt_pressed()
        {
            self.try_rotate(1, sfx);
        }
        if is_key_pressed(KeyCode::Z)
            || crate::gamepad::top_pressed()
            || crate::gamepad::lb_pressed()
        {
            self.try_rotate(-1, sfx);
        }

        // Horizontal movement with DAS/ARR
        let left = is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) || crate::gamepad::left_down();
        let right = is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) || crate::gamepad::right_down();
        let desired_dir = match (left, right) {
            (true, false) => -1,
            (false, true) => 1,
            _ => 0,
        };

        if desired_dir != self.move_dir {
            self.move_dir = desired_dir;
            self.move_held_time = 0.0;
            self.move_repeat_timer = 0.0;
            if desired_dir != 0 {
                let cand = ActivePiece {
                    x: self.active.x + desired_dir,
                    ..self.active
                };
                if self.fits(cand) {
                    self.active = cand;
                    sfx.play(Sfx::Move);
                }
            }
        } else if desired_dir != 0 {
            self.move_held_time += dt;
            if self.move_held_time > 0.16 {
                self.move_repeat_timer += dt;
                if self.move_repeat_timer >= 0.05 {
                    self.move_repeat_timer = 0.0;
                    let cand = ActivePiece {
                        x: self.active.x + desired_dir,
                        ..self.active
                    };
                    if self.fits(cand) {
                        self.active = cand;
                        sfx.play(Sfx::Move);
                    }
                }
            }
        }

        // Hard drop
        if self.hard_drop_enabled
            && (is_key_pressed(KeyCode::Space)
                || is_key_pressed(KeyCode::Up)
                || crate::gamepad::up_pressed())
        {
            let gy = self.ghost_y();
            let dist = (gy - self.active.y).max(0) as u32;
            self.score += dist * 2;
            self.active.y = gy;
            sfx.play(Sfx::Drop);
            self.lock_piece(sfx);
            return;
        }

        // Soft drop & gravity
        let soft_drop = is_key_down(KeyCode::Down) || is_key_down(KeyCode::S) || crate::gamepad::down_down();
        let interval = if soft_drop {
            0.045f32.min(self.fall_interval())
        } else {
            self.fall_interval()
        };

        self.fall_timer += dt;
        if self.fall_timer >= interval {
            self.fall_timer = 0.0;
            let cand = ActivePiece {
                y: self.active.y + 1,
                ..self.active
            };
            if self.fits(cand) {
                self.active = cand;
                if soft_drop {
                    self.score += 1;
                }
            } else {
                sfx.play(Sfx::Drop);
                self.lock_piece(sfx);
            }
        }
    }

    pub fn draw(&mut self, sfx: &SoundBank) -> bool {
        let board_w = COLS as f32 * CELL;
        let board_h = ROWS as f32 * CELL;
        let bx = (crate::ui::view_width() - board_w) * 0.5;
        let by = (crate::ui::view_height() - board_h).max(112.0) * 0.5 + 14.0;

        // Left panel: Hold & Controls
        let lx = bx - 210.0;
        draw_panel(lx, by, 185.0, 145.0, PANEL_BG, PANEL_BORDER);
        draw_centered_text("HOLD", lx + 92.5, by + 26.0, 18.0, TEXT_DIM);
        if let Some(kind) = self.hold {
            self.draw_mini_piece(kind, lx + 42.0, by + 50.0, 22.0);
        }

        draw_panel(lx, by + 165.0, 185.0, 260.0, PANEL_BG, PANEL_BORDER);
        draw_centered_text("GOAL", lx + 92.5, by + 193.0, 18.0, ACCENT);
        let info = [
            "Complete full",
            "horizontal lines",
            "to score points",
            "and level up!",
        ];
        for (i, line) in info.iter().enumerate() {
            draw_text(line, lx + 14.0, by + 232.0 + i as f32 * 28.0, 15.0, TEXT_DIM);
        }

        // Board frame
        draw_panel(bx - 4.0, by - 4.0, board_w + 8.0, board_h + 8.0, Color::new(0.04, 0.05, 0.08, 1.0), PANEL_BORDER);
        for r in 0..ROWS {
            for c in 0..COLS {
                let cx = bx + c as f32 * CELL;
                let cy = by + r as f32 * CELL;
                draw_rectangle_lines(cx, cy, CELL, CELL, 1.0, Color::new(0.12, 0.14, 0.21, 1.0));
                if let Some(color) = self.board[r][c] {
                    if self.flash_rows.contains(&r) {
                        let blink = ((get_time() * 22.0) as i32) % 2 == 0;
                        let fc = if blink { WHITE } else { color };
                        draw_bevel_block(cx, cy, CELL, fc);
                    } else {
                        draw_bevel_block(cx, cy, CELL, color);
                    }
                }
            }
        }

        // Ghost & active piece
        if !self.game_over && self.flash_timer <= 0.0 {
            let gy = self.ghost_y();
            let gc = self.active.kind.color();
            for (cx, cy) in self.active.kind.cells(self.active.rot) {
                let px = bx + (self.active.x + cx) as f32 * CELL;
                let py = by + (gy + cy) as f32 * CELL;
                if gy + cy >= 0 {
                    draw_rectangle(px + 2.0, py + 2.0, CELL - 4.0, CELL - 4.0, Color::new(gc.r, gc.g, gc.b, 0.16));
                    draw_rectangle_lines(px + 2.0, py + 2.0, CELL - 4.0, CELL - 4.0, 2.0, Color::new(gc.r, gc.g, gc.b, 0.55));
                }
            }
            for (cx, cy) in self.active.kind.cells(self.active.rot) {
                let px = bx + (self.active.x + cx) as f32 * CELL;
                let py = by + (self.active.y + cy) as f32 * CELL;
                if self.active.y + cy >= 0 {
                    draw_bevel_block(px, py, CELL, gc);
                }
            }
        }

        // Right panel: Next (single piece) & Stats
        let rx = bx + board_w + 25.0;
        draw_panel(rx, by, 185.0, 155.0, PANEL_BG, PANEL_BORDER);
        draw_centered_text("NEXT", rx + 92.5, by + 26.0, 18.0, TEXT_DIM);
        if let Some(kind) = self.queue.first() {
            self.draw_mini_piece(*kind, rx + 42.0, by + 56.0, 24.0);
        }

        draw_panel(rx, by + 258.0, 185.0, 210.0, PANEL_BG, PANEL_BORDER);
        let stats = [
            ("SCORE", format!("{}", self.score), ACCENT),
            ("BEST", format!("{}", self.best_score), Color::new(0.98, 0.82, 0.25, 1.0)),
            ("LINES", format!("{}", self.lines), TEXT_MAIN),
            ("LEVEL", format!("{}", self.level), Color::new(0.32, 0.90, 0.55, 1.0)),
        ];
        for (i, (label, val, col)) in stats.iter().enumerate() {
            let sy = by + 286.0 + i as f32 * 48.0;
            draw_text(label, rx + 18.0, sy, 15.0, TEXT_DIM);
            draw_text(val, rx + 18.0, sy + 21.0, 24.0, *col);
        }

        // Overlays
        if self.paused {
            draw_rectangle(bx, by, board_w, board_h, Color::new(0.0, 0.0, 0.0, 0.65));
            draw_centered_text("PAUSED", bx + board_w * 0.5, by + board_h * 0.46, 38.0, TEXT_MAIN);
            if crate::gamepad::last_input_is_gamepad() {
                let g = crate::gamepad::active_kind().pause_glyph();
                draw_centered_text(&format!("[{}] Continue", g), bx + board_w * 0.5, by + board_h * 0.54, 18.0, TEXT_DIM);
            }
        } else if self.game_over {
            draw_rectangle(bx, by, board_w, board_h, Color::new(0.0, 0.0, 0.0, 0.72));
            draw_centered_text("GAME OVER", bx + board_w * 0.5, by + board_h * 0.36, 36.0, Color::new(0.96, 0.32, 0.34, 1.0));
            draw_centered_text(
                &format!("Score: {}", self.score),
                bx + board_w * 0.5,
                by + board_h * 0.44,
                22.0,
                TEXT_MAIN,
            );
            if draw_button(
                bx + 50.0,
                by + board_h * 0.50,
                board_w - 100.0,
                42.0,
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
                bx + 50.0,
                by + board_h * 0.50 + 54.0,
                board_w - 100.0,
                42.0,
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

    fn draw_mini_piece(&self, kind: PieceKind, x: f32, y: f32, size: f32) {
        let color = kind.color();
        let cells = kind.cells(0);
        let ox = if kind == PieceKind::I {
            x - size * 0.2
        } else if kind == PieceKind::O {
            x
        } else {
            x + size * 0.35
        };
        for (cx, cy) in cells {
            draw_bevel_block(ox + cx as f32 * size, y + cy as f32 * size, size, color);
        }
    }
}
