use std::fs;

const STATS_FILE: &str = "stats.txt";

#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub tetris_best_score: u32,
    pub tetris_best_lines: u32,
    pub tetris_best_level: u32,

    pub solitaire_best_score: i32,
    pub solitaire_wins: u32,
    pub solitaire_best_time: Option<u32>,

    pub mines_wins: u32,
    pub mines_best_easy: Option<u32>,
    pub mines_best_medium: Option<u32>,
    pub mines_best_expert: Option<u32>,

    pub dr_best_score: u32,
    pub dr_best_level: u32,

    pub block_blast_best_score: u32,

    pub chess_wins: u32,

    pub checkers_wins: u32,

    pub pong_wins: u32,
    pub pong_best_score: u32,

    pub breakout_best_score: u32,
    pub breakout_best_level: u32,

    pub space_best_score: u32,
    pub space_best_wave: u32,
}

impl Stats {
    pub fn load() -> Self {
        let mut s = Self::default();
        let Ok(content) = fs::read_to_string(STATS_FILE) else {
            return s;
        };
        for line in content.lines() {
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let k = k.trim();
            let v = v.trim();
            match k {
                "tetris_best_score" => s.tetris_best_score = v.parse().unwrap_or(0),
                "tetris_best_lines" => s.tetris_best_lines = v.parse().unwrap_or(0),
                "tetris_best_level" => s.tetris_best_level = v.parse().unwrap_or(0),
                "solitaire_best_score" => s.solitaire_best_score = v.parse().unwrap_or(0),
                "solitaire_wins" => s.solitaire_wins = v.parse().unwrap_or(0),
                "solitaire_best_time" => s.solitaire_best_time = v.parse().ok(),
                "mines_wins" => s.mines_wins = v.parse().unwrap_or(0),
                "mines_best_easy" => s.mines_best_easy = v.parse().ok(),
                "mines_best_medium" => s.mines_best_medium = v.parse().ok(),
                "mines_best_expert" => s.mines_best_expert = v.parse().ok(),
                "dr_best_score" => s.dr_best_score = v.parse().unwrap_or(0),
                "dr_best_level" => s.dr_best_level = v.parse().unwrap_or(0),
                "block_blast_best_score" => s.block_blast_best_score = v.parse().unwrap_or(0),
                "chess_wins" => s.chess_wins = v.parse().unwrap_or(0),
                "checkers_wins" => s.checkers_wins = v.parse().unwrap_or(0),
                "pong_wins" => s.pong_wins = v.parse().unwrap_or(0),
                "pong_best_score" => s.pong_best_score = v.parse().unwrap_or(0),
                "breakout_best_score" => s.breakout_best_score = v.parse().unwrap_or(0),
                "breakout_best_level" => s.breakout_best_level = v.parse().unwrap_or(0),
                "space_best_score" => s.space_best_score = v.parse().unwrap_or(0),
                "space_best_wave" => s.space_best_wave = v.parse().unwrap_or(0),
                _ => {}
            }
        }
        s
    }

    pub fn save(&self) {
        let opt_s = |o: Option<u32>| o.map(|x| x.to_string()).unwrap_or_default();
        let data = format!(
            "tetris_best_score={}\ntetris_best_lines={}\ntetris_best_level={}\n\
             solitaire_best_score={}\nsolitaire_wins={}\nsolitaire_best_time={}\n\
             mines_wins={}\nmines_best_easy={}\nmines_best_medium={}\nmines_best_expert={}\n\
             dr_best_score={}\ndr_best_level={}\n\
             block_blast_best_score={}\n\
             chess_wins={}\ncheckers_wins={}\n\
             pong_wins={}\npong_best_score={}\n\
             breakout_best_score={}\nbreakout_best_level={}\n\
             space_best_score={}\nspace_best_wave={}\n",
            self.tetris_best_score,
            self.tetris_best_lines,
            self.tetris_best_level,
            self.solitaire_best_score,
            self.solitaire_wins,
            opt_s(self.solitaire_best_time),
            self.mines_wins,
            opt_s(self.mines_best_easy),
            opt_s(self.mines_best_medium),
            opt_s(self.mines_best_expert),
            self.dr_best_score,
            self.dr_best_level,
            self.block_blast_best_score,
            self.chess_wins,
            self.checkers_wins,
            self.pong_wins,
            self.pong_best_score,
            self.breakout_best_score,
            self.breakout_best_level,
            self.space_best_score,
            self.space_best_wave,
        );
        let _ = fs::write(STATS_FILE, data);
    }

    pub fn reset(&mut self) {
        *self = Self::default();
        self.save();
    }

    pub fn record_tetris(&mut self, score: u32, lines: u32, level: u32) {
        let mut changed = false;
        if score > self.tetris_best_score {
            self.tetris_best_score = score;
            changed = true;
        }
        if lines > self.tetris_best_lines {
            self.tetris_best_lines = lines;
            changed = true;
        }
        if level > self.tetris_best_level {
            self.tetris_best_level = level;
            changed = true;
        }
        if changed {
            self.save();
        }
    }

    pub fn record_solitaire(&mut self, score: i32, won: bool, elapsed_secs: u32, already_counted: bool) {
        let mut changed = false;
        if score > self.solitaire_best_score {
            self.solitaire_best_score = score;
            changed = true;
        }
        if won && !already_counted {
            self.solitaire_wins += 1;
            if self.solitaire_best_time.map(|t| elapsed_secs < t).unwrap_or(true) {
                self.solitaire_best_time = Some(elapsed_secs);
            }
            changed = true;
        }
        if changed {
            self.save();
        }
    }

    pub fn record_minesweeper(&mut self, diff_idx: usize, won: bool, elapsed_secs: u32, already_counted: bool) {
        if !won || already_counted {
            return;
        }
        self.mines_wins += 1;
        if diff_idx < 3 {
            let slot = match diff_idx {
                0 => &mut self.mines_best_easy,
                1 => &mut self.mines_best_medium,
                _ => &mut self.mines_best_expert,
            };
            if slot.map(|t| elapsed_secs < t).unwrap_or(true) {
                *slot = Some(elapsed_secs);
            }
        }
        self.save();
    }

    pub fn record_dr_capsule(&mut self, score: u32, level: u32) {
        let mut changed = false;
        if score > self.dr_best_score {
            self.dr_best_score = score;
            changed = true;
        }
        if level > self.dr_best_level {
            self.dr_best_level = level;
            changed = true;
        }
        if changed {
            self.save();
        }
    }
}

pub fn fmt_time(opt: Option<u32>) -> String {
    match opt {
        Some(secs) => format!("{:02}:{:02}", secs / 60, secs % 60),
        None => "--:--".to_string(),
    }
}
