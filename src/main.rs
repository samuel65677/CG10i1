mod audio;
mod block_blast;
mod breakout;
mod checkers;
mod chess;
mod dr_capsule;
mod gamejolt;
mod gamepad;
mod minesweeper;
mod pixel_art;
mod pong;
mod profiles;
mod resources;
mod settings;
mod solitaire;
mod space_invaders;
mod stats;
mod tetris;
mod touch;
mod ui;

use audio::{MusicMode, Sfx, SoundBank};
use block_blast::BlockBlastGame;
use breakout::BreakoutGame;
use checkers::CheckersGame;
use chess::ChessGame;
use dr_capsule::DrCapsuleGame;
use macroquad::prelude::*;
use minesweeper::MinesweeperGame;
use pong::PongGame;
use profiles::{
    draw_avatar_character, draw_avatar_preview, sanitize_name, AvatarColors, AvatarPart, AvatarRig,
    ProfileStore, BIG_PALETTE,
};
use settings::{AudioMode, GameSettings, GlyphStyle};
use solitaire::{draw_card_face_pub, SolitaireGame};
use space_invaders::SpaceInvadersGame;
use stats::fmt_time;
use tetris::TetrisGame;
use ui::{
    draw_bevel_block, draw_button, draw_centered_text, draw_panel, draw_slider,
    set_buttons_enabled, set_viewport, ui_mouse_pressed,
    view_height, view_mouse, view_width, ACCENT, AERO_LIME, BG_DARK,
    PANEL_BORDER, TEXT_DIM, TEXT_MAIN,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Splash,
    IntroComic,
    FirstRunSetup,
    Title,
    Home,
    GameSelect,
    Stats,
    Profiles,
    Gallery,
    GameJolt,
    Tetris,
    Solitaire,
    Minesweeper,
    DrCapsule,
    BlockBlast,
    Chess,
    Checkers,
    Pong,
    Breakout,
    SpaceInvaders,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Resolution {
    w: u32,
    h: u32,
}

impl Resolution {
    fn size(self) -> (f32, f32) {
        (self.w as f32, self.h as f32)
    }

    fn label(self) -> String {
        format!("{} x {}", self.w, self.h)
    }
}

fn build_supported_resolutions(native_w: u32, native_h: u32) -> Vec<Resolution> {
    let presets: [(u32, u32); 14] = [
        (640, 480),
        (800, 600),
        (1024, 768),
        (1280, 720),
        (1280, 800),
        (1280, 1024),
        (1366, 768),
        (1440, 900),
        (1600, 900),
        (1680, 1050),
        (1920, 1080),
        (1920, 1200),
        (2560, 1440),
        (3840, 2160),
    ];
    let max_w = native_w.max(1280);
    let max_h = native_h.max(720);
    let mut list: Vec<Resolution> = Vec::new();
    for &(w, h) in &presets {
        if w <= max_w && h <= max_h {
            list.push(Resolution { w, h });
        }
    }
    if native_w >= 640 && native_h >= 480 && !list.iter().any(|r| r.w == native_w && r.h == native_h) {
        list.push(Resolution { w: native_w, h: native_h });
    }
    list.sort_by_key(|r| (r.w * r.h, r.w));
    list.dedup();
    if list.is_empty() {
        list.push(Resolution { w: 1280, h: 720 });
    }
    list
}

#[cfg(not(target_os = "android"))]
fn load_window_icon() -> macroquad::miniquad::conf::Icon {
    const SMALL_BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icon_16.rgba"));
    const MEDIUM_BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icon_32.rgba"));
    const BIG_BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icon_64.rgba"));

    let mut small = [0u8; 16 * 16 * 4];
    let mut medium = [0u8; 32 * 32 * 4];
    let mut big = [0u8; 64 * 64 * 4];

    small.copy_from_slice(SMALL_BYTES);
    medium.copy_from_slice(MEDIUM_BYTES);
    big.copy_from_slice(BIG_BYTES);

    macroquad::miniquad::conf::Icon { small, medium, big }
}

fn window_conf() -> Conf {
    Conf {
        window_title: "Casual Games 10 in 1".to_owned(),
        window_width: 1280,
        window_height: 720,
        fullscreen: true,
        window_resizable: true,
        #[cfg(not(target_os = "android"))]
        icon: Some(load_window_icon()),
        ..Default::default()
    }
}

const DESIGN_W: f32 = 1280.0;
const DESIGN_H: f32 = 720.0;
const PORTRAIT_W: f32 = 720.0;
const PORTRAIT_H: f32 = 1280.0;

fn apply_resolution_camera(_res: Resolution) {
    let win_w = screen_width().max(1.0);
    let win_h = screen_height().max(1.0);
    let (ref_w, ref_h) = if win_h > win_w {
        (PORTRAIT_W, PORTRAIT_H)
    } else {
        (DESIGN_W, DESIGN_H)
    };
    let scale = (win_w / ref_w).min(win_h / ref_h).max(0.01);
    let vw = win_w / scale;
    let vh = win_h / scale;

    set_viewport(vw, vh, 0.0, 0.0, win_w, win_h);

    let cam = Camera2D {
        zoom: vec2(2.0 / vw, 2.0 / vh),
        target: vec2(vw * 0.5, vh * 0.5),
        viewport: None,
        ..Default::default()
    };
    set_camera(&cam);
    clear_background(BG_DARK);
}

struct Backgrounds {
    menu: Option<Texture2D>,
    logo: Option<Texture2D>,
    tetris: Option<Texture2D>,
    solitaire: Option<Texture2D>,
    minesweeper: Option<Texture2D>,
    dr_capsule: Option<Texture2D>,
    chess: Option<Texture2D>,
    checkers: Option<Texture2D>,
    pong: Option<Texture2D>,
    breakout: Option<Texture2D>,
    space_invaders: Option<Texture2D>,
}

fn image_format_for(path: &str) -> Option<ImageFormat> {
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".png") {
        Some(ImageFormat::Png)
    } else if lower.ends_with(".jpg") || lower.ends_with(".jpeg") {
        Some(ImageFormat::Jpeg)
    } else {
        None
    }
}

async fn load_first_texture(paths: &[&str], pixel_size: u32) -> Option<Texture2D> {
    for path in paths {
        if let Some(data) = resources::read_asset(path) {
            if let Ok(mut img) = Image::from_file_with_format(&data, image_format_for(path)) {
                pixel_art::apply_to_image(&mut img, pixel_size);
                let tex = Texture2D::from_image(&img);
                tex.set_filter(pixel_art::texture_filter());
                return Some(tex);
            }
        }
        if let Ok(mut img) = load_image(path).await {
            pixel_art::apply_to_image(&mut img, pixel_size);
            let tex = Texture2D::from_image(&img);
            tex.set_filter(pixel_art::texture_filter());
            return Some(tex);
        }
    }
    None
}

async fn load_comic_texture(paths: &[&str]) -> Option<Texture2D> {
    for path in paths {
        let bytes = if let Some(b) = resources::read_asset(path) {
            Some(b)
        } else {
            load_file(path).await.ok()
        };

        if let Some(data) = bytes {
            if let Ok(mut img) = Image::from_file_with_format(&data, image_format_for(path)) {
                pixel_art::apply_to_image(&mut img, pixel_art::INTRO_PIXEL_SIZE);
                let tex = Texture2D::from_image(&img);
                tex.set_filter(pixel_art::texture_filter());
                return Some(tex);
            }
        }
    }
    None
}

async fn load_intro_comic_panels() -> Vec<Texture2D> {
    let candidates: [&[&str]; 5] = [
        &["assets/Intro.jpeg", "Assets/Intro.jpeg", "assets/Intro.jpg", "Assets/Intro.jpg", "assets/Intro.png", "Assets/Intro.png"],
        &["assets/Intro 2.jpeg", "Assets/Intro 2.jpeg", "assets/Intro 2.jpg", "Assets/Intro 2.jpg", "assets/Intro 2.png", "Assets/Intro 2.png"],
        &["assets/Intro 3.jpeg", "Assets/Intro 3.jpeg", "assets/Intro 3.jpg", "Assets/Intro 3.jpg", "assets/Intro 3.png", "Assets/Intro 3.png"],
        &["assets/Intro 4.jpeg", "Assets/Intro 4.jpeg", "assets/Intro 4.jpg", "Assets/Intro 4.jpg", "assets/Intro 4.png", "Assets/Intro 4.png"],
        &["assets/Intro 5.jpeg", "Assets/Intro 5.jpeg", "assets/Intro 5.jpg", "Assets/Intro 5.jpg", "assets/Intro 5.png", "Assets/Intro 5.png"],
    ];
    let mut panels = Vec::new();
    for paths in candidates {
        if let Some(tex) = load_comic_texture(paths).await {
            panels.push(tex);
        }
    }
    panels
}

impl Backgrounds {
    async fn load() -> Self {
        let bg_px = pixel_art::BACKGROUND_PIXEL_SIZE;
        Self {
            menu: load_first_texture(&["Assets/Menu.png", "Assets/Menu.jpeg", "Assets/Menu.jpg"], bg_px).await,
            logo: load_first_texture(
                &["Assets/Logo.png", "Assets/logo.png", "Assets/Logo.jpeg"],
                pixel_art::LOGO_PIXEL_SIZE,
            )
            .await,
            tetris: load_first_texture(&["Assets/Tetris.png", "Assets/Tetris.jpeg", "Assets/Tetris.jpg"], bg_px).await,
            solitaire: load_first_texture(
                &[
                    "Assets/Solitaire.png",
                    "Assets/Solitaire.jpeg",
                    "Assets/Solitaire.jpg",
                    "Assets/Solitario.png",
                    "Assets/Solitario.jpeg",
                    "Assets/Solitario.jpg",
                ],
                bg_px,
            )
            .await,
            minesweeper: load_first_texture(
                &[
                    "Assets/Minesweper.png",
                    "Assets/Minesweper.jpeg",
                    "Assets/Minesweeper.png",
                    "Assets/Minesweeper.jpeg",
                    "Assets/Buscaminas.png",
                    "Assets/Buscaminas.jpeg",
                ],
                bg_px,
            )
            .await,
            dr_capsule: load_first_texture(
                &[
                    "Assets/Dr Virus.png",
                    "Assets/Dr Virus.jpeg",
                    "Assets/Dr Virus.jpg",
                    "Assets/DrCapsule.png",
                    "Assets/DrCapsule.jpeg",
                ],
                bg_px,
            )
            .await,
            chess: load_first_texture(
                &[
                    "Assets/Ajedres.jpeg",
                    "Assets/Ajedres.png",
                    "Assets/Ajedrez.jpeg",
                    "Assets/Chess.jpeg",
                    "Assets/Chess.png",
                ],
                bg_px,
            )
            .await,
            checkers: load_first_texture(
                &[
                    "Assets/Damas.jpeg",
                    "Assets/Damas.png",
                    "Assets/Checkers.jpeg",
                    "Assets/Checkers.png",
                ],
                bg_px,
            )
            .await,
            pong: load_first_texture(&["Assets/Pong.jpeg", "Assets/Pong.png", "Assets/Pong.jpg"], bg_px).await,
            breakout: load_first_texture(
                &["Assets/Breakout.jpeg", "Assets/Breakout.png", "Assets/Breakout.jpg"],
                bg_px,
            )
            .await,
            space_invaders: load_first_texture(
                &["Assets/Space.jpeg", "Assets/Space.png", "Assets/Space.jpg"],
                bg_px,
            )
            .await,
        }
    }

    fn get(&self, screen: Screen) -> Option<&Texture2D> {
        match screen {
            Screen::Tetris | Screen::BlockBlast => self.tetris.as_ref(),
            Screen::Solitaire => self.solitaire.as_ref(),
            Screen::Minesweeper => self.minesweeper.as_ref(),
            Screen::DrCapsule => self.dr_capsule.as_ref(),
            Screen::Chess => self.chess.as_ref(),
            Screen::Checkers => self.checkers.as_ref(),
            Screen::Pong => self.pong.as_ref(),
            Screen::Breakout => self.breakout.as_ref(),
            Screen::SpaceInvaders => self.space_invaders.as_ref(),
            _ => self.menu.as_ref(),
        }
    }

    fn gallery_items(&self) -> Vec<(&'static str, &Texture2D)> {
        let candidates: [(&'static str, Option<&Texture2D>); 9] = [
            ("Tetris", self.tetris.as_ref()),
            ("Solitaire", self.solitaire.as_ref()),
            ("Minesweeper", self.minesweeper.as_ref()),
            ("Dr. Virus", self.dr_capsule.as_ref()),
            ("Chess", self.chess.as_ref()),
            ("Checkers", self.checkers.as_ref()),
            ("Pong", self.pong.as_ref()),
            ("Breakout", self.breakout.as_ref()),
            ("Space Invaders", self.space_invaders.as_ref()),
        ];
        candidates
            .into_iter()
            .filter_map(|(name, tex)| tex.map(|t| (name, t)))
            .collect()
    }
}

fn draw_background_cover(tex: &Texture2D, sw: f32, sh: f32, tint_alpha: f32) {
    let tw = tex.width();
    let th = tex.height();
    if tw <= 0.0 || th <= 0.0 {
        return;
    }
    let scale = (sw / tw).max(sh / th);
    let src_w = sw / scale;
    let src_h = sh / scale;
    let src_x = (tw - src_w) * 0.5;
    let src_y = (th - src_h) * 0.5;

    draw_texture_ex(
        tex,
        0.0,
        0.0,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(sw, sh)),
            source: Some(Rect::new(src_x, src_y, src_w, src_h)),
            ..Default::default()
        },
    );
    // Soft Frutiger Aero sky-blue veil for unifying palette and contrast
    if tint_alpha > 0.0 {
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.14, 0.28, tint_alpha));
    }
}

fn draw_aero_sky_fallback(sw: f32, sh: f32) {
    // Vertical Frutiger Aero sky-to-meadow gradient when no background image is loaded
    let steps = 24;
    let band_h = sh / steps as f32 + 1.0;
    for i in 0..steps {
        let t = i as f32 / (steps - 1) as f32;
        let col = if t < 0.65 {
            let k = t / 0.65;
            Color::new(0.08 + 0.14 * k, 0.36 + 0.34 * k, 0.66 + 0.26 * k, 1.0)
        } else {
            let k = (t - 0.65) / 0.35;
            Color::new(0.18 + 0.10 * k, 0.64 + 0.14 * k, 0.54 - 0.22 * k, 1.0)
        };
        draw_rectangle(0.0, i as f32 * (sh / steps as f32), sw, band_h, col);
    }
}

fn draw_game_logo(logo_tex: Option<&Texture2D>, cx: f32, top_y: f32, max_w: f32, max_h: f32, _t: f32) {
    if let Some(tex) = logo_tex {
        let tw = tex.width();
        let th = tex.height();
        if tw > 0.0 && th > 0.0 {
            let scale = (max_w / tw).min(max_h / th);
            let dw = tw * scale;
            let dh = th * scale;
            let dx = cx - dw * 0.5;
            let dy = top_y + (max_h - dh) * 0.5;
            draw_texture_ex(
                tex,
                dx,
                dy,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(dw, dh)),
                    ..Default::default()
                },
            );
            return;
        }
    }

    // Large Frutiger Aero title lockup (full game name only, no abbreviation)
    let line1_size = if max_w < 380.0 { 44.0 } else { 54.0 };
    let line2_size = if max_w < 380.0 { 52.0 } else { 64.0 };
    let line1_y = top_y + max_h * 0.44;
    let line2_y = line1_y + line2_size * 0.92;
    draw_centered_text(
        "CASUAL GAMES",
        cx + 2.5,
        line1_y + 2.5,
        line1_size,
        Color::new(0.01, 0.08, 0.16, 0.72),
    );
    draw_centered_text("CASUAL GAMES", cx, line1_y, line1_size, WHITE);
    draw_centered_text(
        "10 IN 1",
        cx + 2.5,
        line2_y + 2.5,
        line2_size,
        Color::new(0.01, 0.08, 0.16, 0.72),
    );
    draw_centered_text("10 IN 1", cx, line2_y, line2_size, AERO_LIME);
}

