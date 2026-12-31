use crate::audio::{Sfx, SoundBank};
use crate::ui::{
    draw_button, draw_centered_text, draw_panel, view_height, view_mouse, view_width, Rng, ACCENT,
    AERO_LIME, PANEL_BORDER, TEXT_DIM, TEXT_MAIN,
};
use macroquad::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Piece {
    kind: Kind,
    white: bool,
}

impl Piece {
    fn value(self) -> i32 {
        match self.kind {
            Kind::Pawn => 100,
            Kind::Knight => 320,
            Kind::Bishop => 330,
            Kind::Rook => 500,
            Kind::Queen => 900,
            Kind::King => 20000,
        }
    }

    fn glyph(self) -> &'static str {
        match self.kind {
            Kind::King => "K",
            Kind::Queen => "Q",
            Kind::Rook => "R",
            Kind::Bishop => "B",
            Kind::Knight => "N",
            Kind::Pawn => "P",
        }
    }
}

#[derive(Clone, Copy)]
struct Move {
    fr: usize,
    fc: usize,
    tr: usize,
    tc: usize,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum GameState {
    Playing,
    WhiteWins,
    BlackWins,
    Stalemate,
}

pub struct ChessGame {
    board: [[Option<Piece>; 8]; 8],
    white_turn: bool,
    selected: Option<(usize, usize)>,
    two_player: bool,
    state: GameState,
    ai_timer: f32,
    rng: Rng,
    gp_r: usize,
    gp_c: usize,
}

fn initial_board() -> [[Option<Piece>; 8]; 8] {
    let mut b = [[None; 8]; 8];
    let back = [
        Kind::Rook,
        Kind::Knight,
        Kind::Bishop,
        Kind::Queen,
        Kind::King,
        Kind::Bishop,
        Kind::Knight,
        Kind::Rook,
    ];
    for c in 0..8 {
        b[0][c] = Some(Piece { kind: back[c], white: false });
        b[1][c] = Some(Piece { kind: Kind::Pawn, white: false });
        b[6][c] = Some(Piece { kind: Kind::Pawn, white: true });
        b[7][c] = Some(Piece { kind: back[c], white: true });
    }
    b
}

fn is_square_attacked(board: &[[Option<Piece>; 8]; 8], tr: usize, tc: usize, by_white: bool) -> bool {
    let pr = tr as i32;
    let pc = tc as i32;

    // Pawns
    let p_dir = if by_white { 1 } else { -1 };
    for dc in [-1, 1] {
        let r = pr + p_dir;
        let c = pc + dc;
        if r >= 0 && r < 8 && c >= 0 && c < 8 {
            if let Some(p) = board[r as usize][c as usize] {
                if p.white == by_white && p.kind == Kind::Pawn {
                    return true;
                }
            }
        }
    }

    // Knights
    for (dr, dc) in [(-2, -1), (-2, 1), (-1, -2), (-1, 2), (1, -2), (1, 2), (2, -1), (2, 1)] {
        let r = pr + dr;
        let c = pc + dc;
        if r >= 0 && r < 8 && c >= 0 && c < 8 {
            if let Some(p) = board[r as usize][c as usize] {
                if p.white == by_white && p.kind == Kind::Knight {
                    return true;
                }
            }
        }
    }

    // King
    for dr in -1..=1 {
        for dc in -1..=1 {
            if dr == 0 && dc == 0 {
                continue;
            }
            let r = pr + dr;
            let c = pc + dc;
            if r >= 0 && r < 8 && c >= 0 && c < 8 {
                if let Some(p) = board[r as usize][c as usize] {
                    if p.white == by_white && p.kind == Kind::King {
                        return true;
                    }
                }
            }
        }
    }

    // Orthogonals (Rook/Queen)
    for (dr, dc) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        let mut r = pr + dr;
        let mut c = pc + dc;
        while r >= 0 && r < 8 && c >= 0 && c < 8 {
            if let Some(p) = board[r as usize][c as usize] {
                if p.white == by_white && (p.kind == Kind::Rook || p.kind == Kind::Queen) {
                    return true;
                }
                break;
            }
            r += dr;
            c += dc;
        }
    }

    // Diagonals (Bishop/Queen)
    for (dr, dc) in [(-1, -1), (-1, 1), (1, -1), (1, 1)] {
        let mut r = pr + dr;
        let mut c = pc + dc;
        while r >= 0 && r < 8 && c >= 0 && c < 8 {
            if let Some(p) = board[r as usize][c as usize] {
                if p.white == by_white && (p.kind == Kind::Bishop || p.kind == Kind::Queen) {
                    return true;
                }
                break;
            }
            r += dr;
            c += dc;
        }
    }
    false
}

