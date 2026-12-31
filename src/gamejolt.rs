#![allow(dead_code)]

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::sync::mpsc::{self, Receiver, Sender};

#[link(name = "gamejolt_bridge", kind = "static")]
extern "C" {
    fn gj_init(game_id: *const c_char, private_key: *const c_char) -> c_int;
    fn gj_is_initialized() -> c_int;
    fn gj_set_credentials(username: *const c_char, game_token: *const c_char) -> c_int;
    fn gj_is_authenticated() -> c_int;
    fn gj_clear_credentials();
    fn gj_auth_user(username: *const c_char, game_token: *const c_char) -> c_int;
    fn gj_session_open() -> c_int;
    fn gj_session_ping() -> c_int;
    fn gj_session_close() -> c_int;
    fn gj_submit_score(
        table_id: c_int,
        score: c_int,
        score_text: *const c_char,
        extra_data: *const c_char,
    ) -> c_int;
    fn gj_fetch_scores(
        table_id: c_int,
        limit: c_int,
        out_buf: *mut c_char,
        out_size: usize,
    ) -> c_int;
    fn gj_fetch_friends(out_buf: *mut c_char, out_size: usize) -> c_int;
    fn gj_fetch_users(
        user_ids_csv: *const c_char,
        out_buf: *mut c_char,
        out_size: usize,
    ) -> c_int;
    fn gj_unlock_trophy(trophy_id: c_int) -> c_int;
    fn gj_last_status() -> *const c_char;
}

const RESP_BUF_SIZE: usize = 65536;

#[derive(Clone, Debug)]
pub struct ScoreEntry {
    pub user: String,
    pub score: String,
    pub sort: i32,
}

#[derive(Clone, Debug)]
pub struct FriendUser {
    pub id: String,
    pub username: String,
    pub status: String,
}

#[derive(Clone, Debug)]
pub enum GjEvent {
    AuthResult { ok: bool, username: String, status: String },
    SessionResult { ok: bool, status: String },
    ScoresLoaded { ok: bool, entries: Vec<ScoreEntry>, status: String },
    FriendsLoaded { ok: bool, friends: Vec<FriendUser>, status: String },
    ScoreSubmitted { ok: bool, status: String },
}

pub fn init(game_id: &str, private_key: &str) -> bool {
    let Ok(c_id) = CString::new(game_id) else {
        return false;
    };
    let Ok(c_key) = CString::new(private_key) else {
        return false;
    };
    unsafe { gj_init(c_id.as_ptr(), c_key.as_ptr()) != 0 }
}

pub fn is_initialized() -> bool {
    unsafe { gj_is_initialized() != 0 }
}

pub fn set_credentials(username: &str, game_token: &str) -> bool {
    let Ok(c_user) = CString::new(username) else {
        return false;
    };
    let Ok(c_token) = CString::new(game_token) else {
        return false;
    };
    unsafe { gj_set_credentials(c_user.as_ptr(), c_token.as_ptr()) != 0 }
}

pub fn is_authenticated() -> bool {
    unsafe { gj_is_authenticated() != 0 }
}

pub fn clear_credentials() {
    unsafe { gj_clear_credentials() }
}

pub fn auth_user(username: &str, game_token: &str) -> bool {
    let Ok(c_user) = CString::new(username) else {
        return false;
    };
    let Ok(c_token) = CString::new(game_token) else {
        return false;
    };
    unsafe { gj_auth_user(c_user.as_ptr(), c_token.as_ptr()) != 0 }
}

pub fn session_open() -> bool {
    unsafe { gj_session_open() != 0 }
}

pub fn session_ping() -> bool {
    unsafe { gj_session_ping() != 0 }
}

pub fn session_close() -> bool {
    unsafe { gj_session_close() != 0 }
}