fn ensure_assets_folder_or_exit() {
    let has_assets = resources::has_resources() || {
        let mut found = std::path::Path::new("assets").is_dir()
            || std::path::Path::new("Assets").is_dir();
        if !found {
            if let Ok(exe) = std::env::current_exe() {
                let mut dir = exe.parent();
                for _ in 0..4 {
                    if let Some(d) = dir {
                        if d.join("assets").is_dir() || d.join("Assets").is_dir() {
                            found = true;
                            break;
                        }
                        dir = d.parent();
                    } else {
                        break;
                    }
                }
            }
        }
        found
    };
    if !has_assets {
        let msg = "ERROR: Neither 'resources.d' nor the 'assets' folder was found.\n\nPlease make sure 'resources.d' (or the 'assets' folder) is next to the executable and try again.";
        eprintln!("{}", msg);
        #[cfg(target_os = "windows")]
        {
            extern "system" {
                fn MessageBoxW(
                    hwnd: *mut std::ffi::c_void,
                    text: *const u16,
                    caption: *const u16,
                    utype: u32,
                ) -> i32;
            }
            let text_w: Vec<u16> = msg.encode_utf16().chain(std::iter::once(0)).collect();
            let title_w: Vec<u16> = "Missing Resources"
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            unsafe {
                // MB_OK (0) | MB_ICONERROR (0x10)
                MessageBoxW(std::ptr::null_mut(), text_w.as_ptr(), title_w.as_ptr(), 0x10);
            }
        }
        std::process::exit(1);
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    ensure_assets_folder_or_exit();
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1337);
    macroquad::rand::srand(seed);

    let mut settings = GameSettings::load();
    let console_arg = std::env::args()
        .any(|a| a == "--console" || a == "--modo-consola");
    let console_env = std::env::var("CONSOLE_MODE")
        .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on"))
        .unwrap_or(false);
    let console_mode = cfg!(target_os = "android") || settings.console_mode || console_arg || console_env;
    let mut sfx = SoundBank::new(settings.audio_mode).await;
    sfx.set_music_volume(settings.music_volume);
    sfx.set_sfx_volume(settings.sfx_volume);
    if settings.music_muted {
        sfx.toggle_music();
    }
    if settings.sfx_muted {
        sfx.toggle_sfx();
    }
    let bgs = Backgrounds::load().await;
    let mut avatar_rig = AvatarRig::load().await;
    let mut needs_first_run = !ProfileStore::has_saved_file();
    let mut first_run_mode = false;
    let mut first_run_focus: usize = 0;
    let mut store = ProfileStore::load();
    let mut stats_profile_idx: usize = store.active_idx;
    let mut gallery_idx: usize = 0;
    let mut gallery_hud_visible: bool = true;
    let mut tetris = TetrisGame::new();
    let mut solitaire = SolitaireGame::new();
    let mut minesweeper = MinesweeperGame::new();
    let mut dr_capsule = DrCapsuleGame::new();
    let mut block_blast = BlockBlastGame::new();
    let mut chess = ChessGame::new();
    let mut checkers = CheckersGame::new();
    let mut pong = PongGame::new();
    let mut breakout = BreakoutGame::new();
    let mut space_invaders = SpaceInvadersGame::new();
    let mut solitaire_win_recorded = false;
    let mut mines_win_recorded = false;
    let mut chess_win_recorded = false;
    let mut checkers_win_recorded = false;
    let mut pong_win_recorded = false;
    let mut screen = Screen::Splash;
    let mut splash_timer: f32 = 5.0;
    let intro_comic_panels = load_intro_comic_panels().await;
    let mut intro_comic_timer: f32 = 0.0;
    let mut intro_comic_shown_count: usize = 0;
    let mut prev_screen = screen;
    let mut transition_alpha: f32 = 0.0;
    let mut options_open = false;
    let mut pause_open = false;
    let mut pending_audio_mode: Option<AudioMode> = None;
    let native_w = screen_width().round().max(640.0) as u32;
    let native_h = screen_height().round().max(480.0) as u32;
    let mut supported_resolutions = build_supported_resolutions(native_w, native_h);
    let mut is_fullscreen = settings.fullscreen;
    let mut resolution = Resolution {
        w: settings.res_w.max(640),
        h: settings.res_h.max(480),
    };
    if !supported_resolutions.contains(&resolution) {
        supported_resolutions.push(resolution);
        supported_resolutions.sort_by_key(|r| (r.w * r.h, r.w));
        supported_resolutions.dedup();
    }
    #[cfg(not(target_os = "android"))]
    if is_fullscreen {
        set_fullscreen(true);
    } else {
        let (w, h) = resolution.size();
        request_new_screen_size(w, h);
    }
    let mut should_exit = false;
    let mut selected_part = AvatarPart::Skin;
    let mut editing_name = false;
    let mut name_buffer = store.active().name.clone();
    let mut export_status: Option<(String, f32)> = None;
    let mut gamepad = gamepad::GamepadManager::new();
    let mut glyph_style = settings.glyph_style;
    let mut home_focus: usize = 0;
    let mut select_focus: usize = 0;
    let mut pause_focus: usize = 0;
    let mut options_focus: usize = 0;
    let mut launch_target: Option<Screen> = None;
    let mut stats_reset_confirm = false;
    let mut profile_delete_confirm = false;
    let mut profile_panel: usize = 2; // 0 = Profiles, 1 = Name, 2 = Customization
    let mut gj = gamejolt::GjClient::new();
    let mut gj_user_buf = String::new();
    let mut gj_token_buf = String::new();
    let mut gj_focus_field: usize = 0;

    loop {
        let dt = get_frame_time().min(0.05);
        let options_was_open = options_open;
        gamepad.poll();
        touch::update();
        gj.update(dt);
        apply_resolution_camera(resolution);

        if let Some((_, timer)) = export_status.as_mut() {
            *timer -= dt;
            if *timer <= 0.0 {
                export_status = None;
            }
        }

        let typing_name = screen == Screen::Profiles && editing_name && !options_open;

        if console_mode && screen == Screen::GameJolt {
            screen = Screen::Home;
        }

        if !console_mode && is_key_pressed(KeyCode::F11) {
            is_fullscreen = !is_fullscreen;
            #[cfg(not(target_os = "android"))]
            {
                set_fullscreen(is_fullscreen);
                if !is_fullscreen {
                    let (w, h) = resolution.size();
                    request_new_screen_size(w, h);
                }
            }
            sfx.play(Sfx::UiClick);
        }

        let desired_mode = match screen {
            Screen::Splash | Screen::IntroComic | Screen::FirstRunSetup | Screen::Title => None,
            Screen::Home
            | Screen::GameSelect
            | Screen::Stats
            | Screen::Profiles
            | Screen::Gallery
            | Screen::GameJolt => Some(MusicMode::Menu),
            Screen::Tetris => Some(if tetris.is_danger() {
                MusicMode::Panic
            } else {
                MusicMode::Normal
            }),
            Screen::DrCapsule => Some(if dr_capsule.is_danger() {
                MusicMode::Panic
            } else {
                MusicMode::Normal
            }),
            Screen::Breakout => Some(if breakout.is_danger() {
                MusicMode::Panic
            } else {
                MusicMode::Normal
            }),
            Screen::SpaceInvaders => Some(if space_invaders.is_danger() {
                MusicMode::Panic
            } else {
                MusicMode::Normal
            }),
            Screen::BlockBlast => Some(if block_blast.is_danger() {
                MusicMode::Panic
            } else {
                MusicMode::Normal
            }),
            Screen::Solitaire
            | Screen::Minesweeper
            | Screen::Chess
            | Screen::Checkers
            | Screen::Pong => Some(MusicMode::Normal),
        };
        if let Some(mode) = desired_mode {
            sfx.set_music_mode(mode);
        } else {
            sfx.stop_music();
        }

        let in_game = !matches!(
            screen,
            Screen::Splash
                | Screen::IntroComic
                | Screen::FirstRunSetup
                | Screen::Title
                | Screen::Home
                | Screen::GameSelect
                | Screen::Stats
                | Screen::Profiles
                | Screen::Gallery
                | Screen::GameJolt
        );
        if gamepad.pause_pressed() && in_game {
            if options_open {
                options_open = false;
            } else {
                pause_open = !pause_open;
            }
            gamepad.rumble(0.28, 0.16, 70);
            sfx.play(Sfx::UiClick);
        } else if gamepad.cancel_pressed() {
            if options_open {
                options_open = false;
                gamepad.rumble(0.18, 0.10, 50);
                sfx.play(Sfx::UiClick);
            } else if pause_open {
                pause_open = false;
                gamepad.rumble(0.18, 0.10, 50);
                sfx.play(Sfx::UiClick);
            } else if launch_target.is_some() {
                launch_target = None;
                gamepad.rumble(0.14, 0.08, 40);
                sfx.play(Sfx::UiClick);
            } else if stats_reset_confirm {
                stats_reset_confirm = false;
                gamepad.rumble(0.14, 0.08, 40);
                sfx.play(Sfx::UiClick);
            } else if profile_delete_confirm {
                profile_delete_confirm = false;
                gamepad.rumble(0.14, 0.08, 40);
                sfx.play(Sfx::UiClick);
            } else if screen == Screen::Profiles
                && profile_panel == 0
                && !editing_name
                && store.profiles.len() > 1
            {
                profile_delete_confirm = true;
                gamepad.rumble(0.16, 0.08, 45);
                sfx.play(Sfx::UiClick);
            } else if matches!(
                screen,
                Screen::GameSelect | Screen::Stats | Screen::Gallery | Screen::GameJolt
            ) || (screen == Screen::Profiles && !first_run_mode)
            {
                screen = Screen::Home;
                gamepad.rumble(0.14, 0.08, 40);
                sfx.play(Sfx::UiClick);
            }
        }

        if is_key_pressed(KeyCode::Escape) {
            if typing_name {
                store.active_mut().name = sanitize_name(&name_buffer);
                name_buffer = store.active().name.clone();
                store.save();
                editing_name = false;
                sfx.play(Sfx::UiClick);
            } else if launch_target.is_some() {
                launch_target = None;
                sfx.play(Sfx::UiClick);
            } else if stats_reset_confirm {
                stats_reset_confirm = false;
                sfx.play(Sfx::UiClick);
            } else if profile_delete_confirm {
                profile_delete_confirm = false;
                sfx.play(Sfx::UiClick);
            } else if !matches!(
                screen,
                Screen::Splash
                    | Screen::IntroComic
                    | Screen::FirstRunSetup
                    | Screen::Title
                    | Screen::Home
                    | Screen::GameSelect
                    | Screen::Stats
                    | Screen::Profiles
                    | Screen::Gallery
                    | Screen::GameJolt
            ) {
                if options_open {
                    options_open = false;
                } else {
                    pause_open = !pause_open;
                }
                sfx.play(Sfx::UiClick);
            }
        }

        set_buttons_enabled(
            !pause_open
                && !options_open
                && launch_target.is_none()
                && !stats_reset_confirm
                && !profile_delete_confirm,
        );

        let vw = view_width();
        let vh = view_height();
        if screen == Screen::Splash {
            clear_background(WHITE);
        } else if screen == Screen::Gallery {
            let gallery = bgs.gallery_items();
            if let Some((_, tex)) = gallery.get(gallery_idx).or_else(|| gallery.first()) {
                draw_background_cover(tex, vw, vh, 0.0);
            } else {
                draw_aero_sky_fallback(vw, vh);
            }
        } else if let Some(tex) = bgs.get(screen) {
            let tint = match screen {
                Screen::IntroComic
                | Screen::FirstRunSetup
                | Screen::Title
                | Screen::Home
                | Screen::GameSelect
                | Screen::Stats
                | Screen::Profiles
                | Screen::GameJolt => 0.24,
                _ => 0.34,
            };
            draw_background_cover(tex, vw, vh, tint);
        } else {
            draw_aero_sky_fallback(vw, vh);
        }

        let active_name = store.active().name.clone();
        let active_avatar = store.active().avatar.clone();
        let screen_before = screen;
        match screen {
            Screen::Splash
            | Screen::IntroComic
            | Screen::FirstRunSetup
            | Screen::Title
            | Screen::Home
            | Screen::Gallery => {}
            Screen::GameJolt => {
                draw_top_bar(
                    "GAME JOLT",
                    "< Home",
                    Screen::Home,
                    &mut screen,
                    &mut sfx,
                    &mut options_open,
                    avatar_rig.as_mut(),
                    &active_avatar,
                    &active_name,
                    false,
                );
            }
            Screen::GameSelect => {
                draw_top_bar(
                    "SELECT A GAME",
                    "< Home",
                    Screen::Home,
                    &mut screen,
                    &mut sfx,
                    &mut options_open,
                    avatar_rig.as_mut(),
                    &active_avatar,
                    &active_name,
                    false,
                );
            }
            Screen::Stats => {
                draw_top_bar(
                    "STATISTICS",
                    "< Home",
                    Screen::Home,
                    &mut screen,
                    &mut sfx,
                    &mut options_open,
                    avatar_rig.as_mut(),
                    &active_avatar,
                    &active_name,
                    false,
                );
            }
            Screen::Profiles => {
                if first_run_mode {
                    draw_rectangle(0.0, 0.0, vw, 56.0, Color::new(0.04, 0.22, 0.42, 0.80));
                    draw_rectangle(0.0, 0.0, vw, 26.0, Color::new(1.0, 1.0, 1.0, 0.16));
                    draw_line(0.0, 56.0, vw, 56.0, 1.5, PANEL_BORDER);
                    draw_centered_text("CREATE YOUR PROFILE", vw * 0.5, 36.0, 26.0, WHITE);
                    let btn_w = 160.0;
                    let btn_h = 38.0;
                    let btn_x = vw - btn_w - 18.0;
                    let btn_y = 9.0;
                    if draw_button(
                        btn_x,
                        btn_y,
                        btn_w,
                        btn_h,
                        "Confirm",
                        Color::new(0.16, 0.64, 0.34, 0.90),
                        Color::new(0.84, 1.0, 0.88, 0.95),
                        WHITE,
                    ) {
                        store.active_mut().name = sanitize_name(&name_buffer);
                        name_buffer = store.active().name.clone();
                        store.save();
                        editing_name = false;
                        needs_first_run = false;
                        first_run_mode = false;
                        sfx.play(Sfx::UiClick);
                        screen = Screen::Title;
                    }
                } else {
                    draw_top_bar(
                        "PROFILES & AVATAR",
                        "< Home",
                        Screen::Home,
                        &mut screen,
                        &mut sfx,
                        &mut options_open,
                        avatar_rig.as_mut(),
                        &active_avatar,
                        &active_name,
                        false,
                    );
                }
            }
            Screen::Tetris => {
                draw_game_top_bar(
                    "TETRIS",
                    &mut sfx,
                    &mut pause_open,
                    avatar_rig.as_mut(),
                    &active_avatar,
                    &active_name,
                    false,
                );
            }
            Screen::Solitaire => {
                draw_game_top_bar(
                    "SOLITAIRE",
                    &mut sfx,
                    &mut pause_open,
                    avatar_rig.as_mut(),
                    &active_avatar,
                    &active_name,
                    false,
                );
            }
            Screen::Minesweeper => {
                draw_game_top_bar(
                    "MINESWEEPER",
                    &mut sfx,
                    &mut pause_open,
                    avatar_rig.as_mut(),
                    &active_avatar,
                    &active_name,
                    false,
                );
            }
            Screen::DrCapsule => {
                draw_game_top_bar(
                    "DR. VIRUS",
                    &mut sfx,
                    &mut pause_open,
                    avatar_rig.as_mut(),
                    &active_avatar,
                    &active_name,
                    false,
                );
            }
            Screen::BlockBlast => {
                draw_game_top_bar(
                    "BLOCK BLAST",
                    &mut sfx,
                    &mut pause_open,
                    avatar_rig.as_mut(),
                    &active_avatar,
                    &active_name,
                    false,
                );
            }
            Screen::Chess => {
                draw_game_top_bar(
                    "CHESS",
                    &mut sfx,
                    &mut pause_open,
                    avatar_rig.as_mut(),
                    &active_avatar,
                    &active_name,
                    false,
                );
            }
            Screen::Checkers => {
                draw_game_top_bar(
                    "CHECKERS",
                    &mut sfx,
                    &mut pause_open,
                    avatar_rig.as_mut(),
                    &active_avatar,
                    &active_name,
                    false,
                );
            }
            Screen::Pong => {
                draw_game_top_bar(
                    "PONG",
                    &mut sfx,
                    &mut pause_open,
                    avatar_rig.as_mut(),
                    &active_avatar,
                    &active_name,
                    false,
                );
            }
            Screen::Breakout => {
                draw_game_top_bar(
                    "BREAKOUT",
                    &mut sfx,
                    &mut pause_open,
                    avatar_rig.as_mut(),
                    &active_avatar,
                    &active_name,
                    true,
                );
            }
            Screen::SpaceInvaders => {
                draw_game_top_bar(
                    "SPACE INVADERS",
                    &mut sfx,
                    &mut pause_open,
                    avatar_rig.as_mut(),
                    &active_avatar,
                    &active_name,
                    true,
                );
            }
        }

        if screen == screen_before {
            match screen {
                Screen::Splash => {
                    draw_rectangle(0.0, 0.0, vw, vh, WHITE);
                    let fade = if splash_timer > 4.2 {
                        ((5.0 - splash_timer) / 0.8).clamp(0.0, 1.0)
                    } else if splash_timer < 0.8 {
                        (splash_timer / 0.8).clamp(0.0, 1.0)
                    } else {
                        1.0
                    };
                    draw_centered_text(
                        "Concho68 Presents",
                        vw * 0.5,
                        vh * 0.5 + 12.0,
                        48.0,
                        Color::new(0.08, 0.36, 0.82, fade),
                    );
                    splash_timer -= dt;
                    if splash_timer <= 0.0 {
                        if !intro_comic_panels.is_empty() {
                            intro_comic_timer = 0.0;
                            intro_comic_shown_count = 0;
                            screen = Screen::IntroComic;
                        } else {
                            screen = Screen::Title;
                        }
                    }
                }
                Screen::IntroComic => {
                    const PANEL_INTERVAL: f32 = 1.1;
                    const PANEL_ANIM: f32 = 0.45;
                    let panel_count = intro_comic_panels.len();
                    intro_comic_timer += dt;

                    let visible_count = if panel_count == 0 {
                        0
                    } else {
                        ((intro_comic_timer / PANEL_INTERVAL).floor() as usize + 1).min(panel_count)
                    };
                    if visible_count > intro_comic_shown_count {
                        intro_comic_shown_count = visible_count;
                        sfx.play(Sfx::UiClick);
                    }

                    let all_done = panel_count == 0
                        || intro_comic_timer >= (panel_count.saturating_sub(1) as f32) * PANEL_INTERVAL + PANEL_ANIM;

                    // Espacio reservado abajo para el botón Continue
                    let btn_h = 48.0;
                    let bottom_reserve = btn_h + 44.0;
                    let margin_x = 32.0;
                    let margin_top = 24.0;
                    let avail_w = (vw - margin_x * 2.0).max(200.0);
                    let avail_h = (vh - margin_top - bottom_reserve).max(160.0);

                    // Proporción ideal del cómic 5 viñetas (2 arriba + 3 abajo, paneles 4:3)
                    let page_aspect = 1.60;
                    let mut page_w = avail_w;
                    let mut page_h = page_w / page_aspect;
                    if page_h > avail_h {
                        page_h = avail_h;
                        page_w = page_h * page_aspect;
                    }
                    let page_x = (vw - page_w) * 0.5;
                    let page_y = margin_top + (avail_h - page_h) * 0.5;

                    // Hoja blanca de cómic con sombra
                    draw_rectangle(
                        page_x + 8.0,
                        page_y + 10.0,
                        page_w,
                        page_h,
                        Color::new(0.0, 0.0, 0.0, 0.45),
                    );
                    draw_rectangle(page_x, page_y, page_w, page_h, WHITE);

                    let pad = 12.0;
                    let gap = 10.0;
                    let inner_x = page_x + pad;
                    let inner_y = page_y + pad;
                    let inner_w = (page_w - pad * 2.0).max(10.0);
                    let inner_h = (page_h - pad * 2.0 - gap).max(10.0);

                    let top_h = inner_h * 0.58;
                    let bot_h = inner_h - top_h;
                    let top_cols = panel_count.min(2).max(1);
                    let bot_cols = panel_count.saturating_sub(2).max(1);

                    let panel_rect = |i: usize| -> Rect {
                        if i < 2 {
                            let w = (inner_w - gap * (top_cols.saturating_sub(1) as f32)) / top_cols as f32;
                            let h = if panel_count <= 2 { inner_h + gap } else { top_h };
                            Rect::new(inner_x + i as f32 * (w + gap), inner_y, w, h)
                        } else {
                            let j = i - 2;
                            let w = (inner_w - gap * (bot_cols.saturating_sub(1) as f32)) / bot_cols as f32;
                            Rect::new(inner_x + j as f32 * (w + gap), inner_y + top_h + gap, w, bot_h)
                        }
                    };

                    for (i, tex) in intro_comic_panels.iter().enumerate() {
                        let start = i as f32 * PANEL_INTERVAL;
                        let local = (intro_comic_timer - start) / PANEL_ANIM;
                        if local <= 0.0 {
                            // Marco suave del hueco donde irá la viñeta
                            let r = panel_rect(i);
                            draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.92, 0.94, 0.96, 1.0));
                            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::new(0.78, 0.81, 0.86, 1.0));
                            continue;
                        }
                        let t_raw = local.clamp(0.0, 1.0);
                        // Ease-out cubic
                        let ease = 1.0 - (1.0 - t_raw).powi(3);
                        let scale = 0.88 + 0.12 * ease;
                        let y_off = (1.0 - ease) * 18.0;
                        let r = panel_rect(i);
                        let dw = r.w * scale;
                        let dh = r.h * scale;
                        let dx = r.x + (r.w - dw) * 0.5;
                        let dy = r.y + (r.h - dh) * 0.5 + y_off;

                        // Recorte tipo "cover" para mantener proporción sin deformar
                        let tw = tex.width();
                        let th = tex.height();
                        let src = if tw > 0.0 && th > 0.0 && r.w > 0.0 && r.h > 0.0 {
                            let s = (r.w / tw).max(r.h / th);
                            let sw = r.w / s;
                            let sh = r.h / s;
                            Some(Rect::new((tw - sw) * 0.5, (th - sh) * 0.5, sw, sh))
                        } else {
                            None
                        };

                        draw_texture_ex(
                            tex,
                            dx,
                            dy,
                            Color::new(1.0, 1.0, 1.0, ease),
                            DrawTextureParams {
                                dest_size: Some(vec2(dw, dh)),
                                source: src,
                                ..Default::default()
                            },
                        );
                        draw_rectangle_lines(
                            dx,
                            dy,
                            dw,
                            dh,
                            3.0,
                            Color::new(0.06, 0.07, 0.10, ease),
                        );
                    }

                    let any_key = get_last_key_pressed().is_some();
                    let any_click = is_mouse_button_pressed(MouseButton::Left)
                        || is_mouse_button_pressed(MouseButton::Right);
                    let any_gp = gamepad::confirm_pressed()
                        || gamepad::cancel_pressed()
                        || gamepad::alt_pressed()
                        || gamepad::top_pressed()
                        || gamepad::lb_pressed()
                        || gamepad::rb_pressed()
                        || gamepad::lt_pressed()
                        || gamepad::rt_pressed()
                        || gamepad::select_pressed()
                        || gamepad.pause_pressed();

                    if !all_done {
                        if any_key || any_click || any_gp {
                            intro_comic_timer = (panel_count.saturating_sub(1) as f32)
                                * PANEL_INTERVAL
                                + PANEL_ANIM;
                            intro_comic_shown_count = panel_count;
                            sfx.play(Sfx::UiClick);
                        }
                    } else {
                        let btn_w = 240.0;
                        let btn_x = (vw - btn_w) * 0.5;
                        let btn_y = vh - btn_h - 22.0;
                        let btn_clicked = draw_button(
                            btn_x,
                            btn_y,
                            btn_w,
                            btn_h,
                            "Continue",
                            ACCENT,
                            Color::new(0.75, 0.92, 1.0, 1.0),
                            WHITE,
                        );
                        if gamepad::last_input_is_gamepad() {
                            draw_rectangle_lines(
                                btn_x - 3.0,
                                btn_y - 3.0,
                                btn_w + 6.0,
                                btn_h + 6.0,
                                3.0,
                                Color::new(1.0, 0.95, 0.55, 0.95),
                            );
                        }
                        let key_continue = is_key_pressed(KeyCode::Enter)
                            || is_key_pressed(KeyCode::Space);
                        let gp_continue = gamepad::confirm_pressed();
                        if btn_clicked || key_continue || gp_continue {
                            sfx.play(Sfx::UiClick);
                            if needs_first_run {
                                first_run_mode = true;
                                first_run_focus = 0;
                                screen = Screen::FirstRunSetup;
                            } else {
                                screen = Screen::Title;
                            }
                        }
                    }
                }
                Screen::FirstRunSetup => {
                    if draw_first_run_setup(
                        &mut is_fullscreen,
                        &mut resolution,
                        &supported_resolutions,
                        (native_w, native_h),
                        &mut sfx,
                        &mut first_run_focus,
                        console_mode,
                    ) {
                        settings.music_volume = sfx.music_volume;
                        settings.sfx_volume = sfx.sfx_volume;
                        settings.music_muted = sfx.music_muted;
                        settings.sfx_muted = sfx.sfx_muted;
                        settings.fullscreen = is_fullscreen;
                        settings.res_w = resolution.w;
                        settings.res_h = resolution.h;
                        settings.save();
                        sfx.play(Sfx::UiClick);
                        screen = Screen::Profiles;
                    }
                }
                Screen::Title => {
                    let t = get_time() as f32;
                    let portrait = vh > vw;
                    let compact = vh < 650.0;
                    let rail_w = if portrait {
                        vw
                    } else if compact {
                        360.0
                    } else {
                        460.0
                    };
                    let list_cx = rail_w * 0.5;
                    let logo_max_w = if portrait {
                        (vw - 64.0).min(540.0)
                    } else if compact {
                        320.0
                    } else {
                        416.0
                    };
                    let logo_max_h = if portrait {
                        290.0
                    } else if compact {
                        170.0
                    } else {
                        244.0
                    };
                    let logo_top = if portrait {
                        168.0
                    } else if compact {
                        28.0
                    } else {
                        48.0
                    };
                    draw_game_logo(
                        bgs.logo.as_ref(),
                        list_cx,
                        logo_top,
                        logo_max_w,
                        logo_max_h,
                        t,
                    );
                    let pulse = 0.55 + 0.45 * (t * 2.8).sin();
                    draw_centered_text(
                        "Press any button to continue",
                        vw * 0.5,
                        vh * 0.74,
                        28.0,
                        Color::new(1.0, 1.0, 1.0, pulse),
                    );
                    let any_key = get_last_key_pressed().is_some();
                    let any_click = is_mouse_button_pressed(MouseButton::Left)
                        || is_mouse_button_pressed(MouseButton::Right);
                    let any_gp = gamepad::confirm_pressed()
                        || gamepad::cancel_pressed()
                        || gamepad::alt_pressed()
                        || gamepad::top_pressed()
                        || gamepad::lb_pressed()
                        || gamepad::rb_pressed()
                        || gamepad::lt_pressed()
                        || gamepad::rt_pressed()
                        || gamepad::select_pressed()
                        || gamepad.pause_pressed();
                    if any_key || any_click || any_gp {
                        sfx.play(Sfx::UiClick);
                        screen = Screen::Home;
                    }
                }
                Screen::Home => draw_home(
                    bgs.logo.as_ref(),
                    avatar_rig.as_mut(),
                    &store,
                    &mut screen,
                    &mut sfx,
                    &mut options_open,
                    &mut should_exit,
                    glyph_style,
                    gamepad.kind(),
                    &mut home_focus,
                    console_mode,
                ),
                Screen::GameSelect => {
                    let modal_open = options_open || launch_target.is_some();
                    draw_game_select(
                        &mut launch_target,
                        &mut sfx,
                        modal_open,
                        &mut select_focus,
                        glyph_style,
                        gamepad.kind(),
                    );
                }
                Screen::Stats => draw_stats(
                    &store,
                    &mut stats_profile_idx,
                    avatar_rig.as_mut(),
                    &mut sfx,
                    &mut stats_reset_confirm,
                    glyph_style,
                    gamepad.kind(),
                ),
                Screen::GameJolt => draw_gamejolt(
                    &mut gj,
                    &mut gj_user_buf,
                    &mut gj_token_buf,
                    &mut gj_focus_field,
                    &mut sfx,
                ),
                Screen::Gallery => {
                    let gallery = bgs.gallery_items();
                    let count = gallery.len();
                    if count > 0 {
                        gallery_idx = gallery_idx.min(count - 1);
                    }
                    if is_key_pressed(KeyCode::Escape) {
                        sfx.play(Sfx::UiClick);
                        gallery_hud_visible = true;
                        screen = Screen::Home;
                    } else {
                        if count > 1 {
                            if gamepad::left_pressed()
                                || gamepad::lb_pressed()
                                || is_key_pressed(KeyCode::Left)
                                || is_key_pressed(KeyCode::A)
                            {
                                gallery_idx = if gallery_idx == 0 { count - 1 } else { gallery_idx - 1 };
                                sfx.play(Sfx::Move);
                            } else if gamepad::right_pressed()
                                || gamepad::rb_pressed()
                                || is_key_pressed(KeyCode::Right)
                                || is_key_pressed(KeyCode::D)
                            {
                                gallery_idx = (gallery_idx + 1) % count;
                                sfx.play(Sfx::Move);
                            }
                        }
                        if gamepad::confirm_pressed()
                            || is_key_pressed(KeyCode::H)
                            || is_key_pressed(KeyCode::Space)
                        {
                            gallery_hud_visible = !gallery_hud_visible;
                            sfx.play(Sfx::UiClick);
                        }
                        if gallery_hud_visible {
                            draw_rectangle(0.0, 0.0, vw, 56.0, Color::new(0.02, 0.10, 0.22, 0.72));
                            draw_line(0.0, 56.0, vw, 56.0, 1.2, PANEL_BORDER);
                            if draw_button(
                                14.0,
                                9.0,
                                108.0,
                                38.0,
                                "< Home",
                                Color::new(0.08, 0.30, 0.54, 0.85),
                                PANEL_BORDER,
                                WHITE,
                            ) {
                                sfx.play(Sfx::UiClick);
                                screen = Screen::Home;
                            }
                            let label = if count > 0 {
                                format!("{}  ({}/{})", gallery[gallery_idx].0, gallery_idx + 1, count)
                            } else {
                                "GALLERY (No backgrounds found)".to_owned()
                            };
                            draw_centered_text(&label, vw * 0.5, 36.0, 22.0, WHITE);

                            if count > 1 {
                                let bot_y = vh - 56.0;
                                if draw_button(
                                    vw * 0.5 - 170.0,
                                    bot_y,
                                    104.0,
                                    38.0,
                                    "Prev",
                                    Color::new(0.06, 0.24, 0.44, 0.82),
                                    PANEL_BORDER,
                                    WHITE,
                                ) {
                                    gallery_idx = if gallery_idx == 0 { count - 1 } else { gallery_idx - 1 };
                                    sfx.play(Sfx::UiClick);
                                }
                                if draw_button(
                                    vw * 0.5 - 56.0,
                                    bot_y,
                                    112.0,
                                    38.0,
                                    "Hide UI",
                                    Color::new(0.06, 0.24, 0.44, 0.82),
                                    PANEL_BORDER,
                                    WHITE,
                                ) {
                                    gallery_hud_visible = false;
                                    sfx.play(Sfx::UiClick);
                                }
                                if draw_button(
                                    vw * 0.5 + 66.0,
                                    bot_y,
                                    104.0,
                                    38.0,
                                    "Next",
                                    Color::new(0.06, 0.24, 0.44, 0.82),
                                    PANEL_BORDER,
                                    WHITE,
                                ) {
                                    gallery_idx = (gallery_idx + 1) % count;
                                    sfx.play(Sfx::UiClick);
                                }
                            }
                        } else if is_mouse_button_pressed(MouseButton::Left) {
                            gallery_hud_visible = true;
                            sfx.play(Sfx::UiClick);
                        }
                    }
                }
                Screen::Profiles => draw_profiles(
                    &mut store,
                    avatar_rig.as_mut(),
                    &mut selected_part,
                    &mut editing_name,
                    &mut name_buffer,
                    &mut export_status,
                    &mut sfx,
                    &mut profile_panel,
                    &mut profile_delete_confirm,
                    glyph_style,
                    gamepad.kind(),
                ),
                Screen::Tetris => {
                    if !pause_open && !options_open {
                        tetris.update(dt, &sfx);
                    }
                    store.record_tetris(tetris.score(), tetris.lines(), tetris.level());
                    if tetris.draw(&sfx) {
                        screen = Screen::Home;
                        pause_open = false;
                    }
                }
                Screen::Solitaire => {
                    if !pause_open && !options_open {
                        solitaire.update(dt, &sfx);
                    }
                    let won = solitaire.won();
                    if !won {
                        solitaire_win_recorded = false;
                    }
                    store.record_solitaire(
                        solitaire.score(),
                        won,
                        solitaire.elapsed_secs(),
                        solitaire_win_recorded,
                    );
                    if won {
                        solitaire_win_recorded = true;
                    }
                    solitaire.draw(&sfx);
                }
                Screen::Minesweeper => {
                    if !pause_open && !options_open {
                        minesweeper.update(dt, &sfx);
                    }
                    let won = minesweeper.won();
                    if !won {
                        mines_win_recorded = false;
                    }
                    store.record_minesweeper(
                        minesweeper.diff_idx(),
                        won,
                        minesweeper.elapsed_secs(),
                        mines_win_recorded,
                    );
                    if won {
                        mines_win_recorded = true;
                    }
                    if minesweeper.draw(&sfx) {
                        screen = Screen::Home;
                        pause_open = false;
                    }
                }
                Screen::DrCapsule => {
                    if !pause_open && !options_open {
                        dr_capsule.update(dt, &sfx);
                    }
                    store.record_dr_capsule(dr_capsule.score(), dr_capsule.level());
                    if dr_capsule.draw(&sfx) {
                        screen = Screen::Home;
                        pause_open = false;
                    }
                }
                Screen::BlockBlast => {
                    if !pause_open && !options_open {
                        block_blast.update(dt, &sfx);
                    }
                    store.record_block_blast(block_blast.score());
                    if block_blast.draw(&sfx) {
                        screen = Screen::Home;
                        pause_open = false;
                    }
                }
                Screen::Chess => {
                    if !pause_open && !options_open {
                        chess.update(dt, &sfx);
                    }
                    let won = chess.won_by_player();
                    if !won {
                        chess_win_recorded = false;
                    }
                    store.record_chess(won, chess_win_recorded);
                    if won {
                        chess_win_recorded = true;
                    }
                    chess.draw(&sfx);
                }
                Screen::Checkers => {
                    if !pause_open && !options_open {
                        checkers.update(dt, &sfx);
                    }
                    let won = checkers.won_by_player();
                    if !won {
                        checkers_win_recorded = false;
                    }
                    store.record_checkers(won, checkers_win_recorded);
                    if won {
                        checkers_win_recorded = true;
                    }
                    checkers.draw(&sfx);
                }
                Screen::Pong => {
                    if !pause_open && !options_open {
                        pong.update(dt, &sfx);
                    }
                    let won = pong.won();
                    if !won {
                        pong_win_recorded = false;
                    }
                    store.record_pong(pong.left_score(), won, pong_win_recorded);
                    if won {
                        pong_win_recorded = true;
                    }
                    pong.draw(&sfx);
                }
                Screen::Breakout => {
                    if !pause_open && !options_open {
                        breakout.update(dt, &sfx);
                    }
                    store.record_breakout(breakout.score(), breakout.level());
                    if breakout.draw(&sfx) {
                        screen = Screen::Home;
                        pause_open = false;
                    }
                }
                Screen::SpaceInvaders => {
                    if !pause_open && !options_open {
                        space_invaders.update(dt, &sfx);
                    }
                    store.record_space_invaders(space_invaders.score(), space_invaders.wave());
                    if space_invaders.draw(&sfx) {
                        screen = Screen::Home;
                        pause_open = false;
                    }
                }
            }
        }

        if screen != Screen::Profiles {
            editing_name = false;
        }

        if !matches!(
            screen,
            Screen::Splash
                | Screen::IntroComic
                | Screen::FirstRunSetup
                | Screen::Title
                | Screen::Home
                | Screen::GameSelect
                | Screen::Stats
                | Screen::Profiles
                | Screen::Gallery
                | Screen::GameJolt
                | Screen::Breakout
                | Screen::SpaceInvaders
        ) {
            draw_in_game_avatar_box(avatar_rig.as_mut(), &active_avatar, &active_name);
        } else if matches!(
            screen,
            Screen::Splash
                | Screen::IntroComic
                | Screen::FirstRunSetup
                | Screen::Title
                | Screen::Home
                | Screen::GameSelect
                | Screen::Stats
                | Screen::Profiles
                | Screen::Gallery
                | Screen::GameJolt
        ) {
            pause_open = false;
        }

        gamepad::set_active_kind(gamepad::ControllerKind::resolve(glyph_style, gamepad.kind()));

        if in_game && !pause_open && !options_open && gamepad::last_input_is_gamepad() {
            draw_in_game_glyph_bar(screen, glyph_style, gamepad.kind());
        }

        if let Some(target) = launch_target {
            if screen == Screen::GameSelect && !options_open {
                set_buttons_enabled(true);
                draw_game_setup_modal(
                    target,
                    &mut launch_target,
                    &mut screen,
                    &mut tetris,
                    &mut dr_capsule,
                    &mut minesweeper,
                    &mut chess,
                    &mut checkers,
                    &mut pong,
                    &mut sfx,
                    glyph_style,
                    gamepad.kind(),
                );
                if screen == target {
                    match target {
                        Screen::Tetris => tetris.reset(),
                        Screen::Solitaire => {
                            solitaire.reset();
                            solitaire_win_recorded = false;
                        }
                        Screen::Minesweeper => {
                            minesweeper.reset();
                            mines_win_recorded = false;
                        }
                        Screen::DrCapsule => {
                            let hd = dr_capsule.hard_drop_enabled();
                            dr_capsule = DrCapsuleGame::new();
                            dr_capsule.set_hard_drop_enabled(hd);
                        }
                        Screen::BlockBlast => block_blast.reset(),
                        Screen::Chess => {
                            chess.reset();
                            chess_win_recorded = false;
                        }
                        Screen::Checkers => {
                            checkers.reset();
                            checkers_win_recorded = false;
                        }
                        Screen::Pong => {
                            pong.reset();
                            pong_win_recorded = false;
                        }
                        Screen::Breakout => breakout.reset(),
                        Screen::SpaceInvaders => space_invaders.reset(),
                        _ => {}
                    }
                }
            }
        }

        if stats_reset_confirm && screen == Screen::Stats && !options_open {
            set_buttons_enabled(true);
            let idx = stats_profile_idx.min(store.profiles.len().saturating_sub(1));
            let msg = format!("Clear all records for \"{}\"?", store.profiles[idx].name);
            if draw_confirm_modal(
                &mut stats_reset_confirm,
                "RESET STATISTICS?",
                &msg,
                "Yes, Reset",
                &mut sfx,
                glyph_style,
                gamepad.kind(),
            ) {
                store.profiles[idx].stats = Default::default();
                store.save();
            }
        }

        if profile_delete_confirm && screen == Screen::Profiles && !options_open {
            set_buttons_enabled(true);
            let msg = format!("Delete profile \"{}\"?", store.active().name);
            if draw_confirm_modal(
                &mut profile_delete_confirm,
                "DELETE PROFILE?",
                &msg,
                "Yes, Delete",
                &mut sfx,
                glyph_style,
                gamepad.kind(),
            ) && store.profiles.len() > 1
            {
                store.delete_active();
                name_buffer = store.active().name.clone();
            }
        }

        if pause_open && !options_open {
            set_buttons_enabled(true);
            if draw_pause_modal(
                &mut pause_open,
                &mut options_open,
                &mut screen,
                &mut sfx,
                &mut pause_focus,
            ) {
                match screen {
                    Screen::Tetris => tetris.reset(),
                    Screen::Solitaire => {
                        solitaire.reset();
                        solitaire_win_recorded = false;
                    }
                    Screen::Minesweeper => {
                        minesweeper.reset();
                        mines_win_recorded = false;
                    }
                    Screen::DrCapsule => dr_capsule = DrCapsuleGame::new(),
                    Screen::BlockBlast => block_blast.reset(),
                    Screen::Chess => {
                        chess.reset();
                        chess_win_recorded = false;
                    }
                    Screen::Checkers => {
                        checkers.reset();
                        checkers_win_recorded = false;
                    }
                    Screen::Pong => {
                        pong.reset();
                        pong_win_recorded = false;
                    }
                    Screen::Breakout => breakout.reset(),
                    Screen::SpaceInvaders => space_invaders.reset(),
                    _ => {}
                }
            }
        }

        set_buttons_enabled(true);
        if options_open {
            draw_options_modal(
                &mut options_open,
                &mut is_fullscreen,
                &mut resolution,
                &supported_resolutions,
                (native_w, native_h),
                &mut sfx,
                &mut pending_audio_mode,
                &mut glyph_style,
                gamepad.kind(),
                &mut options_focus,
                options_was_open,
                console_mode,
            );
        }

        if let Some(new_mode) = pending_audio_mode.take() {
            sfx.reload_music_for_mode(new_mode).await;
        }

        if (settings.music_volume - sfx.music_volume).abs() > 0.001
            || settings.music_muted != sfx.music_muted
            || (settings.sfx_volume - sfx.sfx_volume).abs() > 0.001
            || settings.sfx_muted != sfx.sfx_muted
            || settings.audio_mode != sfx.audio_mode
            || settings.fullscreen != is_fullscreen
            || settings.res_w != resolution.w
            || settings.res_h != resolution.h
            || settings.glyph_style != glyph_style
        {
            settings.music_volume = sfx.music_volume;
            settings.music_muted = sfx.music_muted;
            settings.sfx_volume = sfx.sfx_volume;
            settings.sfx_muted = sfx.sfx_muted;
            settings.audio_mode = sfx.audio_mode;
            settings.fullscreen = is_fullscreen;
            settings.res_w = resolution.w;
            settings.res_h = resolution.h;
            settings.glyph_style = glyph_style;
            settings.save();
        }

        if screen != prev_screen {
            prev_screen = screen;
            transition_alpha = 0.85;
        }
        if transition_alpha > 0.005 {
            draw_rectangle(0.0, 0.0, vw, vh, Color::new(0.04, 0.16, 0.30, transition_alpha));
            transition_alpha = (transition_alpha - dt * 3.6).max(0.0);
        }

        set_default_camera();
        touch::draw();
        if should_exit {
            break;
        }
        next_frame().await;
    }
}

