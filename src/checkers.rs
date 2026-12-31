use crate::audio::{Sfx, SoundBank};
use crate::ui::{
    draw_button, draw_centered_text, draw_panel, view_height, view_mouse, view_width, Rng, ACCENT,
    AERO_LIME, PANEL_BORDER, TEXT_DIM, TEXT_MAIN,
};
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Piece {
    white: bool, // true = player (moves up), false = AI / P2 (moves down)
    king: bool,
}

#[derive(Clone, Copy)]
struct Move {
    fr: usize,
    fc: usize,
    tr: usize,
    tc: usize,
    cap: Option<(usize, usize)>,
}

pub struct CheckersGame {
    board: [[Option<Piece>; 8]; 8],
    white_turn: bool,
    selected: Option<(usize, usize)>,
    forced_from: Option<(usize, usize)>,
    two_player: bool,
    winner: Option<bool>,
    ai_timer: f32,
    rng: Rng,
    gp_r: usize,
    gp_c: usize,
}

impl CheckersGame {
    pub fn new() -> Self {
        let mut board = [[None; 8]; 8];
        for r in 0..8 {
            for c in 0..8 {
                if (r + c) % 2 == 1 {
                    if r < 3 {
                        board[r][c] = Some(Piece { white: false, king: false });
                    } else if r > 4 {
                        board[r][c] = Some(Piece { white: true, king: false });
                    }
                }
            }
        }
        Self {
            board,
            white_turn: true,
            selected: None,
            forced_from: None,
            two_player: false,
            winner: None,
            ai_timer: 0.35,
            rng: Rng::from_time(),
            gp_r: 5,
            gp_c: 0,
        }
    }