fn find_king(board: &[[Option<Piece>; 8]; 8], white: bool) -> Option<(usize, usize)> {
    for r in 0..8 {
        for c in 0..8 {
            if let Some(p) = board[r][c] {
                if p.white == white && p.kind == Kind::King {
                    return Some((r, c));
                }
            }
        }
    }
    None
}

fn in_check(board: &[[Option<Piece>; 8]; 8], white: bool) -> bool {
    if let Some((kr, kc)) = find_king(board, white) {
        is_square_attacked(board, kr, kc, !white)
    } else {
        false
    }
}

fn apply_raw(board: &mut [[Option<Piece>; 8]; 8], m: Move) {
    let Some(mut p) = board[m.fr][m.fc].take() else { return };
    if p.kind == Kind::Pawn && (m.tr == 0 || m.tr == 7) {
        p.kind = Kind::Queen;
    }
    board[m.tr][m.tc] = Some(p);
}

fn pseudo_moves(board: &[[Option<Piece>; 8]; 8], r: usize, c: usize) -> Vec<Move> {
    let Some(p) = board[r][c] else { return Vec::new() };
    let mut out = Vec::new();
    let ir = r as i32;
    let ic = c as i32;

    match p.kind {
        Kind::Pawn => {
            let dir = if p.white { -1 } else { 1 };
            let start = if p.white { 6 } else { 1 };
            let nr = ir + dir;
            if nr >= 0 && nr < 8 {
                if board[nr as usize][c].is_none() {
                    out.push(Move { fr: r, fc: c, tr: nr as usize, tc: c });
                    if r == start && board[(ir + dir * 2) as usize][c].is_none() {
                        out.push(Move { fr: r, fc: c, tr: (ir + dir * 2) as usize, tc: c });
                    }
                }
                for dc in [-1, 1] {
                    let nc = ic + dc;
                    if nc >= 0 && nc < 8 {
                        if let Some(t) = board[nr as usize][nc as usize] {
                            if t.white != p.white {
                                out.push(Move { fr: r, fc: c, tr: nr as usize, tc: nc as usize });
                            }
                        }
                    }
                }
            }
        }
        Kind::Knight => {
            for (dr, dc) in [(-2, -1), (-2, 1), (-1, -2), (-1, 2), (1, -2), (1, 2), (2, -1), (2, 1)] {
                let nr = ir + dr;
                let nc = ic + dc;
                if nr >= 0 && nr < 8 && nc >= 0 && nc < 8 {
                    if board[nr as usize][nc as usize].map(|t| t.white != p.white).unwrap_or(true) {
                        out.push(Move { fr: r, fc: c, tr: nr as usize, tc: nc as usize });
                    }
                }
            }
        }
        Kind::Bishop | Kind::Rook | Kind::Queen => {
            let dirs: &[(i32, i32)] = match p.kind {
                Kind::Bishop => &[(-1, -1), (-1, 1), (1, -1), (1, 1)],
                Kind::Rook => &[(-1, 0), (1, 0), (0, -1), (0, 1)],
                _ => &[(-1, -1), (-1, 1), (1, -1), (1, 1), (-1, 0), (1, 0), (0, -1), (0, 1)],
            };
            for &(dr, dc) in dirs {
                let mut nr = ir + dr;
                let mut nc = ic + dc;
                while nr >= 0 && nr < 8 && nc >= 0 && nc < 8 {
                    if let Some(t) = board[nr as usize][nc as usize] {
                        if t.white != p.white {
                            out.push(Move { fr: r, fc: c, tr: nr as usize, tc: nc as usize });
                        }
                        break;
                    }
                    out.push(Move { fr: r, fc: c, tr: nr as usize, tc: nc as usize });
                    nr += dr;
                    nc += dc;
                }
            }
        }
        Kind::King => {
            for dr in -1..=1 {
                for dc in -1..=1 {
                    if dr == 0 && dc == 0 {
                        continue;
                    }
                    let nr = ir + dr;
                    let nc = ic + dc;
                    if nr >= 0 && nr < 8 && nc >= 0 && nc < 8 {
                        if board[nr as usize][nc as usize].map(|t| t.white != p.white).unwrap_or(true) {
                            out.push(Move { fr: r, fc: c, tr: nr as usize, tc: nc as usize });
                        }
                    }
                }
            }
        }
    }
    out
}