pub fn submit_score(table_id: i32, score: i32, score_text: &str, extra_data: Option<&str>) -> bool {
    let Ok(c_text) = CString::new(score_text) else {
        return false;
    };
    let c_extra = extra_data.and_then(|s| CString::new(s).ok());
    let extra_ptr = c_extra.as_ref().map(|s| s.as_ptr()).unwrap_or(std::ptr::null());
    unsafe { gj_submit_score(table_id, score, c_text.as_ptr(), extra_ptr) != 0 }
}

pub fn unlock_trophy(trophy_id: i32) -> bool {
    unsafe { gj_unlock_trophy(trophy_id) != 0 }
}

pub fn last_status() -> String {
    unsafe {
        let ptr = gj_last_status();
        if ptr.is_null() {
            String::new()
        } else {
            CStr::from_ptr(ptr).to_string_lossy().into_owned()
        }
    }
}

fn read_keypair_lines(raw: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let line = line.trim();
        if let Some((k, v)) = line.split_once(':') {
            let val = v.trim().trim_matches('"').replace("\\\"", "\"");
            out.push((k.trim().to_owned(), val));
        }
    }
    out
}

pub fn fetch_scores_raw(table_id: i32, limit: i32) -> Option<String> {
    let mut buf = vec![0u8; RESP_BUF_SIZE];
    let ok = unsafe {
        gj_fetch_scores(table_id, limit, buf.as_mut_ptr() as *mut c_char, buf.len()) != 0
    };
    if !ok {
        return None;
    }
    let nul = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    Some(String::from_utf8_lossy(&buf[..nul]).into_owned())
}

pub fn fetch_scores(table_id: i32, limit: i32) -> Result<Vec<ScoreEntry>, String> {
    let raw = fetch_scores_raw(table_id, limit).ok_or_else(last_status)?;
    let mut entries = Vec::new();
    let mut cur_score: Option<String> = None;
    let mut cur_sort: i32 = 0;
    let mut cur_user = String::new();
    let mut cur_guest = String::new();

    for (k, v) in read_keypair_lines(&raw) {
        match k.as_str() {
            "score" => {
                if let Some(prev) = cur_score.take() {
                    let display_user = if !cur_user.is_empty() {
                        std::mem::take(&mut cur_user)
                    } else if !cur_guest.is_empty() {
                        std::mem::take(&mut cur_guest)
                    } else {
                        "Player".to_owned()
                    };
                    entries.push(ScoreEntry {
                        user: display_user,
                        score: prev,
                        sort: cur_sort,
                    });
                    cur_sort = 0;
                }
                cur_score = Some(v);
            }
            "sort" => cur_sort = v.parse::<i32>().unwrap_or(0),
            "user" => cur_user = v,
            "guest" => cur_guest = v,
            _ => {}
        }
    }
    if let Some(prev) = cur_score.take() {
        let display_user = if !cur_user.is_empty() {
            cur_user
        } else if !cur_guest.is_empty() {
            cur_guest
        } else {
            "Player".to_owned()
        };
        entries.push(ScoreEntry {
            user: display_user,
            score: prev,
            sort: cur_sort,
        });
    }
    Ok(entries)
}

pub fn fetch_friend_ids() -> Result<Vec<String>, String> {
    let mut buf = vec![0u8; RESP_BUF_SIZE];
    let ok = unsafe { gj_fetch_friends(buf.as_mut_ptr() as *mut c_char, buf.len()) != 0 };
    if !ok {
        return Err(last_status());
    }
    let nul = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    let raw = String::from_utf8_lossy(&buf[..nul]);
    let mut ids = Vec::new();
    for (k, v) in read_keypair_lines(&raw) {
        if k == "friend_id" && !v.is_empty() {
            ids.push(v);
        }
    }
    Ok(ids)
}

