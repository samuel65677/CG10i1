use crate::audio::{Sfx, SoundBank};
use crate::ui::{
    draw_button, draw_centered_text, draw_panel, Rng, ACCENT, PANEL_BG, PANEL_BORDER, TEXT_DIM,
    TEXT_MAIN,
};
use macroquad::prelude::*;

const CARD_W: f32 = 88.0;
const CARD_H: f32 = 122.0;
const GAP_X: f32 = 16.0;
const TOP_Y: f32 = 102.0;
const TAB_Y: f32 = 248.0;
const FACE_DOWN_OFFSET: f32 = 18.0;
const FACE_UP_OFFSET: f32 = 26.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Suit {
    Hearts,
    Diamonds,
    Clubs,
    Spades,
}

impl Suit {
    const ALL: [Suit; 4] = [Suit::Hearts, Suit::Diamonds, Suit::Clubs, Suit::Spades];

    fn is_red(self) -> bool {
        matches!(self, Suit::Hearts | Suit::Diamonds)
    }

    fn color(self) -> Color {
        if self.is_red() {
            Color::new(0.86, 0.16, 0.22, 1.0)
        } else {
            Color::new(0.12, 0.14, 0.20, 1.0)
        }
    }

    fn idx(self) -> usize {
        match self {
            Suit::Hearts => 0,
            Suit::Diamonds => 1,
            Suit::Clubs => 2,
            Suit::Spades => 3,
        }
    }
}

#[derive(Clone, Copy)]
struct Card {
    suit: Suit,
    rank: u8, // 1=A .. 13=K
    face_up: bool,
}

impl Card {
    fn rank_label(self) -> &'static str {
        match self.rank {
            1 => "A",
            2 => "2",
            3 => "3",
            4 => "4",
            5 => "5",
            6 => "6",
            7 => "7",
            8 => "8",
            9 => "9",
            10 => "10",
            11 => "J",
            12 => "Q",
            _ => "K",
        }
    }
}

#[derive(Clone)]
struct Snapshot {
    stock: Vec<Card>,
    waste: Vec<Card>,
    foundations: [Vec<Card>; 4],
    tableau: [Vec<Card>; 7],
    moves: u32,
    score: i32,
}

#[derive(Clone, Copy)]
enum DragSource {
    Waste,
    Foundation(usize),
    Tableau { col: usize, index: usize },
}

struct DragState {
    source: DragSource,
    cards: Vec<Card>,
    offset_x: f32,
    offset_y: f32,
}

pub struct SolitaireGame {
    stock: Vec<Card>,
    waste: Vec<Card>,
    foundations: [Vec<Card>; 4],
    tableau: [Vec<Card>; 7],
    history: Vec<Snapshot>,
    drag: Option<DragState>,
    moves: u32,
    score: i32,
    elapsed: f32,
    won: bool,
    last_click_time: f64,
    last_click_pos: (f32, f32),
    rng: Rng,
}

impl SolitaireGame {
    pub fn new() -> Self {
        let mut g = Self {
            stock: Vec::new(),
            waste: Vec::new(),
            foundations: [Vec::new(), Vec::new(), Vec::new(), Vec::new()],
            tableau: [
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
                Vec::new(),
            ],
            history: Vec::new(),
            drag: None,
            moves: 0,
            score: 0,
            elapsed: 0.0,
            won: false,
            last_click_time: -1.0,
            last_click_pos: (0.0, 0.0),
            rng: Rng::from_time(),
        };
        g.reset();
        g
    }

    pub fn score(&self) -> i32 {
        self.score
    }

    pub fn won(&self) -> bool {
        self.won
    }

    pub fn elapsed_secs(&self) -> u32 {
        self.elapsed.max(0.0) as u32
    }

