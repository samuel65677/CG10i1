use crate::audio::{Sfx, SoundBank};
use crate::ui::{
    draw_bevel_block, draw_button, draw_centered_text, draw_panel, view_height, view_mouse,
    view_width, Rng, ACCENT, AERO_LIME, PANEL_BORDER, TEXT_DIM, TEXT_MAIN,
};
use macroquad::prelude::*;

const GRID: usize = 8;

#[derive(Clone)]
struct Piece {
    cells: Vec<(i32, i32)>,
    color: Color,
    used: bool,
}

impl Piece {
    fn bounds(&self) -> (i32, i32) {
        let max_x = self.cells.iter().map(|c| c.0).max().unwrap_or(0) + 1;
        let max_y = self.cells.iter().map(|c| c.1).max().unwrap_or(0) + 1;
        (max_x, max_y)
    }
}

pub struct BlockBlastGame {
    board: [[Option<Color>; GRID]; GRID],
    tray: [Piece; 3],
    selected: Option<usize>,
    dragging: bool,
    gp_tray_idx: usize,
    gp_placing: bool,
    gp_gx: i32,
    gp_gy: i32,
    score: u32,
    combo: u32,
    game_over: bool,
    rng: Rng,
}

fn piece_catalog() -> Vec<Vec<(i32, i32)>> {
    vec![
        vec![(0, 0)],
        vec![(0, 0), (1, 0)],
        vec![(0, 0), (0, 1)],
        vec![(0, 0), (1, 0), (2, 0)],
        vec![(0, 0), (0, 1), (0, 2)],
        vec![(0, 0), (1, 0), (0, 1), (1, 1)],
        vec![(0, 0), (1, 0), (2, 0), (3, 0)],
        vec![(0, 0), (0, 1), (0, 2), (0, 3)],
        vec![(0, 0), (1, 0), (2, 0), (1, 1)],
        vec![(0, 0), (0, 1), (1, 1)],
        vec![(1, 0), (0, 1), (1, 1)],
        vec![(0, 0), (1, 0), (2, 0), (0, 1)],
        vec![(0, 0), (1, 0), (2, 0), (2, 1)],
        vec![(0, 0), (0, 1), (0, 2), (1, 2)],
        vec![(1, 0), (1, 1), (1, 2), (0, 2)],
        vec![(0, 0), (1, 0), (1, 1), (2, 1)],
        vec![(1, 0), (2, 0), (0, 1), (1, 1)],
        vec![
            (0, 0), (1, 0), (2, 0),
            (0, 1), (1, 1), (2, 1),
            (0, 2), (1, 2), (2, 2),
        ],
        vec![(0, 0), (1, 0), (2, 0), (0, 1), (1, 1), (2, 1)],
        vec![(0, 0), (1, 0), (0, 1), (1, 1), (0, 2), (1, 2)],
    ]
}

fn aero_colors() -> [Color; 6] {
    [
        Color::new(0.20, 0.78, 1.0, 1.0),
        AERO_LIME,
        Color::new(1.0, 0.74, 0.22, 1.0),
        Color::new(1.0, 0.36, 0.50, 1.0),
        Color::new(0.68, 0.44, 1.0, 1.0),
        Color::new(0.22, 0.90, 0.76, 1.0),
    ]
}

fn make_random_piece(rng: &mut Rng) -> Piece {
    let cat = piece_catalog();
    let cols = aero_colors();
    let cells = cat[rng.gen_range(cat.len())].clone();
    let color = cols[rng.gen_range(cols.len())];
    Piece {
        cells,
        color,
        used: false,
    }
}

impl BlockBlastGame {
    pub fn new() -> Self {
        let mut rng = Rng::from_time();
        let tray = [
            make_random_piece(&mut rng),
            make_random_piece(&mut rng),
            make_random_piece(&mut rng),
        ];
        Self {
            board: [[None; GRID]; GRID],
            tray,
            selected: None,
            dragging: false,
            gp_tray_idx: 0,
            gp_placing: false,
            gp_gx: 3,
            gp_gy: 3,
            score: 0,
            combo: 0,
            game_over: false,
            rng,
        }
    }