fn draw_top_bar(
    title: &str,
    back_label: &str,
    back_target: Screen,
    screen: &mut Screen,
    sfx: &mut SoundBank,
    options_open: &mut bool,
    avatar_rig: Option<&mut AvatarRig>,
    avatar: &AvatarColors,
    profile_name: &str,
    clickable_profile: bool,
) {
    let sw = view_width();
    // Aero Glass header bar
    draw_rectangle(0.0, 0.0, sw, 56.0, Color::new(0.05, 0.24, 0.44, 0.72));
    draw_rectangle(0.0, 0.0, sw, 26.0, Color::new(1.0, 1.0, 1.0, 0.16));
    draw_line(0.0, 56.0, sw, 56.0, 2.0, PANEL_BORDER);
    draw_line(0.0, 1.0, sw, 1.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.65));

    if draw_button(
        16.0,
        11.0,
        46.0,
        34.0,
        "",
        Color::new(0.08, 0.40, 0.66, 0.80),
        PANEL_BORDER,
        TEXT_MAIN,
    ) {
        sfx.play(Sfx::UiClick);
        *screen = back_target;
    }
    // Back arrow icon (<-)
    {
        let _ = back_label;
        let ax = 39.0;
        let ay = 28.0;
        draw_line(ax - 9.0, ay, ax + 9.0, ay, 2.8, WHITE);
        draw_line(ax - 9.0, ay, ax - 1.0, ay - 7.0, 2.8, WHITE);
        draw_line(ax - 9.0, ay, ax - 1.0, ay + 7.0, 2.8, WHITE);
    }

    draw_centered_text(title, sw * 0.5, 36.0, 28.0, TEXT_MAIN);

    // Compact Aero Glass profile chip aligned to top-right (Options button removed next to profile)
    if sw >= 780.0 && (sw >= 900.0 || clickable_profile) {
        let chip_w = if sw < 900.0 { 138.0 } else { 156.0 };
        let chip_x = sw - chip_w - 16.0;
        let chip_y = 8.0;
        let chip_h = 40.0;
        let (mx, my) = view_mouse();
        let hovered = clickable_profile
            && !*options_open
            && !gamepad::last_input_is_gamepad()
            && mx >= chip_x
            && mx <= chip_x + chip_w
            && my >= chip_y
            && my <= chip_y + chip_h;
        draw_panel(
            chip_x,
            chip_y,
            chip_w,
            chip_h,
            if hovered {
                Color::new(0.12, 0.48, 0.76, 0.84)
            } else {
                Color::new(0.06, 0.28, 0.50, 0.68)
            },
            if hovered { WHITE } else { PANEL_BORDER },
        );
        draw_avatar_preview(avatar_rig, avatar, chip_x + 4.0, chip_y + 3.0, 34.0, 34.0, false, None);
        let short_name: String = profile_name.chars().take(11).collect();
        draw_text(&short_name, chip_x + 44.0, chip_y + 25.0, 15.0, WHITE);
        if hovered && is_mouse_button_pressed(MouseButton::Left) {
            sfx.play(Sfx::UiClick);
            *screen = Screen::Profiles;
        }
    }
}

fn draw_game_top_bar(
    title: &str,
    sfx: &mut SoundBank,
    pause_open: &mut bool,
    avatar_rig: Option<&mut AvatarRig>,
    avatar: &AvatarColors,
    profile_name: &str,
    show_profile: bool,
) {
    let sw = view_width();
    // Aero Glass header bar (in-game: only Pause icon button; Back to Menu & Options live inside Pause)
    draw_rectangle(0.0, 0.0, sw, 56.0, Color::new(0.05, 0.24, 0.44, 0.72));
    draw_rectangle(0.0, 0.0, sw, 26.0, Color::new(1.0, 1.0, 1.0, 0.16));
    draw_line(0.0, 56.0, sw, 56.0, 2.0, PANEL_BORDER);
    draw_line(0.0, 1.0, sw, 1.0, 1.0, Color::new(1.0, 1.0, 1.0, 0.65));

    if draw_button(
        16.0,
        11.0,
        46.0,
        34.0,
        "",
        Color::new(0.10, 0.46, 0.76, 0.84),
        PANEL_BORDER,
        TEXT_MAIN,
    ) {
        *pause_open = !*pause_open;
        sfx.play(Sfx::UiClick);
    }
    // Pause icon (two vertical bars)
    draw_rectangle(32.0, 19.0, 5.0, 18.0, WHITE);
    draw_rectangle(42.0, 19.0, 5.0, 18.0, WHITE);

    draw_centered_text(title, sw * 0.5, 36.0, 28.0, TEXT_MAIN);

    // Compact Aero Glass profile chip (shown only in Space Invaders and Breakout)
    if show_profile && sw >= 780.0 {
        let chip_w = 156.0;
        let chip_x = sw - chip_w - 16.0;
        let chip_y = 8.0;
        let chip_h = 40.0;
        draw_panel(
            chip_x,
            chip_y,
            chip_w,
            chip_h,
            Color::new(0.06, 0.28, 0.50, 0.68),
            PANEL_BORDER,
        );
        draw_avatar_preview(avatar_rig, avatar, chip_x + 4.0, chip_y + 3.0, 34.0, 34.0, false, None);
        let short_name: String = profile_name.chars().take(11).collect();
        draw_text(&short_name, chip_x + 44.0, chip_y + 25.0, 15.0, WHITE);
    }
}

fn draw_in_game_avatar_box(
    avatar_rig: Option<&mut AvatarRig>,
    avatar: &AvatarColors,
    profile_name: &str,
) {
    let sw = view_width();
    let sh = view_height();
    let portrait = sh > sw;
    let bw = if portrait { 146.0 } else { 230.0 };
    let bh = if portrait { 210.0 } else { 360.0 };
    let bx = sw - bw - if portrait { 12.0 } else { 18.0 };
    let by = if portrait {
        sh - bh - 12.0
    } else {
        56.0 + ((sh - 56.0) - bh) * 0.5
    };

    // Frutiger Aero Glass frame
    draw_panel(
        bx,
        by,
        bw,
        bh,
        Color::new(0.05, 0.24, 0.44, 0.70),
        Color::new(0.84, 0.96, 1.0, 0.88),
    );
    draw_rectangle(bx + 2.0, by + 2.0, bw - 4.0, 6.0, ACCENT);
    draw_rectangle(bx + 2.0, by + 2.0, bw - 4.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.65));

    // Static large character portrait inside the Aero frame
    let pad_x = if portrait { 6.0 } else { 10.0 };
    let pad_top = if portrait { 10.0 } else { 16.0 };
    let name_area_h = if portrait { 26.0 } else { 36.0 };
    draw_avatar_character(
        avatar_rig,
        avatar,
        bx + pad_x,
        by + pad_top,
        bw - pad_x * 2.0,
        bh - pad_top - name_area_h,
    );

    // Name banner at the bottom of the frame
    draw_line(
        bx + 10.0,
        by + bh - name_area_h,
        bx + bw - 10.0,
        by + bh - name_area_h,
        1.2,
        Color::new(0.76, 0.93, 1.0, 0.55),
    );
    let max_chars = if portrait { 12 } else { 15 };
    let short_name: String = profile_name.chars().take(max_chars).collect();
    draw_centered_text(
        &short_name,
        bx + bw * 0.5,
        by + bh - if portrait { 8.0 } else { 12.0 },
        if portrait { 14.0 } else { 18.0 },
        WHITE,
    );
}

fn draw_home(
    logo_tex: Option<&Texture2D>,
    avatar_rig: Option<&mut AvatarRig>,
    store: &ProfileStore,
    screen: &mut Screen,
    sfx: &mut SoundBank,
    options_open: &mut bool,
    should_exit: &mut bool,
    glyph_style: GlyphStyle,
    detected_kind: Option<gamepad::ControllerKind>,
    home_focus: &mut usize,
    console_mode: bool,
) {
    let sw = view_width();
    let sh = view_height();
    let interactive = !*options_open;
    let t = get_time() as f32;
    let portrait = sh > sw;
    let compact = sh < 650.0;

    // Translucent Aero Glass panel (left rail on landscape, full-width centered on portrait)
    let rail_w = if portrait {
        sw
    } else if compact {
        360.0
    } else {
        460.0
    };
    let list_cx = rail_w * 0.5;
    draw_rectangle(0.0, 0.0, rail_w, sh, Color::new(0.04, 0.22, 0.44, 0.46));
    draw_rectangle(0.0, 0.0, rail_w * 0.42, sh, Color::new(1.0, 1.0, 1.0, 0.06));
    if !portrait {
        draw_line(rail_w, 0.0, rail_w, sh, 1.5, Color::new(0.76, 0.94, 1.0, 0.55));
    }

    // Active profile card (top-right corner, display-only)
    let prof_w = if compact { 232.0 } else { 284.0 };
    let prof_h = if compact { 106.0 } else { 124.0 };
    let prof_x = if portrait {
        (sw - prof_w) * 0.5
    } else {
        sw - prof_w - 22.0
    };
    let prof_y = 22.0;
    let (mx, my) = view_mouse();
    draw_panel(
        prof_x,
        prof_y,
        prof_w,
        prof_h,
        Color::new(0.05, 0.24, 0.44, 0.66),
        Color::new(0.84, 0.96, 1.0, 0.84),
    );
    let av_size = if compact { 84.0 } else { 100.0 };
    draw_avatar_preview(
        avatar_rig,
        &store.active().avatar,
        prof_x + 12.0,
        prof_y + (prof_h - av_size) * 0.5,
        av_size,
        av_size,
        false,
        None,
    );
    let tx = prof_x + av_size + 24.0;
    draw_text("PROFILE", tx, prof_y + 42.0, 14.0, ACCENT);
    let short_name: String = store.active().name.chars().take(if compact { 10 } else { 13 }).collect();
    draw_text(
        &short_name,
        tx,
        prof_y + 72.0,
        if compact { 18.0 } else { 22.0 },
        WHITE,
    );

    // Larger game title / logo centered over the menu list
    let logo_max_w = if portrait {
        (sw - 64.0).min(540.0)
    } else if compact {
        320.0
    } else {
        416.0
    };
    let logo_max_h = if portrait {
        290.0
    } else if compact {
        170.0
    } else {
        244.0
    };
    let logo_top = if portrait {
        168.0
    } else if compact {
        28.0
    } else {
        48.0
    };
    draw_game_logo(logo_tex, list_cx, logo_top, logo_max_w, logo_max_h, t);

    // Glossy cyan divider line centered under logo
    let item_w = if portrait {
        (sw - 96.0).min(420.0)
    } else if compact {
        270.0
    } else {
        340.0
    };
    let menu_x = list_cx - item_w * 0.5;
    let rule_y = logo_top + logo_max_h + if portrait { 24.0 } else { 12.0 };
    draw_line(menu_x, rule_y, menu_x + item_w, rule_y, 1.5, ACCENT);

    // Vertical menu list styled in Frutiger Aero Glass (centered with logo)
    let mut items: Vec<(&str, u8)> = vec![
        ("PLAY", 0),
        ("STATISTICS", 1),
        ("PROFILES & AVATAR", 2),
        ("GALLERY", 5),
        ("GAME JOLT", 6),
        ("OPTIONS", 3),
        ("QUIT", 4),
    ];
    if console_mode {
        items.retain(|(_, id)| *id != 6);
    }

    let item_h = if portrait {
        48.0
    } else if compact {
        32.0
    } else {
        36.0
    };
    let item_gap = if portrait {
        12.0
    } else if compact {
        4.0
    } else {
        5.0
    };
    let mut iy = rule_y + if portrait {
        26.0
    } else if compact {
        14.0
    } else {
        18.0
    };
    let font_sz = if portrait {
        28.0
    } else if compact {
        20.0
    } else {
        24.0
    };

    if *home_focus >= items.len() {
        *home_focus = items.len().saturating_sub(1);
    }
    if interactive {
        if gamepad::up_pressed() || is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            *home_focus = if *home_focus == 0 { items.len() - 1 } else { *home_focus - 1 };
            sfx.play(Sfx::Move);
        } else if gamepad::down_pressed() || is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            *home_focus = (*home_focus + 1) % items.len();
            sfx.play(Sfx::Move);
        }
    }
    let home_confirm = interactive && (gamepad::confirm_pressed() || is_key_pressed(KeyCode::Enter));

    for (idx, (label, id)) in items.iter().copied().enumerate() {
        let hovered = interactive
            && !gamepad::last_input_is_gamepad()
            && mx >= menu_x - 8.0
            && mx <= menu_x + item_w
            && my >= iy
            && my <= iy + item_h;
        if hovered {
            *home_focus = idx;
        }
        let selected = hovered || (interactive && *home_focus == idx);
        if selected {
            draw_rectangle(
                menu_x - 8.0,
                iy,
                item_w + 8.0,
                item_h,
                Color::new(0.14, 0.56, 0.88, 0.52),
            );
            draw_rectangle(
                menu_x - 8.0,
                iy,
                item_w + 8.0,
                item_h * 0.46,
                Color::new(1.0, 1.0, 1.0, 0.18),
            );
            draw_line(menu_x - 8.0, iy, menu_x - 8.0, iy + item_h, 3.0, AERO_LIME);
            draw_rectangle_lines(
                menu_x - 8.0,
                iy,
                item_w + 8.0,
                item_h,
                1.0,
                Color::new(0.84, 0.96, 1.0, 0.65),
            );
        }

        let text_y = iy + item_h * 0.72;
        let text_x = menu_x + if selected { 14.0 } else { 4.0 };
        let shown = label.to_owned();
        draw_text(
            &shown,
            text_x + 1.5,
            text_y + 1.5,
            font_sz,
            Color::new(0.01, 0.08, 0.16, 0.65),
        );
        draw_text(
            &shown,
            text_x,
            text_y,
            font_sz,
            if selected { AERO_LIME } else { TEXT_MAIN },
        );

        let activate = (hovered && is_mouse_button_pressed(MouseButton::Left))
            || (home_confirm && *home_focus == idx);
        if activate {
            sfx.play(Sfx::UiClick);
            match id {
                0 => *screen = Screen::GameSelect,
                1 => *screen = Screen::Stats,
                2 => *screen = Screen::Profiles,
                3 => *options_open = true,
                5 => *screen = Screen::Gallery,
                6 => *screen = Screen::GameJolt,
                _ => *should_exit = true,
            }
        }
        iy += item_h + item_gap;
    }

    // Compact live controller glyph bar (shown ONLY when using a gamepad)
    if gamepad::last_input_is_gamepad() {
        let resolved = gamepad::ControllerKind::resolve(glyph_style, detected_kind);
        let gy = sh - 28.0;
        let gx0 = if portrait { sw * 0.5 - 165.0 } else { 32.0 };
        gamepad::draw_glyph_badge(gx0 + 22.0, gy, 11.0, resolved.confirm_glyph(), resolved.confirm_color());
        draw_text("Select", gx0 + 50.0, gy + 5.0, 15.0, TEXT_MAIN);
        gamepad::draw_glyph_badge(gx0 + 132.0, gy, 11.0, resolved.cancel_glyph(), resolved.cancel_color());
        draw_text("Back", gx0 + 158.0, gy + 5.0, 15.0, TEXT_MAIN);
        gamepad::draw_glyph_badge(gx0 + 234.0, gy, 11.0, resolved.pause_glyph(), Color::new(0.18, 0.46, 0.78, 1.0));
        draw_text("Pause", gx0 + 266.0, gy + 5.0, 15.0, TEXT_MAIN);
    }
}