    pub fn reset(&mut self) {
        let mut deck = Vec::with_capacity(52);
        for suit in Suit::ALL {
            for rank in 1..=13 {
                deck.push(Card {
                    suit,
                    rank,
                    face_up: false,
                });
            }
        }
        self.rng.shuffle(&mut deck);

        self.stock.clear();
        self.waste.clear();
        self.foundations = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
        self.tableau = [
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ];
        self.history.clear();
        self.drag = None;
        self.moves = 0;
        self.score = 0;
        self.elapsed = 0.0;
        self.won = false;

        for col in 0..7 {
            for row in 0..=col {
                let mut card = deck.pop().unwrap();
                card.face_up = row == col;
                self.tableau[col].push(card);
            }
        }
        self.stock = deck;
    }

    fn save_snapshot(&mut self) {
        self.history.push(Snapshot {
            stock: self.stock.clone(),
            waste: self.waste.clone(),
            foundations: self.foundations.clone(),
            tableau: self.tableau.clone(),
            moves: self.moves,
            score: self.score,
        });
        if self.history.len() > 80 {
            self.history.remove(0);
        }
    }

    fn undo(&mut self, sfx: &SoundBank) {
        if let Some(snap) = self.history.pop() {
            self.stock = snap.stock;
            self.waste = snap.waste;
            self.foundations = snap.foundations;
            self.tableau = snap.tableau;
            self.moves = snap.moves;
            self.score = snap.score;
            self.drag = None;
            self.won = false;
            sfx.play(Sfx::CardFlip);
        }
    }

    fn origin_x(&self) -> f32 {
        let total = 7.0 * CARD_W + 6.0 * GAP_X;
        (crate::ui::view_width() - total) * 0.5
    }

    fn col_x(&self, col: usize) -> f32 {
        self.origin_x() + col as f32 * (CARD_W + GAP_X)
    }

    fn card_y_in_col(&self, col: usize, idx: usize) -> f32 {
        let mut y = TOP_Y + (TAB_Y - TOP_Y);
        for i in 0..idx {
            if self.tableau[col][i].face_up {
                y += FACE_UP_OFFSET;
            } else {
                y += FACE_DOWN_OFFSET;
            }
        }
        y
    }

    fn can_place_on_foundation(&self, f_idx: usize, card: Card) -> bool {
        match self.foundations[f_idx].last() {
            None => card.rank == 1 && card.suit.idx() == f_idx,
            Some(top) => top.suit == card.suit && card.rank == top.rank + 1,
        }
    }

    fn can_place_on_tableau(&self, col: usize, card: Card) -> bool {
        match self.tableau[col].last() {
            None => card.rank == 13,
            Some(top) => top.face_up && top.suit.is_red() != card.suit.is_red() && card.rank + 1 == top.rank,
        }
    }

    fn reveal_top_of_tableau(&mut self, col: usize) {
        if let Some(top) = self.tableau[col].last_mut() {
            if !top.face_up {
                top.face_up = true;
                self.score += 5;
            }
        }
    }

    fn check_win(&mut self, sfx: &SoundBank) {
        if self.foundations.iter().all(|f| f.len() == 13) && !self.won {
            self.won = true;
            sfx.play(Sfx::Victory);
        }
    }

    fn try_auto_foundation(&mut self, source: DragSource, sfx: &SoundBank) -> bool {
        let card = match source {
            DragSource::Waste => self.waste.last().copied(),
            DragSource::Tableau { col, index } => {
                if index + 1 == self.tableau[col].len() {
                    self.tableau[col].last().copied()
                } else {
                    None
                }
            }
            DragSource::Foundation(_) => None,
        };
        let Some(card) = card else {
            return false;
        };
        let fi = card.suit.idx();
        if !self.can_place_on_foundation(fi, card) {
            return false;
        }
        self.save_snapshot();
        match source {
            DragSource::Waste => {
                self.waste.pop();
            }
            DragSource::Tableau { col, .. } => {
                self.tableau[col].pop();
                self.reveal_top_of_tableau(col);
            }
            DragSource::Foundation(_) => {}
        }
        self.foundations[fi].push(card);
        self.moves += 1;
        self.score += 10;
        sfx.play(Sfx::CardPlace);
        self.check_win(sfx);
        true
    }

