use std::fs;

pub const DATA_DIR: &str = "data";
pub const SETTINGS_FILE: &str = "data/settings.json";
pub const PROFILES_FILE: &str = "data/profiles.json";
pub const AVATARS_DIR: &str = "data/Avatarts";

pub fn ensure_data_dirs() {
    let _ = fs::create_dir_all(DATA_DIR);
    let _ = fs::create_dir_all(AVATARS_DIR);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioMode {
    Stereo,
    Surround51,
    Surround71,
}

impl AudioMode {
    pub fn as_str(self) -> &'static str {
        match self {
            AudioMode::Stereo => "stereo",
            AudioMode::Surround51 => "5.1",
            AudioMode::Surround71 => "7.1",
        }
    }

    pub fn from_str_lossy(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "5.1" | "surround51" | "5_1" => AudioMode::Surround51,
            "7.1" | "surround71" | "7_1" => AudioMode::Surround71,
            _ => AudioMode::Stereo,
        }
    }

    pub fn channels(self) -> u16 {
        match self {
            AudioMode::Stereo => 2,
            AudioMode::Surround51 => 6,
            AudioMode::Surround71 => 8,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GlyphStyle {
    Auto,
    Keyboard,
    Xbox,
    PlayStation,
    Nintendo,
    Generic,
}

impl GlyphStyle {
    pub fn as_str(self) -> &'static str {
        match self {
            GlyphStyle::Auto => "auto",
            GlyphStyle::Keyboard => "keyboard",
            GlyphStyle::Xbox => "xbox",
            GlyphStyle::PlayStation => "playstation",
            GlyphStyle::Nintendo => "nintendo",
            GlyphStyle::Generic => "generic",
        }
    }

    pub fn from_str_lossy(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "keyboard" | "kb" | "kbm" | "pc" => GlyphStyle::Keyboard,
            "xbox" => GlyphStyle::Xbox,
            "playstation" | "ps" | "ps4" | "ps5" => GlyphStyle::PlayStation,
            "nintendo" | "switch" => GlyphStyle::Nintendo,
            "generic" => GlyphStyle::Generic,
            _ => GlyphStyle::Auto,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            GlyphStyle::Auto => "Auto",
            GlyphStyle::Keyboard => "Key",
            GlyphStyle::Xbox => "Xbox",
            GlyphStyle::PlayStation => "PS",
            GlyphStyle::Nintendo => "NSW",
            GlyphStyle::Generic => "Gen",
        }
    }

    pub const ALL: [GlyphStyle; 6] = [
        GlyphStyle::Auto,
        GlyphStyle::Keyboard,
        GlyphStyle::Xbox,
        GlyphStyle::PlayStation,
        GlyphStyle::Nintendo,
        GlyphStyle::Generic,
    ];
}

#[derive(Clone, Debug)]
pub struct GameSettings {
    pub music_volume: f32,
    pub music_muted: bool,
    pub sfx_volume: f32,
    pub sfx_muted: bool,
    pub audio_mode: AudioMode,
    pub fullscreen: bool,
    pub res_w: u32,
    pub res_h: u32,
    pub glyph_style: GlyphStyle,
    pub console_mode: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            music_volume: 1.0,
            music_muted: false,
            sfx_volume: 1.0,
            sfx_muted: false,
            audio_mode: AudioMode::Stereo,
            fullscreen: true,
            res_w: 1280,
            res_h: 720,
            glyph_style: GlyphStyle::Auto,
            console_mode: false,
        }
    }
}

fn parse_resolution(raw: &str) -> Option<(u32, u32)> {
    let lower = raw.trim().to_ascii_lowercase();
    let (ws, hs) = lower.split_once('x')?;
    let w: u32 = ws.trim().parse().ok()?;
    let h: u32 = hs.trim().parse().ok()?;
    if w >= 640 && h >= 480 {
        Some((w, h))
    } else {
        None
    }
}