    pub fn won_by_player(&self) -> bool {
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

    fn moves_for_piece(&self, r: usize, c: usize, captures_only: bool) -> Vec<Move> {
        let Some(p) = self.board[r][c] else {
            return Vec::new();
        };
        let dirs: &[(i32, i32)] = if p.king {
            &[(-1, -1), (-1, 1), (1, -1), (1, 1)]
        } else if p.white {
            &[(-1, -1), (-1, 1)]
        } else {
            &[(1, -1), (1, 1)]
        };
        let mut out = Vec::new();
        for &(dr, dc) in dirs {
            let nr = r as i32 + dr;
            let nc = c as i32 + dc;
            if nr < 0 || nc < 0 || nr >= 8 || nc >= 8 {
                continue;
            }
            if !captures_only && self.board[nr as usize][nc as usize].is_none() {
                out.push(Move {
                    fr: r,
                    fc: c,
                    tr: nr as usize,
                    tc: nc as usize,
                    cap: None,
                });
            }
            let jr = r as i32 + dr * 2;
            let jc = c as i32 + dc * 2;
            if jr >= 0 && jc >= 0 && jr < 8 && jc < 8 {
                if let Some(mid) = self.board[nr as usize][nc as usize] {
                    if mid.white != p.white && self.board[jr as usize][jc as usize].is_none() {
                        out.push(Move {
                            fr: r,
                            fc: c,
                            tr: jr as usize,
                            tc: jc as usize,
                            cap: Some((nr as usize, nc as usize)),
                        });
                    }
                }
            }
        }
        out
    }

    fn legal_moves(&self, white: bool) -> Vec<Move> {
        let mut caps = Vec::new();
        let mut normals = Vec::new();
        for r in 0..8 {
            for c in 0..8 {
                let Some(p) = self.board[r][c] else { continue };
                if p.white != white {
                    continue;
                }
                if let Some(ff) = self.forced_from {
                    if (r, c) != ff {
                        continue;
                    }
                }
                for m in self.moves_for_piece(r, c, false) {
                    if m.cap.is_some() {
                        caps.push(m);
                    } else {
                        normals.push(m);
                    }
                }
            }
        }
        if !caps.is_empty() {
            caps
        } else {
            normals
        }
    }

    fn apply_move(&mut self, m: Move, sfx: &SoundBank) {
        let Some(mut p) = self.board[m.fr][m.fc].take() else { return };
        self.board[m.tr][m.tc] = Some(p);
        let mut promoted = false;
        if p.white && m.tr == 0 && !p.king {
            p.king = true;
            self.board[m.tr][m.tc] = Some(p);
            promoted = true;
        } else if !p.white && m.tr == 7 && !p.king {
            p.king = true;
            self.board[m.tr][m.tc] = Some(p);
            promoted = true;
        }

        if let Some((cr, cc)) = m.cap {
            self.board[cr][cc] = None;
            sfx.play(Sfx::VirusPop);
            if !promoted && !self.moves_for_piece(m.tr, m.tc, true).is_empty() {
                self.forced_from = Some((m.tr, m.tc));
                self.selected = Some((m.tr, m.tc));
                return;
            }
        } else {
            sfx.play(Sfx::CardPlace);
        }

        self.forced_from = None;
        self.selected = None;
        self.white_turn = !self.white_turn;
        self.ai_timer = 0.35;

        if self.legal_moves(self.white_turn).is_empty() {
            self.winner = Some(!self.white_turn);
            sfx.play(if !self.white_turn { Sfx::Victory } else { Sfx::GameOver });
        }
    }

    fn layout(&self) -> (f32, f32, f32, f32, f32) {
        let sw = view_width();
        let sh = view_height();
        let compact = sh < 650.0;
        let cell = if compact { 52.0 } else { 62.0 };
        let bp = cell * 8.0;
        let side_w = if compact { 200.0 } else { 240.0 };
        let gap = 24.0;
        let bx = (sw - (bp + gap + side_w)) * 0.5;
        let by = 56.0 + ((sh - 56.0) - bp) * 0.5;
        (bx, by, cell, bx + bp + gap, side_w)
    }

    pub fn update(&mut self, dt: f32, sfx: &SoundBank) {
        if self.winner.is_some() {
            if is_key_pressed(KeyCode::R) || is_key_pressed(KeyCode::Enter) {
                sfx.play(Sfx::UiClick);
                self.reset();
            }
            return;
        }

        // AI turn
        if !self.two_player && !self.white_turn {
            self.ai_timer -= dt;
            if self.ai_timer <= 0.0 {
                let moves = self.legal_moves(false);
                if let Some(best) = moves.iter().copied().max_by_key(|m| {
                    let mut score = if m.cap.is_some() { 100 } else { 10 };
                    if m.tr == 7 {
                        score += 30;
                    }
                    score + self.rng.gen_range(8) as i32
                }) {
                    self.apply_move(best, sfx);
                }
            }
            return;
        }

        // Gamepad direct board selection: D-pad / Stick moves cursor, A selects/moves, B deselects
        if crate::gamepad::up_pressed() {
            self.gp_r = if self.gp_r == 0 { 7 } else { self.gp_r - 1 };
            sfx.play(Sfx::Move);
        } else if crate::gamepad::down_pressed() {
            self.gp_r = (self.gp_r + 1) % 8;
            sfx.play(Sfx::Move);
        }
        if crate::gamepad::left_pressed() {
            self.gp_c = if self.gp_c == 0 { 7 } else { self.gp_c - 1 };
            sfx.play(Sfx::Move);
        } else if crate::gamepad::right_pressed() {
            self.gp_c = (self.gp_c + 1) % 8;
            sfx.play(Sfx::Move);
        }
        if crate::gamepad::cancel_pressed() && self.selected != self.forced_from {
            self.selected = self.forced_from;
            sfx.play(Sfx::UiClick);
        }
        if crate::gamepad::confirm_pressed() {
            let (r, c) = (self.gp_r, self.gp_c);
            let legal = self.legal_moves(self.white_turn);
            if let Some((sr, sc)) = self.selected {
                if let Some(mv) = legal.iter().copied().find(|m| m.fr == sr && m.fc == sc && m.tr == r && m.tc == c) {
                    self.apply_move(mv, sfx);
                    return;
                }
            }
            if let Some(p) = self.board[r][c] {
                if p.white == self.white_turn && legal.iter().any(|m| m.fr == r && m.fc == c) {
                    self.selected = Some((r, c));
                    sfx.play(Sfx::Move);
                } else {
                    self.selected = self.forced_from;
                }
            } else {
                self.selected = self.forced_from;
            }
        }

        if is_mouse_button_pressed(MouseButton::Left) {
            let (bx, by, cell, _, _) = self.layout();
            let (mx, my) = view_mouse();
            if mx >= bx && mx < bx + cell * 8.0 && my >= by && my < by + cell * 8.0 {
                let c = ((mx - bx) / cell) as usize;
                let r = ((my - by) / cell) as usize;
                let legal = self.legal_moves(self.white_turn);
                if let Some((sr, sc)) = self.selected {
                    if let Some(mv) = legal.iter().copied().find(|m| m.fr == sr && m.fc == sc && m.tr == r && m.tc == c) {
                        self.apply_move(mv, sfx);
                        return;
                    }
                }
                if let Some(p) = self.board[r][c] {
                    if p.white == self.white_turn && legal.iter().any(|m| m.fr == r && m.fc == c) {
                        self.selected = Some((r, c));
                        sfx.play(Sfx::Move);
                    } else {
                        self.selected = self.forced_from;
                    }
                } else {
                    self.selected = self.forced_from;
                }
            }
        }
    }

    pub fn draw(&mut self, sfx: &SoundBank) {
        let (bx, by, cell, sx, side_w) = self.layout();
        let bp = cell * 8.0;

        draw_panel(bx - 10.0, by - 10.0, bp + 20.0, bp + 20.0, Color::new(0.05, 0.22, 0.42, 0.80), PANEL_BORDER);

        let legal = self.legal_moves(self.white_turn);

        for r in 0..8 {
            for c in 0..8 {
                let x = bx + c as f32 * cell;
                let y = by + r as f32 * cell;
                let dark = (r + c) % 2 == 1;
                draw_rectangle(
                    x,
                    y,
                    cell,
                    cell,
                    if dark {
                        Color::new(0.08, 0.34, 0.54, 0.92)
                    } else {
                        Color::new(0.84, 0.95, 1.0, 0.90)
                    },
                );

                if self.selected == Some((r, c)) {
                    draw_rectangle(x, y, cell, cell, Color::new(0.36, 0.90, 0.48, 0.45));
                } else if let Some((sr, sc)) = self.selected {
                    if legal.iter().any(|m| m.fr == sr && m.fc == sc && m.tr == r && m.tc == c) {
                        draw_circle(x + cell * 0.5, y + cell * 0.5, cell * 0.16, Color::new(0.36, 0.92, 0.50, 0.85));
                    }
                }
                if r == self.gp_r && c == self.gp_c && crate::gamepad::last_input_is_gamepad() {
                    crate::ui::draw_focus_ring(x + 1.5, y + 1.5, cell - 3.0, cell - 3.0, ACCENT);
                }

                if let Some(p) = self.board[r][c] {
                    let cx = x + cell * 0.5;
                    let cy = y + cell * 0.5;
                    let rad = cell * 0.38;
                    let body = if p.white {
                        Color::new(0.95, 0.98, 1.0, 1.0)
                    } else {
                        Color::new(0.92, 0.26, 0.38, 1.0)
                    };
                    let rim = if p.white { ACCENT } else { Color::new(0.45, 0.08, 0.16, 1.0) };
                    draw_circle(cx, cy + 2.0, rad, Color::new(0.0, 0.0, 0.0, 0.32));
                    draw_circle(cx, cy, rad, body);
                    draw_circle_lines(cx, cy, rad, 2.5, rim);
                    draw_circle(cx - rad * 0.25, cy - rad * 0.25, rad * 0.24, Color::new(1.0, 1.0, 1.0, 0.45));
                    if p.king {
                        draw_centered_text("K", cx, cy + 7.0, cell * 0.36, if p.white { Color::new(0.08, 0.38, 0.72, 1.0) } else { WHITE });
                    }
                }
            }
        }

        // Side panel
        draw_panel(sx, by, side_w, bp, Color::new(0.05, 0.22, 0.42, 0.78), PANEL_BORDER);
        draw_centered_text("CHECKERS", sx + side_w * 0.5, by + 32.0, 22.0, WHITE);
        let turn_str = if let Some(w) = self.winner {
            if w { "WHITE WINS!" } else { "RED WINS!" }
        } else if self.white_turn {
            "Turn: White"
        } else if self.two_player {
            "Turn: Red"
        } else {
            "Turn: AI (Red)"
        };
        draw_centered_text(turn_str, sx + side_w * 0.5, by + 68.0, 18.0, AERO_LIME);

        let wc = self.board.iter().flatten().filter(|p| matches!(p, Some(Piece { white: true, .. }))).count();
        let rc = self.board.iter().flatten().filter(|p| matches!(p, Some(Piece { white: false, .. }))).count();
        draw_text(&format!("White pieces: {}", wc), sx + 18.0, by + 114.0, 16.0, TEXT_MAIN);
        draw_text(&format!("Red pieces:   {}", rc), sx + 18.0, by + 140.0, 16.0, TEXT_MAIN);

        draw_text("Mandatory captures", sx + 18.0, by + 188.0, 13.0, TEXT_DIM);
        draw_text("and chain jumps", sx + 18.0, by + 206.0, 13.0, TEXT_DIM);
    }
}