    fn all_face_up(&self) -> bool {
        self.stock.is_empty()
            && self.waste.is_empty()
            && self
                .tableau
                .iter()
                .all(|col| col.iter().all(|c| c.face_up))
    }

    fn auto_complete_step(&mut self, sfx: &SoundBank) {
        for col in 0..7 {
            if let Some(card) = self.tableau[col].last().copied() {
                let fi = card.suit.idx();
                if self.can_place_on_foundation(fi, card) {
                    self.tableau[col].pop();
                    self.foundations[fi].push(card);
                    self.moves += 1;
                    self.score += 10;
                    sfx.play(Sfx::CardPlace);
                    self.check_win(sfx);
                    return;
                }
            }
        }
    }

    pub fn update(&mut self, dt: f32, sfx: &SoundBank) {
        if is_key_pressed(KeyCode::R) {
            sfx.play(Sfx::UiClick);
            self.reset();
            return;
        }
        if is_key_pressed(KeyCode::Z) {
            self.undo(sfx);
            return;
        }
        if !self.won {
            self.elapsed += dt;
        }

        let (mx, my) = crate::ui::view_mouse();
        let ox = self.origin_x();

        // Right-click quick send to foundation
        if crate::ui::ui_mouse_pressed(MouseButton::Right) && self.drag.is_none() && !self.won {
            let wx = ox + (CARD_W + GAP_X);
            if mx >= wx && mx <= wx + CARD_W && my >= TOP_Y && my <= TOP_Y + CARD_H {
                let _ = self.try_auto_foundation(DragSource::Waste, sfx);
                return;
            }
            for col in 0..7 {
                if let Some(idx) = self.hit_tableau_top(col, mx, my) {
                    let _ = self.try_auto_foundation(DragSource::Tableau { col, index: idx }, sfx);
                    return;
                }
            }
        }

        // Start drag / click
        if crate::ui::ui_mouse_pressed(MouseButton::Left) && !self.won {
            let now = get_time();
            let is_double = (now - self.last_click_time) < 0.35
                && (mx - self.last_click_pos.0).hypot(my - self.last_click_pos.1) < 18.0;
            self.last_click_time = now;
            self.last_click_pos = (mx, my);

            // Stock pile click
            if mx >= ox && mx <= ox + CARD_W && my >= TOP_Y && my <= TOP_Y + CARD_H {
                self.save_snapshot();
                if let Some(mut c) = self.stock.pop() {
                    c.face_up = true;
                    self.waste.push(c);
                    self.moves += 1;
                    sfx.play(Sfx::CardFlip);
                } else if !self.waste.is_empty() {
                    while let Some(mut c) = self.waste.pop() {
                        c.face_up = false;
                        self.stock.push(c);
                    }
                    self.score = (self.score - 20).max(0);
                    sfx.play(Sfx::CardFlip);
                }
                return;
            }

            // Waste pile
            let wx = ox + (CARD_W + GAP_X);
            if mx >= wx && mx <= wx + CARD_W && my >= TOP_Y && my <= TOP_Y + CARD_H {
                if let Some(card) = self.waste.last().copied() {
                    if is_double && self.try_auto_foundation(DragSource::Waste, sfx) {
                        return;
                    }
                    self.drag = Some(DragState {
                        source: DragSource::Waste,
                        cards: vec![card],
                        offset_x: mx - wx,
                        offset_y: my - TOP_Y,
                    });
                    return;
                }
            }

            // Foundations (allow dragging back out)
            for f in 0..4 {
                let fx = ox + (3 + f) as f32 * (CARD_W + GAP_X);
                if mx >= fx && mx <= fx + CARD_W && my >= TOP_Y && my <= TOP_Y + CARD_H {
                    if let Some(card) = self.foundations[f].last().copied() {
                        self.drag = Some(DragState {
                            source: DragSource::Foundation(f),
                            cards: vec![card],
                            offset_x: mx - fx,
                            offset_y: my - TOP_Y,
                        });
                        return;
                    }
                }
            }

            // Tableau columns (from top visible card down)
            for col in 0..7 {
                let cx = self.col_x(col);
                if mx < cx || mx > cx + CARD_W {
                    continue;
                }
                let len = self.tableau[col].len();
                for i in (0..len).rev() {
                    let cy = self.card_y_in_col(col, i);
                    let hit_h = if i + 1 == len {
                        CARD_H
                    } else if self.tableau[col][i].face_up {
                        FACE_UP_OFFSET
                    } else {
                        FACE_DOWN_OFFSET
                    };
                    if my >= cy && my <= cy + hit_h {
                        if self.tableau[col][i].face_up {
                            if is_double
                                && i + 1 == len
                                && self.try_auto_foundation(
                                    DragSource::Tableau { col, index: i },
                                    sfx,
                                )
                            {
                                return;
                            }
                            let cards = self.tableau[col][i..].to_vec();
                            self.drag = Some(DragState {
                                source: DragSource::Tableau { col, index: i },
                                cards,
                                offset_x: mx - cx,
                                offset_y: my - cy,
                            });
                        }
                        return;
                    }
                }
            }
        }

        // Release drag
        if crate::ui::ui_mouse_released(MouseButton::Left) {
            if let Some(drag) = self.drag.take() {
                let drop_cx = mx - drag.offset_x + CARD_W * 0.5;
                let drop_cy = my - drag.offset_y + CARD_H * 0.4;
                let lead = drag.cards[0];

                // Try foundation if single card
                if drag.cards.len() == 1 {
                    for f in 0..4 {
                        let fx = ox + (3 + f) as f32 * (CARD_W + GAP_X);
                        if drop_cx >= fx
                            && drop_cx <= fx + CARD_W
                            && drop_cy >= TOP_Y - 20.0
                            && drop_cy <= TOP_Y + CARD_H + 20.0
                            && self.can_place_on_foundation(f, lead)
                        {
                            self.apply_move(drag.source, MoveDest::Foundation(f), &drag.cards, sfx);
                            return;
                        }
                    }
                }

                // Try tableau columns
                for col in 0..7 {
                    if let DragSource::Tableau { col: scol, .. } = drag.source {
                        if scol == col {
                            continue;
                        }
                    }
                    let cx = self.col_x(col);
                    let bottom_y = if self.tableau[col].is_empty() {
                        TAB_Y
                    } else {
                        self.card_y_in_col(col, self.tableau[col].len() - 1)
                    };
                    if drop_cx >= cx - 10.0
                        && drop_cx <= cx + CARD_W + 10.0
                        && drop_cy >= TAB_Y - 20.0
                        && drop_cy <= bottom_y + CARD_H + 40.0
                        && self.can_place_on_tableau(col, lead)
                    {
                        self.apply_move(drag.source, MoveDest::Tableau(col), &drag.cards, sfx);
                        return;
                    }
                }
            }
        }
    }