fn draw_game_select(
    launch_target: &mut Option<Screen>,
    sfx: &mut SoundBank,
    modal_open: bool,
    select_focus: &mut usize,
    glyph_style: GlyphStyle,
    detected_kind: Option<gamepad::ControllerKind>,
) {
    let sw = view_width();
    let sh = view_height();
    let interactive = !modal_open;
    let t = get_time() as f32;
    let compact = sh > sw || sh < 650.0;

    let items = [
        (Screen::Tetris, "TETRIS", "Blocks & levels", Color::new(0.20, 0.78, 1.0, 1.0)),
        (Screen::Solitaire, "SOLITAIRE", "Classic cards", AERO_LIME),
        (Screen::Minesweeper, "MINESWEEPER", "3 difficulties", Color::new(1.0, 0.74, 0.22, 1.0)),
        (Screen::DrCapsule, "DR. VIRUS", "Viruses & combos", Color::new(1.0, 0.36, 0.50, 1.0)),
        (Screen::BlockBlast, "BLOCK BLAST", "8x8 block puzzle", Color::new(0.32, 0.90, 0.76, 1.0)),
        (Screen::Chess, "CHESS", "vs AI / 2 Players", Color::new(0.84, 0.94, 1.0, 1.0)),
        (Screen::Checkers, "CHECKERS", "Captures & kings", Color::new(1.0, 0.44, 0.44, 1.0)),
        (Screen::Pong, "PONG", "Classic paddle duel", ACCENT),
        (Screen::Breakout, "BREAKOUT", "Smash bricks", Color::new(1.0, 0.64, 0.24, 1.0)),
        (Screen::SpaceInvaders, "INVADERS", "Waves & shields", Color::new(0.68, 0.50, 1.0, 1.0)),
    ];

    let cols: usize = if compact { 2 } else { 5 };
    let rows: usize = if compact { 5 } else { 2 };
    let gap_x = if compact { 16.0 } else { 18.0 };
    let gap_y = if compact { 10.0 } else { 22.0 };
    let avail_w = sw - 48.0;
    let avail_h = sh - 56.0 - 52.0;
    let card_w = ((avail_w - gap_x * (cols as f32 - 1.0)) / cols as f32).min(if compact { 360.0 } else { 232.0 });
    let card_h = ((avail_h - gap_y * (rows as f32 - 1.0)) / rows as f32).min(if compact { 90.0 } else { 238.0 });
    let total_w = card_w * cols as f32 + gap_x * (cols as f32 - 1.0);
    let total_h = card_h * rows as f32 + gap_y * (rows as f32 - 1.0);
    let start_x = (sw - total_w) * 0.5;
    let start_y = 56.0 + (avail_h - total_h) * 0.5;

    let (mx, my) = view_mouse();
    if interactive {
        let total = items.len();
        if *select_focus >= total {
            *select_focus = 0;
        }
        if gamepad::left_pressed() || is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
            *select_focus = if *select_focus == 0 { total - 1 } else { *select_focus - 1 };
            sfx.play(Sfx::Move);
        } else if gamepad::right_pressed() || is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
            *select_focus = (*select_focus + 1) % total;
            sfx.play(Sfx::Move);
        } else if gamepad::up_pressed() || is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            *select_focus = if *select_focus >= cols { *select_focus - cols } else { *select_focus + cols * (rows - 1) };
            sfx.play(Sfx::Move);
        } else if gamepad::down_pressed() || is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            let next = *select_focus + cols;
            *select_focus = if next < total { next } else { *select_focus % cols };
            sfx.play(Sfx::Move);
        }
    }
    let grid_confirm = interactive && (gamepad::confirm_pressed() || is_key_pressed(KeyCode::Enter));

    for (i, (target, title, desc, accent)) in items.iter().enumerate() {
        let col = (i % cols) as f32;
        let row = (i / cols) as f32;
        let x = start_x + col * (card_w + gap_x);
        let y = start_y + row * (card_h + gap_y);
        let raw_hover = interactive
            && !gamepad::last_input_is_gamepad()
            && mx >= x
            && mx <= x + card_w
            && my >= y
            && my <= y + card_h;
        if raw_hover {
            *select_focus = i;
        }
        let hovered = raw_hover || (interactive && *select_focus == i);

        let bg = if hovered {
            Color::new(0.10, 0.44, 0.70, 0.80)
        } else {
            Color::new(0.06, 0.26, 0.46, 0.66)
        };
        let brd = if hovered {
            WHITE
        } else {
            Color::new(0.80, 0.94, 1.0, 0.76)
        };
        draw_panel(x, y, card_w, card_h, bg, brd);
        if hovered {
            ui::draw_focus_ring(x, y, card_w, card_h, *accent);
        }
        draw_rectangle(x + 2.0, y + 2.0, card_w - 4.0, 5.0, *accent);
        draw_rectangle(x + 2.0, y + 2.0, card_w - 4.0, 2.0, Color::new(1.0, 1.0, 1.0, 0.55));

        let ix = if compact { x + 42.0 } else { x + card_w * 0.5 };
        let iy = if compact { y + card_h * 0.52 } else { y + 78.0 };

        match target {
            Screen::Tetris => {
                let s = if compact { 12.0 } else { 19.0 };
                draw_bevel_block(ix - s * 0.5, iy - s, s, *accent);
                draw_bevel_block(ix - s * 1.5, iy, s, *accent);
                draw_bevel_block(ix - s * 0.5, iy, s, Color::new(0.32, 0.88, 1.0, 1.0));
                draw_bevel_block(ix + s * 0.5, iy, s, *accent);
                draw_bevel_block(ix + s * 0.75, iy - s * 1.1, s * 0.55, AERO_LIME);
            }
            Screen::Solitaire => {
                let cw = if compact { 24.0 } else { 38.0 };
                let ch = if compact { 35.0 } else { 54.0 };
                // Fanned back card with soft shadow
                draw_panel(
                    ix - cw * 0.72,
                    iy - ch * 0.44,
                    cw,
                    ch,
                    Color::new(0.14, 0.52, 0.82, 0.92),
                    Color::new(0.88, 0.96, 1.0, 0.92),
                );
                // Glossy front card
                draw_card_face_pub(ix - cw * 0.24, iy - ch * 0.52, cw, ch);
            }
            Screen::Minesweeper => {
                let r = if compact { 11.0 } else { 17.0 };
                let edge = Color::new(0.86, 0.95, 1.0, 0.92);
                for &(dx, dy) in &[
                    (-1.45f32, 0.0f32),
                    (1.45, 0.0),
                    (0.0, -1.45),
                    (0.0, 1.45),
                    (-1.05, -1.05),
                    (1.05, -1.05),
                    (-1.05, 1.05),
                    (1.05, 1.05),
                ] {
                    draw_line(ix, iy, ix + r * dx, iy + r * dy, 2.8, edge);
                    draw_circle(ix + r * dx, iy + r * dy, 2.6, Color::new(0.75, 0.88, 0.98, 1.0));
                }
                draw_circle(ix, iy + 2.0, r, Color::new(0.0, 0.06, 0.14, 0.45));
                draw_circle(ix, iy, r, Color::new(0.12, 0.22, 0.34, 1.0));
                draw_circle_lines(ix, iy, r, 1.8, edge);
                draw_circle(ix - r * 0.30, iy - r * 0.30, r * 0.30, Color::new(1.0, 1.0, 1.0, 0.78));
                // Glowing red warning core
                draw_circle(ix, iy, r * 0.26, Color::new(1.0, 0.32, 0.36, 1.0));
                draw_circle(ix - 1.0, iy - 1.0, r * 0.10, Color::new(1.0, 0.90, 0.90, 0.92));
            }
            Screen::DrCapsule => {
                let bob = (t * 4.0).sin() * 2.0;
                // Glossy two-tone medicinal capsule
                let cy_p = iy - 12.0;
                let r_p = if compact { 7.5 } else { 9.5 };
                draw_circle(ix - r_p * 1.1, cy_p, r_p, Color::new(1.0, 0.28, 0.42, 1.0));
                draw_rectangle(ix - r_p * 1.1, cy_p - r_p, r_p * 1.1, r_p * 2.0, Color::new(1.0, 0.28, 0.42, 1.0));
                draw_circle(ix + r_p * 1.1, cy_p, r_p, Color::new(0.20, 0.76, 1.0, 1.0));
                draw_rectangle(ix, cy_p - r_p, r_p * 1.1, r_p * 2.0, Color::new(0.20, 0.76, 1.0, 1.0));
                draw_rectangle(ix - r_p * 1.1, cy_p - r_p + 2.0, r_p * 2.2, r_p * 0.52, Color::new(1.0, 1.0, 1.0, 0.44));
                draw_line(ix, cy_p - r_p, ix, cy_p + r_p, 1.6, Color::new(0.06, 0.18, 0.32, 0.75));
                // Glowing virus orb below
                let vy = iy + 13.0 + bob;
                let vr = if compact { 8.0 } else { 10.5 };
                for &(dx, dy) in &[(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    draw_line(ix, vy, ix + vr * dx, vy + vr * dy, 2.0, Color::new(0.68, 0.52, 0.08, 1.0));
                }
                draw_circle(ix, vy, vr, Color::new(1.0, 0.86, 0.22, 1.0));
                draw_circle_lines(ix, vy, vr, 1.5, Color::new(0.68, 0.52, 0.08, 1.0));
                draw_circle(ix - 3.2, vy - 2.0, 2.2, WHITE);
                draw_circle(ix + 3.2, vy - 2.0, 2.2, WHITE);
                draw_circle(ix - 3.2, vy - 1.8, 1.0, BLACK);
                draw_circle(ix + 3.2, vy - 1.8, 1.0, BLACK);
            }
            Screen::BlockBlast => {
                let s = if compact { 11.0 } else { 16.0 };
                draw_bevel_block(ix - s - 1.0, iy - s - 1.0, s, *accent);
                draw_bevel_block(ix + 1.0, iy - s - 1.0, s, AERO_LIME);
                draw_bevel_block(ix - s - 1.0, iy + 1.0, s, Color::new(1.0, 0.74, 0.22, 1.0));
                draw_bevel_block(ix + 1.0, iy + 1.0, s, Color::new(0.28, 0.76, 1.0, 1.0));
            }
            Screen::Chess => {
                let sc = if compact { 0.80 } else { 1.08 };
                let col_main = Color::new(0.95, 0.98, 1.0, 1.0);
                let col_shade = Color::new(0.68, 0.84, 0.98, 1.0);
                let col_gold = Color::new(0.98, 0.82, 0.30, 1.0);
                let col_edge = Color::new(0.10, 0.24, 0.42, 0.92);
                // Cross on top of king
                draw_rectangle(ix - 2.5 * sc, iy - 25.0 * sc, 5.0 * sc, 12.0 * sc, col_gold);
                draw_rectangle(ix - 6.0 * sc, iy - 21.5 * sc, 12.0 * sc, 4.5 * sc, col_gold);
                draw_rectangle_lines(ix - 2.5 * sc, iy - 25.0 * sc, 5.0 * sc, 12.0 * sc, 1.2, col_edge);
                draw_rectangle_lines(ix - 6.0 * sc, iy - 21.5 * sc, 12.0 * sc, 4.5 * sc, 1.2, col_edge);
                // Crown lobes with specular shine
                draw_circle(ix - 8.5 * sc, iy - 8.5 * sc, 5.8 * sc, col_main);
                draw_circle(ix + 8.5 * sc, iy - 8.5 * sc, 5.8 * sc, col_main);
                draw_circle(ix, iy - 10.0 * sc, 6.2 * sc, col_main);
                draw_circle_lines(ix - 8.5 * sc, iy - 8.5 * sc, 5.8 * sc, 1.2, col_edge);
                draw_circle_lines(ix + 8.5 * sc, iy - 8.5 * sc, 5.8 * sc, 1.2, col_edge);
                // Gold crown band & tapered body
                draw_rectangle(ix - 11.0 * sc, iy - 5.0 * sc, 22.0 * sc, 6.0 * sc, col_gold);
                draw_rectangle_lines(ix - 11.0 * sc, iy - 5.0 * sc, 22.0 * sc, 6.0 * sc, 1.2, col_edge);
                draw_triangle(
                    vec2(ix - 8.0 * sc, iy + 1.0 * sc),
                    vec2(ix + 8.0 * sc, iy + 1.0 * sc),
                    vec2(ix + 11.5 * sc, iy + 14.0 * sc),
                    col_main,
                );
                draw_triangle(
                    vec2(ix - 8.0 * sc, iy + 1.0 * sc),
                    vec2(ix + 11.5 * sc, iy + 14.0 * sc),
                    vec2(ix - 11.5 * sc, iy + 14.0 * sc),
                    col_main,
                );
                draw_rectangle(ix - 14.0 * sc, iy + 13.5 * sc, 28.0 * sc, 5.5 * sc, col_shade);
                draw_rectangle_lines(ix - 14.0 * sc, iy + 13.5 * sc, 28.0 * sc, 5.5 * sc, 1.2, col_edge);
                draw_rectangle(ix - 16.5 * sc, iy + 19.0 * sc, 33.0 * sc, 5.0 * sc, col_main);
                draw_rectangle_lines(ix - 16.5 * sc, iy + 19.0 * sc, 33.0 * sc, 5.0 * sc, 1.2, col_edge);
            }
            Screen::Checkers => {
                let r = if compact { 12.0 } else { 18.0 };
                // Stacked 3D glossy checker pieces
                draw_circle(ix + 2.0, iy + 5.0, r, Color::new(0.08, 0.22, 0.38, 0.85));
                draw_circle(ix, iy + 3.0, r, Color::new(0.68, 0.14, 0.24, 1.0));
                draw_circle(ix, iy - 1.0, r, Color::new(0.95, 0.28, 0.40, 1.0));
                draw_circle_lines(ix, iy - 1.0, r, 2.0, WHITE);
                draw_circle_lines(ix, iy - 1.0, r * 0.66, 1.4, Color::new(1.0, 0.80, 0.84, 0.80));
                draw_circle(ix - r * 0.30, iy - r * 0.35, r * 0.26, Color::new(1.0, 1.0, 1.0, 0.56));
            }
            Screen::Pong => {
                let h = if compact { 22.0 } else { 32.0 };
                // Glossy energy paddles with glow + ball trail
                draw_rectangle(ix - 21.0, iy - h * 0.5, 7.0, h, Color::new(ACCENT.r, ACCENT.g, ACCENT.b, 0.35));
                draw_rectangle(ix - 20.0, iy - h * 0.5 + 1.0, 5.0, h - 2.0, ACCENT);
                draw_rectangle(ix - 19.0, iy - h * 0.5 + 2.0, 2.0, h * 0.45, WHITE);
                draw_rectangle(ix + 14.0, iy - h * 0.5, 7.0, h, Color::new(AERO_LIME.r, AERO_LIME.g, AERO_LIME.b, 0.35));
                draw_rectangle(ix + 15.0, iy - h * 0.5 + 1.0, 5.0, h - 2.0, AERO_LIME);
                draw_rectangle(ix + 16.0, iy - h * 0.5 + 2.0, 2.0, h * 0.45, WHITE);
                draw_circle(ix - 6.0, iy + 2.0, 3.0, Color::new(1.0, 1.0, 1.0, 0.25));
                draw_circle(ix - 3.0, iy + 1.0, 4.0, Color::new(1.0, 1.0, 1.0, 0.45));
                draw_circle(ix, iy, if compact { 4.8 } else { 6.2 }, WHITE);
                draw_circle_lines(ix, iy, if compact { 4.8 } else { 6.2 }, 1.2, ACCENT);
            }
            Screen::Breakout => {
                let bw = if compact { 11.0 } else { 15.0 };
                for c in 0..3 {
                    let bx_c = ix - bw * 1.65 + c as f32 * (bw + 2.5);
                    draw_bevel_block(bx_c, iy - 19.0, bw * 0.92, Color::new(1.0, 0.42, 0.42, 1.0));
                    draw_bevel_block(bx_c, iy - 7.0, bw * 0.92, *accent);
                }
                // Metallic Aero paddle + glowing ball
                draw_rectangle(ix - 20.0, iy + 14.0, 40.0, 8.0, ACCENT);
                draw_rectangle(ix - 19.0, iy + 15.0, 38.0, 3.0, Color::new(1.0, 1.0, 1.0, 0.65));
                draw_rectangle_lines(ix - 20.0, iy + 14.0, 40.0, 8.0, 1.2, WHITE);
                draw_circle(ix, iy + 6.0, 5.2, WHITE);
                draw_circle_lines(ix, iy + 6.0, 5.2, 1.2, *accent);
            }
            Screen::SpaceInvaders => {
                let s = if compact { 10.0 } else { 14.0 };
                // Detailed glossy alien invader with antennae and glowing eyes
                draw_line(ix - s * 0.65, iy - s * 0.4, ix - s * 0.95, iy - s * 1.05, 2.2, *accent);
                draw_line(ix + s * 0.65, iy - s * 0.4, ix + s * 0.95, iy - s * 1.05, 2.2, *accent);
                draw_circle(ix - s * 0.95, iy - s * 1.05, 2.4, WHITE);
                draw_circle(ix + s * 0.95, iy - s * 1.05, 2.4, WHITE);
                draw_rectangle(ix - s, iy - s * 0.45, s * 2.0, s * 0.95, *accent);
                draw_rectangle(ix - s * 0.85, iy - s * 0.35, s * 1.7, s * 0.36, Color::new(1.0, 1.0, 1.0, 0.30));
                draw_rectangle_lines(ix - s, iy - s * 0.45, s * 2.0, s * 0.95, 1.4, WHITE);
                draw_rectangle(ix - s * 0.58, iy - s * 0.16, 4.5, 4.5, Color::new(0.06, 0.98, 0.72, 1.0));
                draw_rectangle(ix + s * 0.22, iy - s * 0.16, 4.5, 4.5, Color::new(0.06, 0.98, 0.72, 1.0));
                draw_rectangle(ix - s * 0.85, iy + s * 0.50, 4.0, 5.0, *accent);
                draw_rectangle(ix + s * 0.55, iy + s * 0.50, 4.0, 5.0, *accent);
            }
            _ => {}
        }

        if compact {
            draw_text(title, x + 84.0, y + 40.0, 18.0, WHITE);
            draw_text(desc, x + 84.0, y + 62.0, 13.0, TEXT_DIM);
        } else {
            draw_centered_text(title, x + card_w * 0.5, y + 154.0, 20.0, WHITE);
            draw_centered_text(desc, x + card_w * 0.5, y + 180.0, 14.0, TEXT_DIM);
        }

        if (raw_hover && is_mouse_button_pressed(MouseButton::Left))
            || (grid_confirm && *select_focus == i)
        {
            sfx.play(Sfx::UiClick);
            *launch_target = Some(*target);
        }
    }

    // Live controller glyph bar (shown ONLY when using a gamepad)
    if gamepad::last_input_is_gamepad() {
        let resolved = gamepad::ControllerKind::resolve(glyph_style, detected_kind);
        let gy = sh - 24.0;
        let gx0 = sw * 0.5 - 126.0;
        gamepad::draw_glyph_badge(gx0 + 22.0, gy, 10.5, resolved.confirm_glyph(), resolved.confirm_color());
        draw_text("Play", gx0 + 50.0, gy + 5.0, 15.0, TEXT_MAIN);
        gamepad::draw_glyph_badge(gx0 + 132.0, gy, 10.5, resolved.cancel_glyph(), resolved.cancel_color());
        draw_text("Back", gx0 + 158.0, gy + 5.0, 15.0, TEXT_MAIN);
    }
}

fn draw_stats(
    store: &ProfileStore,
    stats_profile_idx: &mut usize,
    avatar_rig: Option<&mut AvatarRig>,
    sfx: &mut SoundBank,
    reset_confirm: &mut bool,
    glyph_style: GlyphStyle,
    detected_kind: Option<gamepad::ControllerKind>,
) {
    let sw = view_width();
    let sh = view_height();
    let compact = sw < 1020.0 || sh < 640.0;
    let resolved = gamepad::ControllerKind::resolve(glyph_style, detected_kind);

    let panel_w = if compact { (sw - 28.0).min(764.0) } else { (sw - 64.0).min(1120.0) };
    let panel_h = if compact { (sh - 76.0).min(510.0) } else { (sh - 86.0).min(548.0) };
    let px = (sw - panel_w) * 0.5;
    let py = 54.0 + ((sh - 54.0) - panel_h) * 0.5;

    draw_panel(
        px,
        py,
        panel_w,
        panel_h,
        Color::new(0.05, 0.24, 0.44, 0.72),
        Color::new(0.84, 0.96, 1.0, 0.85),
    );

    // Gamepad controls for Stats (only when confirmation modal is closed)
    // LB/RB: browse profiles' stats only (does not change active profile) | A: open reset confirmation modal
    let p_count = store.profiles.len();
    if *stats_profile_idx >= p_count {
        *stats_profile_idx = p_count.saturating_sub(1);
    }
    if !*reset_confirm {
        if p_count > 1 {
            if gamepad::lb_pressed() {
                *stats_profile_idx = if *stats_profile_idx == 0 { p_count - 1 } else { *stats_profile_idx - 1 };
                sfx.play(Sfx::UiClick);
            } else if gamepad::rb_pressed() {
                *stats_profile_idx = (*stats_profile_idx + 1) % p_count;
                sfx.play(Sfx::UiClick);
            }
        }
        if gamepad::confirm_pressed() {
            *reset_confirm = true;
            sfx.play(Sfx::UiClick);
        }
    }

    // Profile header with < / > switcher
    let av_sz = if compact { 44.0 } else { 54.0 };
    {
        let viewed = &store.profiles[*stats_profile_idx];
        profiles::draw_avatar_preview_alt(avatar_rig, &viewed.avatar, px + 20.0, py + 12.0, av_sz, av_sz);
        draw_text(&viewed.name, px + 20.0 + av_sz + 14.0, py + 34.0, 22.0, WHITE);
        draw_text("Player Records (10 Games)", px + 20.0 + av_sz + 14.0, py + 53.0, 13.0, TEXT_DIM);
    }

    if gamepad::last_input_is_gamepad() {
        gamepad::draw_glyph_badge(px + panel_w - 166.0, py + 34.0, 10.0, resolved.lb_glyph(), Color::new(0.18, 0.46, 0.78, 1.0));
        gamepad::draw_glyph_badge(px + panel_w - 16.0, py + 34.0, 10.0, resolved.rb_glyph(), Color::new(0.18, 0.46, 0.78, 1.0));
    }

    if draw_button(
        px + panel_w - 142.0,
        py + 18.0,
        52.0,
        32.0,
        "Prev",
        Color::new(0.08, 0.36, 0.62, 0.82),
        PANEL_BORDER,
        WHITE,
    ) && p_count > 1
    {
        *stats_profile_idx = if *stats_profile_idx == 0 { p_count - 1 } else { *stats_profile_idx - 1 };
        sfx.play(Sfx::UiClick);
    }
    if draw_button(
        px + panel_w - 82.0,
        py + 18.0,
        52.0,
        32.0,
        "Next",
        Color::new(0.08, 0.36, 0.62, 0.82),
        PANEL_BORDER,
        WHITE,
    ) && p_count > 1
    {
        *stats_profile_idx = (*stats_profile_idx + 1) % p_count;
        sfx.play(Sfx::UiClick);
    }
    draw_centered_text(
        &format!("Profile {}/{}", *stats_profile_idx + 1, store.profiles.len()),
        px + panel_w - 78.0,
        py + 64.0,
        13.0,
        TEXT_DIM,
    );

    let stats = &store.profiles[*stats_profile_idx].stats;
    let cols: usize = if compact { 2 } else { 5 };
    let rows: usize = 10 / cols;
    let pad = if compact { 16.0 } else { 20.0 };
    let gap_x = if compact { 12.0 } else { 14.0 };
    let gap_y = if compact { 8.0 } else { 14.0 };
    let grid_y = py + if compact { 68.0 } else { 82.0 };
    let avail_h = (py + panel_h - 56.0) - grid_y;
    let card_w = (panel_w - pad * 2.0 - gap_x * (cols as f32 - 1.0)) / cols as f32;
    let card_h = (avail_h - gap_y * (rows as f32 - 1.0)) / rows as f32;

    let cards: [(&str, Color); 10] = [
        ("TETRIS", Color::new(0.20, 0.78, 1.0, 1.0)),
        ("SOLITAIRE", AERO_LIME),
        ("MINESWEEPER", Color::new(1.0, 0.74, 0.22, 1.0)),
        ("DR. VIRUS", Color::new(1.0, 0.36, 0.50, 1.0)),
        ("BLOCK BLAST", Color::new(0.32, 0.88, 0.86, 1.0)),
        ("CHESS", Color::new(0.92, 0.86, 0.72, 1.0)),
        ("CHECKERS", Color::new(0.98, 0.44, 0.34, 1.0)),
        ("PONG", Color::new(0.68, 0.90, 1.0, 1.0)),
        ("BREAKOUT", Color::new(1.0, 0.62, 0.22, 1.0)),
        ("SPACE INV.", Color::new(0.56, 0.96, 0.44, 1.0)),
    ];

    let title_sz = if compact { 15.0 } else { 17.0 };
    let row_sz = if compact { 12.0 } else { 14.0 };

    for (i, (title, accent)) in cards.iter().enumerate() {
        let col = (i % cols) as f32;
        let row = (i / cols) as f32;
        let cx = px + pad + col * (card_w + gap_x);
        let cy = grid_y + row * (card_h + gap_y);

        draw_panel(
            cx,
            cy,
            card_w,
            card_h,
            Color::new(0.06, 0.30, 0.52, 0.70),
            Color::new(0.82, 0.94, 1.0, 0.72),
        );
        draw_rectangle(cx + 2.0, cy + 2.0, card_w - 4.0, 5.0, *accent);
        draw_text(title, cx + 12.0, cy + if compact { 21.0 } else { 28.0 }, title_sz, WHITE);

        let items: Vec<(&str, String, Color)> = match i {
            0 => vec![
                ("Best", stats.tetris_best_score.to_string(), *accent),
                ("Lines", stats.tetris_best_lines.to_string(), WHITE),
                ("Level", stats.tetris_best_level.to_string(), WHITE),
            ],
            1 => vec![
                ("Best", stats.solitaire_best_score.to_string(), *accent),
                ("Wins", stats.solitaire_wins.to_string(), WHITE),
                ("Time", fmt_time(stats.solitaire_best_time), WHITE),
            ],
            2 => vec![
                ("Wins", stats.mines_wins.to_string(), *accent),
                ("Easy", fmt_time(stats.mines_best_easy), WHITE),
                ("Med", fmt_time(stats.mines_best_medium), WHITE),
                ("Exp", fmt_time(stats.mines_best_expert), WHITE),
            ],
            3 => vec![
                ("Best", stats.dr_best_score.to_string(), *accent),
                ("Level", stats.dr_best_level.to_string(), WHITE),
            ],
            4 => vec![
                ("Best", stats.block_blast_best_score.to_string(), *accent),
            ],
            5 => vec![
                ("Wins", stats.chess_wins.to_string(), *accent),
            ],
            6 => vec![
                ("Wins", stats.checkers_wins.to_string(), *accent),
            ],
            7 => vec![
                ("Wins", stats.pong_wins.to_string(), *accent),
                ("Best", stats.pong_best_score.to_string(), WHITE),
            ],
            8 => vec![
                ("Best", stats.breakout_best_score.to_string(), *accent),
                ("Level", stats.breakout_best_level.to_string(), WHITE),
            ],
            _ => vec![
                ("Best", stats.space_best_score.to_string(), *accent),
                ("Wave", stats.space_best_wave.to_string(), WHITE),
            ],
        };

        if compact {
            let col_w = (card_w - 24.0) * 0.5;
            for (j, (label, val, vc)) in items.iter().enumerate() {
                let lx = cx + 12.0 + (j % 2) as f32 * col_w;
                let ly = cy + 40.0 + (j / 2) as f32 * 18.0;
                draw_text(label, lx, ly, row_sz, TEXT_DIM);
                let vw = measure_text(val, None, row_sz as u16, 1.0).width;
                draw_text(val, lx + col_w - vw - 10.0, ly, row_sz, *vc);
            }
        } else {
            let rx = cx + 12.0;
            let rw = card_w - 24.0;
            let start_y = cy + 56.0;
            let step = if items.len() >= 4 { 26.0 } else { 30.0 };
            for (j, (label, val, vc)) in items.iter().enumerate() {
                let ry = start_y + j as f32 * step;
                draw_text(label, rx, ry, row_sz, TEXT_DIM);
                let vw = measure_text(val, None, row_sz as u16, 1.0).width;
                draw_text(val, rx + rw - vw, ry, row_sz, *vc);
                draw_line(
                    rx,
                    ry + 7.0,
                    rx + rw,
                    ry + 7.0,
                    1.0,
                    Color::new(1.0, 1.0, 1.0, 0.14),
                );
            }
        }
    }

    if draw_button(
        sw * 0.5 - 122.0,
        py + panel_h - 48.0,
        244.0,
        34.0,
        "Reset Statistics",
        Color::new(0.76, 0.22, 0.28, 0.82),
        Color::new(1.0, 0.80, 0.82, 0.86),
        WHITE,
    ) {
        *reset_confirm = true;
        sfx.play(Sfx::UiClick);
    }
    if gamepad::last_input_is_gamepad() {
        gamepad::draw_glyph_badge(
            sw * 0.5 - 140.0,
            py + panel_h - 31.0,
            10.5,
            resolved.confirm_glyph(),
            resolved.confirm_color(),
        );
    }
}

