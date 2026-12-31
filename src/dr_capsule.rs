use crate::audio::{Sfx, SoundBank};
use crate::ui::{
    draw_button, draw_centered_text, draw_panel, Rng, ACCENT, PANEL_BG, PANEL_BORDER, TEXT_DIM,
    TEXT_MAIN,
};
use macroquad::prelude::*;

const COLS: usize = 8;
const ROWS: usize = 16;
const CELL: f32 = 30.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PillColor {
    Red,
    Yellow,
    Blue,
}

impl PillColor {
    fn from_idx(i: usize) -> Self {
        match i % 3 {
            0 => PillColor::Red,
            1 => PillColor::Yellow,
            _ => PillColor::Blue,
        }
    }

    fn rgb(self) -> Color {
        match self {
            PillColor::Red => Color::new(0.96, 0.27, 0.34, 1.0),
            PillColor::Yellow => Color::new(0.98, 0.84, 0.18, 1.0),
            PillColor::Blue => Color::new(0.24, 0.62, 0.98, 1.0),
        }
    }

    fn dark(self) -> Color {
        let c = self.rgb();
        Color::new(c.r * 0.55, c.g * 0.55, c.b * 0.55, 1.0)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CellKind {
    Virus,
    Half { link_id: u32, dx: i8, dy: i8 },
}

#[derive(Clone, Copy)]
struct BottleCell {
    color: PillColor,
    kind: CellKind,
}

#[derive(Clone, Copy)]
struct Capsule {
    x: i32,
    y: i32,
    // false = horizontal (x,y) & (x+1,y), true = vertical (x,y) & (x,y-1)
    vertical: bool,
    c1: PillColor,
    c2: PillColor,
}

impl Capsule {
    fn positions(self) -> [(i32, i32, PillColor); 2] {
        if self.vertical {
            [(self.x, self.y, self.c1), (self.x, self.y - 1, self.c2)]
        } else {
            [(self.x, self.y, self.c1), (self.x + 1, self.y, self.c2)]
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    FallingCapsule,
    Clearing,
    Cascading,
    Won,
    GameOver,
}

pub struct DrCapsuleGame {
    grid: [[Option<BottleCell>; COLS]; ROWS],
    active: Capsule,
    next_colors: (PillColor, PillColor),
    next_link_id: u32,
    level: u32,
    score: u32,
    combo: u32,
    phase: Phase,
    fall_timer: f32,
    clear_timer: f32,
    cascade_timer: f32,
    clear_marks: Vec<(usize, usize)>,
    move_dir: i32,
    move_held: f32,
    move_rep: f32,
    paused: bool,
    hard_drop_enabled: bool,
    rng: Rng,
}

impl DrCapsuleGame {
    pub fn new() -> Self {
        let mut g = Self {
            grid: [[None; COLS]; ROWS],
            active: Capsule {
                x: 3,
                y: 1,
                vertical: false,
                c1: PillColor::Red,
                c2: PillColor::Blue,
            },
            next_colors: (PillColor::Yellow, PillColor::Red),
            next_link_id: 1,
            level: 1,
            score: 0,
            combo: 0,
            phase: Phase::FallingCapsule,
            fall_timer: 0.0,
            clear_timer: 0.0,
            cascade_timer: 0.0,
            clear_marks: Vec::new(),
            move_dir: 0,
            move_held: 0.0,
            move_rep: 0.0,
            paused: false,
            hard_drop_enabled: true,
            rng: Rng::from_time(),
        };
        g.start_level(1);
        g
    }

    pub fn score(&self) -> u32 {
        self.score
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

    pub fn start_level(&mut self, level: u32) {
        self.level = level.clamp(1, 20);
        self.grid = [[None; COLS]; ROWS];
        self.clear_marks.clear();
        self.combo = 0;
        self.paused = false;
        self.fall_timer = 0.0;
        self.clear_timer = 0.0;
        self.cascade_timer = 0.0;
        self.next_link_id = 1;

        let virus_count = (4 + self.level * 4).min(48) as usize;
        let top_row = (10 - (self.level as i32 / 3)).clamp(4, 10) as usize;

        let mut positions = Vec::new();
        for r in top_row..ROWS {
            for c in 0..COLS {
                positions.push((r, c));
            }
        }
        self.rng.shuffle(&mut positions);

        let mut placed = 0usize;
        for (r, c) in positions {
            if placed >= virus_count {
                break;
            }
            let color = PillColor::from_idx(self.rng.gen_range(3));
            // Avoid starting with 3+ viruses in a row
            if self.would_make_triple_virus(r, c, color) {
                continue;
            }
            self.grid[r][c] = Some(BottleCell {
                color,
                kind: CellKind::Virus,
            });
            placed += 1;
        }

        self.next_colors = (
            PillColor::from_idx(self.rng.gen_range(3)),
            PillColor::from_idx(self.rng.gen_range(3)),
        );
        self.spawn_capsule();
        self.phase = Phase::FallingCapsule;
    }

    fn would_make_triple_virus(&self, r: usize, c: usize, color: PillColor) -> bool {
        let mut h = 1;
        if c > 0 && self.grid[r][c - 1].map(|x| x.color) == Some(color) {
            h += 1;
            if c > 1 && self.grid[r][c - 2].map(|x| x.color) == Some(color) {
                h += 1;
            }
        }
        if c + 1 < COLS && self.grid[r][c + 1].map(|x| x.color) == Some(color) {
            h += 1;
            if c + 2 < COLS && self.grid[r][c + 2].map(|x| x.color) == Some(color) {
                h += 1;
            }
        }
        let mut v = 1;
        if r > 0 && self.grid[r - 1][c].map(|x| x.color) == Some(color) {
            v += 1;
            if r > 1 && self.grid[r - 2][c].map(|x| x.color) == Some(color) {
                v += 1;
            }
        }
        if r + 1 < ROWS && self.grid[r + 1][c].map(|x| x.color) == Some(color) {
            v += 1;
            if r + 2 < ROWS && self.grid[r + 2][c].map(|x| x.color) == Some(color) {
                v += 1;
            }
        }
        h >= 3 || v >= 3
    }

    fn virus_count(&self) -> usize {
        self.grid
            .iter()
            .flat_map(|row| row.iter())
            .filter(|c| matches!(c, Some(BottleCell { kind: CellKind::Virus, .. })))
            .count()
    }

    pub fn is_danger(&self) -> bool {
        if self.phase == Phase::GameOver || self.phase == Phase::Won {
            return false;
        }
        for r in 0..4 {
            if self.grid[r].iter().any(|c| c.is_some()) {
                return true;
            }
        }
        false
    }

    fn spawn_capsule(&mut self) {
        let (c1, c2) = self.next_colors;
        self.next_colors = (
            PillColor::from_idx(self.rng.gen_range(3)),
            PillColor::from_idx(self.rng.gen_range(3)),
        );
        self.active = Capsule {
            x: 3,
            y: 0,
            vertical: false,
            c1,
            c2,
        };
        self.fall_timer = 0.0;
        self.combo = 0;
        if !self.fits(self.active) {
            self.phase = Phase::GameOver;
        }
    }

    fn fits(&self, cap: Capsule) -> bool {
        for (px, py, _) in cap.positions() {
            if px < 0 || px >= COLS as i32 || py >= ROWS as i32 {
                return false;
            }
            if py >= 0 && self.grid[py as usize][px as usize].is_some() {
                return false;
            }
        }
        true
    }

    fn fall_interval(&self) -> f32 {
        (0.68 - self.level as f32 * 0.025).max(0.14)
    }

    fn lock_capsule(&mut self, sfx: &SoundBank) {
        let link_id = self.next_link_id;
        self.next_link_id += 1;
        let [(x1, y1, c1), (x2, y2, c2)] = self.active.positions();
        let dx = (x2 - x1) as i8;
        let dy = (y2 - y1) as i8;

        if y1 >= 0 && y1 < ROWS as i32 && x1 >= 0 && x1 < COLS as i32 {
            self.grid[y1 as usize][x1 as usize] = Some(BottleCell {
                color: c1,
                kind: CellKind::Half { link_id, dx, dy },
            });
        }
        if y2 >= 0 && y2 < ROWS as i32 && x2 >= 0 && x2 < COLS as i32 {
            self.grid[y2 as usize][x2 as usize] = Some(BottleCell {
                color: c2,
                kind: CellKind::Half {
                    link_id,
                    dx: -dx,
                    dy: -dy,
                },
            });
        }
        sfx.play(Sfx::Drop);
        self.scan_matches(sfx);
    }

    fn scan_matches(&mut self, sfx: &SoundBank) {
        let mut mark = [[false; COLS]; ROWS];

        // Horizontal runs >= 4
        for r in 0..ROWS {
            let mut c = 0;
            while c < COLS {
                if let Some(cell) = self.grid[r][c] {
                    let mut end = c + 1;
                    while end < COLS
                        && self.grid[r][end].map(|x| x.color) == Some(cell.color)
                    {
                        end += 1;
                    }
                    if end - c >= 4 {
                        for k in c..end {
                            mark[r][k] = true;
                        }
                    }
                    c = end;
                } else {
                    c += 1;
                }
            }
        }

        // Vertical runs >= 4
        for c in 0..COLS {
            let mut r = 0;
            while r < ROWS {
                if let Some(cell) = self.grid[r][c] {
                    let mut end = r + 1;
                    while end < ROWS
                        && self.grid[end][c].map(|x| x.color) == Some(cell.color)
                    {
                        end += 1;
                    }
                    if end - r >= 4 {
                        for k in r..end {
                            mark[k][c] = true;
                        }
                    }
                    r = end;
                } else {
                    r += 1;
                }
            }
        }

        let mut list = Vec::new();
        for r in 0..ROWS {
            for c in 0..COLS {
                if mark[r][c] {
                    list.push((r, c));
                }
            }
        }

        if !list.is_empty() {
            self.combo += 1;
            let has_virus = list
                .iter()
                .any(|&(r, c)| matches!(self.grid[r][c], Some(BottleCell { kind: CellKind::Virus, .. })));
            if self.combo >= 2 {
                sfx.play(Sfx::Combo);
            } else if has_virus {
                sfx.play(Sfx::VirusPop);
            } else {
                sfx.play(Sfx::LineClear);
            }
            self.clear_marks = list;
            self.clear_timer = 0.28;
            self.phase = Phase::Clearing;
        } else if self.virus_count() == 0 {
            self.phase = Phase::Won;
            sfx.play(Sfx::Victory);
        } else {
            self.spawn_capsule();
            if self.phase == Phase::GameOver {
                sfx.play(Sfx::GameOver);
            } else {
                self.phase = Phase::FallingCapsule;
            }
        }
    }

    fn execute_clear(&mut self) {
        let mut viruses_cleared = 0u32;
        for &(r, c) in &self.clear_marks {
            if let Some(cell) = self.grid[r][c] {
                if matches!(cell.kind, CellKind::Virus) {
                    viruses_cleared += 1;
                }
                // Break partner link if it exists
                if let CellKind::Half { link_id: _, dx, dy } = cell.kind {
                    if dx != 0 || dy != 0 {
                        let pr = r as i32 + dy as i32;
                        let pc = c as i32 + dx as i32;
                        if pr >= 0 && pr < ROWS as i32 && pc >= 0 && pc < COLS as i32 {
                            if let Some(partner) = self.grid[pr as usize][pc as usize].as_mut() {
                                if let CellKind::Half { link_id: pid, .. } = partner.kind {
                                    partner.kind = CellKind::Half {
                                        link_id: pid,
                                        dx: 0,
                                        dy: 0,
                                    };
                                }
                            }
                        }
                    }
                }
            }
            self.grid[r][c] = None;
        }

        let cleared_count = self.clear_marks.len() as u32;
        let mult = self.combo.max(1);
        self.score += (cleared_count * 40 + viruses_cleared * 120) * mult;
        self.clear_marks.clear();
        self.cascade_timer = 0.0;
        self.phase = Phase::Cascading;
    }

    fn step_gravity(&mut self) -> bool {
        let mut moved = false;
        // Traverse from bottom to top so falling pieces settle naturally
        for r in (0..ROWS - 1).rev() {
            for c in 0..COLS {
                let Some(cell) = self.grid[r][c] else {
                    continue;
                };
                match cell.kind {
                    CellKind::Virus => continue,
                    CellKind::Half { dx, dy, .. } => {
                        if dx == 0 && dy == 0 {
                            // Standalone half
                            if self.grid[r + 1][c].is_none() {
                                self.grid[r + 1][c] = Some(cell);
                                self.grid[r][c] = None;
                                moved = true;
                            }
                        } else if dx == 1 && dy == 0 {
                            // Left half of horizontal pair: move pair together
                            if c + 1 < COLS
                                && self.grid[r + 1][c].is_none()
                                && self.grid[r + 1][c + 1].is_none()
                            {
                                let partner = self.grid[r][c + 1];
                                self.grid[r + 1][c] = Some(cell);
                                self.grid[r + 1][c + 1] = partner;
                                self.grid[r][c] = None;
                                self.grid[r][c + 1] = None;
                                moved = true;
                            }
                        } else if dx == 0 && dy == -1 {
                            // Bottom half of vertical pair: move pair together
                            if r > 0 && self.grid[r + 1][c].is_none() {
                                let top = self.grid[r - 1][c];
                                self.grid[r + 1][c] = Some(cell);
                                self.grid[r][c] = top;
                                self.grid[r - 1][c] = None;
                                moved = true;
                            }
                        }
                    }
                }
            }
        }
        moved
    }

    fn try_rotate(&mut self, swap_colors: bool, sfx: &SoundBank) {
        let mut cand = self.active;
        if swap_colors {
            // CCW swap when toggling orientation
            if cand.vertical {
                std::mem::swap(&mut cand.c1, &mut cand.c2);
            }
        } else if !cand.vertical {
            std::mem::swap(&mut cand.c1, &mut cand.c2);
        }
        cand.vertical = !cand.vertical;

        if self.fits(cand) {
            self.active = cand;
            sfx.play(Sfx::Rotate);
            return;
        }
        // Simple left wall kick when switching to horizontal
        if !cand.vertical {
            cand.x -= 1;
            if self.fits(cand) {
                self.active = cand;
                sfx.play(Sfx::Rotate);
            }
        }
    }

    pub fn update(&mut self, dt: f32, sfx: &SoundBank) {
        if is_key_pressed(KeyCode::R) {
            sfx.play(Sfx::UiClick);
            self.score = 0;
            self.start_level(self.level);
            return;
        }
        if is_key_pressed(KeyCode::P) && self.phase == Phase::FallingCapsule {
            self.paused = !self.paused;
            sfx.play(Sfx::UiClick);
            return;
        }
        if self.paused {
            return;
        }

        match self.phase {
            Phase::Clearing => {
                self.clear_timer -= dt;
                if self.clear_timer <= 0.0 {
                    self.execute_clear();
                }
            }
            Phase::Cascading => {
                self.cascade_timer += dt;
                if self.cascade_timer >= 0.095 {
                    self.cascade_timer = 0.0;
                    if !self.step_gravity() {
                        self.scan_matches(sfx);
                    }
                }
            }
            Phase::Won => {
                if is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Space)
                    || crate::gamepad::confirm_pressed()
                {
                    sfx.play(Sfx::UiClick);
                    self.start_level(self.level + 1);
                }
            }
            Phase::GameOver => {
                if is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Space)
                    || crate::gamepad::confirm_pressed()
                {
                    sfx.play(Sfx::UiClick);
                    self.score = 0;
                    self.start_level(self.level);
                }
            }
            Phase::FallingCapsule => {
                if is_key_pressed(KeyCode::Up)
                    || is_key_pressed(KeyCode::W)
                    || is_key_pressed(KeyCode::X)
                    || crate::gamepad::up_pressed()
                    || crate::gamepad::confirm_pressed()
                    || crate::gamepad::alt_pressed()
                {
                    self.try_rotate(false, sfx);
                }
                if is_key_pressed(KeyCode::Z)
                    || crate::gamepad::top_pressed()
                    || crate::gamepad::lb_pressed()
                {
                    self.try_rotate(true, sfx);
                }

                // Horizontal move with repeat
                let left = is_key_down(KeyCode::Left) || is_key_down(KeyCode::A) || crate::gamepad::left_down();
                let right = is_key_down(KeyCode::Right) || is_key_down(KeyCode::D) || crate::gamepad::right_down();
                let dir = match (left, right) {
                    (true, false) => -1,
                    (false, true) => 1,
                    _ => 0,
                };
                if dir != self.move_dir {
                    self.move_dir = dir;
                    self.move_held = 0.0;
                    self.move_rep = 0.0;
                    if dir != 0 {
                        let cand = Capsule {
                            x: self.active.x + dir,
                            ..self.active
                        };
                        if self.fits(cand) {
                            self.active = cand;
                            sfx.play(Sfx::Move);
                        }
                    }
                } else if dir != 0 {
                    self.move_held += dt;
                    if self.move_held > 0.16 {
                        self.move_rep += dt;
                        if self.move_rep >= 0.06 {
                            self.move_rep = 0.0;
                            let cand = Capsule {
                                x: self.active.x + dir,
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
                    && (is_key_pressed(KeyCode::Space) || crate::gamepad::cancel_pressed())
                {
                    while self.fits(Capsule {
                        y: self.active.y + 1,
                        ..self.active
                    }) {
                        self.active.y += 1;
                    }
                    self.lock_capsule(sfx);
                    return;
                }

                // Soft drop & gravity
                let soft = is_key_down(KeyCode::Down) || is_key_down(KeyCode::S);
                let interval = if soft { 0.055 } else { self.fall_interval() };
                self.fall_timer += dt;
                if self.fall_timer >= interval {
                    self.fall_timer = 0.0;
                    let cand = Capsule {
                        y: self.active.y + 1,
                        ..self.active
                    };
                    if self.fits(cand) {
                        self.active = cand;
                    } else {
                        self.lock_capsule(sfx);
                    }
                }
            }
        }
    }

    pub fn draw(&mut self, sfx: &SoundBank) -> bool {
        let board_w = COLS as f32 * CELL;
        let board_h = ROWS as f32 * CELL;
        let bx = (crate::ui::view_width() - board_w) * 0.5;
        let by = (crate::ui::view_height() - board_h).max(140.0) * 0.5 + 22.0;

        // Bottle neck & glass border
        draw_panel(bx + CELL * 2.5, by - 28.0, CELL * 3.0, 28.0, Color::new(0.06, 0.08, 0.12, 1.0), Color::new(0.55, 0.72, 0.90, 1.0));
        draw_panel(bx - 6.0, by - 6.0, board_w + 12.0, board_h + 12.0, Color::new(0.04, 0.06, 0.10, 1.0), Color::new(0.55, 0.72, 0.90, 1.0));

        // Left panel: Controls & Level selector
        let lx = bx - 220.0;
        draw_panel(lx, by, 192.0, 130.0, PANEL_BG, PANEL_BORDER);
        draw_centered_text("VIRUS LEVEL", lx + 96.0, by + 26.0, 17.0, TEXT_DIM);
        draw_centered_text(&format!("{}", self.level), lx + 96.0, by + 64.0, 34.0, ACCENT);
        if draw_button(lx + 18.0, by + 80.0, 70.0, 34.0, "-", PANEL_BG, PANEL_BORDER, TEXT_MAIN) && self.level > 1 {
            sfx.play(Sfx::UiClick);
            self.score = 0;
            self.start_level(self.level - 1);
            return false;
        }
        if draw_button(lx + 104.0, by + 80.0, 70.0, 34.0, "+", PANEL_BG, PANEL_BORDER, TEXT_MAIN) && self.level < 20 {
            sfx.play(Sfx::UiClick);
            self.score = 0;
            self.start_level(self.level + 1);
            return false;
        }

        draw_panel(lx, by + 150.0, 192.0, 250.0, PANEL_BG, PANEL_BORDER);
        draw_centered_text("GOAL", lx + 96.0, by + 178.0, 17.0, ACCENT);
        let info = [
            "Match 4 of the same",
            "color horizontally",
            "or vertically to",
            "clear all viruses!",
        ];
        for (i, line) in info.iter().enumerate() {
            draw_text(line, lx + 14.0, by + 216.0 + i as f32 * 24.0, 15.0, TEXT_DIM);
        }

        // Right panel: Next Capsule & Stats
        let rx = bx + board_w + 28.0;
        draw_panel(rx, by, 192.0, 125.0, PANEL_BG, PANEL_BORDER);
        draw_centered_text("NEXT", rx + 96.0, by + 26.0, 17.0, TEXT_DIM);
        self.draw_capsule_segment(rx + 62.0, by + 54.0, self.next_colors.0, 1, 0);
        self.draw_capsule_segment(rx + 62.0 + CELL, by + 54.0, self.next_colors.1, -1, 0);

        let vcount = self.virus_count();
        draw_panel(rx, by + 145.0, 192.0, 195.0, PANEL_BG, PANEL_BORDER);
        draw_text("VIRUSES", rx + 18.0, by + 178.0, 16.0, TEXT_DIM);
        draw_text(&format!("{}", vcount), rx + 18.0, by + 212.0, 32.0, Color::new(0.96, 0.34, 0.36, 1.0));
        draw_text("SCORE", rx + 18.0, by + 250.0, 16.0, TEXT_DIM);
        draw_text(&format!("{}", self.score), rx + 18.0, by + 282.0, 28.0, ACCENT);
        if self.combo >= 2 {
            draw_text(
                &format!("COMBO x{}!", self.combo),
                rx + 18.0,
                by + 318.0,
                22.0,
                Color::new(0.98, 0.84, 0.18, 1.0),
            );
        }

        // Draw grid cells
        let t = get_time();
        for r in 0..ROWS {
            for c in 0..COLS {
                let px = bx + c as f32 * CELL;
                let py = by + r as f32 * CELL;
                draw_rectangle_lines(px, py, CELL, CELL, 1.0, Color::new(0.11, 0.14, 0.22, 1.0));

                if let Some(cell) = self.grid[r][c] {
                    let clearing = self.phase == Phase::Clearing && self.clear_marks.contains(&(r, c));
                    if clearing {
                        let blink = ((t * 20.0) as i32) % 2 == 0;
                        let col = if blink { WHITE } else { cell.color.rgb() };
                        draw_circle(px + CELL * 0.5, py + CELL * 0.5, CELL * 0.42, col);
                    } else {
                        match cell.kind {
                            CellKind::Virus => self.draw_virus(px, py, cell.color, t),
                            CellKind::Half { dx, dy, .. } => {
                                self.draw_capsule_segment(px, py, cell.color, dx, dy);
                            }
                        }
                    }
                }
            }
        }

        // Active falling capsule
        if self.phase == Phase::FallingCapsule {
            let [(x1, y1, c1), (x2, y2, c2)] = self.active.positions();
            let dx = (x2 - x1) as i8;
            let dy = (y2 - y1) as i8;
            if y1 >= 0 {
                self.draw_capsule_segment(bx + x1 as f32 * CELL, by + y1 as f32 * CELL, c1, dx, dy);
            }
            if y2 >= 0 {
                self.draw_capsule_segment(bx + x2 as f32 * CELL, by + y2 as f32 * CELL, c2, -dx, -dy);
            }
        }

        // Overlays
        if self.paused {
            draw_rectangle(bx, by, board_w, board_h, Color::new(0.0, 0.0, 0.0, 0.65));
            draw_centered_text("PAUSED", bx + board_w * 0.5, by + board_h * 0.48, 36.0, TEXT_MAIN);
        } else if self.phase == Phase::Won {
            draw_rectangle(bx, by, board_w, board_h, Color::new(0.0, 0.0, 0.0, 0.72));
            draw_centered_text("LEVEL CLEARED!", bx + board_w * 0.5, by + board_h * 0.40, 28.0, Color::new(0.32, 0.92, 0.54, 1.0));
            draw_centered_text(&format!("Score: {}", self.score), bx + board_w * 0.5, by + board_h * 0.48, 22.0, TEXT_MAIN);
            if draw_button(
                bx + 36.0,
                by + board_h * 0.55,
                board_w - 72.0,
                44.0,
                "Next Level",
                Color::new(0.18, 0.46, 0.34, 1.0),
                Color::new(0.32, 0.92, 0.54, 1.0),
                WHITE,
            ) {
                sfx.play(Sfx::UiClick);
                self.start_level(self.level + 1);
            }
        } else if self.phase == Phase::GameOver {
            draw_rectangle(bx, by, board_w, board_h, Color::new(0.0, 0.0, 0.0, 0.72));
            draw_centered_text("BOTTLE FULL", bx + board_w * 0.5, by + board_h * 0.36, 30.0, Color::new(0.96, 0.32, 0.34, 1.0));
            draw_centered_text(&format!("Score: {}", self.score), bx + board_w * 0.5, by + board_h * 0.44, 22.0, TEXT_MAIN);
            if draw_button(
                bx + 36.0,
                by + board_h * 0.50,
                board_w - 72.0,
                42.0,
                "Retry",
                Color::new(0.14, 0.58, 0.38, 0.92),
                Color::new(0.84, 1.0, 0.90, 0.90),
                WHITE,
            ) || crate::gamepad::confirm_pressed()
            {
                sfx.play(Sfx::UiClick);
                self.score = 0;
                self.start_level(self.level);
            }
            if draw_button(
                bx + 36.0,
                by + board_h * 0.50 + 54.0,
                board_w - 72.0,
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

    fn draw_capsule_segment(&self, x: f32, y: f32, color: PillColor, dx: i8, dy: i8) {
        let cx = x + CELL * 0.5;
        let cy = y + CELL * 0.5;
        let r = CELL * 0.42;
        let base = color.rgb();
        let dark = color.dark();
        let gloss = Color::new(1.0, 1.0, 1.0, 0.52);

        // Soft drop shadow
        draw_circle(cx, cy + 2.0, r, Color::new(0.0, 0.06, 0.14, 0.32));

        // Outer pill shape connecting to neighbor if linked
        if dx == 1 {
            draw_rectangle(cx, cy - r, CELL * 0.52, r * 2.0, base);
            draw_rectangle(cx, cy - r + 2.0, CELL * 0.52, r * 0.65, Color::new(1.0, 1.0, 1.0, 0.24));
            draw_line(cx, cy + r - 2.0, cx + CELL * 0.5, cy + r - 2.0, 3.0, dark);
            draw_line(cx, cy - r + 1.5, cx + CELL * 0.5, cy - r + 1.5, 1.5, Color::new(1.0, 1.0, 1.0, 0.45));
        } else if dx == -1 {
            draw_rectangle(x, cy - r, CELL * 0.5, r * 2.0, base);
            draw_rectangle(x, cy - r + 2.0, CELL * 0.5, r * 0.65, Color::new(1.0, 1.0, 1.0, 0.24));
            draw_line(x, cy + r - 2.0, cx, cy + r - 2.0, 3.0, dark);
            draw_line(x, cy - r + 1.5, cx, cy - r + 1.5, 1.5, Color::new(1.0, 1.0, 1.0, 0.45));
        } else if dy == 1 {
            draw_rectangle(cx - r, cy, r * 2.0, CELL * 0.52, base);
            draw_rectangle(cx - r + 2.0, cy, r * 0.55, CELL * 0.52, Color::new(1.0, 1.0, 1.0, 0.22));
            draw_line(cx + r - 2.0, cy, cx + r - 2.0, cy + CELL * 0.5, 3.0, dark);
        } else if dy == -1 {
            draw_rectangle(cx - r, y, r * 2.0, CELL * 0.5, base);
            draw_rectangle(cx - r + 2.0, y, r * 0.55, CELL * 0.5, Color::new(1.0, 1.0, 1.0, 0.22));
            draw_line(cx + r - 2.0, y, cx + r - 2.0, cy, 3.0, dark);
        }

        // Glossy jelly capsule cap
        draw_circle(cx, cy, r, base);
        draw_circle(cx, cy - r * 0.14, r * 0.78, Color::new(1.0, 1.0, 1.0, 0.14));
        draw_circle_lines(cx, cy, r, 1.8, dark);
        draw_circle(cx - r * 0.30, cy - r * 0.30, r * 0.28, gloss);
        draw_circle(cx + r * 0.32, cy + r * 0.32, r * 0.13, Color::new(1.0, 1.0, 1.0, 0.28));
    }

    fn draw_virus(&self, x: f32, y: f32, color: PillColor, t: f64) {
        let bob = (t * 4.5 + x as f64 * 0.1).sin() as f32 * 1.6;
        let cx = x + CELL * 0.5;
        let cy = y + CELL * 0.5 + bob;
        let r = CELL * 0.38;
        let base = color.rgb();
        let dark = color.dark();

        // Soft ambient glow + drop shadow
        draw_circle(cx, cy + 2.5, r * 1.08, Color::new(0.0, 0.06, 0.14, 0.30));
        draw_circle(cx, cy, r * 1.18, Color::new(base.r, base.g, base.b, 0.18));

        // Rounded antennae/spikes with glossy tips
        for &(sx, sy) in &[(-0.92f32, -0.92f32), (0.92, -0.92), (-0.92, 0.92), (0.92, 0.92)] {
            draw_line(cx, cy, cx + r * sx, cy + r * sy, 3.2, dark);
            draw_circle(cx + r * sx, cy + r * sy, 3.2, base);
            draw_circle_lines(cx + r * sx, cy + r * sy, 3.2, 1.2, dark);
            draw_circle(cx + r * sx - 0.8, cy + r * sy - 0.8, 1.1, Color::new(1.0, 1.0, 1.0, 0.72));
        }

        // Glossy orb body
        draw_circle(cx, cy, r, base);
        draw_circle(cx - r * 0.12, cy - r * 0.18, r * 0.68, Color::new(1.0, 1.0, 1.0, 0.18));
        draw_circle_lines(cx, cy, r, 2.0, dark);
        draw_circle(cx - r * 0.38, cy - r * 0.42, r * 0.22, Color::new(1.0, 1.0, 1.0, 0.62));

        // Expressive eyes
        let blink = ((t * 1.4 + y as f64 * 0.05) % 4.0) > 3.85;
        if blink {
            draw_line(cx - 6.5, cy - 2.0, cx - 1.5, cy - 2.0, 2.2, BLACK);
            draw_line(cx + 1.5, cy - 2.0, cx + 6.5, cy - 2.0, 2.2, BLACK);
        } else {
            draw_circle(cx - 4.4, cy - 2.4, 3.6, WHITE);
            draw_circle(cx + 4.4, cy - 2.4, 3.6, WHITE);
            draw_circle_lines(cx - 4.4, cy - 2.4, 3.6, 1.0, dark);
            draw_circle_lines(cx + 4.4, cy - 2.4, 3.6, 1.0, dark);
            draw_circle(cx - 4.2, cy - 1.8, 1.8, BLACK);
            draw_circle(cx + 4.2, cy - 1.8, 1.8, BLACK);
            draw_circle(cx - 5.0, cy - 3.0, 0.9, WHITE);
            draw_circle(cx + 3.4, cy - 3.0, 0.9, WHITE);
        }
        // Mischievous grin with highlight
        draw_line(cx - 4.5, cy + 5.2, cx, cy + 6.4, 2.0, BLACK);
        draw_line(cx, cy + 6.4, cx + 4.5, cy + 5.2, 2.0, BLACK);
    }
}