    fn hit_tableau_top(&self, col: usize, mx: f32, my: f32) -> Option<usize> {
        let cx = self.col_x(col);
        if mx < cx || mx > cx + CARD_W || self.tableau[col].is_empty() {
            return None;
        }
        let idx = self.tableau[col].len() - 1;
        let cy = self.card_y_in_col(col, idx);
        if my >= cy && my <= cy + CARD_H && self.tableau[col][idx].face_up {
            Some(idx)
        } else {
            None
        }
    }

    fn apply_move(&mut self, src: DragSource, dst: MoveDest, cards: &[Card], sfx: &SoundBank) {
        self.save_snapshot();
        match src {
            DragSource::Waste => {
                self.waste.pop();
            }
            DragSource::Foundation(f) => {
                self.foundations[f].pop();
                self.score = (self.score - 10).max(0);
            }
            DragSource::Tableau { col, index } => {
                self.tableau[col].truncate(index);
                self.reveal_top_of_tableau(col);
            }
        }
        match dst {
            MoveDest::Foundation(f) => {
                self.foundations[f].extend_from_slice(cards);
                self.score += 10;
            }
            MoveDest::Tableau(col) => {
                self.tableau[col].extend_from_slice(cards);
                if matches!(src, DragSource::Waste) {
                    self.score += 5;
                }
            }
        }
        self.moves += 1;
        sfx.play(Sfx::CardPlace);
        self.check_win(sfx);
    }

