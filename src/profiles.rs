use crate::settings::{
    ensure_data_dirs, json_escape, json_get_i32, json_get_object_array, json_get_string,
    json_get_u32, json_get_usize, AVATARS_DIR, PROFILES_FILE,
};
use crate::stats::Stats;
use crate::ui::draw_panel;
use macroquad::prelude::*;
use std::collections::VecDeque;
use std::f32::consts::TAU;
use std::fs;

const LEGACY_PROFILES_FILE: &str = "profiles.txt";
const LEGACY_STATS_FILE: &str = "stats.txt";

/// Large 32-color palette shown in a 4x8 swatch grid for every avatar part.
pub const BIG_PALETTE: [(u8, u8, u8); 32] = [
    // Row 1: Skin tones & neutrals
    (255, 224, 198),
    (241, 194, 155),
    (224, 172, 130),
    (198, 134, 92),
    (154, 98, 62),
    (112, 70, 44),
    (74, 46, 30),
    (248, 249, 252),
    // Row 2: Grays, blacks & warm reds/pinks
    (192, 198, 210),
    (112, 120, 136),
    (44, 48, 58),
    (22, 22, 28),
    (218, 42, 62),
    (242, 78, 92),
    (245, 118, 168),
    (255, 174, 206),
    // Row 3: Oranges, yellows & greens
    (238, 112, 42),
    (248, 162, 58),
    (248, 216, 86),
    (196, 156, 48),
    (142, 224, 82),
    (56, 196, 98),
    (28, 138, 86),
    (24, 88, 62),
    // Row 4: Teals, blues & purples
    (68, 214, 216),
    (42, 162, 232),
    (36, 102, 214),
    (28, 54, 132),
    (128, 82, 226),
    (168, 108, 238),
    (102, 44, 158),
    (68, 28, 98),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AvatarPart {
    Skin,
    Hair,
    Dress,
    Trim,
    Bracelet,
    Tights,
    Boots,
    Eyes,
}

impl AvatarPart {
    pub const ALL: [AvatarPart; 8] = [
        AvatarPart::Skin,
        AvatarPart::Hair,
        AvatarPart::Dress,
        AvatarPart::Trim,
        AvatarPart::Bracelet,
        AvatarPart::Tights,
        AvatarPart::Boots,
        AvatarPart::Eyes,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AvatarPart::Skin => "Skin",
            AvatarPart::Hair => "Hair",
            AvatarPart::Dress => "Dress",
            AvatarPart::Trim => "Trim",
            AvatarPart::Bracelet => "Bracelet",
            AvatarPart::Tights => "Tights",
            AvatarPart::Boots => "Boots",
            AvatarPart::Eyes => "Eyes",
        }
    }

    pub fn random_presets(self) -> &'static [(u8, u8, u8)] {
        match self {
            AvatarPart::Skin => &[
                (255, 224, 198),
                (241, 194, 155),
                (224, 172, 130),
                (198, 134, 92),
                (154, 98, 62),
                (112, 70, 44),
                (165, 215, 255),
                (235, 195, 245),
            ],
            AvatarPart::Hair => &[
                (35, 28, 28),
                (92, 56, 36),
                (180, 120, 62),
                (245, 214, 120),
                (215, 58, 72),
                (52, 152, 235),
                (152, 92, 225),
                (82, 210, 148),
            ],
            AvatarPart::Dress => &[
                (218, 42, 62),
                (42, 152, 232),
                (56, 196, 98),
                (148, 86, 222),
                (242, 118, 172),
                (248, 178, 56),
                (44, 48, 58),
                (238, 242, 250),
            ],
            AvatarPart::Trim => &[
                (255, 174, 206),
                (248, 216, 86),
                (248, 249, 252),
                (68, 214, 216),
                (168, 108, 238),
                (142, 224, 82),
                (44, 48, 58),
                (238, 112, 42),
            ],
            AvatarPart::Bracelet => &[
                (218, 42, 62),
                (248, 216, 86),
                (68, 214, 216),
                (128, 82, 226),
                (56, 196, 98),
                (245, 118, 168),
                (44, 48, 58),
                (248, 249, 252),
            ],
            AvatarPart::Tights => &[
                (24, 24, 34),
                (242, 244, 250),
                (64, 158, 238),
                (238, 118, 172),
                (148, 86, 212),
                (62, 196, 152),
                (196, 46, 72),
                (112, 124, 148),
            ],
            AvatarPart::Boots => &[
                (28, 30, 38),
                (115, 68, 42),
                (192, 42, 62),
                (44, 118, 212),
                (116, 62, 185),
                (36, 152, 118),
                (232, 238, 248),
                (224, 168, 44),
            ],
            AvatarPart::Eyes => &[
                (48, 148, 240),
                (64, 196, 112),
                (120, 74, 42),
                (218, 168, 48),
                (218, 56, 86),
                (156, 82, 232),
                (88, 218, 228),
                (48, 52, 64),
            ],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct OverlayColor {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl OverlayColor {
    pub const fn new(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    pub fn to_hex(self) -> String {
        let r = (self.r.clamp(0.0, 1.0) * 255.0).round() as u8;
        let g = (self.g.clamp(0.0, 1.0) * 255.0).round() as u8;
        let b = (self.b.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("#{:02X}{:02X}{:02X}", r, g, b)
    }

    pub fn from_hex(raw: &str) -> Option<(f32, f32, f32)> {
        let s = raw.trim().trim_start_matches('#');
        if s.len() != 6 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let r = u8::from_str_radix(&s[0..2], 16).ok()? as f32 / 255.0;
        let g = u8::from_str_radix(&s[2..4], 16).ok()? as f32 / 255.0;
        let b = u8::from_str_radix(&s[4..6], 16).ok()? as f32 / 255.0;
        Some((r, g, b))
    }

    fn serialize(self) -> String {
        format!("{:.3},{:.3},{:.3},{:.3}", self.r, self.g, self.b, self.a)
    }

    fn parse(s: &str, fallback: Self) -> Self {
        let parts: Vec<&str> = s.split(',').collect();
        if parts.len() != 4 {
            return fallback;
        }
        let r = parts[0].trim().parse::<f32>().unwrap_or(fallback.r).clamp(0.0, 1.0);
        let g = parts[1].trim().parse::<f32>().unwrap_or(fallback.g).clamp(0.0, 1.0);
        let b = parts[2].trim().parse::<f32>().unwrap_or(fallback.b).clamp(0.0, 1.0);
        let a = parts[3].trim().parse::<f32>().unwrap_or(fallback.a).clamp(0.0, 0.85);
        Self { r, g, b, a }
    }
}

#[derive(Clone, Debug)]
pub struct AvatarColors {
    pub skin: OverlayColor,
    pub hair: OverlayColor,
    pub dress: OverlayColor,
    pub trim: OverlayColor,
    pub bracelet: OverlayColor,
    pub tights: OverlayColor,
    pub boots: OverlayColor,
    pub eyes: OverlayColor,
    pub without_tights: bool,
}

impl Default for AvatarColors {
    fn default() -> Self {
        Self::white()
    }
}

impl AvatarColors {
    pub fn white() -> Self {
        let w = OverlayColor::new(1.0, 1.0, 1.0, 0.85);
        Self {
            skin: w,
            hair: w,
            dress: w,
            trim: w,
            bracelet: w,
            tights: w,
            boots: w,
            eyes: w,
            without_tights: false,
        }
    }

    pub fn cache_key(&self) -> [u8; 33] {
        let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        [
            q(self.skin.r), q(self.skin.g), q(self.skin.b), q(self.skin.a),
            q(self.hair.r), q(self.hair.g), q(self.hair.b), q(self.hair.a),
            q(self.dress.r), q(self.dress.g), q(self.dress.b), q(self.dress.a),
            q(self.trim.r), q(self.trim.g), q(self.trim.b), q(self.trim.a),
            q(self.bracelet.r), q(self.bracelet.g), q(self.bracelet.b), q(self.bracelet.a),
            q(self.tights.r), q(self.tights.g), q(self.tights.b), q(self.tights.a),
            q(self.boots.r), q(self.boots.g), q(self.boots.b), q(self.boots.a),
            q(self.eyes.r), q(self.eyes.g), q(self.eyes.b), q(self.eyes.a),
            self.without_tights as u8,
        ]
    }

    pub fn get(&self, part: AvatarPart) -> OverlayColor {
        match part {
            AvatarPart::Skin => self.skin,
            AvatarPart::Hair => self.hair,
            AvatarPart::Dress => self.dress,
            AvatarPart::Trim => self.trim,
            AvatarPart::Bracelet => self.bracelet,
            AvatarPart::Tights => self.tights,
            AvatarPart::Boots => self.boots,
            AvatarPart::Eyes => self.eyes,
        }
    }

    pub fn get_mut(&mut self, part: AvatarPart) -> &mut OverlayColor {
        match part {
            AvatarPart::Skin => &mut self.skin,
            AvatarPart::Hair => &mut self.hair,
            AvatarPart::Dress => &mut self.dress,
            AvatarPart::Trim => &mut self.trim,
            AvatarPart::Bracelet => &mut self.bracelet,
            AvatarPart::Tights => &mut self.tights,
            AvatarPart::Boots => &mut self.boots,
            AvatarPart::Eyes => &mut self.eyes,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Profile {
    pub name: String,
    pub avatar: AvatarColors,
    pub stats: Stats,
}

impl Profile {
    pub fn new(name: &str) -> Self {
        Self {
            name: sanitize_name(name),
            avatar: AvatarColors::white(),
            stats: Stats::default(),
        }
    }
}

pub fn sanitize_name(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii() && !c.is_control() && *c != '=' && *c != '|')
        .take(18)
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "Player".to_string()
    } else {
        trimmed.to_string()
    }
}

pub struct ProfileStore {
    pub profiles: Vec<Profile>,
    pub active_idx: usize,
}

impl ProfileStore {
    pub fn has_saved_file() -> bool {
        if std::path::Path::new(PROFILES_FILE).exists()
            || std::path::Path::new(LEGACY_PROFILES_FILE).exists()
        {
            return true;
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                if dir.join(PROFILES_FILE).exists() || dir.join(LEGACY_PROFILES_FILE).exists() {
                    return true;
                }
                if let Some(root) = dir.parent().and_then(|p| p.parent()) {
                    if root.join(PROFILES_FILE).exists() || root.join(LEGACY_PROFILES_FILE).exists() {
                        return true;
                    }
                }
            }
        }
        false
    }

    pub fn load() -> Self {
        ensure_data_dirs();
        if let Ok(content) = fs::read_to_string(PROFILES_FILE) {
            let active_idx = json_get_usize(&content, "active_idx").unwrap_or(0);
            let mut profiles: Vec<Profile> = Vec::new();
            for obj in json_get_object_array(&content, "profiles") {
                let mut p = Profile::new("Player");
                if let Some(v) = json_get_string(obj, "name") {
                    p.name = sanitize_name(&v);
                }
                if let Some(v) = json_get_string(obj, "skin") {
                    p.avatar.skin = OverlayColor::parse(&v, p.avatar.skin);
                }
                if let Some(v) = json_get_string(obj, "hair") {
                    p.avatar.hair = OverlayColor::parse(&v, p.avatar.hair);
                }
                if let Some(v) = json_get_string(obj, "dress") {
                    p.avatar.dress = OverlayColor::parse(&v, p.avatar.dress);
                }
                if let Some(v) = json_get_string(obj, "trim") {
                    p.avatar.trim = OverlayColor::parse(&v, p.avatar.trim);
                }
                if let Some(v) = json_get_string(obj, "bracelet") {
                    p.avatar.bracelet = OverlayColor::parse(&v, p.avatar.bracelet);
                }
                if let Some(v) = json_get_string(obj, "tights") {
                    p.avatar.tights = OverlayColor::parse(&v, p.avatar.tights);
                }
                if let Some(v) = json_get_string(obj, "boots") {
                    p.avatar.boots = OverlayColor::parse(&v, p.avatar.boots);
                }
                if let Some(v) = json_get_string(obj, "eyes") {
                    p.avatar.eyes = OverlayColor::parse(&v, p.avatar.eyes);
                }
                if obj.contains("\"without_tights\": true") {
                    p.avatar.without_tights = true;
                }
                if let Some(v) = json_get_u32(obj, "tetris_best_score") {
                    p.stats.tetris_best_score = v;
                }
                if let Some(v) = json_get_u32(obj, "tetris_best_lines") {
                    p.stats.tetris_best_lines = v;
                }
                if let Some(v) = json_get_u32(obj, "tetris_best_level") {
                    p.stats.tetris_best_level = v;
                }
                if let Some(v) = json_get_i32(obj, "solitaire_best_score") {
                    p.stats.solitaire_best_score = v;
                }
                if let Some(v) = json_get_u32(obj, "solitaire_wins") {
                    p.stats.solitaire_wins = v;
                }
                p.stats.solitaire_best_time = json_get_u32(obj, "solitaire_best_time");
                if let Some(v) = json_get_u32(obj, "mines_wins") {
                    p.stats.mines_wins = v;
                }
                p.stats.mines_best_easy = json_get_u32(obj, "mines_best_easy");
                p.stats.mines_best_medium = json_get_u32(obj, "mines_best_medium");
                p.stats.mines_best_expert = json_get_u32(obj, "mines_best_expert");
                if let Some(v) = json_get_u32(obj, "dr_best_score") {
                    p.stats.dr_best_score = v;
                }
                if let Some(v) = json_get_u32(obj, "dr_best_level") {
                    p.stats.dr_best_level = v;
                }
                if let Some(v) = json_get_u32(obj, "block_blast_best_score") {
                    p.stats.block_blast_best_score = v;
                }
                if let Some(v) = json_get_u32(obj, "chess_wins") {
                    p.stats.chess_wins = v;
                }
                if let Some(v) = json_get_u32(obj, "checkers_wins") {
                    p.stats.checkers_wins = v;
                }
                if let Some(v) = json_get_u32(obj, "pong_wins") {
                    p.stats.pong_wins = v;
                }
                if let Some(v) = json_get_u32(obj, "pong_best_score") {
                    p.stats.pong_best_score = v;
                }
                if let Some(v) = json_get_u32(obj, "breakout_best_score") {
                    p.stats.breakout_best_score = v;
                }
                if let Some(v) = json_get_u32(obj, "breakout_best_level") {
                    p.stats.breakout_best_level = v;
                }
                if let Some(v) = json_get_u32(obj, "space_best_score") {
                    p.stats.space_best_score = v;
                }
                if let Some(v) = json_get_u32(obj, "space_best_wave") {
                    p.stats.space_best_wave = v;
                }
                profiles.push(p);
            }
            if !profiles.is_empty() {
                return Self {
                    active_idx: active_idx.min(profiles.len() - 1),
                    profiles,
                };
            }
        }

        // Automatic migration from legacy profiles.txt if present
        if let Ok(content) = fs::read_to_string(LEGACY_PROFILES_FILE) {
            let mut profiles: Vec<Profile> = Vec::new();
            let mut active_idx: usize = 0;
            let mut current: Option<Profile> = None;

            for raw_line in content.lines() {
                let line = raw_line.trim();
                if line.is_empty() {
                    continue;
                }
                if line == "[profile]" {
                    if let Some(p) = current.take() {
                        profiles.push(p);
                    }
                    current = Some(Profile::new("Player"));
                    continue;
                }
                let Some((k, v)) = line.split_once('=') else {
                    continue;
                };
                let k = k.trim();
                let v = v.trim();
                if current.is_none() && k == "active" {
                    active_idx = v.parse().unwrap_or(0);
                    continue;
                }
                if let Some(p) = current.as_mut() {
                    match k {
                        "name" => p.name = sanitize_name(v),
                        "skin" => p.avatar.skin = OverlayColor::parse(v, p.avatar.skin),
                        "hair" => p.avatar.hair = OverlayColor::parse(v, p.avatar.hair),
                        "dress" => p.avatar.dress = OverlayColor::parse(v, p.avatar.dress),
                        "trim" => p.avatar.trim = OverlayColor::parse(v, p.avatar.trim),
                        "bracelet" => p.avatar.bracelet = OverlayColor::parse(v, p.avatar.bracelet),
                        "tights" => p.avatar.tights = OverlayColor::parse(v, p.avatar.tights),
                        "boots" => p.avatar.boots = OverlayColor::parse(v, p.avatar.boots),
                        "eyes" => p.avatar.eyes = OverlayColor::parse(v, p.avatar.eyes),
                        "tetris_best_score" => p.stats.tetris_best_score = v.parse().unwrap_or(0),
                        "tetris_best_lines" => p.stats.tetris_best_lines = v.parse().unwrap_or(0),
                        "tetris_best_level" => p.stats.tetris_best_level = v.parse().unwrap_or(0),
                        "solitaire_best_score" => p.stats.solitaire_best_score = v.parse().unwrap_or(0),
                        "solitaire_wins" => p.stats.solitaire_wins = v.parse().unwrap_or(0),
                        "solitaire_best_time" => p.stats.solitaire_best_time = v.parse().ok(),
                        "mines_wins" => p.stats.mines_wins = v.parse().unwrap_or(0),
                        "mines_best_easy" => p.stats.mines_best_easy = v.parse().ok(),
                        "mines_best_medium" => p.stats.mines_best_medium = v.parse().ok(),
                        "mines_best_expert" => p.stats.mines_best_expert = v.parse().ok(),
                        "dr_best_score" => p.stats.dr_best_score = v.parse().unwrap_or(0),
                        "dr_best_level" => p.stats.dr_best_level = v.parse().unwrap_or(0),
                        "block_blast_best_score" => p.stats.block_blast_best_score = v.parse().unwrap_or(0),
                        "chess_wins" => p.stats.chess_wins = v.parse().unwrap_or(0),
                        "checkers_wins" => p.stats.checkers_wins = v.parse().unwrap_or(0),
                        "pong_wins" => p.stats.pong_wins = v.parse().unwrap_or(0),
                        "pong_best_score" => p.stats.pong_best_score = v.parse().unwrap_or(0),
                        "breakout_best_score" => p.stats.breakout_best_score = v.parse().unwrap_or(0),
                        "breakout_best_level" => p.stats.breakout_best_level = v.parse().unwrap_or(0),
                        "space_best_score" => p.stats.space_best_score = v.parse().unwrap_or(0),
                        "space_best_wave" => p.stats.space_best_wave = v.parse().unwrap_or(0),
                        _ => {}
                    }
                }
            }
            if let Some(p) = current.take() {
                profiles.push(p);
            }
            if !profiles.is_empty() {
                let store = Self {
                    active_idx: active_idx.min(profiles.len() - 1),
                    profiles,
                };
                store.save();
                return store;
            }
        }

        // Automatic migration from legacy stats.txt if present
        let mut first = Profile::new("Player 1");
        if fs::metadata(LEGACY_STATS_FILE).is_ok() {
            first.stats = Stats::load();
        }
        let store = Self {
            profiles: vec![first],
            active_idx: 0,
        };
        store.save();
        store
    }

    pub fn save(&self) {
        ensure_data_dirs();
        let opt_json = |o: Option<u32>| o.map(|x| x.to_string()).unwrap_or_else(|| "null".to_string());
        let mut out = format!("{{\n  \"active_idx\": {},\n  \"profiles\": [\n", self.active_idx);
        for (i, p) in self.profiles.iter().enumerate() {
            let comma = if i + 1 < self.profiles.len() { "," } else { "" };
            out.push_str(&format!(
                "    {{\n      \
                 \"name\": \"{}\",\n      \
                 \"skin\": \"{}\",\n      \
                 \"hair\": \"{}\",\n      \
                 \"dress\": \"{}\",\n      \
                 \"trim\": \"{}\",\n      \
                 \"bracelet\": \"{}\",\n      \
                 \"tights\": \"{}\",\n      \
                 \"boots\": \"{}\",\n      \
                 \"eyes\": \"{}\",\n      \
                 \"without_tights\": {},\n      \
                 \"tetris_best_score\": {},\n      \
                 \"tetris_best_lines\": {},\n      \
                 \"tetris_best_level\": {},\n      \
                 \"solitaire_best_score\": {},\n      \
                 \"solitaire_wins\": {},\n      \
                 \"solitaire_best_time\": {},\n      \
                 \"mines_wins\": {},\n      \
                 \"mines_best_easy\": {},\n      \
                 \"mines_best_medium\": {},\n      \
                 \"mines_best_expert\": {},\n      \
                 \"dr_best_score\": {},\n      \
                 \"dr_best_level\": {},\n      \
                 \"block_blast_best_score\": {},\n      \
                 \"chess_wins\": {},\n      \
                 \"checkers_wins\": {},\n      \
                 \"pong_wins\": {},\n      \
                 \"pong_best_score\": {},\n      \
                 \"breakout_best_score\": {},\n      \
                 \"breakout_best_level\": {},\n      \
                 \"space_best_score\": {},\n      \
                 \"space_best_wave\": {}\n    \
                 }}{}\n",
                json_escape(&sanitize_name(&p.name)),
                p.avatar.skin.serialize(),
                p.avatar.hair.serialize(),
                p.avatar.dress.serialize(),
                p.avatar.trim.serialize(),
                p.avatar.bracelet.serialize(),
                p.avatar.tights.serialize(),
                p.avatar.boots.serialize(),
                p.avatar.eyes.serialize(),
                p.avatar.without_tights,
                p.stats.tetris_best_score,
                p.stats.tetris_best_lines,
                p.stats.tetris_best_level,
                p.stats.solitaire_best_score,
                p.stats.solitaire_wins,
                opt_json(p.stats.solitaire_best_time),
                p.stats.mines_wins,
                opt_json(p.stats.mines_best_easy),
                opt_json(p.stats.mines_best_medium),
                opt_json(p.stats.mines_best_expert),
                p.stats.dr_best_score,
                p.stats.dr_best_level,
                p.stats.block_blast_best_score,
                p.stats.chess_wins,
                p.stats.checkers_wins,
                p.stats.pong_wins,
                p.stats.pong_best_score,
                p.stats.breakout_best_score,
                p.stats.breakout_best_level,
                p.stats.space_best_score,
                p.stats.space_best_wave,
                comma
            ));
        }
        out.push_str("  ]\n}\n");
        let _ = fs::write(PROFILES_FILE, out);
    }

    pub fn active(&self) -> &Profile {
        &self.profiles[self.active_idx]
    }

    pub fn active_mut(&mut self) -> &mut Profile {
        &mut self.profiles[self.active_idx]
    }

    pub fn select(&mut self, idx: usize) {
        if idx < self.profiles.len() {
            self.active_idx = idx;
            self.save();
        }
    }

    pub fn cycle(&mut self, delta: isize) {
        let len = self.profiles.len() as isize;
        if len <= 1 {
            return;
        }
        let next = (self.active_idx as isize + delta).rem_euclid(len) as usize;
        self.active_idx = next;
        self.save();
    }

    pub fn create_profile(&mut self) {
        let next_num = self.profiles.len() + 1;
        let name = format!("Player {}", next_num);
        self.profiles.push(Profile::new(&name));
        self.active_idx = self.profiles.len() - 1;
        self.save();
    }

    pub fn delete_active(&mut self) {
        if self.profiles.len() <= 1 {
            return;
        }
        self.profiles.remove(self.active_idx);
        if self.active_idx >= self.profiles.len() {
            self.active_idx = self.profiles.len() - 1;
        }
        self.save();
    }

    pub fn record_tetris(&mut self, score: u32, lines: u32, level: u32) {
        let s = &mut self.active_mut().stats;
        let mut changed = false;
        if score > s.tetris_best_score {
            s.tetris_best_score = score;
            changed = true;
        }
        if lines > s.tetris_best_lines {
            s.tetris_best_lines = lines;
            changed = true;
        }
        if level > s.tetris_best_level {
            s.tetris_best_level = level;
            changed = true;
        }
        if changed {
            self.save();
        }
    }

    pub fn record_solitaire(&mut self, score: i32, won: bool, elapsed_secs: u32, already_counted: bool) {
        let s = &mut self.active_mut().stats;
        let mut changed = false;
        if score > s.solitaire_best_score {
            s.solitaire_best_score = score;
            changed = true;
        }
        if won && !already_counted {
            s.solitaire_wins += 1;
            if s.solitaire_best_time.map(|t| elapsed_secs < t).unwrap_or(true) {
                s.solitaire_best_time = Some(elapsed_secs);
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
        let s = &mut self.active_mut().stats;
        s.mines_wins += 1;
        if diff_idx < 3 {
            let slot = match diff_idx {
                0 => &mut s.mines_best_easy,
                1 => &mut s.mines_best_medium,
                _ => &mut s.mines_best_expert,
            };
            if slot.map(|t| elapsed_secs < t).unwrap_or(true) {
                *slot = Some(elapsed_secs);
            }
        }
        self.save();
    }

    pub fn record_dr_capsule(&mut self, score: u32, level: u32) {
        let s = &mut self.active_mut().stats;
        let mut changed = false;
        if score > s.dr_best_score {
            s.dr_best_score = score;
            changed = true;
        }
        if level > s.dr_best_level {
            s.dr_best_level = level;
            changed = true;
        }
        if changed {
            self.save();
        }
    }

    pub fn record_block_blast(&mut self, score: u32) {
        let s = &mut self.active_mut().stats;
        if score > s.block_blast_best_score {
            s.block_blast_best_score = score;
            self.save();
        }
    }

    pub fn record_chess(&mut self, won: bool, already_counted: bool) {
        if !won || already_counted {
            return;
        }
        let s = &mut self.active_mut().stats;
        s.chess_wins += 1;
        self.save();
    }

    pub fn record_checkers(&mut self, won: bool, already_counted: bool) {
        if !won || already_counted {
            return;
        }
        let s = &mut self.active_mut().stats;
        s.checkers_wins += 1;
        self.save();
    }

    pub fn record_pong(&mut self, score: u32, won: bool, already_counted: bool) {
        let s = &mut self.active_mut().stats;
        let mut changed = false;
        if score > s.pong_best_score {
            s.pong_best_score = score;
            changed = true;
        }
        if won && !already_counted {
            s.pong_wins += 1;
            changed = true;
        }
        if changed {
            self.save();
        }
    }

    pub fn record_breakout(&mut self, score: u32, level: u32) {
        let s = &mut self.active_mut().stats;
        let mut changed = false;
        if score > s.breakout_best_score {
            s.breakout_best_score = score;
            changed = true;
        }
        if level > s.breakout_best_level {
            s.breakout_best_level = level;
            changed = true;
        }
        if changed {
            self.save();
        }
    }

    pub fn record_space_invaders(&mut self, score: u32, wave: u32) {
        let s = &mut self.active_mut().stats;
        let mut changed = false;
        if score > s.space_best_score {
            s.space_best_score = score;
            changed = true;
        }
        if wave > s.space_best_wave {
            s.space_best_wave = wave;
            changed = true;
        }
        if changed {
            self.save();
        }
    }

    pub fn reset_active_stats(&mut self) {
        self.active_mut().stats = Stats::default();
        self.save();
    }
}

fn draw_oval(cx: f32, cy: f32, rx: f32, ry: f32, color: Color) {
    let segs = 20;
    for i in 0..segs {
        let a0 = (i as f32 / segs as f32) * TAU;
        let a1 = ((i + 1) as f32 / segs as f32) * TAU;
        let p0 = vec2(cx, cy);
        let p1 = vec2(cx + a0.cos() * rx, cy + a0.sin() * ry);
        let p2 = vec2(cx + a1.cos() * rx, cy + a1.sin() * ry);
        draw_triangle(p0, p1, p2, color);
    }
}

fn draw_oval_outline(cx: f32, cy: f32, rx: f32, ry: f32, thickness: f32, color: Color) {
    let segs = 20;
    for i in 0..segs {
        let a0 = (i as f32 / segs as f32) * TAU;
        let a1 = ((i + 1) as f32 / segs as f32) * TAU;
        draw_line(
            cx + a0.cos() * rx,
            cy + a0.sin() * ry,
            cx + a1.cos() * rx,
            cy + a1.sin() * ry,
            thickness,
            color,
        );
    }
}

struct AvatarVariant {
    orig_image: Image,
    base_lum: Vec<f32>,
    region_mask: Vec<u8>,
}

impl AvatarVariant {
    fn from_image(orig_image: Image, without_tights: bool) -> Self {
        let w = orig_image.width as usize;
        let h = orig_image.height as usize;
        let n = w * h;
        let bytes = &orig_image.bytes;
        let mut region_mask = vec![0u8; n];
        let mut base_lum = vec![1.0f32; n];

        let mut is_ext = vec![false; n];
        for i in 0..n {
            let r = bytes[i * 4] as i32;
            let g = bytes[i * 4 + 1] as i32;
            let b = bytes[i * 4 + 2] as i32;
            let a = bytes[i * 4 + 3] as i32;
            is_ext[i] = a < 128 || (r > 238 && g > 238 && b > 238);
        }

        // Flood-fill from corners to separate exterior background from interior white tights
        let mut is_bg = vec![false; n];
        let mut queue = VecDeque::new();
        for &(sx, sy) in &[(0, 0), (w.saturating_sub(1), 0), (0, h.saturating_sub(1)), (w.saturating_sub(1), h.saturating_sub(1))] {
            let idx = sy * w + sx;
            if idx < n && is_ext[idx] && !is_bg[idx] {
                is_bg[idx] = true;
                queue.push_back((sx, sy));
            }
        }
        while let Some((cx, cy)) = queue.pop_front() {
            if cx > 0 {
                let ni = cy * w + (cx - 1);
                if !is_bg[ni] && is_ext[ni] {
                    is_bg[ni] = true;
                    queue.push_back((cx - 1, cy));
                }
            }
            if cx + 1 < w {
                let ni = cy * w + (cx + 1);
                if !is_bg[ni] && is_ext[ni] {
                    is_bg[ni] = true;
                    queue.push_back((cx + 1, cy));
                }
            }
            if cy > 0 {
                let ni = (cy - 1) * w + cx;
                if !is_bg[ni] && is_ext[ni] {
                    is_bg[ni] = true;
                    queue.push_back((cx, cy - 1));
                }
            }
            if cy + 1 < h {
                let ni = (cy + 1) * w + cx;
                if !is_bg[ni] && is_ext[ni] {
                    is_bg[ni] = true;
                    queue.push_back((cx, cy + 1));
                }
            }
        }

        let wf = w.max(1) as f32;
        let hf = h.max(1) as f32;

        for y in 0..h {
            let fy = y as f32 / hf;
            for x in 0..w {
                let fx = x as f32 / wf;
                let i = y * w + x;
                let r = bytes[i * 4] as i32;
                let g = bytes[i * 4 + 1] as i32;
                let b = bytes[i * 4 + 2] as i32;
                let a = bytes[i * 4 + 3] as i32;

                if a < 128 {
                    continue;
                }

                let lum = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) / 255.0;
                base_lum[i] = (lum * 1.18 + 0.08).clamp(0.0, 1.0);

                // 8. Eyes (bright blue irises)
                if b > 135 && b - r > 40 && g > 55 && fy > 0.14 && fy < 0.21 && fx > 0.40 && fx < 0.58 {
                    region_mask[i] = 8;
                    continue;
                }

                // 1. Skin (warm peach tones; extended to legs when without_tights is enabled)
                let skin_max_y = if without_tights { 0.82 } else { 0.49 };
                if r > 165 && g > 95 && g < 215 && b > 55 && b < 168 && r - g > 28 && g - b > 14 && fy > 0.10 && fy < skin_max_y {
                    region_mask[i] = 1;
                    continue;
                }

                // 4. Dress Trim (light pink collar rim & bottom hem border)
                let collar_trim = fx >= 0.420 && fx <= 0.558 && fy >= 0.264 && fy <= 0.312 && r > 165 && g > 85 && b > 95 && r - g > 38;
                let hem_trim = fx >= 0.315 && fx <= 0.648 && fy >= 0.556 && fy <= 0.630 && r > 155 && g > 80 && b > 88 && r - g > 35;
                if collar_trim || hem_trim {
                    region_mask[i] = 4;
                    continue;
                }

                // 5. Bracelet (tight red wrist band, excluding pink hair behind wrist)
                if fx >= 0.642 && fx <= 0.696 && fy >= 0.310 && fy <= 0.346 && r > 115 && r - g > 55 && g < 105 && b - g <= 25 {
                    region_mask[i] = 5;
                    continue;
                }

                let in_mouth = fy > 0.212 && fy < 0.258 && fx > 0.435 && fx < 0.545;
                let in_collar = fy > 0.268 && fy < 0.335 && fx > 0.432 && fx < 0.548;
                let in_torso_front = fx >= 0.38 && fx <= 0.58 && fy >= 0.29;

                // 2. Hair (pink + dark pink shadow behind neck/ears, checked before dress)
                let hair_main = r > 155
                    && g > 55
                    && g < 205
                    && b > 90
                    && b < 228
                    && r - g > 18
                    && r - b > 10
                    && r - b < 145
                    && b >= g - 18
                    && fy < 0.44;
                let hair_shadow = r > 110
                    && r <= 175
                    && g > 32
                    && g < 110
                    && b > 55
                    && b < 140
                    && r - g > 55
                    && b - g >= 12
                    && fy > 0.10
                    && fy < 0.42;
                if !in_mouth && !in_collar && !in_torso_front && (hair_main || hair_shadow) {
                    region_mask[i] = 2;
                    continue;
                }

                // 3. Dress body (deep red dress between shoulders and hem)
                if fx >= 0.305 && fx <= 0.650 && fy >= 0.260 && fy <= 0.625 && r > 110 && r - g > 55 && g < 115 && b < 125 {
                    region_mask[i] = 3;
                    continue;
                }

                // 7. Boots (red + pink highlights below y=0.75, keeping grey soles untouched)
                if fy >= 0.75 && fy <= 0.96 && r > 120 && r - g > 30 && g < 165 {
                    region_mask[i] = 7;
                    continue;
                }

                // 6. Tights (white and cool light-gray shading inside legs)
                if !without_tights
                    && !is_bg[i]
                    && fy >= 0.58
                    && fy <= 0.815
                    && r > 135
                    && g > 135
                    && b > 140
                    && (r - g).abs() < 35
                    && (r - b).abs() < 42
                {
                    region_mask[i] = 6;
                }
            }
        }

        // Normalize luminance for naturally dark base regions (Dress = 3, Boots = 7)
        // so selected colors render at their true brightness while preserving shading.
        for target_pid in [3u8, 7u8] {
            let mut sum = 0.0f32;
            let mut count = 0u32;
            for i in 0..n {
                if region_mask[i] == target_pid {
                    let r = bytes[i * 4] as f32;
                    let g = bytes[i * 4 + 1] as f32;
                    let b = bytes[i * 4 + 2] as f32;
                    sum += (0.299 * r + 0.587 * g + 0.114 * b) / 255.0;
                    count += 1;
                }
            }
            if count > 0 {
                let mean = (sum / count as f32).max(0.08);
                for i in 0..n {
                    if region_mask[i] == target_pid {
                        let r = bytes[i * 4] as f32;
                        let g = bytes[i * 4 + 1] as f32;
                        let b = bytes[i * 4 + 2] as f32;
                        let raw_lum = (0.299 * r + 0.587 * g + 0.114 * b) / 255.0;
                        base_lum[i] = ((raw_lum / mean) * 0.90).clamp(0.18, 1.15);
                    }
                }
            }
        }

        Self {
            orig_image,
            base_lum,
            region_mask,
        }
    }
}

/// Real-time 8-part avatar recoloring engine preserving shading, lineart, and alpha transparency.
/// Region mask IDs: 0=untouched, 1=Skin, 2=Hair, 3=Dress, 4=Trim, 5=Bracelet, 6=Tights, 7=Boots, 8=Eyes.
pub struct AvatarRig {
    with_tights: AvatarVariant,
    without_tights: Option<AvatarVariant>,
    texture: Texture2D,
    last_key: Option<[u8; 33]>,
    alt_texture: Texture2D,
    alt_last_key: Option<[u8; 33]>,
}

impl AvatarRig {
    async fn load_avatar_image(paths: &[&str]) -> Option<Image> {
        for path in paths {
            let lower = path.to_ascii_lowercase();
            let fmt = if lower.ends_with(".png") {
                Some(ImageFormat::Png)
            } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
                Some(ImageFormat::Jpeg)
            } else {
                None
            };
            if let Some(bytes) = crate::resources::read_asset(path) {
                if let Ok(im) = Image::from_file_with_format(&bytes, fmt) {
                    return Some(im);
                }
            }
            if let Ok(im) = load_image(path).await {
                return Some(im);
            }
        }
        None
    }

    pub async fn load() -> Option<Self> {
        let orig_image = Self::load_avatar_image(&[
            "Assets/Avatar.png",
            "Assets/avatar.png",
            "Assets/Avatar.jpeg",
        ])
        .await?;
        let mut preview = orig_image.clone();
        crate::pixel_art::apply_to_avatar(&mut preview);
        let texture = Texture2D::from_image(&preview);
        texture.set_filter(crate::pixel_art::texture_filter());
        let alt_texture = Texture2D::from_image(&preview);
        alt_texture.set_filter(crate::pixel_art::texture_filter());
        let with_tights = AvatarVariant::from_image(orig_image, false);

        let no_tights_opt = Self::load_avatar_image(&[
            "Assets/Avatar (Without Pantys).png",
            "Assets/avatar (without pantys).png",
        ])
        .await
        .map(|im| AvatarVariant::from_image(im, true));

        Some(Self {
            with_tights,
            without_tights: no_tights_opt,
            texture,
            last_key: None,
            alt_texture,
            alt_last_key: None,
        })
    }

    pub fn build_image(&self, avatar: &AvatarColors) -> Image {
        let variant = if avatar.without_tights {
            self.without_tights.as_ref().unwrap_or(&self.with_tights)
        } else {
            &self.with_tights
        };
        let mut img = variant.orig_image.clone();
        let n = variant.region_mask.len();
        let palette = [
            avatar.skin,
            avatar.hair,
            avatar.dress,
            avatar.trim,
            avatar.bracelet,
            avatar.tights,
            avatar.boots,
            avatar.eyes,
        ];

        for i in 0..n {
            let pid = variant.region_mask[i];
            if pid == 0 {
                continue;
            }
            let ov = palette[(pid - 1) as usize];
            let lum = variant.base_lum[i];
            let strength = (ov.a / 0.85).clamp(0.0, 1.0);
            let nr = lum * (1.0 - strength + strength * ov.r.clamp(0.0, 1.0));
            let ng = lum * (1.0 - strength + strength * ov.g.clamp(0.0, 1.0));
            let nb = lum * (1.0 - strength + strength * ov.b.clamp(0.0, 1.0));
            img.bytes[i * 4] = (nr * 255.0).clamp(0.0, 255.0) as u8;
            img.bytes[i * 4 + 1] = (ng * 255.0).clamp(0.0, 255.0) as u8;
            img.bytes[i * 4 + 2] = (nb * 255.0).clamp(0.0, 255.0) as u8;
        }
        img
    }

    pub fn ensure_synced(&mut self, avatar: &AvatarColors) {
        let key = avatar.cache_key();
        if self.last_key == Some(key) {
            return;
        }
        self.last_key = Some(key);
        let mut img = self.build_image(avatar);
        crate::pixel_art::apply_to_avatar(&mut img);
        self.texture.update(&img);
        self.texture.set_filter(crate::pixel_art::texture_filter());
    }

    pub fn ensure_synced_alt(&mut self, avatar: &AvatarColors) {
        let key = avatar.cache_key();
        if self.alt_last_key == Some(key) {
            return;
        }
        self.alt_last_key = Some(key);
        let mut img = self.build_image(avatar);
        crate::pixel_art::apply_to_avatar(&mut img);
        self.alt_texture.update(&img);
        self.alt_texture.set_filter(crate::pixel_art::texture_filter());
    }

    fn export_png_inner(&self, avatar: &AvatarColors, profile_name: &str, apply_pixel_art: bool) -> String {
        ensure_data_dirs();
        let safe_name: String = profile_name
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        let base = if safe_name.trim_matches('_').is_empty() {
            "avatar".to_string()
        } else {
            safe_name.trim_matches('_').to_string()
        };
        let suffix = if apply_pixel_art { "avatar" } else { "avatar_art" };
        let filename = format!("{}_{}.png", base, suffix);
        let full_path = format!("{}/{}", AVATARS_DIR, filename);

        let mut out = self.build_image(avatar);
        if apply_pixel_art {
            crate::pixel_art::apply_to_avatar(&mut out);
        }
        // macroquad 0.4's Image::export_png flips rows vertically before writing.
        // Pre-flip here so the exported PNG opens right-side up.
        flip_image_vertical(&mut out);
        out.export_png(&full_path);
        full_path
    }

    /// Exports the avatar with transparent background and the game's pixel art filter.
    pub fn export_png(&self, avatar: &AvatarColors, profile_name: &str) -> String {
        self.export_png_inner(avatar, profile_name, true)
    }

    /// Exports the avatar with transparent background and without the pixel art filter.
    pub fn export_art_png(&self, avatar: &AvatarColors, profile_name: &str) -> String {
        self.export_png_inner(avatar, profile_name, false)
    }

    pub fn texture(&self) -> &Texture2D {
        &self.texture
    }

    pub fn alt_texture(&self) -> &Texture2D {
        &self.alt_texture
    }
}

fn lerp_f(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerp_rgb(a: (f32, f32, f32), b: (f32, f32, f32), t: f32) -> (f32, f32, f32) {
    let t = t.clamp(0.0, 1.0);
    (
        lerp_f(a.0, b.0, t),
        lerp_f(a.1, b.1, t),
        lerp_f(a.2, b.2, t),
    )
}

fn blend_pixel(buf: &mut [u8], idx: usize, sr: f32, sg: f32, sb: f32, sa: f32) {
    let a = sa.clamp(0.0, 1.0);
    let inv = 1.0 - a;
    let dr = buf[idx] as f32 / 255.0;
    let dg = buf[idx + 1] as f32 / 255.0;
    let db = buf[idx + 2] as f32 / 255.0;
    buf[idx] = ((sr * a + dr * inv).clamp(0.0, 1.0) * 255.0) as u8;
    buf[idx + 1] = ((sg * a + dg * inv).clamp(0.0, 1.0) * 255.0) as u8;
    buf[idx + 2] = ((sb * a + db * inv).clamp(0.0, 1.0) * 255.0) as u8;
    buf[idx + 3] = 255;
}

/// Generates a procedural Frutiger Aero background (cerulean sky, sunburst,
/// glossy glass swooshes, rolling lime hills, and translucent bubbles).
fn render_frutiger_aero_bg(w: u16, h: u16) -> Image {
    let width = w as usize;
    let height = h as usize;
    let mut img = Image::gen_image_color(w, h, Color::from_rgba(20, 118, 224, 255));
    let wf = width as f32;
    let hf = height as f32;
    let min_dim = wf.min(hf);

    // Deterministic bubble specs: (cx_norm, cy_norm, radius_norm, alpha)
    let bubbles: [(f32, f32, f32, f32); 14] = [
        (0.11, 0.28, 0.068, 0.50),
        (0.22, 0.16, 0.036, 0.44),
        (0.84, 0.18, 0.078, 0.46),
        (0.76, 0.34, 0.042, 0.42),
        (0.90, 0.46, 0.056, 0.44),
        (0.09, 0.56, 0.052, 0.46),
        (0.20, 0.64, 0.030, 0.38),
        (0.83, 0.64, 0.048, 0.42),
        (0.14, 0.78, 0.026, 0.34),
        (0.91, 0.76, 0.034, 0.36),
        (0.32, 0.09, 0.024, 0.36),
        (0.68, 0.11, 0.030, 0.40),
        (0.27, 0.46, 0.020, 0.30),
        (0.72, 0.52, 0.022, 0.32),
    ];

    let sun_x = wf * 0.17;
    let sun_y = hf * 0.13;

    let sky_top = (0.06, 0.41, 0.86); // Rich cerulean blue
    let sky_mid = (0.20, 0.72, 0.99); // Bright Aero sky blue
    let sky_hor = (0.76, 0.97, 1.00); // Luminous aqua-white horizon

    for y in 0..height {
        let ny = y as f32 / hf;
        let yf = y as f32;

        // Sky gradient for this scanline
        let sky_col = if ny < 0.52 {
            lerp_rgb(sky_top, sky_mid, ny / 0.52)
        } else {
            lerp_rgb(sky_mid, sky_hor, (ny - 0.52) / 0.48)
        };

        for x in 0..width {
            let nx = x as f32 / wf;
            let xf = x as f32;
            let idx = (y * width + x) * 4;

            // Base sky
            let mut r = sky_col.0;
            let mut g = sky_col.1;
            let mut b = sky_col.2;

            // Soft sunburst glow + subtle diagonal rays in upper-left
            let dx_s = xf - sun_x;
            let dy_s = yf - sun_y;
            let dist_s = (dx_s * dx_s + dy_s * dy_s).sqrt() / (min_dim * 0.95);
            if dist_s < 1.15 {
                let glow = (1.0 - dist_s / 1.15).powf(2.2);
                let angle = dy_s.atan2(dx_s);
                let ray = 0.5 + 0.5 * (angle * 9.0).sin();
                let ray_glow = glow * (0.58 + 0.24 * ray * (1.0 - dist_s.min(1.0)));
                r = lerp_f(r, 1.0, (ray_glow * 0.85).clamp(0.0, 1.0));
                g = lerp_f(g, 1.0, (ray_glow * 0.80).clamp(0.0, 1.0));
                b = lerp_f(b, 0.96, (ray_glow * 0.72).clamp(0.0, 1.0));
            }

            // Glossy curved sky swoosh ribbons
            let swoosh1 = 0.34 - 0.16 * (nx * 2.2 - 0.15).sin();
            let d1 = (ny - swoosh1).abs();
            if d1 < 0.085 {
                let a = (1.0 - d1 / 0.085).powf(2.0) * 0.20;
                r = lerp_f(r, 1.0, a);
                g = lerp_f(g, 1.0, a);
                b = lerp_f(b, 1.0, a);
            }
            let swoosh2 = 0.50 + 0.10 * (nx * 2.7 + 0.6).cos();
            let d2 = (ny - swoosh2).abs();
            if d2 < 0.055 {
                let a = (1.0 - d2 / 0.055).powf(2.0) * 0.14;
                r = lerp_f(r, 0.82, a);
                g = lerp_f(g, 1.0, a);
                b = lerp_f(b, 0.96, a);
            }

            // Horizon mist glow
            if ny > 0.58 && ny < 0.82 {
                let hm = (1.0 - ((ny - 0.71).abs() / 0.13)).clamp(0.0, 1.0);
                let ha = hm * hm * 0.30;
                r = lerp_f(r, 0.94, ha);
                g = lerp_f(g, 1.0, ha);
                b = lerp_f(b, 1.0, ha);
            }

            // Write sky first
            img.bytes[idx] = (r.clamp(0.0, 1.0) * 255.0) as u8;
            img.bytes[idx + 1] = (g.clamp(0.0, 1.0) * 255.0) as u8;
            img.bytes[idx + 2] = (b.clamp(0.0, 1.0) * 255.0) as u8;
            img.bytes[idx + 3] = 255;

            // Back rolling lime hill
            let back_hill = 0.735 + 0.048 * (nx * 3.8 + 1.1).sin();
            if ny >= back_hill {
                let depth = ((ny - back_hill) / 0.28).clamp(0.0, 1.0);
                let hcol = lerp_rgb((0.46, 0.89, 0.32), (0.16, 0.64, 0.22), depth);
                let rim = ((ny - back_hill) < 0.008) as u8 as f32 * 0.28;
                blend_pixel(
                    &mut img.bytes,
                    idx,
                    lerp_f(hcol.0, 0.92, rim),
                    lerp_f(hcol.1, 1.0, rim),
                    lerp_f(hcol.2, 0.72, rim),
                    1.0,
                );
            }

            // Front glossy emerald-lime hill
            let front_hill = 0.795 + 0.055 * (nx * 3.1 - 0.8).sin();
            if ny >= front_hill {
                let depth = ((ny - front_hill) / 0.22).clamp(0.0, 1.0);
                let hcol = lerp_rgb((0.62, 0.96, 0.34), (0.18, 0.68, 0.20), depth);
                let crest_dist = ny - front_hill;
                let rim = if crest_dist < 0.014 {
                    (1.0 - crest_dist / 0.014) * 0.42
                } else {
                    0.0
                };
                blend_pixel(
                    &mut img.bytes,
                    idx,
                    lerp_f(hcol.0, 0.95, rim),
                    lerp_f(hcol.1, 1.0, rim),
                    lerp_f(hcol.2, 0.78, rim),
                    1.0,
                );
            }

            // Soft diagonal top glass gloss across whole card
            let diag = nx * 0.62 + ny * 0.95;
            if diag < 0.56 {
                let ga = ((0.56 - diag) / 0.56).powf(2.4) * 0.14;
                blend_pixel(&mut img.bytes, idx, 1.0, 1.0, 1.0, ga);
            }
        }
    }

    // Draw translucent glass/water bubbles with specular highlights
    for &(bcx, bcy, br, base_a) in &bubbles {
        let cx = bcx * wf;
        let cy = bcy * hf;
        let rad = br * min_dim;
        let r_ceil = rad.ceil() as i32 + 2;
        let x0 = (cx as i32 - r_ceil).max(0) as usize;
        let x1 = (cx as i32 + r_ceil).min(width as i32 - 1) as usize;
        let y0 = (cy as i32 - r_ceil).max(0) as usize;
        let y1 = (cy as i32 + r_ceil).min(height as i32 - 1) as usize;

        for y in y0..=y1 {
            let dy = (y as f32 - cy) / rad;
            for x in x0..=x1 {
                let dx = (x as f32 - cx) / rad;
                let d = (dx * dx + dy * dy).sqrt();
                if d > 1.02 {
                    continue;
                }
                let idx = (y * width + x) * 4;
                // Soft inner glass body
                if d <= 1.0 {
                    let body_a = base_a * (0.14 + 0.34 * d.powf(2.4));
                    blend_pixel(&mut img.bytes, idx, 0.86, 0.98, 1.0, body_a);
                }
                // Crisp outer rim
                let rim_dist = (d - 0.94).abs();
                if rim_dist < 0.08 {
                    let rim_a = (1.0 - rim_dist / 0.08) * base_a * 0.88;
                    blend_pixel(&mut img.bytes, idx, 1.0, 1.0, 1.0, rim_a);
                }
                // Top-left glossy specular dot
                let sx = dx + 0.34;
                let sy = dy + 0.36;
                let sd = (sx * sx + sy * sy).sqrt();
                if sd < 0.34 {
                    let spec_a = (1.0 - sd / 0.34).powf(1.8) * 0.72;
                    blend_pixel(&mut img.bytes, idx, 1.0, 1.0, 1.0, spec_a);
                }
                // Subtle bottom-right bounce tint
                let bx = dx - 0.32;
                let by = dy - 0.38;
                let bd = (bx * bx + by * by).sqrt();
                if bd < 0.38 {
                    let b_a = (1.0 - bd / 0.38).powf(2.0) * 0.24;
                    blend_pixel(&mut img.bytes, idx, 0.72, 1.0, 0.92, b_a);
                }
            }
        }
    }

    img
}

/// Alpha-composites `fg` centered over `bg` (same dimensions).
fn composite_image_over(bg: &mut Image, fg: &Image) {
    let n = (bg.width as usize) * (bg.height as usize);
    for i in 0..n {
        let idx = i * 4;
        let sa = fg.bytes[idx + 3] as f32 / 255.0;
        if sa <= 0.002 {
            continue;
        }
        let sr = fg.bytes[idx] as f32 / 255.0;
        let sg = fg.bytes[idx + 1] as f32 / 255.0;
        let sb = fg.bytes[idx + 2] as f32 / 255.0;
        blend_pixel(&mut bg.bytes, idx, sr, sg, sb, sa);
    }
}

/// Flips image rows vertically in place.
fn flip_image_vertical(img: &mut Image) {
    let w = img.width as usize;
    let h = img.height as usize;
    let row_bytes = w * 4;
    for y in 0..(h / 2) {
        let top = y * row_bytes;
        let bot = (h - 1 - y) * row_bytes;
        for x in 0..row_bytes {
            img.bytes.swap(top + x, bot + x);
        }
    }
}

/// Draws the customized avatar as a large, frameless standing character portrait (puzzle-game style).
pub fn draw_avatar_character(
    rig: Option<&mut AvatarRig>,
    avatar: &AvatarColors,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) {
    if let Some(r) = rig {
        r.ensure_synced(avatar);
        let t = r.texture();
        let tw = t.width().max(1.0);
        let th = t.height().max(1.0);
        let scale = (w / tw).min(h / th);
        let dw = tw * scale;
        let dh = th * scale;
        let dx = x + (w - dw) * 0.5;
        let dy = y + (h - dh);
        draw_texture_ex(
            t,
            dx,
            dy,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(dw, dh)),
                ..Default::default()
            },
        );
    } else {
        let cx = x + w * 0.5;
        draw_oval(cx, y + h * 0.21, w * 0.14, h * 0.10, Color::new(0.88, 0.95, 1.0, 0.85));
        draw_oval(cx, y + h * 0.44, w * 0.20, h * 0.16, Color::new(0.75, 0.88, 0.98, 0.78));
        draw_oval(cx - w * 0.09, y + h * 0.70, w * 0.07, h * 0.15, Color::new(0.70, 0.84, 0.95, 0.75));
        draw_oval(cx + w * 0.09, y + h * 0.70, w * 0.07, h * 0.15, Color::new(0.70, 0.84, 0.95, 0.75));
        draw_oval(cx - w * 0.09, y + h * 0.89, w * 0.08, h * 0.08, Color::new(0.55, 0.72, 0.86, 0.85));
        draw_oval(cx + w * 0.09, y + h * 0.89, w * 0.08, h * 0.08, Color::new(0.55, 0.72, 0.86, 0.85));
    }
}

/// Draws an avatar using the secondary cache texture (used by Statistics so browsing
/// profiles never overwrites the active profile's top-bar avatar texture).
pub fn draw_avatar_preview_alt(
    rig: Option<&mut AvatarRig>,
    avatar: &AvatarColors,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
) {
    draw_panel(
        x,
        y,
        w,
        h,
        Color::new(0.06, 0.28, 0.48, 0.62),
        Color::new(0.84, 0.96, 1.0, 0.88),
    );
    let pad = (w.min(h) * 0.05).clamp(2.0, 10.0);
    let inner_x = x + pad;
    let inner_y = y + pad;
    let inner_w = (w - pad * 2.0).max(1.0);
    let inner_h = (h - pad * 2.0).max(1.0);
    if let Some(r) = rig {
        r.ensure_synced_alt(avatar);
        let t = r.alt_texture();
        let tw = t.width().max(1.0);
        let th = t.height().max(1.0);
        let scale = (inner_w / tw).min(inner_h / th);
        let dw = tw * scale;
        let dh = th * scale;
        let dx = inner_x + (inner_w - dw) * 0.5;
        let dy = inner_y + (inner_h - dh) * 0.5;
        draw_texture_ex(
            t,
            dx,
            dy,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(dw, dh)),
                ..Default::default()
            },
        );
    }
}

/// Draws the customized avatar inside an Aero Glass frame with optional region guide outlines.
pub fn draw_avatar_preview(
    rig: Option<&mut AvatarRig>,
    avatar: &AvatarColors,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    show_guides: bool,
    selected_part: Option<AvatarPart>,
) {
    draw_panel(
        x,
        y,
        w,
        h,
        Color::new(0.06, 0.28, 0.48, 0.62),
        Color::new(0.84, 0.96, 1.0, 0.88),
    );

    let pad = (w.min(h) * 0.05).clamp(2.0, 10.0);
    let inner_x = x + pad;
    let inner_y = y + pad;
    let inner_w = (w - pad * 2.0).max(1.0);
    let inner_h = (h - pad * 2.0).max(1.0);

    let (dx, dy, dw, dh) = if let Some(r) = rig {
        r.ensure_synced(avatar);
        let t = r.texture();
        let tw = t.width().max(1.0);
        let th = t.height().max(1.0);
        let scale = (inner_w / tw).min(inner_h / th);
        let dw = tw * scale;
        let dh = th * scale;
        let dx = inner_x + (inner_w - dw) * 0.5;
        let dy = inner_y + (inner_h - dh) * 0.5;
        draw_texture_ex(
            t,
            dx,
            dy,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(dw, dh)),
                ..Default::default()
            },
        );
        (dx, dy, dw, dh)
    } else {
        let cx = inner_x + inner_w * 0.5;
        draw_oval(cx, inner_y + inner_h * 0.21, inner_w * 0.14, inner_h * 0.10, Color::new(0.88, 0.95, 1.0, 0.85));
        draw_oval(cx, inner_y + inner_h * 0.44, inner_w * 0.20, inner_h * 0.16, Color::new(0.75, 0.88, 0.98, 0.78));
        draw_oval(cx - inner_w * 0.09, inner_y + inner_h * 0.70, inner_w * 0.07, inner_h * 0.15, Color::new(0.70, 0.84, 0.95, 0.75));
        draw_oval(cx + inner_w * 0.09, inner_y + inner_h * 0.70, inner_w * 0.07, inner_h * 0.15, Color::new(0.70, 0.84, 0.95, 0.75));
        draw_oval(cx - inner_w * 0.09, inner_y + inner_h * 0.89, inner_w * 0.08, inner_h * 0.08, Color::new(0.55, 0.72, 0.86, 0.85));
        draw_oval(cx + inner_w * 0.09, inner_y + inner_h * 0.89, inner_w * 0.08, inner_h * 0.08, Color::new(0.55, 0.72, 0.86, 0.85));
        (inner_x, inner_y, inner_w, inner_h)
    };

    if show_guides {
        let px = |nx: f32| dx + nx * dw;
        let py = |ny: f32| dy + ny * dh;
        let guide_col = |part: AvatarPart, base: Color| {
            if selected_part == Some(part) {
                WHITE
            } else {
                Color::new(base.r, base.g, base.b, 0.72)
            }
        };
        let th = |part: AvatarPart| if selected_part == Some(part) { 2.4 } else { 1.4 };

        let hc = guide_col(AvatarPart::Hair, Color::new(0.45, 0.85, 1.0, 1.0));
        draw_oval_outline(px(0.486), py(0.095), dw * 0.132, dh * 0.058, th(AvatarPart::Hair), hc);
        draw_oval_outline(px(0.371), py(0.240), dw * 0.040, dh * 0.105, th(AvatarPart::Hair), hc);
        draw_oval_outline(px(0.606), py(0.238), dw * 0.040, dh * 0.100, th(AvatarPart::Hair), hc);

        let sc = guide_col(AvatarPart::Skin, Color::new(1.0, 0.82, 0.62, 1.0));
        draw_oval_outline(px(0.490), py(0.185), dw * 0.092, dh * 0.066, th(AvatarPart::Skin), sc);
        draw_oval_outline(px(0.352), py(0.382), dw * 0.048, dh * 0.072, th(AvatarPart::Skin), sc);
        draw_oval_outline(px(0.684), py(0.286), dw * 0.048, dh * 0.046, th(AvatarPart::Skin), sc);

        let dc = guide_col(AvatarPart::Dress, Color::new(1.0, 0.48, 0.56, 1.0));
        draw_oval_outline(px(0.480), py(0.455), dw * 0.125, dh * 0.135, th(AvatarPart::Dress), dc);

        let trc = guide_col(AvatarPart::Trim, Color::new(1.0, 0.88, 0.35, 1.0));
        draw_oval_outline(px(0.489), py(0.286), dw * 0.062, dh * 0.018, th(AvatarPart::Trim), trc);
        draw_oval_outline(px(0.480), py(0.592), dw * 0.145, dh * 0.022, th(AvatarPart::Trim), trc);

        let brc = guide_col(AvatarPart::Bracelet, Color::new(0.40, 0.96, 0.72, 1.0));
        draw_oval_outline(px(0.668), py(0.328), dw * 0.028, dh * 0.018, th(AvatarPart::Bracelet), brc);

        let ec = guide_col(AvatarPart::Eyes, Color::new(0.42, 0.98, 0.68, 1.0));
        draw_oval_outline(px(0.446), py(0.175), dw * 0.018, dh * 0.017, th(AvatarPart::Eyes), ec);
        draw_oval_outline(px(0.535), py(0.178), dw * 0.019, dh * 0.017, th(AvatarPart::Eyes), ec);

        let tc = guide_col(AvatarPart::Tights, Color::new(0.84, 0.62, 1.0, 1.0));
        draw_oval_outline(px(0.426), py(0.695), dw * 0.040, dh * 0.095, th(AvatarPart::Tights), tc);
        draw_oval_outline(px(0.580), py(0.695), dw * 0.040, dh * 0.095, th(AvatarPart::Tights), tc);

        let bc = guide_col(AvatarPart::Boots, Color::new(1.0, 0.56, 0.62, 1.0));
        draw_oval_outline(px(0.415), py(0.865), dw * 0.066, dh * 0.078, th(AvatarPart::Boots), bc);
        draw_oval_outline(px(0.630), py(0.868), dw * 0.056, dh * 0.078, th(AvatarPart::Boots), bc);
    }
}