fn draw_profiles(
    store: &mut ProfileStore,
    mut avatar_rig: Option<&mut AvatarRig>,
    selected_part: &mut AvatarPart,
    editing_name: &mut bool,
    name_buffer: &mut String,
    export_status: &mut Option<(String, f32)>,
    sfx: &mut SoundBank,
    profile_panel: &mut usize,
    delete_confirm: &mut bool,
    glyph_style: GlyphStyle,
    detected_kind: Option<gamepad::ControllerKind>,
) {
    let sw = view_width();
    let sh = view_height();
    let t = get_time() as f32;
    let compact = sh < 650.0;
    let resolved = gamepad::ControllerKind::resolve(glyph_style, detected_kind);
    let show_gp = gamepad::last_input_is_gamepad();

    let outer_w = if compact { 768.0 } else { 1140.0 };
    let outer_h = if compact { 508.0 } else { 584.0 };
    let ox = (sw - outer_w) * 0.5;
    let oy = 56.0 + ((sh - 56.0) - outer_h) * 0.5;

    let gap = if compact { 12.0 } else { 18.0 };
    let left_w = if compact { 176.0 } else { 240.0 };
    let right_w = if compact { 300.0 } else { 440.0 };
    let mid_w = outer_w - left_w - right_w - gap * 2.0;

    // Gamepad controls for Profiles & Avatar:
    // LT/RT: switch panel (0 = Profiles, 1 = Name, 2 = Customization)
    // LB/RB: switch clothing/avatar part
    // X (alt): toggle tights | Y (top): random outfit | Select: export PNG
    if !*editing_name && !*delete_confirm {
        if gamepad::lt_pressed() {
            *profile_panel = if *profile_panel == 0 { 2 } else { *profile_panel - 1 };
            sfx.play(Sfx::Move);
        } else if gamepad::rt_pressed() {
            *profile_panel = (*profile_panel + 1) % 3;
            sfx.play(Sfx::Move);
        }

        // Front bumpers switch clothing/avatar part from any panel
        let parts = AvatarPart::ALL;
        let cur_p = parts.iter().position(|p| *p == *selected_part).unwrap_or(0);
        if gamepad::lb_pressed() {
            *selected_part = parts[if cur_p == 0 { parts.len() - 1 } else { cur_p - 1 }];
            sfx.play(Sfx::Move);
        } else if gamepad::rb_pressed() {
            *selected_part = parts[(cur_p + 1) % parts.len()];
            sfx.play(Sfx::Move);
        }

        // Panel-specific D-Pad / Stick / A controls
        let p_count = store.profiles.len();
        if *profile_panel == 0 {
            // Profiles panel: Up/Down chooses profile, A creates a new profile, B opens delete confirmation
            if p_count > 1 {
                if gamepad::up_pressed() {
                    let prev = if store.active_idx == 0 { p_count - 1 } else { store.active_idx - 1 };
                    store.select(prev);
                    *name_buffer = store.active().name.clone();
                    sfx.play(Sfx::Move);
                } else if gamepad::down_pressed() {
                    let next = (store.active_idx + 1) % p_count;
                    store.select(next);
                    *name_buffer = store.active().name.clone();
                    sfx.play(Sfx::Move);
                }
            }
            if gamepad::confirm_pressed() {
                store.create_profile();
                *name_buffer = store.active().name.clone();
                sfx.play(Sfx::UiClick);
            }
        } else if *profile_panel == 1 {
            // Name panel: A generates a random name
            if gamepad::confirm_pressed() {
                let mut rng = ui::Rng::from_time();
                let next_name = random_profile_name(&mut rng);
                store.active_mut().name = next_name.clone();
                *name_buffer = next_name;
                store.save();
                sfx.play(Sfx::UiClick);
            }
        }

        // Reassigned global shortcuts inside Profiles & Avatar
        if gamepad::alt_pressed() {
            let cur = store.active().avatar.without_tights;
            store.active_mut().avatar.without_tights = !cur;
            store.save();
            sfx.play(Sfx::UiClick);
        }
        if gamepad::select_pressed() {
            if let Some(rig) = avatar_rig.as_deref() {
                let saved = rig.export_png(&store.active().avatar, &store.active().name);
                *export_status = Some((format!("Saved {}", saved), 3.5));
            } else {
                *export_status = Some(("Avatar image not available".to_owned(), 3.0));
            }
            sfx.play(Sfx::UiClick);
        }
    }

    // --- Left panel: profile list ---
    draw_panel(
        ox,
        oy,
        left_w,
        outer_h,
        Color::new(0.05, 0.24, 0.44, 0.74),
        Color::new(0.84, 0.96, 1.0, 0.84),
    );
    if *profile_panel == 0 && show_gp {
        ui::draw_focus_ring(ox, oy, left_w, outer_h, AERO_LIME);
    }
    draw_centered_text("PROFILES", ox + left_w * 0.5, oy + 30.0, 20.0, WHITE);
    draw_line(ox + 12.0, oy + 42.0, ox + left_w - 12.0, oy + 42.0, 1.0, PANEL_BORDER);

    let mut list_y = oy + 54.0;
    let row_h = if compact { 36.0 } else { 42.0 };
    let max_visible = ((outer_h - 156.0) / (row_h + 8.0)).max(1.0) as usize;
    let count = store.profiles.len();
    for idx in 0..count.min(max_visible) {
        let active = idx == store.active_idx;
        let label = format!("{}. {}", idx + 1, store.profiles[idx].name);
        if draw_button(
            ox + 12.0,
            list_y,
            left_w - 24.0,
            row_h,
            &label,
            if active {
                Color::new(0.14, 0.56, 0.88, 0.90)
            } else {
                Color::new(0.06, 0.28, 0.48, 0.68)
            },
            if active { WHITE } else { PANEL_BORDER },
            WHITE,
        ) {
            store.select(idx);
            *name_buffer = store.active().name.clone();
            *editing_name = false;
            sfx.play(Sfx::UiClick);
        }
        list_y += row_h + 8.0;
    }

    if draw_button(
        ox + 12.0,
        oy + outer_h - 92.0,
        left_w - 24.0,
        34.0,
        "+ New Profile",
        Color::new(0.14, 0.64, 0.34, 0.86),
        Color::new(0.86, 1.0, 0.90, 0.90),
        WHITE,
    ) {
        store.create_profile();
        *name_buffer = store.active().name.clone();
        *editing_name = true;
        sfx.play(Sfx::UiClick);
    }
    if show_gp && *profile_panel == 0 {
        gamepad::draw_glyph_badge(ox + 28.0, oy + outer_h - 75.0, 8.5, resolved.confirm_glyph(), resolved.confirm_color());
    }

    let can_del = store.profiles.len() > 1;
    if draw_button(
        ox + 12.0,
        oy + outer_h - 48.0,
        left_w - 24.0,
        34.0,
        "Delete Profile",
        if can_del {
            Color::new(0.76, 0.22, 0.28, 0.84)
        } else {
            Color::new(0.22, 0.28, 0.36, 0.55)
        },
        PANEL_BORDER,
        if can_del { WHITE } else { TEXT_DIM },
    ) && can_del
    {
        *delete_confirm = true;
        *editing_name = false;
        sfx.play(Sfx::UiClick);
    }
    if show_gp && *profile_panel == 0 && can_del {
        gamepad::draw_glyph_badge(ox + 28.0, oy + outer_h - 31.0, 8.5, resolved.cancel_glyph(), resolved.cancel_color());
    }

    // --- Center panel: avatar preview + name editor ---
    let mid_x = ox + left_w + gap;
    draw_panel(
        mid_x,
        oy,
        mid_w,
        outer_h,
        Color::new(0.05, 0.24, 0.44, 0.74),
        Color::new(0.84, 0.96, 1.0, 0.84),
    );
    draw_centered_text("PREVIEW", mid_x + mid_w * 0.5, oy + 30.0, 20.0, WHITE);

    let av_pad = if compact { 12.0 } else { 20.0 };
    let av_w = mid_w - av_pad * 2.0;
    let av_h = outer_h - 146.0;
    let has_avatar = avatar_rig.is_some();
    draw_avatar_preview(
        avatar_rig.as_deref_mut(),
        &store.active().avatar,
        mid_x + av_pad,
        oy + 44.0,
        av_w,
        av_h,
        false,
        Some(*selected_part),
    );

    if !has_avatar {
        draw_centered_text(
            "Avatar image not available",
            mid_x + mid_w * 0.5,
            oy + 44.0 + av_h - 14.0,
            13.0,
            TEXT_DIM,
        );
    }

    // Editable name field + Random Name button
    let name_y = oy + outer_h - 86.0;
    if *profile_panel == 1 && show_gp {
        ui::draw_focus_ring(mid_x + av_pad - 6.0, name_y - 18.0, mid_w - av_pad * 2.0 + 12.0, 82.0, AERO_LIME);
    }
    draw_text("Profile name:", mid_x + av_pad, name_y, 15.0, TEXT_DIM);
    let rand_name_w = if compact { 92.0 } else { 118.0 };
    let inp_gap = 8.0;
    let inp_x = mid_x + av_pad;
    let inp_y = name_y + 10.0;
    let inp_w = mid_w - av_pad * 2.0 - rand_name_w - inp_gap;
    let inp_h = 36.0;
    let (mx, my) = view_mouse();
    let inp_hover = mx >= inp_x && mx <= inp_x + inp_w && my >= inp_y && my <= inp_y + inp_h;
    if is_mouse_button_pressed(MouseButton::Left) {
        if inp_hover {
            if !*editing_name {
                *name_buffer = store.active().name.clone();
                *editing_name = true;
                sfx.play(Sfx::UiClick);
            }
        } else if *editing_name {
            store.active_mut().name = sanitize_name(name_buffer);
            *name_buffer = store.active().name.clone();
            store.save();
            *editing_name = false;
        }
    }

    if *editing_name {
        while let Some(ch) = get_char_pressed() {
            if ch.is_ascii() && !ch.is_control() && ch != '=' && ch != '|' && name_buffer.len() < 18 {
                name_buffer.push(ch);
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            name_buffer.pop();
        }
        if is_key_pressed(KeyCode::Enter) {
            store.active_mut().name = sanitize_name(name_buffer);
            *name_buffer = store.active().name.clone();
            store.save();
            *editing_name = false;
            sfx.play(Sfx::UiClick);
        }
    }

    draw_rectangle(
        inp_x,
        inp_y,
        inp_w,
        inp_h,
        if *editing_name {
            Color::new(0.08, 0.36, 0.62, 0.92)
        } else {
            Color::new(0.04, 0.20, 0.36, 0.86)
        },
    );
    draw_rectangle_lines(
        inp_x,
        inp_y,
        inp_w,
        inp_h,
        if *editing_name { 2.2 } else { 1.4 },
        if *editing_name { AERO_LIME } else { PANEL_BORDER },
    );
    let shown_name = if *editing_name {
        if (t * 2.5).sin() > 0.0 {
            format!("{}|", name_buffer)
        } else {
            name_buffer.clone()
        }
    } else {
        store.active().name.clone()
    };
    draw_text(&shown_name, inp_x + 12.0, inp_y + 24.0, 19.0, WHITE);

    if draw_button(
        inp_x + inp_w + inp_gap,
        inp_y,
        rand_name_w,
        inp_h,
        if compact { "Rand Name" } else { "Random Name" },
        Color::new(0.16, 0.56, 0.84, 0.88),
        PANEL_BORDER,
        WHITE,
    ) {
        let mut rng = ui::Rng::from_time();
        let next_name = random_profile_name(&mut rng);
        store.active_mut().name = next_name.clone();
        *name_buffer = next_name;
        *editing_name = false;
        store.save();
        sfx.play(Sfx::UiClick);
    }

    if *editing_name {
        draw_centered_text("Editing name...", mid_x + mid_w * 0.5, inp_y + inp_h + 18.0, 13.0, AERO_LIME);
    }

    // --- Right panel: zone selector + palette + hex input ---
    let rx = mid_x + mid_w + gap;
    draw_panel(
        rx,
        oy,
        right_w,
        outer_h,
        Color::new(0.05, 0.24, 0.44, 0.74),
        Color::new(0.84, 0.96, 1.0, 0.84),
    );
    if *profile_panel == 2 && show_gp {
        ui::draw_focus_ring(rx, oy, right_w, outer_h, AERO_LIME);
    }
    draw_centered_text("AVATAR COLORS", rx + right_w * 0.5, oy + 30.0, 20.0, WHITE);
    draw_centered_text(
        selected_part.label(),
        rx + right_w * 0.5,
        oy + 48.0,
        14.0,
        ACCENT,
    );
    if show_gp {
        gamepad::draw_glyph_badge(rx + 28.0, oy + 42.0, 9.5, resolved.lb_glyph(), Color::new(0.18, 0.46, 0.78, 1.0));
        gamepad::draw_glyph_badge(rx + right_w - 28.0, oy + 42.0, 9.5, resolved.rb_glyph(), Color::new(0.18, 0.46, 0.78, 1.0));
    }

    // 2x4 icon-only zone buttons (8 parts)
    let pad_r = 14.0;
    let tab_gap = 6.0;
    let tab_w = (right_w - pad_r * 2.0 - tab_gap * 3.0) / 4.0;
    let tab_h = if compact { 30.0 } else { 36.0 };
    let tab_y = oy + 58.0;
    for (i, part) in AvatarPart::ALL.iter().enumerate() {
        let col_i = i % 4;
        let row_i = i / 4;
        let tx = rx + pad_r + col_i as f32 * (tab_w + tab_gap);
        let ty = tab_y + row_i as f32 * (tab_h + tab_gap);
        let active = *selected_part == *part;
        if draw_button(
            tx,
            ty,
            tab_w,
            tab_h,
            "",
            if active {
                Color::new(0.14, 0.56, 0.88, 0.94)
            } else {
                Color::new(0.06, 0.28, 0.48, 0.72)
            },
            if active { WHITE } else { PANEL_BORDER },
            WHITE,
        ) {
            *selected_part = *part;
            sfx.play(Sfx::UiClick);
        }
        draw_part_icon(
            *part,
            tx + tab_w * 0.5,
            ty + tab_h * 0.5,
            if compact { 10.0 } else { 12.0 },
            if active { WHITE } else { Color::new(0.84, 0.94, 1.0, 0.92) },
        );
    }

    // Preset/default colors only (custom HSV picker, hex input, and tint slider removed)
    let mut ov = store.active().avatar.get(*selected_part);
    let pal_y = tab_y + tab_h * 2.0 + tab_gap + if compact { 18.0 } else { 22.0 };
    draw_text(
        &format!("Preset Colors ({})", selected_part.label()),
        rx + pad_r,
        pal_y,
        15.0,
        TEXT_MAIN,
    );

    let cols = 6usize;
    let total_presets = BIG_PALETTE.len();
    let rows = (total_presets + cols - 1) / cols;
    let sw_gap = if compact { 6.0 } else { 8.0 };
    let grid_y = pal_y + 12.0;
    let grid_w = right_w - pad_r * 2.0;
    let max_grid_h = if compact { 196.0 } else { 260.0 };
    let cell_w = (grid_w - sw_gap * (cols as f32 - 1.0)) / cols as f32;
    let cell_h = ((max_grid_h - sw_gap * (rows as f32 - 1.0)) / rows as f32).min(if compact { 32.0 } else { 38.0 });

    let mut changed = false;
    // Find closest matching preset swatch to highlight currently active color
    let mut best_idx = 0usize;
    let mut best_dist = f32::MAX;
    for (i, &(pr, pg, pb)) in BIG_PALETTE.iter().enumerate() {
        let dr = ov.r - pr as f32 / 255.0;
        let dg = ov.g - pg as f32 / 255.0;
        let db = ov.b - pb as f32 / 255.0;
        let d = dr * dr + dg * dg + db * db;
        if d < best_dist {
            best_dist = d;
            best_idx = i;
        }
    }

    // Gamepad color grid navigation when Customization panel (2) is active
    if *profile_panel == 2 && !*editing_name {
        let mut gp_delta: i32 = 0;
        if gamepad::left_pressed() {
            gp_delta = -1;
        } else if gamepad::right_pressed() {
            gp_delta = 1;
        } else if gamepad::up_pressed() {
            gp_delta = -(cols as i32);
        } else if gamepad::down_pressed() {
            gp_delta = cols as i32;
        }
        if gp_delta != 0 {
            let next_i = (best_idx as i32 + gp_delta).rem_euclid(total_presets as i32) as usize;
            let (pr, pg, pb) = BIG_PALETTE[next_i];
            ov.r = pr as f32 / 255.0;
            ov.g = pg as f32 / 255.0;
            ov.b = pb as f32 / 255.0;
            ov.a = 0.74;
            best_idx = next_i;
            best_dist = 0.0;
            changed = true;
            sfx.play(Sfx::Move);
        }
        if gamepad::confirm_pressed() {
            let (pr, pg, pb) = BIG_PALETTE[best_idx];
            ov.r = pr as f32 / 255.0;
            ov.g = pg as f32 / 255.0;
            ov.b = pb as f32 / 255.0;
            ov.a = 0.74;
            best_dist = 0.0;
            changed = true;
            sfx.play(Sfx::UiClick);
        }
    }

    for (i, &(pr, pg, pb)) in BIG_PALETTE.iter().enumerate() {
        let col_i = i % cols;
        let row_i = i / cols;
        let sx = rx + pad_r + col_i as f32 * (cell_w + sw_gap);
        let sy = grid_y + row_i as f32 * (cell_h + sw_gap);
        let col = Color::new(pr as f32 / 255.0, pg as f32 / 255.0, pb as f32 / 255.0, 1.0);
        let hovered = !show_gp && mx >= sx && mx <= sx + cell_w && my >= sy && my <= sy + cell_h;
        let is_selected = i == best_idx && best_dist < 0.02;

        draw_rectangle(sx, sy, cell_w, cell_h, col);
        draw_rectangle(sx, sy, cell_w, cell_h * 0.36, Color::new(1.0, 1.0, 1.0, 0.24));
        if is_selected {
            draw_rectangle_lines(sx - 2.0, sy - 2.0, cell_w + 4.0, cell_h + 4.0, 2.6, AERO_LIME);
        } else if hovered {
            draw_rectangle_lines(sx - 1.0, sy - 1.0, cell_w + 2.0, cell_h + 2.0, 2.0, WHITE);
        } else {
            draw_rectangle_lines(sx, sy, cell_w, cell_h, 1.2, PANEL_BORDER);
        }

        if hovered && is_mouse_button_pressed(MouseButton::Left) {
            ov.r = pr as f32 / 255.0;
            ov.g = pg as f32 / 255.0;
            ov.b = pb as f32 / 255.0;
            ov.a = 0.74;
            changed = true;
            sfx.play(Sfx::UiClick);
        }
    }

    // Selected color preview chip below the preset grid
    let prev_y = grid_y + rows as f32 * (cell_h + sw_gap) + 8.0;
    let cur_col = Color::new(ov.r, ov.g, ov.b, 1.0);
    draw_rectangle(rx + pad_r, prev_y, 38.0, 26.0, cur_col);
    draw_rectangle(rx + pad_r, prev_y, 38.0, 10.0, Color::new(1.0, 1.0, 1.0, 0.22));
    draw_rectangle_lines(rx + pad_r, prev_y, 38.0, 26.0, 1.4, PANEL_BORDER);
    draw_text(
        &format!("Selected: {} ({}/{})", selected_part.label(), best_idx + 1, total_presets),
        rx + pad_r + 48.0,
        prev_y + 18.0,
        14.0,
        TEXT_MAIN,
    );

    if changed {
        *store.active_mut().avatar.get_mut(*selected_part) = ov;
        store.save();
    }

    // Bottom action buttons
    // Tights: X (alt) | Export PNG: Select
    let btn_h = if compact { 34.0 } else { 38.0 };
    let btn_gap = 10.0;
    let half_w = (right_w - pad_r * 2.0 - btn_gap) * 0.5;
    let bot_row_y = oy + outer_h - if compact { 46.0 } else { 54.0 };
    let tights_btn_y = bot_row_y - btn_h - btn_gap;
    let no_tights = store.active().avatar.without_tights;
    if draw_button(
        rx + pad_r,
        tights_btn_y,
        right_w - pad_r * 2.0,
        btn_h,
        if no_tights { "Tights: OFF" } else { "Tights: ON" },
        if no_tights {
            Color::new(0.62, 0.34, 0.14, 0.86)
        } else {
            Color::new(0.10, 0.44, 0.68, 0.84)
        },
        if no_tights { Color::new(1.0, 0.84, 0.60, 0.90) } else { PANEL_BORDER },
        WHITE,
    ) {
        store.active_mut().avatar.without_tights = !no_tights;
        store.save();
        sfx.play(Sfx::UiClick);
    }
    if show_gp {
        gamepad::draw_glyph_badge(
            rx + pad_r + 24.0,
            tights_btn_y + btn_h * 0.5,
            9.5,
            resolved.alt_glyph(),
            Color::new(0.18, 0.52, 0.88, 1.0),
        );
    }

    if let Some((msg, _)) = export_status.as_ref() {
        draw_centered_text(msg, rx + right_w * 0.5, tights_btn_y - 10.0, 13.0, AERO_LIME);
    }

    if draw_button(
        rx + pad_r,
        bot_row_y,
        half_w,
        btn_h,
        "Export PNG",
        Color::new(0.14, 0.64, 0.38, 0.90),
        Color::new(0.86, 1.0, 0.90, 0.90),
        WHITE,
    ) {
        if let Some(rig) = avatar_rig.as_deref() {
            let saved = rig.export_png(&store.active().avatar, &store.active().name);
            *export_status = Some((format!("Saved {}", saved), 3.5));
        } else {
            *export_status = Some(("Avatar image not available".to_owned(), 3.0));
        }
        sfx.play(Sfx::UiClick);
    }
    if show_gp {
        gamepad::draw_glyph_badge(
            rx + pad_r + 18.0,
            bot_row_y + btn_h * 0.5,
            8.5,
            resolved.select_glyph(),
            Color::new(0.24, 0.42, 0.62, 1.0),
        );
    }

    if draw_button(
        rx + pad_r + half_w + btn_gap,
        bot_row_y,
        half_w,
        btn_h,
        "Export art png",
        Color::new(0.22, 0.48, 0.82, 0.90),
        Color::new(0.86, 0.96, 1.0, 0.90),
        WHITE,
    ) {
        if let Some(rig) = avatar_rig.as_deref() {
            let saved = rig.export_art_png(&store.active().avatar, &store.active().name);
            *export_status = Some((format!("Saved {}", saved), 3.5));
        } else {
            *export_status = Some(("Avatar image not available".to_owned(), 3.0));
        }
        sfx.play(Sfx::UiClick);
    }

    // Bottom glyph strip when using a gamepad
    if show_gp {
        let gy = sh - 18.0;
        let gx0 = sw * 0.5 - 245.0;
        gamepad::draw_glyph_badge(gx0 + 18.0, gy, 9.0, resolved.lt_glyph(), Color::new(0.18, 0.46, 0.78, 1.0));
        gamepad::draw_glyph_badge(gx0 + 48.0, gy, 9.0, resolved.rt_glyph(), Color::new(0.18, 0.46, 0.78, 1.0));
        draw_text("Panel", gx0 + 70.0, gy + 4.0, 14.0, TEXT_MAIN);

        gamepad::draw_glyph_badge(gx0 + 148.0, gy, 9.0, resolved.lb_glyph(), Color::new(0.18, 0.46, 0.78, 1.0));
        gamepad::draw_glyph_badge(gx0 + 178.0, gy, 9.0, resolved.rb_glyph(), Color::new(0.18, 0.46, 0.78, 1.0));
        draw_text("Part", gx0 + 200.0, gy + 4.0, 14.0, TEXT_MAIN);

        draw_text("R-Stick: Hue/Tone", gx0 + 264.0, gy + 4.0, 14.0, AERO_LIME);

        gamepad::draw_glyph_badge(gx0 + 422.0, gy, 9.0, resolved.cancel_glyph(), resolved.cancel_color());
        draw_text("Back", gx0 + 444.0, gy + 4.0, 14.0, TEXT_MAIN);
    }
}

fn random_profile_name(rng: &mut ui::Rng) -> String {
    const ADJ: &[&str] = &[
        "Aero", "Sky", "Aqua", "Nova", "Cloud", "Mint", "Azure", "Solar", "Luna", "Echo",
        "Pixel", "Wave", "Star", "Frost", "Bright", "Cobalt", "Glass", "Breeze", "Neon", "Prism",
    ];
    const NOUN: &[&str] = &[
        "Fox", "Ace", "Kite", "Spark", "Pulse", "Runner", "Pilot", "Drift", "Hawk", "Comet",
        "Wave", "Gem", "Leaf", "Dash", "Orb", "Ray", "Lynx", "Byte", "Finn", "Aura",
    ];
    let a = ADJ[rng.gen_range(ADJ.len())];
    let n = NOUN[rng.gen_range(NOUN.len())];
    format!("{}{}", a, n)
}

fn draw_in_game_glyph_bar(
    screen: Screen,
    glyph_style: GlyphStyle,
    detected_kind: Option<gamepad::ControllerKind>,
) {
    let sw = view_width();
    let sh = view_height();
    let resolved = gamepad::ControllerKind::resolve(glyph_style, detected_kind);

    let items: &[(&str, &str)] = match screen {
        Screen::Minesweeper => &[
            ("Move", "Stick/D-Pad"),
            ("Mine", resolved.confirm_glyph()),
            ("Flag", resolved.cancel_glyph()),
            ("Size", resolved.lb_glyph()),
            ("Pause", resolved.pause_glyph()),
        ],
        Screen::BlockBlast => &[
            ("Select/Place", resolved.confirm_glyph()),
            ("Tray", resolved.cancel_glyph()),
            ("Move", "Stick/D-Pad"),
            ("Pause", resolved.pause_glyph()),
        ],
        Screen::Chess | Screen::Checkers => &[
            ("Move", "Stick/D-Pad"),
            ("Select", resolved.confirm_glyph()),
            ("Cancel", resolved.cancel_glyph()),
            ("Pause", resolved.pause_glyph()),
        ],
        Screen::Solitaire => &[
            ("Select/Drop", resolved.confirm_glyph()),
            ("Cancel", resolved.cancel_glyph()),
            ("Draw", resolved.alt_glyph()),
            ("Pause", resolved.pause_glyph()),
        ],
        Screen::Tetris | Screen::DrCapsule => &[
            ("Move", "Stick/D-Pad"),
            ("Rotate", resolved.confirm_glyph()),
            ("Drop", resolved.cancel_glyph()),
            ("Pause", resolved.pause_glyph()),
        ],
        Screen::Pong | Screen::Breakout => &[
            ("Move", "Stick/D-Pad"),
            ("Launch", resolved.confirm_glyph()),
            ("Pause", resolved.pause_glyph()),
        ],
        Screen::SpaceInvaders => &[
            ("Move", "Stick/D-Pad"),
            ("Fire", resolved.confirm_glyph()),
            ("Pause", resolved.pause_glyph()),
        ],
        _ => return,
    };

    let item_w = 132.0;
    let bar_w = (items.len() as f32 * item_w + 24.0).min(sw - 32.0);
    let bar_h = 30.0;
    let bx = (sw - bar_w) * 0.5;
    let by = sh - bar_h - 6.0;
    draw_rectangle(bx, by, bar_w, bar_h, Color::new(0.03, 0.14, 0.28, 0.72));
    draw_rectangle_lines(bx, by, bar_w, bar_h, 1.2, Color::new(0.76, 0.92, 1.0, 0.55));

    let step = (bar_w - 20.0) / items.len() as f32;
    for (i, (label, badge)) in items.iter().enumerate() {
        let cx = bx + 10.0 + i as f32 * step;
        let cy = by + bar_h * 0.5;
        let col = if *badge == resolved.confirm_glyph() {
            resolved.confirm_color()
        } else if *badge == resolved.cancel_glyph() {
            resolved.cancel_color()
        } else {
            Color::new(0.18, 0.46, 0.78, 1.0)
        };
        if badge.len() <= 6 {
            gamepad::draw_glyph_badge(cx + 22.0, cy, 9.0, badge, col);
            draw_text(label, cx + 48.0, cy + 4.5, 13.0, TEXT_MAIN);
        } else {
            draw_text(&format!("{}: {}", badge, label), cx + 4.0, cy + 4.5, 12.0, TEXT_MAIN);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_game_setup_modal(
    target: Screen,
    launch_target: &mut Option<Screen>,
    screen: &mut Screen,
    tetris: &mut TetrisGame,
    dr_capsule: &mut DrCapsuleGame,
    minesweeper: &mut MinesweeperGame,
    chess: &mut ChessGame,
    checkers: &mut CheckersGame,
    pong: &mut PongGame,
    sfx: &mut SoundBank,
    glyph_style: GlyphStyle,
    detected_kind: Option<gamepad::ControllerKind>,
) {
    let sw = view_width();
    let sh = view_height();
    let resolved = gamepad::ControllerKind::resolve(glyph_style, detected_kind);
    let using_gp = gamepad::last_input_is_gamepad()
        || !matches!(glyph_style, GlyphStyle::Auto | GlyphStyle::Keyboard);

    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.10, 0.22, 0.66));

    let mw = (sw - 48.0).min(640.0);
    let mh = (sh - 64.0).min(430.0);
    let mx = (sw - mw) * 0.5;
    let my = (sh - mh) * 0.5;

    draw_panel(
        mx,
        my,
        mw,
        mh,
        Color::new(0.06, 0.26, 0.48, 0.92),
        Color::new(0.86, 0.96, 1.0, 0.92),
    );
    draw_rectangle(mx + 2.0, my + 2.0, mw - 4.0, 56.0, Color::new(0.10, 0.46, 0.78, 0.72));
    draw_rectangle(mx + 2.0, my + 2.0, mw - 4.0, 24.0, Color::new(1.0, 1.0, 1.0, 0.22));

    let (title, summary, gp_controls) = match target {
        Screen::Tetris => (
            "TETRIS",
            "Stack falling tetrominoes to clear complete rows and level up.",
            format!("Move: D-Pad/Stick  |  Rotate: {}  |  Drop: {}  |  Pause: {}", resolved.confirm_glyph(), resolved.cancel_glyph(), resolved.pause_glyph()),
        ),
        Screen::Solitaire => (
            "SOLITAIRE",
            "Build 4 foundation piles by suit from Ace to King in alternating stacks.",
            format!("Move: D-Pad/Stick  |  Pick/Drop: {}  |  Cancel: {}  |  Draw: {}", resolved.confirm_glyph(), resolved.cancel_glyph(), resolved.alt_glyph()),
        ),
        Screen::Minesweeper => (
            "MINESWEEPER",
            "Reveal every safe tile without detonating a mine using number clues.",
            format!("Move: D-Pad/Stick  |  Mine: {}  |  Flag: {}  |  Size: {}/{}", resolved.confirm_glyph(), resolved.cancel_glyph(), resolved.lb_glyph(), resolved.rb_glyph()),
        ),
        Screen::DrCapsule => (
            "DR. VIRUS",
            "Match 4 pills or viruses of the same color to clear the bottle.",
            format!("Move: D-Pad/Stick  |  Rotate: {}  |  Drop: {}  |  Pause: {}", resolved.confirm_glyph(), resolved.cancel_glyph(), resolved.pause_glyph()),
        ),
        Screen::BlockBlast => (
            "BLOCK BLAST",
            "Place 3 shapes on the 8x8 board to clear full rows and columns.",
            format!("Stick: Choose piece  |  {}: Pick / Place  |  {}: Back to tray", resolved.confirm_glyph(), resolved.cancel_glyph()),
        ),
        Screen::Chess => (
            "CHESS",
            "Outsmart your opponent or AI and checkmate the enemy King.",
            format!("Move: D-Pad/Stick  |  Select/Move: {}  |  Cancel: {}", resolved.confirm_glyph(), resolved.cancel_glyph()),
        ),
        Screen::Checkers => (
            "CHECKERS",
            "Jump diagonally to capture enemy pieces and crown your Kings.",
            format!("Move: D-Pad/Stick  |  Select/Move: {}  |  Cancel: {}", resolved.confirm_glyph(), resolved.cancel_glyph()),
        ),
        Screen::Pong => (
            "PONG",
            "Deflect the ball past your opponent's paddle in a classic arcade duel.",
            format!("Move Paddle: D-Pad/Stick  |  Launch: {}  |  Pause: {}", resolved.confirm_glyph(), resolved.pause_glyph()),
        ),
        Screen::Breakout => (
            "BREAKOUT",
            "Bounce the ball with your paddle to smash every brick on screen.",
            format!("Move Paddle: D-Pad/Stick  |  Launch: {}  |  Pause: {}", resolved.confirm_glyph(), resolved.pause_glyph()),
        ),
        Screen::SpaceInvaders => (
            "SPACE INVADERS",
            "Defend Earth by blasting incoming alien waves from behind your shields.",
            format!("Move: D-Pad/Stick  |  Fire: {}  |  Pause: {}", resolved.confirm_glyph(), resolved.pause_glyph()),
        ),
        _ => ("GAME", "", String::new()),
    };

    draw_centered_text(title, mx + mw * 0.5, my + 39.0, 28.0, WHITE);

    // Game explanation
    draw_text("HOW TO PLAY", mx + 28.0, my + 86.0, 14.0, AERO_LIME);
    draw_text(summary, mx + 28.0, my + 110.0, 16.0, TEXT_MAIN);

    // Configurable options per game
    let opt_y = my + 166.0;
    match target {
        Screen::Tetris | Screen::DrCapsule => {
            draw_text("INSTANT DROP (HARD DROP)", mx + 28.0, opt_y, 14.0, AERO_LIME);
            let enabled = if target == Screen::Tetris {
                tetris.hard_drop_enabled()
            } else {
                dr_capsule.hard_drop_enabled()
            };
            if gamepad::lb_pressed() || gamepad::rb_pressed() || gamepad::left_pressed() || gamepad::right_pressed() {
                if target == Screen::Tetris {
                    tetris.set_hard_drop_enabled(!enabled);
                } else {
                    dr_capsule.set_hard_drop_enabled(!enabled);
                }
                sfx.play(Sfx::Move);
            }
            let bw = (mw - 56.0 - 16.0) * 0.5;
            if draw_button(
                mx + 28.0,
                opt_y + 14.0,
                bw,
                38.0,
                "ON",
                if enabled { Color::new(0.14, 0.58, 0.38, 0.94) } else { Color::new(0.06, 0.24, 0.42, 0.78) },
                if enabled { AERO_LIME } else { PANEL_BORDER },
                WHITE,
            ) {
                if target == Screen::Tetris {
                    tetris.set_hard_drop_enabled(true);
                } else {
                    dr_capsule.set_hard_drop_enabled(true);
                }
                sfx.play(Sfx::UiClick);
            }
            if draw_button(
                mx + 28.0 + bw + 16.0,
                opt_y + 14.0,
                bw,
                38.0,
                "OFF",
                if !enabled { Color::new(0.76, 0.22, 0.28, 0.90) } else { Color::new(0.06, 0.24, 0.42, 0.78) },
                if !enabled { Color::new(1.0, 0.80, 0.82, 0.90) } else { PANEL_BORDER },
                WHITE,
            ) {
                if target == Screen::Tetris {
                    tetris.set_hard_drop_enabled(false);
                } else {
                    dr_capsule.set_hard_drop_enabled(false);
                }
                sfx.play(Sfx::UiClick);
            }
        }
        Screen::Minesweeper => {
            draw_text("DIFFICULTY / BOARD SIZE", mx + 28.0, opt_y, 14.0, AERO_LIME);
            let cur = minesweeper.diff_idx();
            if gamepad::lb_pressed() || gamepad::left_pressed() {
                minesweeper.set_diff_idx(if cur == 0 { 3 } else { cur - 1 });
                sfx.play(Sfx::Move);
            } else if gamepad::rb_pressed() || gamepad::right_pressed() {
                minesweeper.set_diff_idx((cur + 1) % 4);
                sfx.play(Sfx::Move);
            }
            let labels = ["Easy", "Medium", "Expert", "Custom"];
            let bw = (mw - 56.0 - 30.0) / 4.0;
            for (i, lbl) in labels.iter().enumerate() {
                let active = minesweeper.diff_idx() == i;
                if draw_button(
                    mx + 28.0 + i as f32 * (bw + 10.0),
                    opt_y + 14.0,
                    bw,
                    36.0,
                    lbl,
                    if active { Color::new(0.14, 0.58, 0.88, 0.94) } else { Color::new(0.06, 0.24, 0.42, 0.78) },
                    if active { AERO_LIME } else { PANEL_BORDER },
                    WHITE,
                ) {
                    minesweeper.set_diff_idx(i);
                    sfx.play(Sfx::UiClick);
                }
            }
            if minesweeper.diff_idx() == 3 {
                let cw = (mw - 56.0 - 20.0) / 3.0;
                let ry = opt_y + 66.0;
                let rows_cfg = [
                    ("Width", minesweeper.custom_cols(), 0usize),
                    ("Height", minesweeper.custom_rows(), 1usize),
                    ("Mines", minesweeper.custom_mines(), 2usize),
                ];
                for (i, (label, val, id)) in rows_cfg.iter().enumerate() {
                    let cx = mx + 28.0 + i as f32 * (cw + 10.0);
                    draw_centered_text(
                        &format!("{}: {}", label, val),
                        cx + cw * 0.5,
                        ry + 12.0,
                        14.0,
                        TEXT_MAIN,
                    );
                    if draw_button(cx + 8.0, ry + 20.0, cw * 0.40, 28.0, "-", Color::new(0.06, 0.24, 0.42, 0.78), PANEL_BORDER, TEXT_MAIN) {
                        match id {
                            0 => minesweeper.set_custom_cols(minesweeper.custom_cols().saturating_sub(1)),
                            1 => minesweeper.set_custom_rows(minesweeper.custom_rows().saturating_sub(1)),
                            _ => minesweeper.set_custom_mines(minesweeper.custom_mines().saturating_sub(1)),
                        }
                        minesweeper.reset();
                        sfx.play(Sfx::UiClick);
                    }
                    if draw_button(cx + cw - cw * 0.40 - 8.0, ry + 20.0, cw * 0.40, 28.0, "+", Color::new(0.06, 0.24, 0.42, 0.78), PANEL_BORDER, TEXT_MAIN) {
                        match id {
                            0 => minesweeper.set_custom_cols(minesweeper.custom_cols() + 1),
                            1 => minesweeper.set_custom_rows(minesweeper.custom_rows() + 1),
                            _ => minesweeper.set_custom_mines(minesweeper.custom_mines() + 1),
                        }
                        minesweeper.reset();
                        sfx.play(Sfx::UiClick);
                    }
                }
            }
        }
        Screen::Chess | Screen::Checkers | Screen::Pong => {
            draw_text("MODE", mx + 28.0, opt_y, 14.0, AERO_LIME);
            let is_2p = match target {
                Screen::Chess => chess.two_player(),
                Screen::Checkers => checkers.two_player(),
                Screen::Pong => pong.two_player(),
                _ => false,
            };
            if gamepad::lb_pressed() || gamepad::rb_pressed() || gamepad::left_pressed() || gamepad::right_pressed() {
                match target {
                    Screen::Chess => chess.set_two_player(!is_2p),
                    Screen::Checkers => checkers.set_two_player(!is_2p),
                    Screen::Pong => pong.set_two_player(!is_2p),
                    _ => {}
                }
                sfx.play(Sfx::Move);
            }
            let bw = (mw - 56.0 - 16.0) * 0.5;
            if draw_button(
                mx + 28.0,
                opt_y + 14.0,
                bw,
                38.0,
                "1 Player vs AI",
                if !is_2p { Color::new(0.14, 0.58, 0.88, 0.94) } else { Color::new(0.06, 0.24, 0.42, 0.78) },
                if !is_2p { AERO_LIME } else { PANEL_BORDER },
                WHITE,
            ) {
                match target {
                    Screen::Chess => chess.set_two_player(false),
                    Screen::Checkers => checkers.set_two_player(false),
                    Screen::Pong => pong.set_two_player(false),
                    _ => {}
                }
                sfx.play(Sfx::UiClick);
            }
            if draw_button(
                mx + 28.0 + bw + 16.0,
                opt_y + 14.0,
                bw,
                38.0,
                "2 Players (Local)",
                if is_2p { Color::new(0.14, 0.58, 0.88, 0.94) } else { Color::new(0.06, 0.24, 0.42, 0.78) },
                if is_2p { AERO_LIME } else { PANEL_BORDER },
                WHITE,
            ) {
                match target {
                    Screen::Chess => chess.set_two_player(true),
                    Screen::Checkers => checkers.set_two_player(true),
                    Screen::Pong => pong.set_two_player(true),
                    _ => {}
                }
                sfx.play(Sfx::UiClick);
            }
        }
        _ => {
            draw_centered_text(
                "Standard mode ready.",
                mx + mw * 0.5,
                opt_y + 34.0,
                16.0,
                TEXT_DIM,
            );
        }
    }

    // Start & Back buttons
    let btn_y = my + mh - 66.0;
    let bw = (mw - 72.0) * 0.5;
    if draw_button(
        mx + 28.0,
        btn_y,
        bw,
        44.0,
        "Back",
        Color::new(0.14, 0.30, 0.48, 0.88),
        PANEL_BORDER,
        WHITE,
    ) {
        *launch_target = None;
        sfx.play(Sfx::UiClick);
    }
    if draw_button(
        mx + 44.0 + bw,
        btn_y,
        bw,
        44.0,
        "Start Game",
        Color::new(0.14, 0.68, 0.36, 0.94),
        AERO_LIME,
        WHITE,
    ) || gamepad::confirm_pressed()
        || is_key_pressed(KeyCode::Enter)
    {
        *screen = target;
        *launch_target = None;
        sfx.play(Sfx::UiClick);
    }

    if using_gp {
        gamepad::draw_glyph_badge(mx + 48.0, btn_y + 22.0, 10.0, resolved.cancel_glyph(), resolved.cancel_color());
        gamepad::draw_glyph_badge(mx + 64.0 + bw, btn_y + 22.0, 10.0, resolved.confirm_glyph(), resolved.confirm_color());
    }
}

fn draw_confirm_modal(
    open: &mut bool,
    title: &str,
    message: &str,
    confirm_label: &str,
    sfx: &mut SoundBank,
    glyph_style: GlyphStyle,
    detected_kind: Option<gamepad::ControllerKind>,
) -> bool {
    let sw = view_width();
    let sh = view_height();
    let resolved = gamepad::ControllerKind::resolve(glyph_style, detected_kind);

    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.10, 0.22, 0.66));

    let mw = 460.0;
    let mh = 216.0;
    let mx = (sw - mw) * 0.5;
    let my = (sh - mh) * 0.5;

    draw_panel(
        mx,
        my,
        mw,
        mh,
        Color::new(0.06, 0.24, 0.44, 0.94),
        Color::new(1.0, 0.80, 0.82, 0.92),
    );
    draw_centered_text(title, mx + mw * 0.5, my + 44.0, 24.0, WHITE);
    draw_centered_text(message, mx + mw * 0.5, my + 86.0, 16.0, TEXT_MAIN);
    draw_centered_text("This action cannot be undone.", mx + mw * 0.5, my + 112.0, 14.0, TEXT_DIM);

    let btn_y = my + mh - 62.0;
    let bw = 180.0;
    if draw_button(
        mx + 34.0,
        btn_y,
        bw,
        40.0,
        "No, Cancel",
        Color::new(0.14, 0.34, 0.56, 0.90),
        PANEL_BORDER,
        WHITE,
    ) {
        *open = false;
        sfx.play(Sfx::UiClick);
    }

    let confirmed = draw_button(
        mx + mw - 34.0 - bw,
        btn_y,
        bw,
        40.0,
        confirm_label,
        Color::new(0.80, 0.20, 0.26, 0.94),
        Color::new(1.0, 0.82, 0.84, 0.94),
        WHITE,
    ) || gamepad::confirm_pressed()
        || is_key_pressed(KeyCode::Enter);

    if gamepad::last_input_is_gamepad() {
        gamepad::draw_glyph_badge(mx + 56.0, btn_y + 20.0, 9.5, resolved.cancel_glyph(), resolved.cancel_color());
        gamepad::draw_glyph_badge(mx + mw - bw - 12.0, btn_y + 20.0, 9.5, resolved.confirm_glyph(), resolved.confirm_color());
    }

    if confirmed {
        *open = false;
        sfx.play(Sfx::UiClick);
    }
    confirmed
}