    pub fn draw(&mut self, sfx: &SoundBank) {
        let sw = crate::ui::view_width();
        let sh = crate::ui::view_height();
        let ox = self.origin_x();
        let felt_w = 7.0 * CARD_W + 6.0 * GAP_X;

        // Felt table background accent (cristal esmeralda-aqua Aero)
        draw_panel(
            ox - 24.0,
            72.0,
            felt_w + 48.0,
            sh - 102.0,
            Color::new(0.06, 0.42, 0.34, 0.72),
            Color::new(0.76, 0.96, 0.92, 0.78),
        );

        // Top HUD inside felt
        draw_text(
            &format!("Moves: {}   Score: {}   Time: {:02}:{:02}", self.moves, self.score, (self.elapsed as u32) / 60, (self.elapsed as u32) % 60),
            ox,
            92.0,
            17.0,
            TEXT_MAIN,
        );

        if draw_button(ox + felt_w - 262.0, 74.0, 125.0, 26.0, "Undo (Z)", PANEL_BG, PANEL_BORDER, TEXT_MAIN) {
            self.undo(sfx);
        }
        if draw_button(ox + felt_w - 125.0, 74.0, 125.0, 26.0, "New Game (R)", PANEL_BG, PANEL_BORDER, TEXT_MAIN) {
            sfx.play(Sfx::UiClick);
            self.reset();
            return;
        }
        if self.all_face_up() && !self.won {
            if draw_button(ox + felt_w - 416.0, 74.0, 142.0, 26.0, "Auto-Complete", Color::new(0.18, 0.46, 0.34, 1.0), Color::new(0.35, 0.90, 0.55, 1.0), WHITE) {
                self.auto_complete_step(sfx);
            }
        }

        // Stock slot
        if let Some(_) = self.stock.last() {
            draw_card_back(ox, TOP_Y);
            draw_centered_text(&format!("{}", self.stock.len()), ox + CARD_W * 0.5, TOP_Y + CARD_H * 0.56, 20.0, WHITE);
        } else {
            draw_empty_slot(ox, TOP_Y, "DRAW");
        }

        // Waste slot
        let wx = ox + (CARD_W + GAP_X);
        draw_empty_slot(wx, TOP_Y, "");
        if let Some(card) = self.waste.last() {
            let skip = matches!(self.drag.as_ref().map(|d| d.source), Some(DragSource::Waste));
            if !skip {
                draw_card_face(*card, wx, TOP_Y);
            } else if self.waste.len() >= 2 {
                draw_card_face(self.waste[self.waste.len() - 2], wx, TOP_Y);
            }
        }

        // Foundation slots
        for (f, suit) in Suit::ALL.iter().enumerate() {
            let fx = ox + (3 + f) as f32 * (CARD_W + GAP_X);
            draw_empty_slot(fx, TOP_Y, "");
            draw_suit_icon(*suit, fx + CARD_W * 0.5, TOP_Y + CARD_H * 0.5, 22.0, Color::new(1.0, 1.0, 1.0, 0.22));
            let skip = matches!(self.drag.as_ref().map(|d| d.source), Some(DragSource::Foundation(sf)) if sf == f);
            let show_idx = if skip {
                self.foundations[f].len().checked_sub(2)
            } else {
                self.foundations[f].len().checked_sub(1)
            };
            if let Some(idx) = show_idx {
                draw_card_face(self.foundations[f][idx], fx, TOP_Y);
            }
        }

        // Tableau columns
        for col in 0..7 {
            let cx = self.col_x(col);
            draw_empty_slot(cx, TAB_Y, "K");
            let mut y = TAB_Y;
            for (i, card) in self.tableau[col].iter().enumerate() {
                let being_dragged = matches!(
                    self.drag.as_ref().map(|d| d.source),
                    Some(DragSource::Tableau { col: sc, index: si }) if sc == col && i >= si
                );
                if being_dragged {
                    break;
                }
                if card.face_up {
                    draw_card_face(*card, cx, y);
                    y += FACE_UP_OFFSET;
                } else {
                    draw_card_back(cx, y);
                    y += FACE_DOWN_OFFSET;
                }
            }
        }

        // Dragged stack on top
        if let Some(drag) = &self.drag {
            let (mx, my) = crate::ui::view_mouse();
            let dx = mx - drag.offset_x;
            let dy = my - drag.offset_y;
            for (i, card) in drag.cards.iter().enumerate() {
                draw_card_face(*card, dx, dy + i as f32 * FACE_UP_OFFSET);
            }
        }

        if self.won {
            draw_rectangle(0.0, 60.0, sw, sh - 60.0, Color::new(0.0, 0.0, 0.0, 0.65));
            draw_centered_text("SOLITAIRE COMPLETE!", sw * 0.5, 290.0, 40.0, Color::new(0.98, 0.84, 0.22, 1.0));
            draw_centered_text(
                &format!("Moves: {}   Score: {}", self.moves, self.score),
                sw * 0.5,
                340.0,
                24.0,
                TEXT_MAIN,
            );
            if draw_button(
                sw * 0.5 - 105.0,
                376.0,
                210.0,
                46.0,
                "Play Again",
                Color::new(0.18, 0.42, 0.72, 1.0),
                ACCENT,
                WHITE,
            ) {
                sfx.play(Sfx::UiClick);
                self.reset();
            }
        }
    }
}