fn legal_moves(board: &[[Option<Piece>; 8]; 8], white: bool) -> Vec<Move> {
    let mut out = Vec::new();
    for r in 0..8 {
        for c in 0..8 {
            let Some(p) = board[r][c] else { continue };
            if p.white != white {
                continue;
            }
            for m in pseudo_moves(board, r, c) {
                let mut copy = *board;
                apply_raw(&mut copy, m);
                if !in_check(&copy, white) {
                    out.push(m);
                }
            }
        }
    }
    out
}

fn evaluate(board: &[[Option<Piece>; 8]; 8]) -> i32 {
    let mut score = 0;
    for r in 0..8 {
        for c in 0..8 {
            if let Some(p) = board[r][c] {
                let center_bonus = 4 - ((r as i32 - 3).abs().max((c as i32 - 3).abs()));
                let val = p.value() + center_bonus * 4;
                if p.white {
                    score += val;
                } else {
                    score -= val;
                }
            }
        }
    }
    score
}

impl ChessGame {
    pub fn new() -> Self {
        Self {
            board: initial_board(),
            white_turn: true,
            selected: None,
            two_player: false,
            state: GameState::Playing,
            ai_timer: 0.35,
            rng: Rng::from_time(),
            gp_r: 6,
            gp_c: 4,
        }
    }