fn draw_pause_modal(
    pause_open: &mut bool,
    options_open: &mut bool,
    screen: &mut Screen,
    sfx: &mut SoundBank,
    pause_focus: &mut usize,
) -> bool {
    let sw = view_width();
    let sh = view_height();

    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.10, 0.22, 0.58));

    let mw = 360.0;
    let mh = 334.0;
    let mx = (sw - mw) * 0.5;
    let my = (sh - mh) * 0.5;

    draw_panel(
        mx,
        my,
        mw,
        mh,
        Color::new(0.06, 0.28, 0.50, 0.88),
        Color::new(0.86, 0.96, 1.0, 0.90),
    );
    draw_rectangle(mx + 2.0, my + 2.0, mw - 4.0, 52.0, Color::new(0.10, 0.46, 0.78, 0.68));
    draw_rectangle(mx + 2.0, my + 2.0, mw - 4.0, 24.0, Color::new(1.0, 1.0, 1.0, 0.20));
    draw_centered_text("PAUSED", mx + mw * 0.5, my + 37.0, 28.0, WHITE);
    draw_line(mx + 20.0, my + 54.0, mx + mw - 20.0, my + 54.0, 1.5, PANEL_BORDER);

    if gamepad::up_pressed() || is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
        *pause_focus = if *pause_focus == 0 { 3 } else { *pause_focus - 1 };
        sfx.play(Sfx::Move);
    } else if gamepad::down_pressed() || is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
        *pause_focus = (*pause_focus + 1) % 4;
        sfx.play(Sfx::Move);
    }
    let confirm = gamepad::confirm_pressed() || is_key_pressed(KeyCode::Enter);

    let bx = mx + 44.0;
    let bw = mw - 88.0;
    let bh = 44.0;

    if *pause_focus == 0 {
        ui::draw_focus_ring(bx, my + 78.0, bw, bh, AERO_LIME);
    }
    if draw_button(
        bx,
        my + 78.0,
        bw,
        bh,
        "Resume",
        Color::new(0.14, 0.64, 0.36, 0.88),
        Color::new(0.86, 1.0, 0.90, 0.90),
        WHITE,
    ) || (confirm && *pause_focus == 0)
    {
        *pause_open = false;
        sfx.play(Sfx::UiClick);
    }

    let mut restart_requested = false;
    if *pause_focus == 1 {
        ui::draw_focus_ring(bx, my + 136.0, bw, bh, Color::new(1.0, 0.78, 0.24, 1.0));
    }
    if draw_button(
        bx,
        my + 136.0,
        bw,
        bh,
        "Restart",
        Color::new(0.76, 0.48, 0.12, 0.88),
        Color::new(1.0, 0.92, 0.70, 0.90),
        WHITE,
    ) || (confirm && *pause_focus == 1)
    {
        restart_requested = true;
        *pause_open = false;
        *options_open = false;
        sfx.play(Sfx::UiClick);
    }

    if *pause_focus == 2 {
        ui::draw_focus_ring(bx, my + 194.0, bw, bh, ACCENT);
    }
    if draw_button(
        bx,
        my + 194.0,
        bw,
        bh,
        "Options",
        Color::new(0.10, 0.46, 0.76, 0.86),
        PANEL_BORDER,
        WHITE,
    ) || (confirm && *pause_focus == 2)
    {
        *options_open = true;
        sfx.play(Sfx::UiClick);
    }

    if *pause_focus == 3 {
        ui::draw_focus_ring(bx, my + 252.0, bw, bh, Color::new(1.0, 0.56, 0.56, 1.0));
    }
    if draw_button(
        bx,
        my + 252.0,
        bw,
        bh,
        "Back to Menu",
        Color::new(0.68, 0.22, 0.28, 0.84),
        PANEL_BORDER,
        WHITE,
    ) || (confirm && *pause_focus == 3)
    {
        *pause_open = false;
        *options_open = false;
        *screen = Screen::GameSelect;
        sfx.play(Sfx::UiClick);
    }

    restart_requested
}