enum MoveDest {
    Foundation(usize),
    Tableau(usize),
}

fn draw_empty_slot(x: f32, y: f32, label: &str) {
    draw_rectangle(x, y, CARD_W, CARD_H, Color::new(0.03, 0.14, 0.10, 0.65));
    draw_rectangle_lines(x, y, CARD_W, CARD_H, 2.0, Color::new(0.32, 0.62, 0.46, 0.55));
    if !label.is_empty() {
        draw_centered_text(label, x + CARD_W * 0.5, y + CARD_H * 0.55, 18.0, Color::new(0.55, 0.80, 0.66, 0.55));
    }
}

fn draw_card_back(x: f32, y: f32) {
    draw_rectangle(x + 2.0, y + 3.0, CARD_W, CARD_H, Color::new(0.0, 0.0, 0.0, 0.30));
    draw_rectangle(x, y, CARD_W, CARD_H, Color::new(0.95, 0.96, 0.98, 1.0));
    draw_rectangle(x + 5.0, y + 5.0, CARD_W - 10.0, CARD_H - 10.0, Color::new(0.16, 0.30, 0.64, 1.0));
    draw_rectangle_lines(x + 10.0, y + 10.0, CARD_W - 20.0, CARD_H - 20.0, 2.0, Color::new(0.42, 0.64, 0.96, 0.7));
    draw_rectangle_lines(x, y, CARD_W, CARD_H, 1.5, Color::new(0.20, 0.24, 0.30, 1.0));
}