    pub fn won_by_player(&self) -> bool {
        self.state == GameState::WhiteWins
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

    fn make_move(&mut self, m: Move, sfx: &SoundBank) {
        let captured = self.board[m.tr][m.tc].is_some();
        apply_raw(&mut self.board, m);
        sfx.play(if captured { Sfx::Drop } else { Sfx::CardPlace });
        self.selected = None;
        self.white_turn = !self.white_turn;
        self.ai_timer = 0.35;

        let next_moves = legal_moves(&self.board, self.white_turn);
        if next_moves.is_empty() {
            if in_check(&self.board, self.white_turn) {
                self.state = if self.white_turn {
                    GameState::BlackWins
                } else {
                    GameState::WhiteWins
                };
                sfx.play(if self.state == GameState::WhiteWins { Sfx::Victory } else { Sfx::GameOver });
            } else {
                self.state = GameState::Stalemate;
            }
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
        if self.state != GameState::Playing {
            if is_key_pressed(KeyCode::R) || is_key_pressed(KeyCode::Enter) {
                sfx.play(Sfx::UiClick);
                self.reset();
            }
            return;
        }

        if !self.two_player && !self.white_turn {
            self.ai_timer -= dt;
            if self.ai_timer <= 0.0 {
                let moves = legal_moves(&self.board, false);
                if let Some(best) = moves.iter().copied().min_by_key(|m| {
                    let mut copy = self.board;
                    apply_raw(&mut copy, *m);
                    evaluate(&copy) + self.rng.gen_range(12) as i32
                }) {
                    self.make_move(best, sfx);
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
        if crate::gamepad::cancel_pressed() && self.selected.is_some() {
            self.selected = None;
            sfx.play(Sfx::UiClick);
        }
        if crate::gamepad::confirm_pressed() {
            let (r, c) = (self.gp_r, self.gp_c);
            let legal = legal_moves(&self.board, self.white_turn);
            if let Some((sr, sc)) = self.selected {
                if let Some(mv) = legal.iter().copied().find(|m| m.fr == sr && m.fc == sc && m.tr == r && m.tc == c) {
                    self.make_move(mv, sfx);
                    return;
                }
            }
            if let Some(p) = self.board[r][c] {
                if p.white == self.white_turn {
                    self.selected = Some((r, c));
                    sfx.play(Sfx::Move);
                } else {
                    self.selected = None;
                }
            } else {
                self.selected = None;
            }
        }

        if is_mouse_button_pressed(MouseButton::Left) {
            let (bx, by, cell, _, _) = self.layout();
            let (mx, my) = view_mouse();
            if mx >= bx && mx < bx + cell * 8.0 && my >= by && my < by + cell * 8.0 {
                let c = ((mx - bx) / cell) as usize;
                let r = ((my - by) / cell) as usize;
                let legal = legal_moves(&self.board, self.white_turn);
                if let Some((sr, sc)) = self.selected {
                    if let Some(mv) = legal.iter().copied().find(|m| m.fr == sr && m.fc == sc && m.tr == r && m.tc == c) {
                        self.make_move(mv, sfx);
                        return;
                    }
                }
                if let Some(p) = self.board[r][c] {
                    if p.white == self.white_turn {
                        self.selected = Some((r, c));
                        sfx.play(Sfx::Move);
                    } else {
                        self.selected = None;
                    }
                } else {
                    self.selected = None;
                }
            }
        }
    }

    pub fn draw(&mut self, sfx: &SoundBank) {
        let (bx, by, cell, sx, side_w) = self.layout();
        let bp = cell * 8.0;

        draw_panel(bx - 10.0, by - 10.0, bp + 20.0, bp + 20.0, Color::new(0.05, 0.22, 0.42, 0.80), PANEL_BORDER);

        let legal = legal_moves(&self.board, self.white_turn);
        let checked = in_check(&self.board, self.white_turn);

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
                        Color::new(0.10, 0.36, 0.58, 0.92)
                    } else {
                        Color::new(0.86, 0.96, 1.0, 0.92)
                    },
                );

                if checked {
                    if let Some(p) = self.board[r][c] {
                        if p.white == self.white_turn && p.kind == Kind::King {
                            draw_rectangle(x, y, cell, cell, Color::new(1.0, 0.28, 0.32, 0.55));
                        }
                    }
                }
                if r == self.gp_r && c == self.gp_c && crate::gamepad::last_input_is_gamepad() {
                    crate::ui::draw_focus_ring(x + 1.5, y + 1.5, cell - 3.0, cell - 3.0, ACCENT);
                }

                if self.selected == Some((r, c)) {
                    draw_rectangle(x, y, cell, cell, Color::new(0.36, 0.90, 0.48, 0.48));
                } else if let Some((sr, sc)) = self.selected {
                    if legal.iter().any(|m| m.fr == sr && m.fc == sc && m.tr == r && m.tc == c) {
                        draw_circle(x + cell * 0.5, y + cell * 0.5, cell * 0.16, Color::new(0.36, 0.92, 0.50, 0.85));
                    }
                }

                if let Some(p) = self.board[r][c] {
                    let cx = x + cell * 0.5;
                    let cy = y + cell * 0.5;
                    let rad = cell * 0.36;
                    let bg = if p.white {
                        Color::new(0.96, 0.99, 1.0, 1.0)
                    } else {
                        Color::new(0.10, 0.18, 0.28, 1.0)
                    };
                    let fg = if p.white {
                        Color::new(0.08, 0.30, 0.56, 1.0)
                    } else {
                        Color::new(0.92, 0.97, 1.0, 1.0)
                    };
                    let brd = if p.white { ACCENT } else { AERO_LIME };
                    draw_circle(cx, cy + 2.0, rad, Color::new(0.0, 0.0, 0.0, 0.28));
                    draw_circle(cx, cy, rad, bg);
                    draw_circle_lines(cx, cy, rad, 2.2, brd);
                    draw_centered_text(p.glyph(), cx, cy + cell * 0.15, cell * 0.46, fg);
                }
            }
        }

        // Side panel
        draw_panel(sx, by, side_w, bp, Color::new(0.05, 0.22, 0.42, 0.78), PANEL_BORDER);
        draw_centered_text("CHESS", sx + side_w * 0.5, by + 32.0, 22.0, WHITE);
        let status = match self.state {
            GameState::WhiteWins => "WHITE WINS!",
            GameState::BlackWins => "BLACK WINS!",
            GameState::Stalemate => "STALEMATE",
            GameState::Playing => {
                if self.white_turn {
                    "Turn: White"
                } else if self.two_player {
                    "Turn: Black"
                } else {
                    "Turn: AI (Black)"
                }
            }
        };
        draw_centered_text(status, sx + side_w * 0.5, by + 68.0, 18.0, AERO_LIME);
        if checked && self.state == GameState::Playing {
            draw_centered_text("CHECK!", sx + side_w * 0.5, by + 94.0, 16.0, Color::new(1.0, 0.42, 0.46, 1.0));
        }

        draw_text("K: King  Q: Queen", sx + 18.0, by + 138.0, 14.0, TEXT_MAIN);
        draw_text("R: Rook  B: Bishop", sx + 18.0, by + 160.0, 14.0, TEXT_MAIN);
        draw_text("N: Knight  P: Pawn", sx + 18.0, by + 182.0, 14.0, TEXT_MAIN);
        draw_text("Pawns promote to Q", sx + 18.0, by + 214.0, 13.0, TEXT_DIM);
    }
}
