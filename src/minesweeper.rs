use crate::audio::{Sfx, SoundBank};
use crate::ui::{
    draw_button, draw_centered_text, draw_panel, Rng, ACCENT, PANEL_BG, PANEL_BORDER, TEXT_DIM,
    TEXT_MAIN,
};
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Difficulty {
    name: &'static str,
    cols: usize,
    rows: usize,
    mines: usize,
}

const DIFFS: [Difficulty; 3] = [
    Difficulty { name: "Easy", cols: 9, rows: 9, mines: 10 },
    Difficulty { name: "Medium", cols: 16, rows: 16, mines: 40 },
    Difficulty { name: "Expert", cols: 24, rows: 16, mines: 75 },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum CellState {
    Hidden,
    Revealed,
    Flagged,
}

#[derive(Clone, Copy)]
struct Cell {
    mine: bool,
    adj: u8,
    state: CellState,
    exploded: bool,
}

pub struct MinesweeperGame {
    diff_idx: usize,
    custom_cols: usize,
    custom_rows: usize,
    custom_mines: usize,
    custom_open: bool,
    cells: Vec<Vec<Cell>>,
    started: bool,
    won: bool,
    lost: bool,
    elapsed: f32,
    rng: Rng,
    cursor_r: usize,
    cursor_c: usize,
}

impl MinesweeperGame {
    pub fn new() -> Self {
        let mut g = Self {
            diff_idx: 0,
            custom_cols: 12,
            custom_rows: 12,
            custom_mines: 25,
            custom_open: false,
            cells: Vec::new(),
            started: false,
            won: false,
            lost: false,
            elapsed: 0.0,
            rng: Rng::from_time(),
            cursor_r: 0,
            cursor_c: 0,
        };
        g.reset();
        g
    }

    pub fn won(&self) -> bool {
        self.won
    }

    pub fn diff_idx(&self) -> usize {
        self.diff_idx
    }

    pub fn set_diff_idx(&mut self, idx: usize) {
        self.diff_idx = idx.min(3);
        self.custom_open = false;
        self.reset();
    }

    pub fn custom_cols(&self) -> usize {
        self.custom_cols
    }

    pub fn set_custom_cols(&mut self, cols: usize) {
        self.custom_cols = cols.clamp(6, 30);
        let max_mines = (self.custom_cols * self.custom_rows).saturating_sub(9).max(1);
        self.custom_mines = self.custom_mines.clamp(1, max_mines);
    }

    pub fn custom_rows(&self) -> usize {
        self.custom_rows
    }

    pub fn set_custom_rows(&mut self, rows: usize) {
        self.custom_rows = rows.clamp(6, 20);
        let max_mines = (self.custom_cols * self.custom_rows).saturating_sub(9).max(1);
        self.custom_mines = self.custom_mines.clamp(1, max_mines);
    }

    pub fn custom_mines(&self) -> usize {
        self.custom_mines
    }

    pub fn set_custom_mines(&mut self, mines: usize) {
        let max_mines = (self.custom_cols * self.custom_rows).saturating_sub(9).max(1);
        self.custom_mines = mines.clamp(1, max_mines);
    }

    pub fn elapsed_secs(&self) -> u32 {
        self.elapsed.max(0.0) as u32
    }

    fn diff(&self) -> Difficulty {
        if self.diff_idx == 3 {
            let max_mines = (self.custom_cols * self.custom_rows).saturating_sub(9).max(1);
            Difficulty {
                name: "Custom",
                cols: self.custom_cols.clamp(6, 30),
                rows: self.custom_rows.clamp(6, 20),
                mines: self.custom_mines.clamp(1, max_mines),
            }
        } else {
            DIFFS[self.diff_idx]
        }
    }

    pub fn reset(&mut self) {
        let d = self.diff();
        self.cells = vec![
            vec![
                Cell {
                    mine: false,
                    adj: 0,
                    state: CellState::Hidden,
                    exploded: false,
                };
                d.cols
            ];
            d.rows
        ];
        self.started = false;
        self.won = false;
        self.lost = false;
        self.elapsed = 0.0;
    }

    fn place_mines(&mut self, safe_r: usize, safe_c: usize) {
        let d = self.diff();
        let mut candidates = Vec::new();
        for r in 0..d.rows {
            for c in 0..d.cols {
                let dr = (r as i32 - safe_r as i32).abs();
                let dc = (c as i32 - safe_c as i32).abs();
                if dr > 1 || dc > 1 {
                    candidates.push((r, c));
                }
            }
        }
        self.rng.shuffle(&mut candidates);
        for &(r, c) in candidates.iter().take(d.mines) {
            self.cells[r][c].mine = true;
        }
        for r in 0..d.rows {
            for c in 0..d.cols {
                if self.cells[r][c].mine {
                    continue;
                }
                let mut count = 0u8;
                for dr in -1i32..=1 {
                    for dc in -1i32..=1 {
                        if dr == 0 && dc == 0 {
                            continue;
                        }
                        let nr = r as i32 + dr;
                        let nc = c as i32 + dc;
                        if nr >= 0
                            && nr < d.rows as i32
                            && nc >= 0
                            && nc < d.cols as i32
                            && self.cells[nr as usize][nc as usize].mine
                        {
                            count += 1;
                        }
                    }
                }
                self.cells[r][c].adj = count;
            }
        }
        self.started = true;
    }

    fn reveal(&mut self, r: usize, c: usize, sfx: &SoundBank) {
        let d = self.diff();
        if self.cells[r][c].state != CellState::Hidden || self.won || self.lost {
            return;
        }
        if !self.started {
            self.place_mines(r, c);
        }
        if self.cells[r][c].mine {
            self.cells[r][c].state = CellState::Revealed;
            self.cells[r][c].exploded = true;
            self.lost = true;
            for row in self.cells.iter_mut() {
                for cell in row.iter_mut() {
                    if cell.mine {
                        cell.state = CellState::Revealed;
                    }
                }
            }
            sfx.play(Sfx::Explosion);
            return;
        }

        let mut stack = vec![(r, c)];
        while let Some((cr, cc)) = stack.pop() {
            if self.cells[cr][cc].state != CellState::Hidden {
                continue;
            }
            self.cells[cr][cc].state = CellState::Revealed;
            if self.cells[cr][cc].adj == 0 {
                for dr in -1i32..=1 {
                    for dc in -1i32..=1 {
                        let nr = cr as i32 + dr;
                        let nc = cc as i32 + dc;
                        if nr >= 0 && nr < d.rows as i32 && nc >= 0 && nc < d.cols as i32 {
                            let ur = nr as usize;
                            let uc = nc as usize;
                            if self.cells[ur][uc].state == CellState::Hidden && !self.cells[ur][uc].mine {
                                stack.push((ur, uc));
                            }
                        }
                    }
                }
            }
        }
        sfx.play(Sfx::Reveal);
        self.check_win(sfx);
    }

    fn chord(&mut self, r: usize, c: usize, sfx: &SoundBank) {
        let d = self.diff();
        if self.cells[r][c].state != CellState::Revealed || self.cells[r][c].adj == 0 {
            return;
        }
        let mut flags = 0u8;
        let mut hidden = Vec::new();
        for dr in -1i32..=1 {
            for dc in -1i32..=1 {
                if dr == 0 && dc == 0 {
                    continue;
                }
                let nr = r as i32 + dr;
                let nc = c as i32 + dc;
                if nr >= 0 && nr < d.rows as i32 && nc >= 0 && nc < d.cols as i32 {
                    let ur = nr as usize;
                    let uc = nc as usize;
                    match self.cells[ur][uc].state {
                        CellState::Flagged => flags += 1,
                        CellState::Hidden => hidden.push((ur, uc)),
                        _ => {}
                    }
                }
            }
        }
        if flags == self.cells[r][c].adj {
            for (hr, hc) in hidden {
                self.reveal(hr, hc, sfx);
                if self.lost {
                    break;
                }
            }
        }
    }

    fn check_win(&mut self, sfx: &SoundBank) {
        let d = self.diff();
        let mut hidden_safe = 0usize;
        for r in 0..d.rows {
            for c in 0..d.cols {
                if !self.cells[r][c].mine && self.cells[r][c].state != CellState::Revealed {
                    hidden_safe += 1;
                }
            }
        }
        if hidden_safe == 0 {
            self.won = true;
            for r in 0..d.rows {
                for c in 0..d.cols {
                    if self.cells[r][c].mine {
                        self.cells[r][c].state = CellState::Flagged;
                    }
                }
            }
            sfx.play(Sfx::Victory);
        }
    }

    fn flagged_count(&self) -> usize {
        self.cells
            .iter()
            .flat_map(|row| row.iter())
            .filter(|c| c.state == CellState::Flagged)
            .count()
    }

    pub fn update(&mut self, dt: f32, sfx: &SoundBank) {
        if is_key_pressed(KeyCode::R) {
            sfx.play(Sfx::UiClick);
            self.reset();
        }
        if self.started && !self.won && !self.lost {
            self.elapsed += dt;
        }
    }

    pub fn draw(&mut self, sfx: &SoundBank) -> bool {
        let sw = crate::ui::view_width();
        let sh = crate::ui::view_height();
        let d = self.diff();

        // Compute cell size to fit nicely
        let max_w = sw - 80.0;
        let max_h = sh - 210.0;
        let cell_size = (max_w / d.cols as f32).min(max_h / d.rows as f32).clamp(22.0, 44.0);
        let board_w = d.cols as f32 * cell_size;
        let board_h = d.rows as f32 * cell_size;
        let ox = (sw - board_w) * 0.5;
        let oy = 178.0 + (max_h - board_h) * 0.5;

        // Status header bar
        let hdr_w = board_w.max(360.0);
        let hx = (sw - hdr_w) * 0.5;
        draw_panel(hx, oy - 54.0, hdr_w, 46.0, PANEL_BG, PANEL_BORDER);

        let mines_left = d.mines as i32 - self.flagged_count() as i32;
        draw_text(
            &format!("Mines: {}", mines_left),
            hx + 18.0,
            oy - 24.0,
            22.0,
            Color::new(0.96, 0.36, 0.36, 1.0),
        );

        let timer_text = format!("Time: {:03}", self.elapsed.min(999.0) as u32);
        let td = measure_text(&timer_text, None, 22, 1.0);
        draw_text(&timer_text, hx + hdr_w - td.width - 18.0, oy - 24.0, 22.0, ACCENT);

        // Smiley reset button
        let fx = sw * 0.5;
        let fy = oy - 31.0;
        let (mx, my) = crate::ui::view_mouse();
        let enabled = crate::ui::buttons_enabled();
        let hover_face = enabled && (mx - fx).hypot(my - fy) <= 18.0;
        draw_circle(fx, fy, 17.0, if hover_face { Color::new(1.0, 0.88, 0.25, 1.0) } else { Color::new(0.94, 0.78, 0.18, 1.0) });
        draw_circle_lines(fx, fy, 17.0, 2.0, Color::new(0.45, 0.32, 0.05, 1.0));
        if self.lost {
            // X eyes
            draw_line(fx - 8.0, fy - 6.0, fx - 3.0, fy - 1.0, 2.0, BLACK);
            draw_line(fx - 3.0, fy - 6.0, fx - 8.0, fy - 1.0, 2.0, BLACK);
            draw_line(fx + 3.0, fy - 6.0, fx + 8.0, fy - 1.0, 2.0, BLACK);
            draw_line(fx + 8.0, fy - 6.0, fx + 3.0, fy - 1.0, 2.0, BLACK);
            draw_line(fx - 7.0, fy + 9.0, fx + 7.0, fy + 9.0, 2.0, BLACK);
        } else if self.won {
            // Sunglasses cool face
            draw_rectangle(fx - 10.0, fy - 6.0, 8.0, 5.0, BLACK);
            draw_rectangle(fx + 2.0, fy - 6.0, 8.0, 5.0, BLACK);
            draw_line(fx - 12.0, fy - 4.0, fx + 12.0, fy - 4.0, 2.0, BLACK);
            draw_line(fx - 6.0, fy + 6.0, fx, fy + 10.0, 2.0, BLACK);
            draw_line(fx, fy + 10.0, fx + 6.0, fy + 6.0, 2.0, BLACK);
        } else {
            draw_circle(fx - 5.5, fy - 4.0, 2.3, BLACK);
            draw_circle(fx + 5.5, fy - 4.0, 2.3, BLACK);
            draw_line(fx - 6.0, fy + 5.0, fx, fy + 9.0, 2.0, BLACK);
            draw_line(fx, fy + 9.0, fx + 6.0, fy + 5.0, 2.0, BLACK);
        }
        if hover_face && !self.custom_open && crate::ui::ui_mouse_pressed(MouseButton::Left) {
            sfx.play(Sfx::UiClick);
            self.reset();
            return false;
        }

        // Board background
        draw_panel(ox - 4.0, oy - 4.0, board_w + 8.0, board_h + 8.0, PANEL_BG, PANEL_BORDER);

        // Gamepad controls: LB/RB cycle board size, D-pad/Stick moves cell, A reveals, B flags
        if enabled && !self.custom_open && !self.won && !self.lost {
            if crate::gamepad::lb_pressed() {
                self.diff_idx = if self.diff_idx == 0 { 2 } else { (self.diff_idx - 1).min(2) };
                sfx.play(Sfx::UiClick);
                self.reset();
                return false;
            } else if crate::gamepad::rb_pressed() {
                self.diff_idx = (self.diff_idx + 1) % 3;
                sfx.play(Sfx::UiClick);
                self.reset();
                return false;
            }
            if crate::gamepad::up_pressed() {
                self.cursor_r = if self.cursor_r == 0 { d.rows - 1 } else { self.cursor_r - 1 };
                sfx.play(Sfx::Move);
            } else if crate::gamepad::down_pressed() {
                self.cursor_r = (self.cursor_r + 1) % d.rows;
                sfx.play(Sfx::Move);
            }
            if crate::gamepad::left_pressed() {
                self.cursor_c = if self.cursor_c == 0 { d.cols - 1 } else { self.cursor_c - 1 };
                sfx.play(Sfx::Move);
            } else if crate::gamepad::right_pressed() {
                self.cursor_c = (self.cursor_c + 1) % d.cols;
                sfx.play(Sfx::Move);
            }
            self.cursor_r = self.cursor_r.min(d.rows - 1);
            self.cursor_c = self.cursor_c.min(d.cols - 1);

            if crate::gamepad::confirm_pressed() {
                let st = self.cells[self.cursor_r][self.cursor_c].state;
                if st == CellState::Hidden {
                    self.reveal(self.cursor_r, self.cursor_c, sfx);
                } else if st == CellState::Revealed {
                    self.chord(self.cursor_r, self.cursor_c, sfx);
                }
            } else if crate::gamepad::cancel_pressed() {
                match self.cells[self.cursor_r][self.cursor_c].state {
                    CellState::Hidden => {
                        self.cells[self.cursor_r][self.cursor_c].state = CellState::Flagged;
                        sfx.play(Sfx::Flag);
                    }
                    CellState::Flagged => {
                        self.cells[self.cursor_r][self.cursor_c].state = CellState::Hidden;
                        sfx.play(Sfx::Reveal);
                    }
                    CellState::Revealed => {}
                }
            }
        }

        // Input handling on grid (real mouse)
        let left_click = enabled && is_mouse_button_pressed(MouseButton::Left);
        let right_click = enabled && is_mouse_button_pressed(MouseButton::Right);

        for r in 0..d.rows {
            for c in 0..d.cols {
                let cx = ox + c as f32 * cell_size;
                let cy = oy + r as f32 * cell_size;
                let hovered = enabled && mx >= cx && mx < cx + cell_size && my >= cy && my < cy + cell_size;
                let cell = self.cells[r][c];

                match cell.state {
                    CellState::Hidden | CellState::Flagged => {
                        let base = if hovered && !self.won && !self.lost {
                            Color::new(0.32, 0.37, 0.50, 1.0)
                        } else {
                            Color::new(0.24, 0.28, 0.39, 1.0)
                        };
                        draw_rectangle(cx + 1.0, cy + 1.0, cell_size - 2.0, cell_size - 2.0, base);
                        draw_line(cx + 1.0, cy + 1.0, cx + cell_size - 2.0, cy + 1.0, 2.0, Color::new(0.45, 0.50, 0.65, 1.0));
                        draw_line(cx + 1.0, cy + 1.0, cx + 1.0, cy + cell_size - 2.0, 2.0, Color::new(0.45, 0.50, 0.65, 1.0));
                        draw_line(cx + 1.0, cy + cell_size - 1.0, cx + cell_size - 1.0, cy + cell_size - 1.0, 2.0, Color::new(0.11, 0.13, 0.19, 1.0));
                        draw_line(cx + cell_size - 1.0, cy + 1.0, cx + cell_size - 1.0, cy + cell_size - 1.0, 2.0, Color::new(0.11, 0.13, 0.19, 1.0));

                        if cell.state == CellState::Flagged {
                            let mid_x = cx + cell_size * 0.5;
                            let mid_y = cy + cell_size * 0.5;
                            // Pole
                            draw_line(mid_x - 2.0, mid_y + cell_size * 0.28, mid_x - 2.0, mid_y - cell_size * 0.28, 2.5, BLACK);
                            draw_line(mid_x - 7.0, mid_y + cell_size * 0.28, mid_x + 4.0, mid_y + cell_size * 0.28, 2.5, BLACK);
                            // Red flag triangle
                            draw_triangle(
                                vec2(mid_x - 1.0, mid_y - cell_size * 0.28),
                                vec2(mid_x + cell_size * 0.28, mid_y - cell_size * 0.10),
                                vec2(mid_x - 1.0, mid_y + cell_size * 0.04),
                                Color::new(0.95, 0.22, 0.26, 1.0),
                            );
                        }
                    }
                    CellState::Revealed => {
                        let bg = if cell.exploded {
                            Color::new(0.82, 0.18, 0.20, 1.0)
                        } else {
                            Color::new(0.14, 0.16, 0.22, 1.0)
                        };
                        draw_rectangle(cx, cy, cell_size, cell_size, bg);
                        draw_rectangle_lines(cx, cy, cell_size, cell_size, 1.0, Color::new(0.20, 0.23, 0.30, 1.0));

                        if cell.mine {
                            let mx0 = cx + cell_size * 0.5;
                            let my0 = cy + cell_size * 0.5;
                            let r0 = cell_size * 0.25;
                            draw_line(mx0 - r0 * 1.4, my0, mx0 + r0 * 1.4, my0, 2.5, BLACK);
                            draw_line(mx0, my0 - r0 * 1.4, mx0, my0 + r0 * 1.4, 2.5, BLACK);
                            draw_line(mx0 - r0, my0 - r0, mx0 + r0, my0 + r0, 2.0, BLACK);
                            draw_line(mx0 - r0, my0 + r0, mx0 + r0, my0 - r0, 2.0, BLACK);
                            draw_circle(mx0, my0, r0, Color::new(0.10, 0.10, 0.12, 1.0));
                            draw_circle(mx0 - r0 * 0.32, my0 - r0 * 0.32, r0 * 0.26, WHITE);
                        } else if cell.adj > 0 {
                            let col = match cell.adj {
                                1 => Color::new(0.36, 0.68, 1.0, 1.0),
                                2 => Color::new(0.32, 0.88, 0.45, 1.0),
                                3 => Color::new(0.98, 0.34, 0.34, 1.0),
                                4 => Color::new(0.68, 0.48, 0.98, 1.0),
                                5 => Color::new(0.96, 0.62, 0.22, 1.0),
                                6 => Color::new(0.25, 0.88, 0.84, 1.0),
                                7 => TEXT_MAIN,
                                _ => TEXT_DIM,
                            };
                            let s = format!("{}", cell.adj);
                            let fs = cell_size * 0.62;
                            let dims = measure_text(&s, None, fs as u16, 1.0);
                            draw_text(
                                &s,
                                cx + (cell_size - dims.width) * 0.5,
                                cy + (cell_size + dims.height * 0.72) * 0.5,
                                fs,
                                col,
                            );
                        }
                    }
                }

                if hovered && !self.won && !self.lost && !self.custom_open {
                    if left_click {
                        if cell.state == CellState::Hidden {
                            self.reveal(r, c, sfx);
                        } else if cell.state == CellState::Revealed {
                            self.chord(r, c, sfx);
                        }
                    } else if right_click {
                        match self.cells[r][c].state {
                            CellState::Hidden => {
                                self.cells[r][c].state = CellState::Flagged;
                                sfx.play(Sfx::Flag);
                            }
                            CellState::Flagged => {
                                self.cells[r][c].state = CellState::Hidden;
                                sfx.play(Sfx::Reveal);
                            }
                            CellState::Revealed => {}
                        }
                    }
                }
                if !self.won && !self.lost && !self.custom_open && r == self.cursor_r && c == self.cursor_c && crate::gamepad::last_input_is_gamepad() {
                    crate::ui::draw_focus_ring(cx + 1.0, cy + 1.0, cell_size - 2.0, cell_size - 2.0, ACCENT);
                }
            }
        }

        // Bottom hint / status or Game Over buttons
        if self.lost {
            let pw = 340.0;
            let ph = 98.0;
            let px = (sw - pw) * 0.5;
            let py = sh - ph - 12.0;
            draw_panel(px, py, pw, ph, Color::new(0.05, 0.22, 0.42, 0.94), WHITE);
            draw_centered_text(
                "GAME OVER",
                px + pw * 0.5,
                py + 28.0,
                24.0,
                Color::new(0.96, 0.34, 0.34, 1.0),
            );
            if draw_button(
                px + 18.0,
                py + 44.0,
                144.0,
                38.0,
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
                px + pw - 162.0,
                py + 44.0,
                144.0,
                38.0,
                "Back to Menu",
                Color::new(0.14, 0.44, 0.74, 0.92),
                PANEL_BORDER,
                WHITE,
            ) || crate::gamepad::cancel_pressed()
            {
                sfx.play(Sfx::UiClick);
                return true;
            }
        } else if self.won {
            draw_centered_text(
                "VICTORY! All mines cleared",
                sw * 0.5,
                sh - 18.0,
                16.0,
                Color::new(0.32, 0.90, 0.52, 1.0),
            );
        }
        false
    }
}
