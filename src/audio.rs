use crate::settings::AudioMode;
use macroquad::audio::{
    load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound,
};
use std::f32::consts::PI;

const SAMPLE_RATE: u32 = 44100;
const MUSIC_VOL_MENU: f32 = 0.16;
const MUSIC_VOL_NORMAL: f32 = 0.20;
const MUSIC_VOL_PANIC: f32 = MUSIC_VOL_NORMAL;
const LIMITER_THRESHOLD: f32 = 0.55;
const LIMITER_CEILING: f32 = 0.72;
const LIMITER_MAKEUP: f32 = 1.12;

#[derive(Clone, Copy)]
enum Wave {
    Sine,
    Square,
    Triangle,
    Saw,
    Noise,
}

#[derive(Clone, Copy)]
struct ToneSpec {
    wave: Wave,
    freq_start: f32,
    freq_end: f32,
    duration: f32,
    volume: f32,
    attack: f32,
    decay_power: f32,
}

fn synth_tones(specs: &[ToneSpec], seed_init: u32) -> Vec<u8> {
    let mut samples: Vec<i16> = Vec::new();
    let mut phase: f32 = 0.0;
    let mut lcg: u32 = seed_init.wrapping_add(12345);

    for spec in specs {
        let count = (spec.duration * SAMPLE_RATE as f32).max(1.0) as usize;
        let attack_samples = (spec.attack * SAMPLE_RATE as f32).max(1.0);
        for i in 0..count {
            let t = i as f32 / count as f32;
            let freq = spec.freq_start + (spec.freq_end - spec.freq_start) * t;
            phase += freq / SAMPLE_RATE as f32;
            if phase >= 1.0 {
                phase -= phase.floor();
            }

            let raw = match spec.wave {
                Wave::Sine => (phase * 2.0 * PI).sin(),
                Wave::Square => {
                    if phase < 0.5 {
                        1.0
                    } else {
                        -1.0
                    }
                }
                Wave::Triangle => 1.0 - 4.0 * (phase - 0.5).abs(),
                Wave::Saw => 2.0 * phase - 1.0,
                Wave::Noise => {
                    lcg = lcg.wrapping_mul(1664525).wrapping_add(1013904223);
                    ((lcg >> 16) as f32 / 32768.0) - 1.0
                }
            };

            let env_attack = (i as f32 / attack_samples).min(1.0);
            let env_decay = (1.0 - t).max(0.0).powf(spec.decay_power);
            let s = (raw * spec.volume * env_attack * env_decay).clamp(-1.0, 1.0);
            samples.push((s * 30000.0) as i16);
        }
    }

    encode_wav(&samples)
}

fn encode_wav(samples: &[i16]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let file_len = 36 + data_len;
    let mut out = Vec::with_capacity(44 + data_len as usize);

    // RIFF header
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&file_len.to_le_bytes());
    out.extend_from_slice(b"WAVE");

    // fmt chunk
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM chunk size
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM format
    out.extend_from_slice(&1u16.to_le_bytes()); // Mono
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // Byte rate
    out.extend_from_slice(&2u16.to_le_bytes()); // Block align
    out.extend_from_slice(&16u16.to_le_bytes()); // Bits per sample

    // data chunk
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for &s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

async fn load_wav(bytes: Vec<u8>) -> Option<Sound> {
    load_sound_from_bytes(&bytes).await.ok()
}