pub fn fetch_users_by_ids(ids: &[String]) -> Result<Vec<FriendUser>, String> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let csv = ids.join(",");
    let c_csv = CString::new(csv).map_err(|_| "Invalid user IDs".to_owned())?;
    let mut buf = vec![0u8; RESP_BUF_SIZE];
    let ok = unsafe {
        gj_fetch_users(c_csv.as_ptr(), buf.as_mut_ptr() as *mut c_char, buf.len()) != 0
    };
    if !ok {
        return Err(last_status());
    }
    let nul = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
    let raw = String::from_utf8_lossy(&buf[..nul]);
    let mut users = Vec::new();
    let mut cur_id: Option<String> = None;
    let mut cur_name = String::new();
    let mut cur_status = String::new();

    for (k, v) in read_keypair_lines(&raw) {
        match k.as_str() {
            "id" => {
                if let Some(prev_id) = cur_id.take() {
                    users.push(FriendUser {
                        id: prev_id,
                        username: std::mem::take(&mut cur_name),
                        status: std::mem::take(&mut cur_status),
                    });
                }
                cur_id = Some(v);
            }
            "username" => cur_name = v,
            "status" => cur_status = v,
            _ => {}
        }
    }
    if let Some(prev_id) = cur_id.take() {
        users.push(FriendUser {
            id: prev_id,
            username: cur_name,
            status: cur_status,
        });
    }
    Ok(users)
}

/// Loads (game_id, private_key) from env vars `GJ_GAME_ID` / `GJ_PRIVATE_KEY`
/// or from `data/gamejolt.txt` (line 1 = game_id, line 2 = private_key).
pub fn load_config() -> Option<(String, String)> {
    if let (Ok(id), Ok(key)) = (std::env::var("GJ_GAME_ID"), std::env::var("GJ_PRIVATE_KEY")) {
        let id = id.trim();
        let key = key.trim();
        if !id.is_empty() && !key.is_empty() {
            return Some((id.to_owned(), key.to_owned()));
        }
    }
    let mut candidates = vec![
        std::path::PathBuf::from("data/gamejolt.txt"),
        std::path::PathBuf::from("gamejolt.txt"),
    ];
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent();
        for _ in 0..4 {
            if let Some(d) = dir {
                candidates.push(d.join("data").join("gamejolt.txt"));
                candidates.push(d.join("gamejolt.txt"));
                dir = d.parent();
            } else {
                break;
            }
        }
    }
    for path in candidates {
        if let Ok(content) = std::fs::read_to_string(&path) {
            let mut lines = content.lines().map(|l| l.trim()).filter(|l| !l.is_empty());
            if let (Some(id), Some(key)) = (lines.next(), lines.next()) {
                return Some((id.to_owned(), key.to_owned()));
            }
        }
    }
    None
}

/// Non-blocking Game Jolt client state for use inside the macroquad render loop.
pub struct GjClient {
    tx: Sender<GjEvent>,
    rx: Receiver<GjEvent>,
    pub configured: bool,
    pub logged_in: bool,
    pub username: String,
    pub token: String,
    pub status: String,
    pub busy: bool,
    pub scores: Vec<ScoreEntry>,
    pub friends: Vec<FriendUser>,
    pub active_tab: usize, // 0 = Account, 1 = Leaderboard, 2 = Friends
    pub ping_timer: f32,
}