pub fn draw_card_face_pub(x: f32, y: f32, w: f32, h: f32) {
    draw_rectangle(x + 2.0, y + 3.0, w, h, Color::new(0.0, 0.0, 0.0, 0.28));
    draw_rectangle(x, y, w, h, Color::new(0.97, 0.97, 0.99, 1.0));
    draw_rectangle_lines(x, y, w, h, 2.0, Color::new(0.20, 0.24, 0.30, 1.0));
    draw_text("A", x + 8.0, y + 24.0, 24.0, Color::new(0.86, 0.16, 0.22, 1.0));
    draw_suit_icon(Suit::Hearts, x + w * 0.5, y + h * 0.55, w * 0.25, Color::new(0.86, 0.16, 0.22, 1.0));
}

fn draw_card_face(card: Card, x: f32, y: f32) {
    draw_rectangle(x + 2.0, y + 3.0, CARD_W, CARD_H, Color::new(0.0, 0.0, 0.0, 0.28));
    draw_rectangle(x, y, CARD_W, CARD_H, Color::new(0.97, 0.97, 0.99, 1.0));
    draw_rectangle_lines(x, y, CARD_W, CARD_H, 1.5, Color::new(0.22, 0.25, 0.32, 1.0));

    let col = card.suit.color();
    let label = card.rank_label();
    draw_text(label, x + 8.0, y + 23.0, 22.0, col);
    draw_suit_icon(card.suit, x + CARD_W - 18.0, y + 16.0, 8.0, col);

    // Big center suit icon
    draw_suit_icon(card.suit, x + CARD_W * 0.5, y + CARD_H * 0.56, 20.0, col);

    // Bottom-right corner rank
    let d = measure_text(label, None, 18, 1.0);
    draw_text(label, x + CARD_W - d.width - 8.0, y + CARD_H - 9.0, 18.0, col);
}

fn draw_suit_icon(suit: Suit, cx: f32, cy: f32, size: f32, color: Color) {
    match suit {
        Suit::Hearts => {
            let r = size * 0.42;
            draw_circle(cx - r * 0.72, cy - r * 0.45, r, color);
            draw_circle(cx + r * 0.72, cy - r * 0.45, r, color);
            draw_triangle(
                vec2(cx - r * 1.65, cy - r * 0.15),
                vec2(cx + r * 1.65, cy - r * 0.15),
                vec2(cx, cy + size * 0.95),
                color,
            );
        }
        Suit::Diamonds => {
            draw_triangle(
                vec2(cx, cy - size),
                vec2(cx + size * 0.72, cy),
                vec2(cx - size * 0.72, cy),
                color,
            );
            draw_triangle(
                vec2(cx, cy + size),
                vec2(cx + size * 0.72, cy),
                vec2(cx - size * 0.72, cy),
                color,
            );
        }
        Suit::Spades => {
            let r = size * 0.40;
            draw_triangle(
                vec2(cx, cy - size * 0.98),
                vec2(cx + r * 1.65, cy + r * 0.25),
                vec2(cx - r * 1.65, cy + r * 0.25),
                color,
            );
            draw_circle(cx - r * 0.72, cy + r * 0.35, r, color);
            draw_circle(cx + r * 0.72, cy + r * 0.35, r, color);
            draw_triangle(
                vec2(cx, cy + r * 0.3),
                vec2(cx - r * 0.65, cy + size * 0.98),
                vec2(cx + r * 0.65, cy + size * 0.98),
                color,
            );
        }
        Suit::Clubs => {
            let r = size * 0.38;
            draw_circle(cx, cy - r * 0.95, r, color);
            draw_circle(cx - r * 0.92, cy + r * 0.28, r, color);
            draw_circle(cx + r * 0.92, cy + r * 0.28, r, color);
            draw_triangle(
                vec2(cx, cy + r * 0.1),
                vec2(cx - r * 0.60, cy + size * 0.98),
                vec2(cx + r * 0.60, cy + size * 0.98),
                color,
            );
        }
    }
}