fn decode_wav_and_limit(raw: &[u8]) -> Option<(Vec<f32>, u16, u32)> {
    if raw.len() < 44 || &raw[0..4] != b"RIFF" || &raw[8..12] != b"WAVE" {
        return None;
    }

    let mut pos = 12usize;
    let mut audio_format = 0u16;
    let mut channels = 0u16;
    let mut sample_rate = 0u32;
    let mut bits_per_sample = 0u16;
    let mut data_slice: Option<&[u8]> = None;

    // Recorre chunks RIFF para soportar metadatos extra (LIST, INFO, JUNK, etc.)
    while pos + 8 <= raw.len() {
        let id = &raw[pos..pos + 4];
        let size = u32::from_le_bytes([raw[pos + 4], raw[pos + 5], raw[pos + 6], raw[pos + 7]]) as usize;
        let body_start = pos + 8;
        if body_start > raw.len() {
            break;
        }
        let body_end = body_start.saturating_add(size).min(raw.len());
        let body = &raw[body_start..body_end];

        if id == b"fmt " && body.len() >= 16 {
            audio_format = u16::from_le_bytes([body[0], body[1]]);
            channels = u16::from_le_bytes([body[2], body[3]]);
            sample_rate = u32::from_le_bytes([body[4], body[5], body[6], body[7]]);
            bits_per_sample = u16::from_le_bytes([body[14], body[15]]);
        } else if id == b"data" {
            data_slice = Some(body);
        }

        pos = body_start.saturating_add(size + (size & 1));
    }

    let data = data_slice?;
    if channels == 0 || sample_rate == 0 {
        return None;
    }

    let mut samples: Vec<f32> = match (audio_format, bits_per_sample) {
        (1, 16) => data
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0)
            .collect(),
        (1, 24) => data
            .chunks_exact(3)
            .map(|c| {
                let v = ((c[0] as i32) | ((c[1] as i32) << 8) | ((c[2] as i32) << 16)) << 8 >> 8;
                v as f32 / 8_388_608.0
            })
            .collect(),
        (3, 32) => data
            .chunks_exact(4)
            .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect(),
        _ => return None,
    };

    let ch = channels as usize;
    let frames = samples.len() / ch;
    if frames == 0 {
        return None;
    }

    // Limitador estéreo/multicanal con seguidor de envolvente (attack/release) + soft-clipping
    let attack_coeff = (-1.0 / (0.002 * sample_rate as f32)).exp();
    let release_coeff = (-1.0 / (0.140 * sample_rate as f32)).exp();
    let mut gain = 1.0f32;

    for f in 0..frames {
        let base = f * ch;
        let mut peak = 0.0f32;
        for c in 0..ch {
            let s = (samples[base + c] * LIMITER_MAKEUP).abs();
            if s > peak {
                peak = s;
            }
        }

        let target_gain = if peak > LIMITER_THRESHOLD {
            LIMITER_THRESHOLD / peak
        } else {
            1.0
        };

        if target_gain < gain {
            gain = attack_coeff * gain + (1.0 - attack_coeff) * target_gain;
        } else {
            gain = release_coeff * gain + (1.0 - release_coeff) * target_gain;
        }

        for c in 0..ch {
            let limited = samples[base + c] * LIMITER_MAKEUP * gain;
            let soft = (limited / LIMITER_CEILING).tanh() * LIMITER_CEILING;
            samples[base + c] = soft.clamp(-LIMITER_CEILING, LIMITER_CEILING);
        }
    }

    Some((samples, channels, sample_rate))
}


fn apply_distance_effect(samples: &[f32], ch: usize, sample_rate: u32) -> Vec<f32> {
    let frames = samples.len() / ch;
    if frames == 0 {
        return Vec::new();
    }
    // Filtro paso bajo de 2 polos (~680 Hz) para simular sonido lejano/amortiguado
    let cutoff = 680.0f32;
    let alpha = 1.0 - (-2.0 * PI * cutoff / sample_rate as f32).exp();
    let mut lp1 = vec![0.0f32; ch];
    let mut lp2 = vec![0.0f32; ch];

    // Eco suave (~180 ms) para sensación de espacio abierto / lejanía
    let delay_frames = (sample_rate as f32 * 0.18) as usize;
    let mut delay_buf = vec![0.0f32; delay_frames.max(1) * ch];
    let mut delay_pos = 0usize;

    let mut out = Vec::with_capacity(samples.len());
    for f in 0..frames {
        for c in 0..ch {
            let x = samples[f * ch + c];
            lp1[c] += alpha * (x - lp1[c]);
            lp2[c] += alpha * (lp1[c] - lp2[c]);
            let filtered = lp2[c];

            let d_idx = delay_pos * ch + c;
            let delayed = delay_buf[d_idx];
            delay_buf[d_idx] = filtered + delayed * 0.34;

            let wet = (filtered * 0.68 + delayed * 0.32).clamp(-LIMITER_CEILING, LIMITER_CEILING);
            out.push(wet);
        }
        delay_pos = (delay_pos + 1) % delay_frames.max(1);
    }
    out
}