    pub fn score(&self) -> u32 {
        self.score
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    fn layout(&self) -> (f32, f32, f32, f32, f32, f32) {
        let sw = view_width();
        let sh = view_height();
        let compact = sh < 650.0;
        let cell = if compact { 44.0 } else { 54.0 };
        let board_px = cell * GRID as f32;
        let side_w = if compact { 200.0 } else { 250.0 };
        let gap = if compact { 20.0 } else { 32.0 };
        let total_w = board_px + gap + side_w;
        let bx = (sw - total_w) * 0.5;
        let by = 56.0 + ((sh - 56.0) - board_px) * 0.5;
        let tx = bx + board_px + gap;
        (bx, by, cell, tx, by, side_w)
    }

    fn can_place(&self, piece: &Piece, gx: i32, gy: i32) -> bool {
        for &(cx, cy) in &piece.cells {
            let x = gx + cx;
            let y = gy + cy;
            if x < 0 || y < 0 || x >= GRID as i32 || y >= GRID as i32 {
                return false;
            }
            if self.board[y as usize][x as usize].is_some() {
                return false;
            }
        }
        true
    }

    fn any_move_available(&self) -> bool {
        for p in &self.tray {
            if p.used {
                continue;
            }
            for y in 0..GRID as i32 {
                for x in 0..GRID as i32 {
                    if self.can_place(p, x, y) {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn is_danger(&self) -> bool {
        if self.game_over {
            return false;
        }
        let filled: usize = self
            .board
            .iter()
            .flat_map(|row| row.iter())
            .filter(|c| c.is_some())
            .count();
        filled >= (GRID * GRID * 78) / 100
    }

    fn place_piece(&mut self, idx: usize, gx: i32, gy: i32, sfx: &SoundBank) {
        let piece = self.tray[idx].clone();
        for &(cx, cy) in &piece.cells {
            let x = (gx + cx) as usize;
            let y = (gy + cy) as usize;
            self.board[y][x] = Some(piece.color);
        }
        self.tray[idx].used = true;
        self.score += piece.cells.len() as u32 * 10;

        let mut full_rows = Vec::new();
        let mut full_cols = Vec::new();
        for y in 0..GRID {
            if (0..GRID).all(|x| self.board[y][x].is_some()) {
                full_rows.push(y);
            }
        }
        for x in 0..GRID {
            if (0..GRID).all(|y| self.board[y][x].is_some()) {
                full_cols.push(x);
            }
        }

        let lines = (full_rows.len() + full_cols.len()) as u32;
        if lines > 0 {
            for r in full_rows {
                for x in 0..GRID {
                    self.board[r][x] = None;
                }
            }
            for c in full_cols {
                for y in 0..GRID {
                    self.board[y][c] = None;
                }
            }
            self.combo += 1;
            self.score += lines * lines * 100 + self.combo * 50;
            if lines >= 2 || self.combo >= 2 {
                sfx.play(Sfx::Combo);
            } else {
                sfx.play(Sfx::LineClear);
            }
        } else {
            self.combo = 0;
            sfx.play(Sfx::Drop);
        }

        if self.tray.iter().all(|p| p.used) {
            self.tray = [
                make_random_piece(&mut self.rng),
                make_random_piece(&mut self.rng),
                make_random_piece(&mut self.rng),
            ];
        }

        self.selected = None;
        self.dragging = false;
        self.gp_placing = false;
        if self.tray[self.gp_tray_idx].used {
            if let Some(next) = (0..3).find(|&i| !self.tray[i].used) {
                self.gp_tray_idx = next;
            }
        }

        if !self.any_move_available() {
            self.game_over = true;
            sfx.play(Sfx::GameOver);
        }
    }

    pub fn update(&mut self, _dt: f32, sfx: &SoundBank) {
        if self.game_over {
            if is_key_pressed(KeyCode::R)
                || is_key_pressed(KeyCode::Enter)
                || crate::gamepad::confirm_pressed()
            {
                sfx.play(Sfx::UiClick);
                self.reset();
            }
            return;
        }

        // Gamepad two-phase scheme:
        // 1) Tray mode: Stick / D-pad chooses block, A selects and enters placement mode.
        // 2) Placement mode: Stick / D-pad moves block on the 8x8 grid, A places, B cancels back to tray.
        if self.gp_placing {
            let sel = self.selected.unwrap_or(self.gp_tray_idx);
            if self.tray[sel].used {
                self.gp_placing = false;
                self.selected = None;
            } else {
                let (pw, ph) = self.tray[sel].bounds();
                let max_x = (GRID as i32 - pw).max(0);
                let max_y = (GRID as i32 - ph).max(0);
                if crate::gamepad::left_pressed() {
                    self.gp_gx = (self.gp_gx - 1).max(0);
                    sfx.play(Sfx::Move);
                } else if crate::gamepad::right_pressed() {
                    self.gp_gx = (self.gp_gx + 1).min(max_x);
                    sfx.play(Sfx::Move);
                }
                if crate::gamepad::up_pressed() {
                    self.gp_gy = (self.gp_gy - 1).max(0);
                    sfx.play(Sfx::Move);
                } else if crate::gamepad::down_pressed() {
                    self.gp_gy = (self.gp_gy + 1).min(max_y);
                    sfx.play(Sfx::Move);
                }
                self.gp_gx = self.gp_gx.clamp(0, max_x);
                self.gp_gy = self.gp_gy.clamp(0, max_y);

                if crate::gamepad::confirm_pressed() {
                    if self.can_place(&self.tray[sel], self.gp_gx, self.gp_gy) {
                        self.place_piece(sel, self.gp_gx, self.gp_gy, sfx);
                        return;
                    }
                } else if crate::gamepad::cancel_pressed() {
                    self.gp_placing = false;
                    self.selected = None;
                    sfx.play(Sfx::UiClick);
                    return;
                }
            }
        } else {
            if self.tray[self.gp_tray_idx].used {
                if let Some(next) = (0..3).find(|&i| !self.tray[i].used) {
                    self.gp_tray_idx = next;
                }
            }
            let dir = if crate::gamepad::up_pressed() || crate::gamepad::left_pressed() {
                -1i32
            } else if crate::gamepad::down_pressed() || crate::gamepad::right_pressed() {
                1i32
            } else {
                0
            };
            if dir != 0 {
                for step in 1..=3 {
                    let cand = (self.gp_tray_idx as i32 + dir * step).rem_euclid(3) as usize;
                    if !self.tray[cand].used {
                        self.gp_tray_idx = cand;
                        sfx.play(Sfx::Move);
                        break;
                    }
                }
            }
            if crate::gamepad::confirm_pressed() && !self.tray[self.gp_tray_idx].used {
                self.selected = Some(self.gp_tray_idx);
                self.dragging = false;
                self.gp_placing = true;
                let (pw, ph) = self.tray[self.gp_tray_idx].bounds();
                self.gp_gx = ((GRID as i32 - pw) / 2).max(0);
                self.gp_gy = ((GRID as i32 - ph) / 2).max(0);
                sfx.play(Sfx::UiClick);
                return;
            }
        }

        let (bx, by, cell, tx, ty, side_w) = self.layout();
        let board_px = cell * GRID as f32;
        let (mx, my) = view_mouse();

        let slot_y0 = ty + 116.0;
        let slot_h = (board_px - 172.0) / 3.0;

        if is_mouse_button_pressed(MouseButton::Left) {
            self.gp_placing = false;
            // Check tray click
            let mut picked = None;
            for i in 0..3 {
                if self.tray[i].used {
                    continue;
                }
                let sy = slot_y0 + i as f32 * slot_h;
                if mx >= tx && mx <= tx + side_w && my >= sy && my <= sy + slot_h - 6.0 {
                    picked = Some(i);
                    break;
                }
            }
            if let Some(i) = picked {
                self.selected = Some(i);
                self.gp_tray_idx = i;
                self.dragging = true;
                sfx.play(Sfx::Move);
            } else if let Some(sel) = self.selected {
                // Click-to-place mode
                let (pw, ph) = self.tray[sel].bounds();
                let gx = ((mx - bx) / cell - pw as f32 * 0.5 + 0.5).floor() as i32;
                let gy = ((my - by) / cell - ph as f32 * 0.5 + 0.5).floor() as i32;
                if self.can_place(&self.tray[sel], gx, gy) {
                    self.place_piece(sel, gx, gy, sfx);
                } else {
                    self.selected = None;
                    self.dragging = false;
                }
            }
        }

        if self.dragging && is_mouse_button_released(MouseButton::Left) {
            if let Some(sel) = self.selected {
                let (pw, ph) = self.tray[sel].bounds();
                let gx = ((mx - bx) / cell - pw as f32 * 0.5 + 0.5).floor() as i32;
                let gy = ((my - by) / cell - ph as f32 * 0.5 + 0.5).floor() as i32;
                if mx >= bx - cell && mx <= bx + board_px + cell && my >= by - cell && my <= by + board_px + cell {
                    if self.can_place(&self.tray[sel], gx, gy) {
                        self.place_piece(sel, gx, gy, sfx);
                    }
                }
            }
            self.dragging = false;
        }

        if is_key_pressed(KeyCode::Key1) && !self.tray[0].used {
            self.selected = Some(0);
            sfx.play(Sfx::Move);
        } else if is_key_pressed(KeyCode::Key2) && !self.tray[1].used {
            self.selected = Some(1);
            sfx.play(Sfx::Move);
        } else if is_key_pressed(KeyCode::Key3) && !self.tray[2].used {
            self.selected = Some(2);
            sfx.play(Sfx::Move);
        }
    }

    pub fn draw(&mut self, sfx: &SoundBank) -> bool {
        let (bx, by, cell, tx, ty, side_w) = self.layout();
        let board_px = cell * GRID as f32;
        let (mx, my) = view_mouse();

        // Main 8x8 board panel
        draw_panel(
            bx - 10.0,
            by - 10.0,
            board_px + 20.0,
            board_px + 20.0,
            Color::new(0.05, 0.22, 0.42, 0.78),
            PANEL_BORDER,
        );

        for y in 0..GRID {
            for x in 0..GRID {
                let cx = bx + x as f32 * cell;
                let cy = by + y as f32 * cell;
                if let Some(col) = self.board[y][x] {
                    draw_bevel_block(cx, cy, cell, col);
                } else {
                    draw_rectangle(
                        cx + 2.0,
                        cy + 2.0,
                        cell - 4.0,
                        cell - 4.0,
                        Color::new(0.08, 0.28, 0.50, 0.55),
                    );
                    draw_rectangle_lines(
                        cx + 2.0,
                        cy + 2.0,
                        cell - 4.0,
                        cell - 4.0,
                        1.0,
                        Color::new(0.60, 0.86, 1.0, 0.22),
                    );
                }
            }
        }

        // Placement preview ghost (gamepad placement mode or mouse hover/drag)
        if !self.game_over {
            if let Some(sel) = self.selected {
                if !self.tray[sel].used {
                    let (pw, ph) = self.tray[sel].bounds();
                    let (gx, gy, show) = if self.gp_placing {
                        (self.gp_gx, self.gp_gy, true)
                    } else {
                        let gx = ((mx - bx) / cell - pw as f32 * 0.5 + 0.5).floor() as i32;
                        let gy = ((my - by) / cell - ph as f32 * 0.5 + 0.5).floor() as i32;
                        let over = mx >= bx - cell
                            && mx <= bx + board_px + cell
                            && my >= by - cell
                            && my <= by + board_px + cell;
                        (gx, gy, over)
                    };
                    if show {
                        let valid = self.can_place(&self.tray[sel], gx, gy);
                        for &(px, py) in &self.tray[sel].cells {
                            let x = gx + px;
                            let y = gy + py;
                            if x >= 0 && y >= 0 && x < GRID as i32 && y < GRID as i32 {
                                let col = if valid {
                                    Color::new(
                                        self.tray[sel].color.r,
                                        self.tray[sel].color.g,
                                        self.tray[sel].color.b,
                                        0.72,
                                    )
                                } else {
                                    Color::new(1.0, 0.28, 0.34, 0.58)
                                };
                                draw_rectangle(
                                    bx + x as f32 * cell + 2.0,
                                    by + y as f32 * cell + 2.0,
                                    cell - 4.0,
                                    cell - 4.0,
                                    col,
                                );
                                if self.gp_placing {
                                    draw_rectangle_lines(
                                        bx + x as f32 * cell + 2.0,
                                        by + y as f32 * cell + 2.0,
                                        cell - 4.0,
                                        cell - 4.0,
                                        2.0,
                                        if valid { WHITE } else { Color::new(1.0, 0.45, 0.45, 1.0) },
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }

        // Side panel: score, combo, tray, restart
        draw_panel(
            tx,
            ty,
            side_w,
            board_px,
            Color::new(0.05, 0.22, 0.42, 0.76),
            PANEL_BORDER,
        );
        draw_centered_text("SCORE", tx + side_w * 0.5, ty + 28.0, 16.0, TEXT_DIM);
        draw_centered_text(&self.score.to_string(), tx + side_w * 0.5, ty + 62.0, 32.0, WHITE);
        if self.combo > 1 {
            draw_centered_text(
                &format!("COMBO x{}", self.combo),
                tx + side_w * 0.5,
                ty + 86.0,
                16.0,
                AERO_LIME,
            );
        }
        draw_line(tx + 12.0, ty + 102.0, tx + side_w - 12.0, ty + 102.0, 1.2, PANEL_BORDER);

        let slot_y0 = ty + 116.0;
        let slot_h = (board_px - 172.0) / 3.0;
        for i in 0..3 {
            let sy = slot_y0 + i as f32 * slot_h;
            let sh_box = slot_h - 8.0;
            let is_sel = self.selected == Some(i) && !self.tray[i].used;
            draw_rectangle(
                tx + 10.0,
                sy,
                side_w - 20.0,
                sh_box,
                if is_sel {
                    Color::new(0.14, 0.52, 0.84, 0.65)
                } else {
                    Color::new(0.04, 0.18, 0.34, 0.60)
                },
            );
            draw_rectangle_lines(
                tx + 10.0,
                sy,
                side_w - 20.0,
                sh_box,
                if is_sel { 2.0 } else { 1.0 },
                if is_sel { AERO_LIME } else { PANEL_BORDER },
            );
            if !self.game_over
                && !self.gp_placing
                && i == self.gp_tray_idx
                && crate::gamepad::last_input_is_gamepad()
            {
                crate::ui::draw_focus_ring(tx + 10.0, sy, side_w - 20.0, sh_box, ACCENT);
            }

            if !self.tray[i].used && !(self.dragging && is_sel) {
                let (pw, ph) = self.tray[i].bounds();
                let mc = ((side_w - 44.0) / pw.max(1) as f32)
                    .min((sh_box - 14.0) / ph.max(1) as f32)
                    .min(24.0);
                let ox = tx + (side_w - pw as f32 * mc) * 0.5;
                let oy = sy + (sh_box - ph as f32 * mc) * 0.5;
                for &(cx, cy) in &self.tray[i].cells {
                    draw_bevel_block(
                        ox + cx as f32 * mc,
                        oy + cy as f32 * mc,
                        mc,
                        self.tray[i].color,
                    );
                }
            }
        }

        // Floating dragged piece
        if self.dragging {
            if let Some(sel) = self.selected {
                if !self.tray[sel].used {
                    let (pw, ph) = self.tray[sel].bounds();
                    let mc = cell * 0.82;
                    let ox = mx - pw as f32 * mc * 0.5;
                    let oy = my - ph as f32 * mc * 0.5;
                    for &(cx, cy) in &self.tray[sel].cells {
                        draw_bevel_block(
                            ox + cx as f32 * mc,
                            oy + cy as f32 * mc,
                            mc,
                            self.tray[sel].color,
                        );
                    }
                }
            }
        }

        if self.game_over {
            let pw = 320.0;
            let ph = 164.0;
            let px = bx + (board_px - pw) * 0.5;
            let py = by + (board_px - ph) * 0.5;
            draw_panel(px, py, pw, ph, Color::new(0.05, 0.22, 0.42, 0.94), WHITE);
            draw_centered_text("GAME OVER", px + pw * 0.5, py + 42.0, 28.0, ACCENT);
            draw_centered_text(
                &format!("Final Score: {}", self.score),
                px + pw * 0.5,
                py + 76.0,
                20.0,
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