fn draw_gamejolt(
    gj: &mut gamejolt::GjClient,
    user_buf: &mut String,
    token_buf: &mut String,
    focus_field: &mut usize, // 0 = none, 1 = username, 2 = token
    sfx: &mut SoundBank,
) {
    let sw = view_width();
    let sh = view_height();
    let compact = sh < 650.0;
    let pw = if compact { 680.0 } else { 780.0 };
    let ph = if compact { 460.0 } else { 520.0 };
    let px = (sw - pw) * 0.5;
    let py = 64.0 + ((sh - 64.0) - ph) * 0.5;

    // Text input for Username (1) or Game Token (2) when on Account tab
    if gj.active_tab == 0 && !gj.logged_in && *focus_field > 0 {
        {
            let buf: &mut String = if *focus_field == 1 {
                &mut *user_buf
            } else {
                &mut *token_buf
            };
            while let Some(ch) = get_char_pressed() {
                if !ch.is_control() && buf.len() < 48 {
                    buf.push(ch);
                }
            }
            if is_key_pressed(KeyCode::Backspace) {
                buf.pop();
            }
        }
        if is_key_pressed(KeyCode::Tab) {
            *focus_field = if *focus_field == 1 { 2 } else { 1 };
        }
        if is_key_pressed(KeyCode::Enter) && !gj.busy {
            gj.login_async(user_buf.trim().to_owned(), token_buf.trim().to_owned());
            sfx.play(Sfx::UiClick);
        }
    }

    // Main glass panel
    draw_panel(
        px,
        py,
        pw,
        ph,
        Color::new(0.05, 0.24, 0.44, 0.86),
        Color::new(0.84, 0.96, 1.0, 0.90),
    );

    // Tab bar: Account | Leaderboard | Friends
    let tab_y = py + 16.0;
    let tab_h = 36.0;
    let tab_gap = 12.0;
    let tab_w = (pw - 48.0 - tab_gap * 2.0) / 3.0;
    let tabs = ["Account", "Leaderboard", "Friends"];
    for (i, label) in tabs.iter().enumerate() {
        let tx = px + 24.0 + i as f32 * (tab_w + tab_gap);
        let active = gj.active_tab == i;
        if draw_button(
            tx,
            tab_y,
            tab_w,
            tab_h,
            label,
            if active {
                Color::new(0.14, 0.56, 0.88, 0.92)
            } else {
                Color::new(0.06, 0.24, 0.44, 0.72)
            },
            if active { WHITE } else { PANEL_BORDER },
            WHITE,
        ) {
            gj.active_tab = i;
            sfx.play(Sfx::UiClick);
            if i == 1 && gj.scores.is_empty() && gj.configured && !gj.busy {
                gj.fetch_scores_async(0, 10);
            } else if i == 2 && gj.friends.is_empty() && gj.logged_in && !gj.busy {
                gj.fetch_friends_async();
            }
        }
    }

    let content_y = tab_y + tab_h + 24.0;
    match gj.active_tab {
        0 => {
            if !gj.configured {
                draw_centered_text(
                    "Game Jolt is not configured yet",
                    px + pw * 0.5,
                    content_y + 52.0,
                    22.0,
                    WHITE,
                );
                draw_centered_text(
                    "Create data/gamejolt.txt with:",
                    px + pw * 0.5,
                    content_y + 92.0,
                    16.0,
                    TEXT_MAIN,
                );
                draw_centered_text(
                    "Line 1: your Game ID",
                    px + pw * 0.5,
                    content_y + 122.0,
                    16.0,
                    ACCENT,
                );
                draw_centered_text(
                    "Line 2: your Private Key",
                    px + pw * 0.5,
                    content_y + 150.0,
                    16.0,
                    ACCENT,
                );
                draw_centered_text(
                    "Or set GJ_GAME_ID and GJ_PRIVATE_KEY env vars.",
                    px + pw * 0.5,
                    content_y + 188.0,
                    14.0,
                    TEXT_DIM,
                );
            } else if gj.logged_in {
                draw_centered_text(
                    &format!("Signed in as {}", gj.username),
                    px + pw * 0.5,
                    content_y + 84.0,
                    24.0,
                    AERO_LIME,
                );
                draw_centered_text(
                    "Active session (pings every 30s)",
                    px + pw * 0.5,
                    content_y + 122.0,
                    16.0,
                    TEXT_DIM,
                );
                if draw_button(
                    px + (pw - 220.0) * 0.5,
                    content_y + 168.0,
                    220.0,
                    40.0,
                    "Sign Out",
                    Color::new(0.72, 0.22, 0.28, 0.88),
                    Color::new(1.0, 0.80, 0.82, 0.90),
                    WHITE,
                ) {
                    gj.logout_async();
                    sfx.play(Sfx::UiClick);
                }
            } else {
                let fx = px + 90.0;
                let fw = pw - 180.0;
                let fh = 38.0;
                draw_text("Game Jolt Username", fx, content_y + 24.0, 17.0, TEXT_MAIN);
                let u_hovered = {
                    let (mx, my) = view_mouse();
                    mx >= fx && mx <= fx + fw && my >= content_y + 34.0 && my <= content_y + 34.0 + fh
                };
                if u_hovered && is_mouse_button_pressed(MouseButton::Left) {
                    *focus_field = 1;
                }
                draw_panel(
                    fx,
                    content_y + 34.0,
                    fw,
                    fh,
                    Color::new(0.03, 0.14, 0.28, 0.90),
                    if *focus_field == 1 { AERO_LIME } else { PANEL_BORDER },
                );
                draw_text(
                    if user_buf.is_empty() { "Type username..." } else { user_buf.as_str() },
                    fx + 12.0,
                    content_y + 59.0,
                    18.0,
                    if user_buf.is_empty() { TEXT_DIM } else { WHITE },
                );

                let ty = content_y + 104.0;
                draw_text("Game Token", fx, ty, 17.0, TEXT_MAIN);
                let t_hovered = {
                    let (mx, my) = view_mouse();
                    mx >= fx && mx <= fx + fw && my >= ty + 10.0 && my <= ty + 10.0 + fh
                };
                if t_hovered && is_mouse_button_pressed(MouseButton::Left) {
                    *focus_field = 2;
                }
                draw_panel(
                    fx,
                    ty + 10.0,
                    fw,
                    fh,
                    Color::new(0.03, 0.14, 0.28, 0.90),
                    if *focus_field == 2 { AERO_LIME } else { PANEL_BORDER },
                );
                let masked: String = std::iter::repeat('*').take(token_buf.len()).collect();
                draw_text(
                    if token_buf.is_empty() { "Type Game Token..." } else { masked.as_str() },
                    fx + 12.0,
                    ty + 35.0,
                    18.0,
                    if token_buf.is_empty() { TEXT_DIM } else { WHITE },
                );

                if draw_button(
                    px + (pw - 220.0) * 0.5,
                    ty + 74.0,
                    220.0,
                    42.0,
                    if gj.busy { "Signing in..." } else { "Sign In" },
                    Color::new(0.16, 0.64, 0.34, 0.90),
                    Color::new(0.84, 1.0, 0.88, 0.95),
                    WHITE,
                ) && !gj.busy
                {
                    gj.login_async(user_buf.trim().to_owned(), token_buf.trim().to_owned());
                    sfx.play(Sfx::UiClick);
                }
            }
        }
        1 => {
            if draw_button(
                px + pw - 154.0,
                content_y - 4.0,
                130.0,
                32.0,
                if gj.busy { "Loading..." } else { "Refresh" },
                Color::new(0.14, 0.54, 0.86, 0.88),
                PANEL_BORDER,
                WHITE,
            ) && !gj.busy
            {
                gj.fetch_scores_async(0, 10);
                sfx.play(Sfx::UiClick);
            }
            draw_text("GLOBAL LEADERBOARD", px + 28.0, content_y + 18.0, 18.0, AERO_LIME);
            if gj.scores.is_empty() {
                draw_centered_text(
                    "No scores loaded yet.",
                    px + pw * 0.5,
                    content_y + 130.0,
                    17.0,
                    TEXT_DIM,
                );
            } else {
                for (i, entry) in gj.scores.iter().take(10).enumerate() {
                    let ry = content_y + 52.0 + i as f32 * 30.0;
                    draw_text(&format!("{}. {}", i + 1, entry.user), px + 34.0, ry, 17.0, WHITE);
                    let sw_t = measure_text(&entry.score, None, 17, 1.0).width;
                    draw_text(&entry.score, px + pw - 34.0 - sw_t, ry, 17.0, ACCENT);
                    draw_line(
                        px + 28.0,
                        ry + 8.0,
                        px + pw - 28.0,
                        ry + 8.0,
                        1.0,
                        Color::new(1.0, 1.0, 1.0, 0.14),
                    );
                }
            }
        }
        _ => {
            if draw_button(
                px + pw - 154.0,
                content_y - 4.0,
                130.0,
                32.0,
                if gj.busy { "Loading..." } else { "Refresh" },
                Color::new(0.14, 0.54, 0.86, 0.88),
                PANEL_BORDER,
                WHITE,
            ) && !gj.busy
            {
                gj.fetch_friends_async();
                sfx.play(Sfx::UiClick);
            }
            draw_text("FRIENDS", px + 28.0, content_y + 18.0, 18.0, AERO_LIME);
            if !gj.logged_in {
                draw_centered_text(
                    "Sign in on the Account tab to view your friends.",
                    px + pw * 0.5,
                    content_y + 130.0,
                    17.0,
                    TEXT_DIM,
                );
            } else if gj.friends.is_empty() {
                draw_centered_text(
                    "No friends loaded yet.",
                    px + pw * 0.5,
                    content_y + 130.0,
                    17.0,
                    TEXT_DIM,
                );
            } else {
                for (i, f) in gj.friends.iter().take(10).enumerate() {
                    let ry = content_y + 52.0 + i as f32 * 30.0;
                    draw_text(&f.username, px + 34.0, ry, 17.0, WHITE);
                    let st_w = measure_text(&f.status, None, 15, 1.0).width;
                    draw_text(&f.status, px + pw - 34.0 - st_w, ry, 15.0, TEXT_DIM);
                    draw_line(
                        px + 28.0,
                        ry + 8.0,
                        px + pw - 28.0,
                        ry + 8.0,
                        1.0,
                        Color::new(1.0, 1.0, 1.0, 0.14),
                    );
                }
            }
        }
    }

    // Status bar
    draw_centered_text(&gj.status, px + pw * 0.5, py + ph - 20.0, 14.0, ACCENT);
}

fn draw_first_run_setup(
    is_fullscreen: &mut bool,
    resolution: &mut Resolution,
    supported_resolutions: &[Resolution],
    native_size: (u32, u32),
    sfx: &mut SoundBank,
    focus: &mut usize,
    console_mode: bool,
) -> bool {
    let sw = view_width();
    let sh = view_height();
    let show_gp = gamepad::last_input_is_gamepad();

    let mw = 540.0;
    let mh = 510.0;
    let mx = (sw - mw) * 0.5;
    let my = (sh - mh) * 0.5;

    // Gamepad navigation (0 = Music, 1 = SFX, 2 = Resolution, 3 = Display Mode, 4 = Confirm)
    let mut confirmed = false;
    if gamepad::up_pressed() {
        *focus = match *focus {
            0 => 4,
            4 if console_mode => 1,
            n => n - 1,
        };
        sfx.play(Sfx::Move);
    } else if gamepad::down_pressed() {
        *focus = match *focus {
            1 if console_mode => 4,
            4 => 0,
            n => n + 1,
        };
        sfx.play(Sfx::Move);
    }
    if gamepad::left_pressed() {
        match *focus {
            0 => sfx.set_music_volume(sfx.music_volume - 0.05),
            1 => {
                sfx.set_sfx_volume(sfx.sfx_volume - 0.05);
                sfx.play(Sfx::UiClick);
            }
            2 => {
                let cnt = supported_resolutions.len().max(1);
                let cur = supported_resolutions.iter().position(|r| r == resolution).unwrap_or(0);
                let prev = if cur == 0 { cnt - 1 } else { cur - 1 };
                *resolution = supported_resolutions[prev];
                #[cfg(not(target_os = "android"))]
                {
                    let (w, h) = resolution.size();
                    request_new_screen_size(w, h);
                }
                sfx.play(Sfx::UiClick);
            }
            3 => {
                if *is_fullscreen {
                    *is_fullscreen = false;
                    #[cfg(not(target_os = "android"))]
                    {
                        set_fullscreen(false);
                        let (w, h) = resolution.size();
                        request_new_screen_size(w, h);
                    }
                    sfx.play(Sfx::UiClick);
                }
            }
            _ => {}
        }
    } else if gamepad::right_pressed() {
        match *focus {
            0 => sfx.set_music_volume(sfx.music_volume + 0.05),
            1 => {
                sfx.set_sfx_volume(sfx.sfx_volume + 0.05);
                sfx.play(Sfx::UiClick);
            }
            2 => {
                let cnt = supported_resolutions.len().max(1);
                let cur = supported_resolutions.iter().position(|r| r == resolution).unwrap_or(0);
                let next = (cur + 1) % cnt;
                *resolution = supported_resolutions[next];
                #[cfg(not(target_os = "android"))]
                {
                    let (w, h) = resolution.size();
                    request_new_screen_size(w, h);
                }
                sfx.play(Sfx::UiClick);
            }
            3 => {
                if !*is_fullscreen {
                    *is_fullscreen = true;
                    #[cfg(not(target_os = "android"))]
                    set_fullscreen(true);
                    sfx.play(Sfx::UiClick);
                }
            }
            _ => {}
        }
    }
    if gamepad::confirm_pressed() {
        match *focus {
            0 => {
                sfx.toggle_music();
                sfx.play(Sfx::UiClick);
            }
            1 => {
                sfx.toggle_sfx();
                sfx.play(Sfx::UiClick);
            }
            3 => {
                *is_fullscreen = !*is_fullscreen;
                #[cfg(not(target_os = "android"))]
                {
                    set_fullscreen(*is_fullscreen);
                    if !*is_fullscreen {
                        let (w, h) = resolution.size();
                        request_new_screen_size(w, h);
                    }
                }
                sfx.play(Sfx::UiClick);
            }
            4 => confirmed = true,
            _ => {}
        }
    }

    draw_panel(
        mx,
        my,
        mw,
        mh,
        Color::new(0.06, 0.28, 0.50, 0.88),
        Color::new(0.86, 0.96, 1.0, 0.92),
    );
    draw_rectangle(mx + 2.0, my + 2.0, mw - 4.0, 56.0, Color::new(0.10, 0.46, 0.78, 0.72));
    draw_rectangle(mx + 2.0, my + 2.0, mw - 4.0, 26.0, Color::new(1.0, 1.0, 1.0, 0.20));
    draw_centered_text("INITIAL SETUP", mx + mw * 0.5, my + 39.0, 28.0, WHITE);
    draw_line(mx + 20.0, my + 58.0, mx + mw - 20.0, my + 58.0, 1.5, PANEL_BORDER);

    let on_bg = Color::new(0.16, 0.64, 0.34, 0.85);
    let off_bg = Color::new(0.68, 0.20, 0.26, 0.82);
    let sel_bg = Color::new(0.14, 0.56, 0.88, 0.88);
    let idle_bg = Color::new(0.08, 0.28, 0.48, 0.72);

    // --- Music Volume ---
    let y_mus = my + 98.0;
    if show_gp && *focus == 0 {
        ui::draw_focus_ring(mx + 20.0, y_mus - 28.0, mw - 40.0, 78.0, AERO_LIME);
    }
    let mus_pct = (sfx.music_volume * 100.0).round() as u32;
    draw_text("Music Volume", mx + 30.0, y_mus, 20.0, TEXT_MAIN);
    let mus_pct_str = format!("{}%", mus_pct);
    draw_panel(
        mx + mw - 208.0,
        y_mus - 22.0,
        74.0,
        28.0,
        Color::new(0.04, 0.18, 0.34, 0.78),
        Color::new(0.45, 0.82, 1.0, 0.65),
    );
    draw_centered_text(&mus_pct_str, mx + mw - 171.0, y_mus - 2.0, 18.0, ACCENT);
    if draw_button(
        mx + mw - 122.0,
        y_mus - 22.0,
        92.0,
        28.0,
        if sfx.music_muted { "OFF" } else { "ON" },
        if sfx.music_muted { off_bg } else { on_bg },
        PANEL_BORDER,
        TEXT_MAIN,
    ) {
        sfx.toggle_music();
        sfx.play(Sfx::UiClick);
    }
    if draw_button(mx + 30.0, y_mus + 14.0, 34.0, 28.0, "-", idle_bg, PANEL_BORDER, TEXT_MAIN) {
        sfx.set_music_volume(sfx.music_volume - 0.05);
    }
    let mut mv = sfx.music_volume;
    if draw_slider(mx + 78.0, y_mus + 14.0, mw - 156.0, 28.0, &mut mv, ACCENT) {
        sfx.set_music_volume(mv);
    }
    if draw_button(mx + mw - 64.0, y_mus + 14.0, 34.0, 28.0, "+", idle_bg, PANEL_BORDER, TEXT_MAIN) {
        sfx.set_music_volume(sfx.music_volume + 0.05);
    }

    // --- Sound Effects ---
    let y_sfx = my + 188.0;
    if show_gp && *focus == 1 {
        ui::draw_focus_ring(mx + 20.0, y_sfx - 28.0, mw - 40.0, 78.0, AERO_LIME);
    }
    let sfx_pct = (sfx.sfx_volume * 100.0).round() as u32;
    draw_text("Sound Effects", mx + 30.0, y_sfx, 20.0, TEXT_MAIN);
    let sfx_pct_str = format!("{}%", sfx_pct);
    draw_panel(
        mx + 224.0,
        y_sfx - 22.0,
        74.0,
        28.0,
        Color::new(0.04, 0.18, 0.34, 0.78),
        Color::new(0.50, 0.90, 0.56, 0.65),
    );
    draw_centered_text(&sfx_pct_str, mx + 261.0, y_sfx - 2.0, 18.0, AERO_LIME);
    if draw_button(
        mx + mw - 210.0,
        y_sfx - 22.0,
        78.0,
        28.0,
        "Test",
        idle_bg,
        PANEL_BORDER,
        TEXT_MAIN,
    ) {
        sfx.play(Sfx::UiClick);
    }
    if draw_button(
        mx + mw - 122.0,
        y_sfx - 22.0,
        92.0,
        28.0,
        if sfx.sfx_muted { "OFF" } else { "ON" },
        if sfx.sfx_muted { off_bg } else { on_bg },
        PANEL_BORDER,
        TEXT_MAIN,
    ) {
        sfx.toggle_sfx();
        sfx.play(Sfx::UiClick);
    }
    if draw_button(mx + 30.0, y_sfx + 14.0, 34.0, 28.0, "-", idle_bg, PANEL_BORDER, TEXT_MAIN) {
        sfx.set_sfx_volume(sfx.sfx_volume - 0.05);
        sfx.play(Sfx::UiClick);
    }
    let mut sv = sfx.sfx_volume;
    if draw_slider(mx + 78.0, y_sfx + 14.0, mw - 156.0, 28.0, &mut sv, AERO_LIME) {
        sfx.set_sfx_volume(sv);
    }
    if draw_button(mx + mw - 64.0, y_sfx + 14.0, 34.0, 28.0, "+", idle_bg, PANEL_BORDER, TEXT_MAIN) {
        sfx.set_sfx_volume(sfx.sfx_volume + 0.05);
        sfx.play(Sfx::UiClick);
    }

    if !console_mode {
        // --- Screen Size ---
        let y_res = my + 278.0;
        if show_gp && *focus == 2 {
            ui::draw_focus_ring(mx + 20.0, y_res - 24.0, mw - 40.0, 82.0, AERO_LIME);
        }
        draw_text("Screen Size", mx + 30.0, y_res, 20.0, TEXT_MAIN);
        let res_count = supported_resolutions.len().max(1);
        let cur_idx = supported_resolutions.iter().position(|r| r == resolution).unwrap_or(0);
        let res_btn_w = 84.0;
        let res_btn_h = 36.0;
        let res_gap = 10.0;
        if draw_button(
            mx + 30.0,
            y_res + 14.0,
            res_btn_w,
            res_btn_h,
            "Prev",
            idle_bg,
            PANEL_BORDER,
            TEXT_MAIN,
        ) {
            let prev_idx = if cur_idx == 0 { res_count - 1 } else { cur_idx - 1 };
            *resolution = supported_resolutions[prev_idx];
            #[cfg(not(target_os = "android"))]
            {
                let (w, h) = resolution.size();
                request_new_screen_size(w, h);
            }
            sfx.play(Sfx::UiClick);
        }
        let is_native = resolution.w == native_size.0 && resolution.h == native_size.1;
        let res_text = if is_native {
            format!("{} (Native)", resolution.label())
        } else {
            resolution.label()
        };
        let box_x = mx + 30.0 + res_btn_w + res_gap;
        let box_w = mw - 60.0 - (res_btn_w + res_gap) * 2.0;
        draw_panel(
            box_x,
            y_res + 14.0,
            box_w,
            res_btn_h,
            Color::new(0.05, 0.22, 0.40, 0.80),
            if is_native { ACCENT } else { PANEL_BORDER },
        );
        draw_centered_text(&res_text, box_x + box_w * 0.5, y_res + 39.0, 19.0, WHITE);
        if draw_button(
            mx + mw - 30.0 - res_btn_w,
            y_res + 14.0,
            res_btn_w,
            res_btn_h,
            "Next",
            idle_bg,
            PANEL_BORDER,
            TEXT_MAIN,
        ) {
            let next_idx = (cur_idx + 1) % res_count;
            *resolution = supported_resolutions[next_idx];
            #[cfg(not(target_os = "android"))]
            {
                let (w, h) = resolution.size();
                request_new_screen_size(w, h);
            }
            sfx.play(Sfx::UiClick);
        }

        // --- Display Mode ---
        let y_disp = my + 368.0;
        if show_gp && *focus == 3 {
            ui::draw_focus_ring(mx + 20.0, y_disp - 24.0, mw - 40.0, 82.0, AERO_LIME);
        }
        draw_text("Display Mode", mx + 30.0, y_disp, 20.0, TEXT_MAIN);
        let win_active = !*is_fullscreen;
        let mode_w = (mw - 76.0) * 0.5;
        if draw_button(
            mx + 30.0,
            y_disp + 14.0,
            mode_w,
            36.0,
            "Windowed",
            if win_active { sel_bg } else { idle_bg },
            if win_active { WHITE } else { PANEL_BORDER },
            TEXT_MAIN,
        ) {
            if *is_fullscreen {
                *is_fullscreen = false;
                #[cfg(not(target_os = "android"))]
                {
                    set_fullscreen(false);
                    let (w, h) = resolution.size();
                    request_new_screen_size(w, h);
                }
                sfx.play(Sfx::UiClick);
            }
        }
        let fs_active = *is_fullscreen;
        if draw_button(
            mx + 46.0 + mode_w,
            y_disp + 14.0,
            mode_w,
            36.0,
            "Fullscreen",
            if fs_active { sel_bg } else { idle_bg },
            if fs_active { WHITE } else { PANEL_BORDER },
            TEXT_MAIN,
        ) {
            if !*is_fullscreen {
                *is_fullscreen = true;
                #[cfg(not(target_os = "android"))]
                set_fullscreen(true);
                sfx.play(Sfx::UiClick);
            }
        }
    }

    // --- Confirm ---
    let btn_w = 240.0;
    let btn_h = 44.0;
    let btn_x = mx + (mw - btn_w) * 0.5;
    let btn_y = my + mh - btn_h - 22.0;
    if show_gp && *focus == 4 {
        ui::draw_focus_ring(btn_x - 3.0, btn_y - 3.0, btn_w + 6.0, btn_h + 6.0, AERO_LIME);
    }
    if draw_button(
        btn_x,
        btn_y,
        btn_w,
        btn_h,
        "Confirm",
        Color::new(0.16, 0.64, 0.34, 0.92),
        Color::new(0.84, 1.0, 0.88, 0.95),
        WHITE,
    ) {
        confirmed = true;
    }

    confirmed
}