fn encode_wav_pcm16(samples: &[f32], channels: u16, sample_rate: u32) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let file_len = 36 + data_len;
    let byte_rate = sample_rate * channels as u32 * 2;
    let block_align = channels * 2;

    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&file_len.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for &s in samples {
        out.extend_from_slice(&((s * 32767.0).clamp(-32767.0, 32767.0) as i16).to_le_bytes());
    }
    out
}

/// Virtualizes 5.1 / 7.1 surround into a 2-channel stereo mix because quad-snd
/// asserts `channels_count == 1 || channels_count == 2` at runtime.
fn apply_surround_virtualizer(samples: &[f32], in_ch: usize, sample_rate: u32, mode: AudioMode) -> (Vec<f32>, u16) {
    if in_ch == 0 || mode == AudioMode::Stereo {
        return (samples.to_vec(), in_ch.min(2) as u16);
    }

    let frames = samples.len() / in_ch;
    let mut out = Vec::with_capacity(frames * 2);

    let (side_gain, lfe_boost, rear_mix, rear_ms, side_ms) = match mode {
        AudioMode::Surround51 => (1.28f32, 0.22f32, 0.18f32, 0.014f32, 0.0f32),
        AudioMode::Surround71 => (1.52f32, 0.30f32, 0.22f32, 0.023f32, 0.011f32),
        AudioMode::Stereo => unreachable!(),
    };

    let lfe_alpha = 1.0 - (-2.0 * PI * 120.0 / sample_rate.max(1) as f32).exp();
    let mut lfe_state = 0.0f32;

    let rear_delay = ((sample_rate as f32 * rear_ms) as usize).max(1);
    let side_delay = ((sample_rate as f32 * side_ms) as usize).max(1);
    let mut rear_l = vec![0.0f32; rear_delay];
    let mut rear_r = vec![0.0f32; rear_delay];
    let mut side_buf = vec![0.0f32; side_delay];
    let mut r_pos = 0usize;
    let mut s_pos = 0usize;

    for f in 0..frames {
        let base = f * in_ch;
        let l = samples[base];
        let r = if in_ch > 1 { samples[base + 1] } else { l };

        // Mid/Side decomposition for wider surround soundstage
        let mid = 0.5 * (l + r);
        let side = 0.5 * (l - r) * side_gain;

        // Subtle LFE low-pass bass warmth
        lfe_state += lfe_alpha * (mid - lfe_state);
        let mid_plus_lfe = mid + lfe_state * lfe_boost;

        let dl = rear_l[r_pos];
        let dr = rear_r[r_pos];
        rear_l[r_pos] = mid + side * 0.65;
        rear_r[r_pos] = mid - side * 0.65;
        r_pos = (r_pos + 1) % rear_delay;

        let mut out_l = mid_plus_lfe + side + (dl - dr * 0.35) * rear_mix;
        let mut out_r = mid_plus_lfe - side + (dr - dl * 0.35) * rear_mix;

        // Extra side-speaker tap for 7.1
        if mode == AudioMode::Surround71 {
            let sd = side_buf[s_pos];
            side_buf[s_pos] = side;
            s_pos = (s_pos + 1) % side_delay;
            out_l += sd * 0.24;
            out_r -= sd * 0.24;
        }

        out.push(out_l.clamp(-LIMITER_CEILING, LIMITER_CEILING));
        out.push(out_r.clamp(-LIMITER_CEILING, LIMITER_CEILING));
    }

    (out, 2)
}