impl GjClient {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let (configured, status) = if let Some((id, key)) = load_config() {
            if init(&id, &key) {
                (true, "Ready to sign in".to_owned())
            } else {
                (false, last_status())
            }
        } else {
            (
                false,
                "Add data/gamejolt.txt (line 1: Game ID, line 2: Private Key)".to_owned(),
            )
        };
        Self {
            tx,
            rx,
            configured,
            logged_in: false,
            username: String::new(),
            token: String::new(),
            status,
            busy: false,
            scores: Vec::new(),
            friends: Vec::new(),
            active_tab: 0,
            ping_timer: 0.0,
        }
    }

    pub fn update(&mut self, dt: f32) {
        while let Ok(ev) = self.rx.try_recv() {
            self.busy = false;
            match ev {
                GjEvent::AuthResult { ok, username, status } => {
                    self.logged_in = ok;
                    if ok {
                        self.username = username;
                        self.ping_timer = 0.0;
                    }
                    self.status = status;
                }
                GjEvent::SessionResult { ok: _, status } => {
                    self.status = status;
                }
                GjEvent::ScoresLoaded { ok, entries, status } => {
                    if ok {
                        self.scores = entries;
                    }
                    self.status = status;
                }
                GjEvent::FriendsLoaded { ok, friends, status } => {
                    if ok {
                        self.friends = friends;
                    }
                    self.status = status;
                }
                GjEvent::ScoreSubmitted { ok: _, status } => {
                    self.status = status;
                }
            }
        }

        if self.logged_in && self.configured {
            self.ping_timer += dt;
            if self.ping_timer >= 30.0 {
                self.ping_timer = 0.0;
                std::thread::spawn(|| {
                    let _ = session_ping();
                });
            }
        }
    }

    pub fn login_async(&mut self, username: String, token: String) {
        if !self.configured {
            self.status = "Add data/gamejolt.txt first".to_owned();
            return;
        }
        self.busy = true;
        self.status = "Signing in...".to_owned();
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let ok = auth_user(&username, &token);
            let status = if ok {
                let _ = session_open();
                "Signed in!".to_owned()
            } else {
                last_status()
            };
            let _ = tx.send(GjEvent::AuthResult { ok, username, status });
        });
    }

    pub fn logout_async(&mut self) {
        if self.logged_in {
            std::thread::spawn(|| {
                let _ = session_close();
                clear_credentials();
            });
        } else {
            clear_credentials();
        }
        self.logged_in = false;
        self.friends.clear();
        self.status = "Signed out".to_owned();
    }

    pub fn fetch_scores_async(&mut self, table_id: i32, limit: i32) {
        if !self.configured {
            self.status = "Add data/gamejolt.txt first".to_owned();
            return;
        }
        self.busy = true;
        self.status = "Loading leaderboard...".to_owned();
        let tx = self.tx.clone();
        std::thread::spawn(move || match fetch_scores(table_id, limit) {
            Ok(entries) => {
                let _ = tx.send(GjEvent::ScoresLoaded {
                    ok: true,
                    entries,
                    status: "Leaderboard updated".to_owned(),
                });
            }
            Err(err) => {
                let _ = tx.send(GjEvent::ScoresLoaded {
                    ok: false,
                    entries: Vec::new(),
                    status: err,
                });
            }
        });
    }

    pub fn fetch_friends_async(&mut self) {
        if !self.logged_in {
            self.status = "Sign in to view friends".to_owned();
            return;
        }
        self.busy = true;
        self.status = "Loading friends...".to_owned();
        let tx = self.tx.clone();
        std::thread::spawn(move || match fetch_friend_ids() {
            Ok(ids) => {
                if ids.is_empty() {
                    let _ = tx.send(GjEvent::FriendsLoaded {
                        ok: true,
                        friends: Vec::new(),
                        status: "No friends found".to_owned(),
                    });
                    return;
                }
                match fetch_users_by_ids(&ids) {
                    Ok(friends) => {
                        let _ = tx.send(GjEvent::FriendsLoaded {
                            ok: true,
                            friends,
                            status: "Friends updated".to_owned(),
                        });
                    }
                    Err(err) => {
                        let _ = tx.send(GjEvent::FriendsLoaded {
                            ok: false,
                            friends: Vec::new(),
                            status: err,
                        });
                    }
                }
            }
            Err(err) => {
                let _ = tx.send(GjEvent::FriendsLoaded {
                    ok: false,
                    friends: Vec::new(),
                    status: err,
                });
            }
        });
    }

    pub fn submit_score_async(&mut self, table_id: i32, score: i32, score_text: String) {
        if !self.logged_in {
            return;
        }
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let ok = submit_score(table_id, score, &score_text, None);
            let status = if ok {
                "Score submitted!".to_owned()
            } else {
                last_status()
            };
            let _ = tx.send(GjEvent::ScoreSubmitted { ok, status });
        });
    }
}