impl GameSettings {
    pub fn load() -> Self {
        ensure_data_dirs();
        let Ok(content) = fs::read_to_string(SETTINGS_FILE) else {
            let defaults = Self::default();
            defaults.save();
            return defaults;
        };

        let mut s = Self::default();
        if let Some(v) = json_get_f32(&content, "music_volume") {
            s.music_volume = v.clamp(0.0, 1.0);
        }
        if let Some(v) = json_get_bool(&content, "music_muted") {
            s.music_muted = v;
        }
        if let Some(v) = json_get_f32(&content, "sfx_volume") {
            s.sfx_volume = v.clamp(0.0, 1.0);
        }
        if let Some(v) = json_get_bool(&content, "sfx_muted") {
            s.sfx_muted = v;
        }
        if let Some(mode) = json_get_string(&content, "audio_mode") {
            s.audio_mode = AudioMode::from_str_lossy(&mode);
        }
        if let Some(v) = json_get_bool(&content, "fullscreen") {
            s.fullscreen = v;
        }
        if let Some(res) = json_get_string(&content, "resolution") {
            if let Some((w, h)) = parse_resolution(&res) {
                s.res_w = w;
                s.res_h = h;
            }
        }
        if let Some(gs) = json_get_string(&content, "glyph_style") {
            s.glyph_style = GlyphStyle::from_str_lossy(&gs);
        }
        if let Some(v) = json_get_bool(&content, "console_mode") {
            s.console_mode = v;
        }
        s
    }

    pub fn save(&self) {
        ensure_data_dirs();
        let res = format!("{}x{}", self.res_w.max(640), self.res_h.max(480));
        let json = format!(
            "{{\n  \
             \"music_volume\": {:.3},\n  \
             \"music_muted\": {},\n  \
             \"sfx_volume\": {:.3},\n  \
             \"sfx_muted\": {},\n  \
             \"audio_mode\": \"{}\",\n  \
             \"fullscreen\": {},\n  \
             \"resolution\": \"{}\",\n  \
             \"glyph_style\": \"{}\",\n  \
             \"console_mode\": {}\n\
             }}\n",
            self.music_volume.clamp(0.0, 1.0),
            self.music_muted,
            self.sfx_volume.clamp(0.0, 1.0),
            self.sfx_muted,
            self.audio_mode.as_str(),
            self.fullscreen,
            res,
            self.glyph_style.as_str(),
            self.console_mode
        );
        let _ = fs::write(SETTINGS_FILE, json);
    }
}

pub fn json_escape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

fn find_json_value<'a>(src: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{}\"", key);
    let mut search_from = 0usize;
    while let Some(rel) = src[search_from..].find(&needle) {
        let key_end = search_from + rel + needle.len();
        let rest = src[key_end..].trim_start();
        if let Some(after_colon) = rest.strip_prefix(':') {
            return Some(after_colon.trim_start());
        }
        search_from = key_end;
    }
    None
}

pub fn json_get_string(src: &str, key: &str) -> Option<String> {
    let rest = find_json_value(src, key)?;
    let inner = rest.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => return Some(out),
            '\\' => {
                if let Some(esc) = chars.next() {
                    match esc {
                        '"' => out.push('"'),
                        '\\' => out.push('\\'),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        other => out.push(other),
                    }
                }
            }
            c => out.push(c),
        }
    }
    None
}

pub fn json_get_bool(src: &str, key: &str) -> Option<bool> {
    let rest = find_json_value(src, key)?;
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

pub fn json_get_f32(src: &str, key: &str) -> Option<f32> {
    let rest = find_json_value(src, key)?;
    let token: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-' || *c == '+' || *c == '.')
        .collect();
    if token.is_empty() {
        None
    } else {
        token.parse().ok()
    }
}

pub fn json_get_u32(src: &str, key: &str) -> Option<u32> {
    let rest = find_json_value(src, key)?;
    if rest.starts_with("null") {
        return None;
    }
    let token: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    token.parse().ok()
}

pub fn json_get_i32(src: &str, key: &str) -> Option<i32> {
    let rest = find_json_value(src, key)?;
    let token: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    token.parse().ok()
}

pub fn json_get_usize(src: &str, key: &str) -> Option<usize> {
    let rest = find_json_value(src, key)?;
    let token: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    token.parse().ok()
}

/// Extracts top-level flat `{ ... }` objects from a named JSON array field.
pub fn json_get_object_array<'a>(src: &'a str, key: &str) -> Vec<&'a str> {
    let Some(rest) = find_json_value(src, key) else {
        return Vec::new();
    };
    let Some(after_open) = rest.strip_prefix('[') else {
        return Vec::new();
    };

    let mut objs = Vec::new();
    let mut in_str = false;
    let mut escaped = false;
    let mut depth = 0i32;
    let mut obj_start: Option<usize> = None;

    for (idx, ch) in after_open.char_indices() {
        if in_str {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '{' => {
                if depth == 0 {
                    obj_start = Some(idx);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 0 {
                    if let Some(start) = obj_start.take() {
                        objs.push(&after_open[start..=idx]);
                    }
                }
            }
            ']' if depth == 0 => break,
            _ => {}
        }
    }
    objs
}