fn speed_up_samples(samples: &[f32], channels: usize, factor: f32) -> Vec<f32> {
    if channels == 0 || samples.is_empty() || (factor - 1.0).abs() < 0.01 {
        return samples.to_vec();
    }
    let in_frames = samples.len() / channels;
    let out_frames = ((in_frames as f32) / factor).max(1.0) as usize;
    let mut out = Vec::with_capacity(out_frames * channels);
    for f in 0..out_frames {
        let pos = f as f32 * factor;
        let idx = (pos as usize).min(in_frames.saturating_sub(1));
        let next = (idx + 1).min(in_frames.saturating_sub(1));
        let frac = pos - idx as f32;
        for c in 0..channels {
            let a = samples[idx * channels + c];
            let b = samples[next * channels + c];
            out.push(a + (b - a) * frac);
        }
    }
    out
}

async fn load_music_variants(mode: AudioMode) -> (Option<Sound>, Option<Sound>, Option<Sound>) {
    let Some(raw) = crate::resources::read_asset("Assets/Music.wav")
        .or_else(|| crate::resources::read_asset("assets/Music.wav"))
    else {
        return (None, None, None);
    };

    if let Some((limited, channels, sample_rate)) = decode_wav_and_limit(&raw) {
        let ch = channels as usize;
        // Menú: efecto de lejanía (filtro paso bajo + eco suave)
        let menu_samples = apply_distance_effect(&limited, ch, sample_rate);
        let (menu_mix, menu_ch) = apply_surround_virtualizer(&menu_samples, ch, sample_rate, mode);
        let menu_wav = encode_wav_pcm16(&menu_mix, menu_ch, sample_rate);

        // Juego: solo limitador y volumen reducido, sin cambiar velocidad ni tono
        let (norm_mix, norm_ch) = apply_surround_virtualizer(&limited, ch, sample_rate, mode);
        let normal_wav = encode_wav_pcm16(&norm_mix, norm_ch, sample_rate);

        // Peligro: música acelerada (x1.32) cuando el jugador está a punto de perder
        let panic_samples = speed_up_samples(&limited, ch, 1.32);
        let (panic_mix, panic_ch) = apply_surround_virtualizer(&panic_samples, ch, sample_rate, mode);
        let panic_wav = encode_wav_pcm16(&panic_mix, panic_ch, sample_rate);

        let menu = load_sound_from_bytes(&menu_wav).await.ok();
        let normal = load_sound_from_bytes(&normal_wav).await.ok();
        let panic = load_sound_from_bytes(&panic_wav).await.ok().or_else(|| normal.clone());
        (menu, normal, panic)
    } else {
        let fallback = load_sound_from_bytes(&raw).await.ok();
        (fallback.clone(), fallback.clone(), fallback)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MusicMode {
    Menu,
    Normal,
    Panic,
}

#[derive(Clone, Copy)]
pub enum Sfx {
    UiClick,
    Move,
    Rotate,
    Drop,
    LineClear,
    TetrisClear,
    VirusPop,
    Combo,
    CardFlip,
    CardPlace,
    Flag,
    Reveal,
    Explosion,
    GameOver,
    Victory,
}

pub struct SoundBank {
    pub music_muted: bool,
    pub sfx_muted: bool,
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub audio_mode: AudioMode,
    music_menu: Option<Sound>,
    music_normal: Option<Sound>,
    music_panic: Option<Sound>,
    active_mode: Option<MusicMode>,
    ui_click: Option<Sound>,
    move_tick: Option<Sound>,
    rotate: Option<Sound>,
    drop: Option<Sound>,
    line_clear: Option<Sound>,
    tetris_clear: Option<Sound>,
    virus_pop: Option<Sound>,
    combo: Option<Sound>,
    card_flip: Option<Sound>,
    card_place: Option<Sound>,
    flag: Option<Sound>,
    reveal: Option<Sound>,
    explosion: Option<Sound>,
    game_over: Option<Sound>,
    victory: Option<Sound>,
}

impl SoundBank {
    pub async fn new(audio_mode: AudioMode) -> Self {
        let (music_menu, music_normal, music_panic) = load_music_variants(audio_mode).await;
        let ui_click = load_wav(synth_tones(
            &[ToneSpec {
                wave: Wave::Triangle,
                freq_start: 620.0,
                freq_end: 880.0,
                duration: 0.055,
                volume: 0.28,
                attack: 0.004,
                decay_power: 1.8,
            }],
            1,
        ))
        .await;

        let move_tick = load_wav(synth_tones(
            &[ToneSpec {
                wave: Wave::Square,
                freq_start: 280.0,
                freq_end: 220.0,
                duration: 0.035,
                volume: 0.14,
                attack: 0.003,
                decay_power: 2.0,
            }],
            2,
        ))
        .await;

        let rotate = load_wav(synth_tones(
            &[ToneSpec {
                wave: Wave::Triangle,
                freq_start: 420.0,
                freq_end: 660.0,
                duration: 0.06,
                volume: 0.22,
                attack: 0.004,
                decay_power: 1.5,
            }],
            3,
        ))
        .await;

        let drop = load_wav(synth_tones(
            &[ToneSpec {
                wave: Wave::Sine,
                freq_start: 210.0,
                freq_end: 68.0,
                duration: 0.11,
                volume: 0.36,
                attack: 0.003,
                decay_power: 1.4,
            }],
            4,
        ))
        .await;

        let line_clear = load_wav(synth_tones(
            &[
                ToneSpec { wave: Wave::Square, freq_start: 523.25, freq_end: 523.25, duration: 0.06, volume: 0.20, attack: 0.004, decay_power: 1.2 },
                ToneSpec { wave: Wave::Square, freq_start: 659.25, freq_end: 659.25, duration: 0.06, volume: 0.20, attack: 0.004, decay_power: 1.2 },
                ToneSpec { wave: Wave::Square, freq_start: 783.99, freq_end: 783.99, duration: 0.12, volume: 0.24, attack: 0.004, decay_power: 1.5 },
            ],
            5,
        ))
        .await;

        let tetris_clear = load_wav(synth_tones(
            &[
                ToneSpec { wave: Wave::Square, freq_start: 523.25, freq_end: 523.25, duration: 0.07, volume: 0.22, attack: 0.004, decay_power: 1.1 },
                ToneSpec { wave: Wave::Square, freq_start: 659.25, freq_end: 659.25, duration: 0.07, volume: 0.22, attack: 0.004, decay_power: 1.1 },
                ToneSpec { wave: Wave::Square, freq_start: 783.99, freq_end: 783.99, duration: 0.07, volume: 0.22, attack: 0.004, decay_power: 1.1 },
                ToneSpec { wave: Wave::Saw, freq_start: 1046.5, freq_end: 1080.0, duration: 0.22, volume: 0.24, attack: 0.006, decay_power: 1.6 },
            ],
            6,
        ))
        .await;

        let virus_pop = load_wav(synth_tones(
            &[
                ToneSpec { wave: Wave::Sine, freq_start: 300.0, freq_end: 950.0, duration: 0.07, volume: 0.28, attack: 0.003, decay_power: 1.2 },
                ToneSpec { wave: Wave::Triangle, freq_start: 740.0, freq_end: 1200.0, duration: 0.08, volume: 0.22, attack: 0.003, decay_power: 1.8 },
            ],
            7,
        ))
        .await;

        let combo = load_wav(synth_tones(
            &[
                ToneSpec { wave: Wave::Triangle, freq_start: 587.33, freq_end: 587.33, duration: 0.06, volume: 0.24, attack: 0.003, decay_power: 1.2 },
                ToneSpec { wave: Wave::Triangle, freq_start: 880.0, freq_end: 1174.66, duration: 0.14, volume: 0.28, attack: 0.004, decay_power: 1.5 },
            ],
            8,
        ))
        .await;

        let card_flip = load_wav(synth_tones(
            &[ToneSpec {
                wave: Wave::Noise,
                freq_start: 900.0,
                freq_end: 400.0,
                duration: 0.045,
                volume: 0.16,
                attack: 0.005,
                decay_power: 2.2,
            }],
            99,
        ))
        .await;

        let card_place = load_wav(synth_tones(
            &[ToneSpec {
                wave: Wave::Triangle,
                freq_start: 260.0,
                freq_end: 110.0,
                duration: 0.055,
                volume: 0.24,
                attack: 0.002,
                decay_power: 2.2,
            }],
            10,
        ))
        .await;

        let flag = load_wav(synth_tones(
            &[ToneSpec {
                wave: Wave::Sine,
                freq_start: 760.0,
                freq_end: 1020.0,
                duration: 0.075,
                volume: 0.22,
                attack: 0.003,
                decay_power: 1.8,
            }],
            11,
        ))
        .await;

        let reveal = load_wav(synth_tones(
            &[ToneSpec {
                wave: Wave::Sine,
                freq_start: 480.0,
                freq_end: 560.0,
                duration: 0.04,
                volume: 0.16,
                attack: 0.002,
                decay_power: 2.0,
            }],
            12,
        ))
        .await;

        let explosion = load_wav(synth_tones(
            &[
                ToneSpec { wave: Wave::Noise, freq_start: 180.0, freq_end: 40.0, duration: 0.35, volume: 0.42, attack: 0.005, decay_power: 1.5 },
                ToneSpec { wave: Wave::Saw, freq_start: 140.0, freq_end: 36.0, duration: 0.25, volume: 0.30, attack: 0.004, decay_power: 1.8 },
            ],
            777,
        ))
        .await;

        let game_over = load_wav(synth_tones(
            &[
                ToneSpec { wave: Wave::Saw, freq_start: 392.0, freq_end: 370.0, duration: 0.14, volume: 0.20, attack: 0.005, decay_power: 1.2 },
                ToneSpec { wave: Wave::Saw, freq_start: 349.23, freq_end: 330.0, duration: 0.14, volume: 0.20, attack: 0.005, decay_power: 1.2 },
                ToneSpec { wave: Wave::Saw, freq_start: 293.66, freq_end: 240.0, duration: 0.30, volume: 0.24, attack: 0.005, decay_power: 1.5 },
            ],
            14,
        ))
        .await;

        let victory = load_wav(synth_tones(
            &[
                ToneSpec { wave: Wave::Square, freq_start: 523.25, freq_end: 523.25, duration: 0.09, volume: 0.20, attack: 0.004, decay_power: 1.1 },
                ToneSpec { wave: Wave::Square, freq_start: 659.25, freq_end: 659.25, duration: 0.09, volume: 0.20, attack: 0.004, decay_power: 1.1 },
                ToneSpec { wave: Wave::Square, freq_start: 783.99, freq_end: 783.99, duration: 0.09, volume: 0.20, attack: 0.004, decay_power: 1.1 },
                ToneSpec { wave: Wave::Square, freq_start: 1046.5, freq_end: 1046.5, duration: 0.28, volume: 0.24, attack: 0.005, decay_power: 1.4 },
            ],
            15,
        ))
        .await;

        Self {
            music_muted: false,
            sfx_muted: false,
            music_volume: 1.0,
            sfx_volume: 1.0,
            audio_mode,
            music_menu,
            music_normal,
            music_panic,
            active_mode: None,
            ui_click,
            move_tick,
            rotate,
            drop,
            line_clear,
            tetris_clear,
            virus_pop,
            combo,
            card_flip,
            card_place,
            flag,
            reveal,
            explosion,
            game_over,
            victory,
        }
    }

    pub async fn reload_music_for_mode(&mut self, mode: AudioMode) {
        if self.audio_mode == mode {
            return;
        }
        let prev_mode = self.active_mode;
        if let Some(pm) = prev_mode {
            let (prev_sound, _) = self.mode_track_and_vol(pm);
            if let Some(s) = prev_sound {
                stop_sound(s);
            }
        }
        self.audio_mode = mode;
        let (menu, normal, panic) = load_music_variants(mode).await;
        self.music_menu = menu;
        self.music_normal = normal;
        self.music_panic = panic;
        self.active_mode = None;
        if let Some(pm) = prev_mode {
            self.set_music_mode(pm);
        }
    }

    fn mode_track_and_vol(&self, mode: MusicMode) -> (&Option<Sound>, f32) {
        match mode {
            MusicMode::Menu => (&self.music_menu, MUSIC_VOL_MENU),
            MusicMode::Normal => (&self.music_normal, MUSIC_VOL_NORMAL),
            MusicMode::Panic => (&self.music_panic, MUSIC_VOL_PANIC),
        }
    }

    fn apply_music_volume(&self) {
        if let Some(mode) = self.active_mode {
            let (sound, base_vol) = self.mode_track_and_vol(mode);
            if let Some(s) = sound {
                let v = if self.music_muted {
                    0.0
                } else {
                    base_vol * self.music_volume
                };
                set_sound_volume(s, v);
            }
        }
    }

    pub fn set_music_mode(&mut self, mode: MusicMode) {
        if self.active_mode == Some(mode) {
            return;
        }
        if let Some(prev) = self.active_mode {
            let (prev_sound, _) = self.mode_track_and_vol(prev);
            if let Some(s) = prev_sound {
                stop_sound(s);
            }
        }
        let (next_sound, base_vol) = self.mode_track_and_vol(mode);
        if let Some(s) = next_sound {
            play_sound(
                s,
                PlaySoundParams {
                    looped: true,
                    volume: if self.music_muted {
                        0.0
                    } else {
                        base_vol * self.music_volume
                    },
                },
            );
        }
        self.active_mode = Some(mode);
    }

    pub fn stop_music(&mut self) {
        if let Some(prev) = self.active_mode.take() {
            let (prev_sound, _) = self.mode_track_and_vol(prev);
            if let Some(s) = prev_sound {
                stop_sound(s);
            }
        }
    }

    pub fn set_music_volume(&mut self, vol: f32) {
        self.music_volume = vol.clamp(0.0, 1.0);
        self.apply_music_volume();
    }

    pub fn set_sfx_volume(&mut self, vol: f32) {
        self.sfx_volume = vol.clamp(0.0, 1.0);
    }

    pub fn toggle_music(&mut self) {
        self.music_muted = !self.music_muted;
        self.apply_music_volume();
    }

    pub fn toggle_sfx(&mut self) {
        self.sfx_muted = !self.sfx_muted;
    }

    pub fn play(&self, sfx: Sfx) {
        if self.sfx_muted || self.sfx_volume <= 0.001 {
            return;
        }
        let sound = match sfx {
            Sfx::UiClick => &self.ui_click,
            Sfx::Move => &self.move_tick,
            Sfx::Rotate => &self.rotate,
            Sfx::Drop => &self.drop,
            Sfx::LineClear => &self.line_clear,
            Sfx::TetrisClear => &self.tetris_clear,
            Sfx::VirusPop => &self.virus_pop,
            Sfx::Combo => &self.combo,
            Sfx::CardFlip => &self.card_flip,
            Sfx::CardPlace => &self.card_place,
            Sfx::Flag => &self.flag,
            Sfx::Reveal => &self.reveal,
            Sfx::Explosion => &self.explosion,
            Sfx::GameOver => &self.game_over,
            Sfx::Victory => &self.victory,
        };
        if let Some(s) = sound {
            play_sound(
                s,
                PlaySoundParams {
                    looped: false,
                    volume: 0.65 * self.sfx_volume,
                },
            );
        }
    }
}