fn draw_options_modal(
    options_open: &mut bool,
    is_fullscreen: &mut bool,
    resolution: &mut Resolution,
    supported_resolutions: &[Resolution],
    native_size: (u32, u32),
    sfx: &mut SoundBank,
    pending_audio_mode: &mut Option<AudioMode>,
    glyph_style: &mut GlyphStyle,
    detected_kind: Option<gamepad::ControllerKind>,
    options_focus: &mut usize,
    allow_confirm: bool,
    console_mode: bool,
) {
    let sw = view_width();
    let sh = view_height();

    draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.10, 0.22, 0.58));

    let mw = 528.0;
    let mh = 626.0;
    let mx = (sw - mw) * 0.5;
    let my = (sh - mh) * 0.5;

    draw_panel(
        mx,
        my,
        mw,
        mh,
        Color::new(0.06, 0.28, 0.50, 0.86),
        Color::new(0.86, 0.96, 1.0, 0.90),
    );
    draw_rectangle(mx + 2.0, my + 2.0, mw - 4.0, 52.0, Color::new(0.10, 0.46, 0.78, 0.68));
    draw_rectangle(mx + 2.0, my + 2.0, mw - 4.0, 24.0, Color::new(1.0, 1.0, 1.0, 0.20));
    draw_centered_text("OPTIONS", mx + mw * 0.5, my + 37.0, 28.0, WHITE);
    draw_line(mx + 20.0, my + 54.0, mx + mw - 20.0, my + 54.0, 1.5, PANEL_BORDER);

    let on_bg = Color::new(0.16, 0.64, 0.34, 0.85);
    let off_bg = Color::new(0.68, 0.20, 0.26, 0.82);
    let sel_bg = Color::new(0.14, 0.56, 0.88, 0.88);
    let idle_bg = Color::new(0.08, 0.28, 0.48, 0.72);

    // --- Music ---
    let y_mus = my + 90.0;
    let mus_pct = (sfx.music_volume * 100.0).round() as u32;
    draw_text("Music Volume", mx + 30.0, y_mus, 20.0, TEXT_MAIN);
    let mus_pct_str = format!("{}%", mus_pct);
    draw_panel(
        mx + mw - 208.0,
        y_mus - 22.0,
        74.0,
        28.0,
        Color::new(0.04, 0.18, 0.34, 0.78),
        Color::new(0.45, 0.82, 1.0, 0.65),
    );
    draw_centered_text(&mus_pct_str, mx + mw - 171.0, y_mus - 2.0, 18.0, ACCENT);
    if draw_button(
        mx + mw - 122.0,
        y_mus - 22.0,
        92.0,
        28.0,
        if sfx.music_muted { "OFF" } else { "ON" },
        if sfx.music_muted { off_bg } else { on_bg },
        PANEL_BORDER,
        TEXT_MAIN,
    ) {
        sfx.toggle_music();
        sfx.play(Sfx::UiClick);
    }

    if draw_button(mx + 30.0, y_mus + 14.0, 34.0, 28.0, "-", idle_bg, PANEL_BORDER, TEXT_MAIN) {
        sfx.set_music_volume(sfx.music_volume - 0.05);
    }
    let mut mv = sfx.music_volume;
    if draw_slider(mx + 78.0, y_mus + 14.0, mw - 156.0, 28.0, &mut mv, ACCENT) {
        sfx.set_music_volume(mv);
    }
    if draw_button(mx + mw - 64.0, y_mus + 14.0, 34.0, 28.0, "+", idle_bg, PANEL_BORDER, TEXT_MAIN) {
        sfx.set_music_volume(sfx.music_volume + 0.05);
    }

    // --- Sound Effects ---
    let y_sfx = my + 168.0;
    let sfx_pct = (sfx.sfx_volume * 100.0).round() as u32;
    draw_text("Sound Effects", mx + 30.0, y_sfx, 20.0, TEXT_MAIN);
    let sfx_pct_str = format!("{}%", sfx_pct);
    draw_panel(
        mx + 224.0,
        y_sfx - 22.0,
        74.0,
        28.0,
        Color::new(0.04, 0.18, 0.34, 0.78),
        Color::new(0.50, 0.90, 0.56, 0.65),
    );
    draw_centered_text(&sfx_pct_str, mx + 261.0, y_sfx - 2.0, 18.0, AERO_LIME);
    if draw_button(
        mx + mw - 210.0,
        y_sfx - 22.0,
        78.0,
        28.0,
        "Test",
        idle_bg,
        PANEL_BORDER,
        TEXT_MAIN,
    ) {
        sfx.play(Sfx::UiClick);
    }
    if draw_button(
        mx + mw - 122.0,
        y_sfx - 22.0,
        92.0,
        28.0,
        if sfx.sfx_muted { "OFF" } else { "ON" },
        if sfx.sfx_muted { off_bg } else { on_bg },
        PANEL_BORDER,
        TEXT_MAIN,
    ) {
        sfx.toggle_sfx();
        if !sfx.sfx_muted {
            sfx.play(Sfx::UiClick);
        }
    }

    if draw_button(mx + 30.0, y_sfx + 14.0, 34.0, 28.0, "-", idle_bg, PANEL_BORDER, TEXT_MAIN) {
        sfx.set_sfx_volume(sfx.sfx_volume - 0.05);
        sfx.play(Sfx::UiClick);
    }
    let mut sv = sfx.sfx_volume;
    if draw_slider(mx + 78.0, y_sfx + 14.0, mw - 156.0, 28.0, &mut sv, AERO_LIME) {
        sfx.set_sfx_volume(sv);
    }
    if draw_button(mx + mw - 64.0, y_sfx + 14.0, 34.0, 28.0, "+", idle_bg, PANEL_BORDER, TEXT_MAIN) {
        sfx.set_sfx_volume(sfx.sfx_volume + 0.05);
        sfx.play(Sfx::UiClick);
    }

    // --- Audio Channels ---
    let y_audio = my + 246.0;
    draw_text("Audio Channels", mx + 30.0, y_audio, 20.0, TEXT_MAIN);
    let ch_gap = 12.0;
    let ch_w = (mw - 60.0 - ch_gap * 2.0) / 3.0;
    for (i, (mode, label)) in [
        (AudioMode::Stereo, "Stereo"),
        (AudioMode::Surround51, "5.1 Surround"),
        (AudioMode::Surround71, "7.1 Surround"),
    ]
    .iter()
    .enumerate()
    {
        let active = sfx.audio_mode == *mode;
        let bx = mx + 30.0 + i as f32 * (ch_w + ch_gap);
        if draw_button(
            bx,
            y_audio + 14.0,
            ch_w,
            34.0,
            label,
            if active { sel_bg } else { idle_bg },
            if active { WHITE } else { PANEL_BORDER },
            TEXT_MAIN,
        ) {
            if !active {
                *pending_audio_mode = Some(*mode);
            }
            sfx.play(Sfx::UiClick);
        }
    }

    if !console_mode {
        // --- Screen Size ---
        let y_res = my + 328.0;
        draw_text("Screen Size", mx + 30.0, y_res, 20.0, TEXT_MAIN);
        let res_count = supported_resolutions.len().max(1);
        let cur_idx = supported_resolutions
            .iter()
            .position(|r| r == resolution)
            .unwrap_or(0);
        let res_btn_w = 84.0;
        let res_btn_h = 36.0;
        let res_gap = 10.0;
        if draw_button(
            mx + 30.0,
            y_res + 14.0,
            res_btn_w,
            res_btn_h,
            "Prev",
            idle_bg,
            PANEL_BORDER,
            TEXT_MAIN,
        ) {
            let prev_idx = if cur_idx == 0 { res_count - 1 } else { cur_idx - 1 };
            *resolution = supported_resolutions[prev_idx];
            #[cfg(not(target_os = "android"))]
            {
                let (w, h) = resolution.size();
                request_new_screen_size(w, h);
            }
            sfx.play(Sfx::UiClick);
        }
        let is_native = resolution.w == native_size.0 && resolution.h == native_size.1;
        let res_text = if is_native {
            format!("{} (Native)", resolution.label())
        } else {
            resolution.label()
        };
        let box_x = mx + 30.0 + res_btn_w + res_gap;
        let box_w = mw - 60.0 - (res_btn_w + res_gap) * 2.0;
        draw_panel(
            box_x,
            y_res + 14.0,
            box_w,
            res_btn_h,
            Color::new(0.05, 0.22, 0.40, 0.80),
            if is_native { ACCENT } else { PANEL_BORDER },
        );
        draw_centered_text(
            &res_text,
            box_x + box_w * 0.5,
            y_res + 39.0,
            19.0,
            WHITE,
        );
        if draw_button(
            mx + mw - 30.0 - res_btn_w,
            y_res + 14.0,
            res_btn_w,
            res_btn_h,
            "Next",
            idle_bg,
            PANEL_BORDER,
            TEXT_MAIN,
        ) {
            let next_idx = (cur_idx + 1) % res_count;
            *resolution = supported_resolutions[next_idx];
            #[cfg(not(target_os = "android"))]
            {
                let (w, h) = resolution.size();
                request_new_screen_size(w, h);
            }
            sfx.play(Sfx::UiClick);
        }

        // --- Display Mode ---
        let y_disp = my + 410.0;
        draw_text("Display Mode", mx + 30.0, y_disp, 20.0, TEXT_MAIN);
        let win_active = !*is_fullscreen;
        if draw_button(
            mx + 30.0,
            y_disp + 14.0,
            224.0,
            36.0,
            "Windowed",
            if win_active { sel_bg } else { idle_bg },
            if win_active { WHITE } else { PANEL_BORDER },
            TEXT_MAIN,
        ) {
            if *is_fullscreen {
                *is_fullscreen = false;
                #[cfg(not(target_os = "android"))]
                {
                    set_fullscreen(false);
                    let (w, h) = resolution.size();
                    request_new_screen_size(w, h);
                }
            }
            sfx.play(Sfx::UiClick);
        }
        if draw_button(
            mx + mw - 254.0,
            y_disp + 14.0,
            224.0,
            36.0,
            "Fullscreen",
            if *is_fullscreen { sel_bg } else { idle_bg },
            if *is_fullscreen { WHITE } else { PANEL_BORDER },
            TEXT_MAIN,
        ) {
            if !*is_fullscreen {
                *is_fullscreen = true;
                #[cfg(not(target_os = "android"))]
                set_fullscreen(true);
            }
            sfx.play(Sfx::UiClick);
        }
    }

    // --- Controller Glyphs ---
    let y_glyph = my + 492.0;
    if gamepad::SHOW_GLYPH_SELECTOR {
        let resolved = gamepad::ControllerKind::resolve(*glyph_style, detected_kind);
        draw_text("Controller Glyphs", mx + 30.0, y_glyph, 20.0, TEXT_MAIN);
        gamepad::draw_glyph_badge(mx + mw - 140.0, y_glyph - 8.0, 10.0, resolved.confirm_glyph(), resolved.confirm_color());
        gamepad::draw_glyph_badge(mx + mw - 96.0, y_glyph - 8.0, 10.0, resolved.cancel_glyph(), resolved.cancel_color());
        gamepad::draw_glyph_badge(mx + mw - 54.0, y_glyph - 8.0, 10.0, resolved.alt_glyph(), resolved.alt_color());
    }

    static CREDITS_OPEN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    let credits_open = CREDITS_OPEN.load(std::sync::atomic::Ordering::Relaxed);

    if !gamepad::SHOW_GLYPH_SELECTOR && *options_focus == 5 {
        *options_focus = 6;
    }
    if !credits_open {
        if gamepad::up_pressed() || is_key_pressed(KeyCode::Up) {
            *options_focus = match *options_focus {
                0 => 6,
                5 if console_mode => 2,
                6 | 7 => {
                    if gamepad::SHOW_GLYPH_SELECTOR {
                        5
                    } else if !console_mode {
                        4
                    } else {
                        2
                    }
                }
                n => n - 1,
            };
            sfx.play(Sfx::Move);
        } else if gamepad::down_pressed() || is_key_pressed(KeyCode::Down) {
            *options_focus = match *options_focus {
                2 if console_mode => {
                    if gamepad::SHOW_GLYPH_SELECTOR {
                        5
                    } else {
                        6
                    }
                }
                4 if !gamepad::SHOW_GLYPH_SELECTOR => 6,
                6 | 7 => 0,
                n => n + 1,
            };
            sfx.play(Sfx::Move);
        }
    }
    let opt_left = !credits_open && (gamepad::left_pressed() || is_key_pressed(KeyCode::Left));
    let opt_right = !credits_open && (gamepad::right_pressed() || is_key_pressed(KeyCode::Right));
    let opt_confirm = allow_confirm && !credits_open && (gamepad::confirm_pressed() || is_key_pressed(KeyCode::Enter));
    let bot_bw = 188.0;
    let bot_gap = 16.0;
    let bot_x0 = mx + (mw - (bot_bw * 2.0 + bot_gap)) * 0.5;
    match *options_focus {
        0 => {
            ui::draw_focus_ring(mx + 22.0, my + 62.0, mw - 44.0, 74.0, ACCENT);
            if opt_left {
                sfx.set_music_volume(sfx.music_volume - 0.05);
            } else if opt_right {
                sfx.set_music_volume(sfx.music_volume + 0.05);
            } else if opt_confirm {
                sfx.toggle_music();
                sfx.play(Sfx::UiClick);
            }
        }
        1 => {
            ui::draw_focus_ring(mx + 22.0, my + 140.0, mw - 44.0, 74.0, AERO_LIME);
            if opt_left {
                sfx.set_sfx_volume(sfx.sfx_volume - 0.05);
                sfx.play(Sfx::UiClick);
            } else if opt_right {
                sfx.set_sfx_volume(sfx.sfx_volume + 0.05);
                sfx.play(Sfx::UiClick);
            } else if opt_confirm {
                sfx.toggle_sfx();
                if !sfx.sfx_muted {
                    sfx.play(Sfx::UiClick);
                }
            }
        }
        2 => {
            ui::draw_focus_ring(mx + 22.0, my + 220.0, mw - 44.0, 78.0, ACCENT);
            if opt_left || opt_right {
                let modes = [AudioMode::Stereo, AudioMode::Surround51, AudioMode::Surround71];
                let idx = modes.iter().position(|m| *m == sfx.audio_mode).unwrap_or(0);
                let next = if opt_right { (idx + 1) % 3 } else { (idx + 2) % 3 };
                *pending_audio_mode = Some(modes[next]);
                sfx.play(Sfx::UiClick);
            }
        }
        3 => {
            ui::draw_focus_ring(mx + 22.0, my + 302.0, mw - 44.0, 78.0, ACCENT);
            if opt_left || opt_right {
                let cnt = supported_resolutions.len().max(1);
                let cur = supported_resolutions.iter().position(|r| r == resolution).unwrap_or(0);
                let next = if opt_right { (cur + 1) % cnt } else if cur == 0 { cnt - 1 } else { cur - 1 };
                *resolution = supported_resolutions[next];
                #[cfg(not(target_os = "android"))]
                {
                    let (w, h) = resolution.size();
                    request_new_screen_size(w, h);
                }
                sfx.play(Sfx::UiClick);
            }
        }
        4 => {
            ui::draw_focus_ring(mx + 22.0, my + 384.0, mw - 44.0, 78.0, ACCENT);
            if opt_left || opt_right || opt_confirm {
                *is_fullscreen = !*is_fullscreen;
                #[cfg(not(target_os = "android"))]
                {
                    set_fullscreen(*is_fullscreen);
                    if !*is_fullscreen {
                        let (w, h) = resolution.size();
                        request_new_screen_size(w, h);
                    }
                }
                sfx.play(Sfx::UiClick);
            }
        }
        5 => {
            if gamepad::SHOW_GLYPH_SELECTOR {
                ui::draw_focus_ring(mx + 22.0, my + 466.0, mw - 44.0, 78.0, AERO_LIME);
                if opt_left || opt_right || opt_confirm {
                    let all = GlyphStyle::ALL;
                    let idx = all.iter().position(|g| *g == *glyph_style).unwrap_or(0);
                    let next = if opt_left {
                        if idx == 0 { all.len() - 1 } else { idx - 1 }
                    } else {
                        (idx + 1) % all.len()
                    };
                    *glyph_style = all[next];
                    sfx.play(Sfx::UiClick);
                }
            }
        }
        6 => {
            ui::draw_focus_ring(bot_x0, my + mh - 50.0, bot_bw, 36.0, ACCENT);
            if opt_left || opt_right {
                *options_focus = 7;
                sfx.play(Sfx::Move);
            }
        }
        _ => {
            ui::draw_focus_ring(bot_x0 + bot_bw + bot_gap, my + mh - 50.0, bot_bw, 36.0, WHITE);
            if opt_left || opt_right {
                *options_focus = 6;
                sfx.play(Sfx::Move);
            }
        }
    }

    if gamepad::SHOW_GLYPH_SELECTOR {
        let g_gap = 6.0;
        let g_w = (mw - 60.0 - g_gap * (GlyphStyle::ALL.len() as f32 - 1.0)) / GlyphStyle::ALL.len() as f32;
        for (i, gs) in GlyphStyle::ALL.iter().enumerate() {
            let active = *glyph_style == *gs;
            let bx = mx + 30.0 + i as f32 * (g_w + g_gap);
            if draw_button(
                bx,
                y_glyph + 14.0,
                g_w,
                34.0,
                gs.label(),
                if active { sel_bg } else { idle_bg },
                if active { WHITE } else { PANEL_BORDER },
                TEXT_MAIN,
            ) {
                *glyph_style = *gs;
                sfx.play(Sfx::UiClick);
            }
        }
    }

    // Credits & Close
    if !credits_open {
        if draw_button(
            bot_x0,
            my + mh - 50.0,
            bot_bw,
            36.0,
            "Credits",
            Color::new(0.10, 0.36, 0.64, 0.85),
            PANEL_BORDER,
            TEXT_MAIN,
        ) || (opt_confirm && *options_focus == 6)
        {
            CREDITS_OPEN.store(true, std::sync::atomic::Ordering::Relaxed);
            sfx.play(Sfx::UiClick);
        }
        if draw_button(
            bot_x0 + bot_bw + bot_gap,
            my + mh - 50.0,
            bot_bw,
            36.0,
            "Close",
            Color::new(0.14, 0.54, 0.82, 0.85),
            PANEL_BORDER,
            TEXT_MAIN,
        ) || (opt_confirm && *options_focus == 7)
        {
            *options_open = false;
            sfx.play(Sfx::UiClick);
        }
    } else {
        draw_rectangle(0.0, 0.0, sw, sh, Color::new(0.02, 0.08, 0.18, 0.72));
        let cw = 580.0;
        let ch = 290.0;
        let cx = (sw - cw) * 0.5;
        let cy = (sh - ch) * 0.5;
        draw_panel(cx, cy, cw, ch, Color::new(0.06, 0.24, 0.46, 0.96), WHITE);
        draw_centered_text("CREDITS", cx + cw * 0.5, cy + 48.0, 28.0, WHITE);
        draw_line(cx + 28.0, cy + 68.0, cx + cw - 28.0, cy + 68.0, 1.2, PANEL_BORDER);
        draw_centered_text(
            "Created by Samuel Concho (Concho68) with the help",
            cx + cw * 0.5,
            cy + 116.0,
            19.0,
            WHITE,
        );
        draw_centered_text(
            "of Gemini, using the Rust programming language.",
            cx + cw * 0.5,
            cy + 144.0,
            19.0,
            WHITE,
        );
        draw_centered_text(
            "Credits to Unity for the song used in the game.",
            cx + cw * 0.5,
            cy + 194.0,
            19.0,
            ACCENT,
        );
        if draw_button(
            cx + (cw - 160.0) * 0.5,
            cy + ch - 54.0,
            160.0,
            36.0,
            "Close",
            Color::new(0.14, 0.54, 0.82, 0.90),
            PANEL_BORDER,
            WHITE,
        ) || gamepad::cancel_pressed()
            || gamepad::confirm_pressed()
            || is_key_pressed(KeyCode::Escape)
        {
            CREDITS_OPEN.store(false, std::sync::atomic::Ordering::Relaxed);
            sfx.play(Sfx::UiClick);
        }
    }
}

fn draw_part_icon(part: AvatarPart, cx: f32, cy: f32, s: f32, col: Color) {
    match part {
        AvatarPart::Skin => {
            // Face / head circle with smile
            draw_circle_lines(cx, cy, s * 0.78, 1.8, col);
            draw_circle(cx - s * 0.28, cy - s * 0.16, s * 0.11, col);
            draw_circle(cx + s * 0.28, cy - s * 0.16, s * 0.11, col);
            draw_line(cx - s * 0.26, cy + s * 0.24, cx, cy + s * 0.36, 1.6, col);
            draw_line(cx, cy + s * 0.36, cx + s * 0.26, cy + s * 0.24, 1.6, col);
        }
        AvatarPart::Hair => {
            // Flowing hair crown
            draw_circle(cx, cy - s * 0.15, s * 0.56, col);
            draw_triangle(
                vec2(cx - s * 0.65, cy - s * 0.05),
                vec2(cx - s * 0.22, cy - s * 0.25),
                vec2(cx - s * 0.58, cy + s * 0.72),
                col,
            );
            draw_triangle(
                vec2(cx + s * 0.65, cy - s * 0.05),
                vec2(cx + s * 0.22, cy - s * 0.25),
                vec2(cx + s * 0.58, cy + s * 0.72),
                col,
            );
        }
        AvatarPart::Dress => {
            // Flared dress silhouette
            draw_triangle(
                vec2(cx - s * 0.36, cy - s * 0.68),
                vec2(cx + s * 0.36, cy - s * 0.68),
                vec2(cx, cy + s * 0.05),
                col,
            );
            draw_triangle(
                vec2(cx, cy - s * 0.18),
                vec2(cx - s * 0.76, cy + s * 0.72),
                vec2(cx + s * 0.76, cy + s * 0.72),
                col,
            );
        }
        AvatarPart::Trim => {
            // Double ribbon / trim band
            draw_line(cx - s * 0.76, cy - s * 0.24, cx + s * 0.76, cy - s * 0.24, 2.6, col);
            draw_line(cx - s * 0.76, cy + s * 0.22, cx + s * 0.76, cy + s * 0.22, 2.6, col);
            for dx in [-0.46, 0.0, 0.46] {
                draw_circle(cx + s * dx, cy - s * 0.01, s * 0.14, col);
            }
        }
        AvatarPart::Bracelet => {
            // Ring bracelet with gem dot
            draw_circle_lines(cx, cy + s * 0.08, s * 0.58, 2.6, col);
            draw_circle(cx, cy - s * 0.52, s * 0.22, col);
        }
        AvatarPart::Tights => {
            // Two slim legs silhouette
            draw_rectangle(cx - s * 0.46, cy - s * 0.68, s * 0.30, s * 1.34, col);
            draw_rectangle(cx + s * 0.16, cy - s * 0.68, s * 0.30, s * 1.34, col);
            draw_rectangle(cx - s * 0.46, cy - s * 0.68, s * 0.92, s * 0.34, col);
        }
        AvatarPart::Boots => {
            // L-shaped boot silhouette
            draw_rectangle(cx - s * 0.34, cy - s * 0.68, s * 0.42, s * 1.18, col);
            draw_rectangle(cx - s * 0.34, cy + s * 0.24, s * 0.92, s * 0.42, col);
        }
        AvatarPart::Eyes => {
            // Almond eye with iris & shine dot
            draw_line(cx - s * 0.76, cy, cx, cy - s * 0.48, 2.0, col);
            draw_line(cx, cy - s * 0.48, cx + s * 0.76, cy, 2.0, col);
            draw_line(cx - s * 0.76, cy, cx, cy + s * 0.48, 2.0, col);
            draw_line(cx, cy + s * 0.48, cx + s * 0.76, cy, 2.0, col);
            draw_circle(cx, cy, s * 0.28, col);
            draw_circle(cx - s * 0.09, cy - s * 0.09, s * 0.09, Color::new(0.06, 0.22, 0.40, 1.0));
        }
    }
}
