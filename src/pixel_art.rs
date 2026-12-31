//! Control centralizado del efecto Pixel Art para las imágenes del juego.
//!
//! Ajusta las constantes de abajo para regular la intensidad del efecto sin
//! tocar el resto del código. Tras modificar cualquier valor, recompila con:
//! `cargo run --release`

use macroquad::prelude::*;

/// Activa (`true`) o desactiva (`false`) el efecto pixel art en todas las imágenes.
pub const ENABLED: bool = true;

/// Tamaño del bloque de píxel para los fondos (1 = sin pixelar, 4–12 = más pixelado).
pub const BACKGROUND_PIXEL_SIZE: u32 = 2;

/// Tamaño del bloque de píxel para las viñetas del cómic de intro (1 = sin pixelar, 4–12 = más pixelado).
pub const INTRO_PIXEL_SIZE: u32 = 4;

/// Tamaño mínimo del bloque de píxel para el avatar del jugador.
/// Si [`AVATAR_TARGET_HEIGHT`] es mayor que 0, se escala automáticamente según la
/// resolución real de `Avatar.png` para que el efecto siempre se note.
pub const AVATAR_PIXEL_SIZE: u32 = 6;

/// Resolución vertical aproximada de la cuadrícula pixel art para el avatar.
/// - `0` = usar únicamente [`AVATAR_PIXEL_SIZE`] en píxeles de imagen.
/// - `64`–`120` = pixel art bien definido sin importar qué tan grande sea la imagen original.
pub const AVATAR_TARGET_HEIGHT: u32 = 205;

/// Tamaño del bloque de píxel para el logo de imagen (si existe en `Assets/`).
pub const LOGO_PIXEL_SIZE: u32 = 4;

/// Niveles de color por canal RGB (cuantización / paleta retro).
/// - `0` = sin cuantización (colores originales de 24 bits).
/// - `6` a `16` = aspecto retro más marcado.
/// - `20` a `24` = pixel art suave con buena transición de color.
pub const COLOR_LEVELS: u8 = 20;

/// Filtro de escalado que debe aplicarse a las texturas.
/// Usa `Nearest` con el efecto activo para que los píxeles se vean nítidos.
pub fn texture_filter() -> FilterMode {
    if ENABLED {
        FilterMode::Nearest
    } else {
        FilterMode::Linear
    }
}

/// Calcula el tamaño de bloque efectivo para el avatar según su altura real.
pub fn avatar_block_size(img_height: u16) -> u32 {
    if AVATAR_TARGET_HEIGHT > 0 {
        ((img_height as u32) / AVATAR_TARGET_HEIGHT)
            .max(AVATAR_PIXEL_SIZE)
            .max(1)
    } else {
        AVATAR_PIXEL_SIZE.max(1)
    }
}

/// Aplica el efecto pixel art específico al avatar (resolución-independiente).
pub fn apply_to_avatar(img: &mut Image) {
    let block = avatar_block_size(img.height);
    apply_to_image(img, block);
}

/// Cuantiza un canal de color (0..=255) al número de niveles configurado.
#[inline]
fn quantize_channel(value: u8, levels: u8) -> u8 {
    if levels <= 1 {
        return value;
    }
    let max_idx = (levels - 1) as f32;
    let step = ((value as f32 / 255.0) * max_idx).round();
    ((step / max_idx) * 255.0).round().clamp(0.0, 255.0) as u8
}

/// Aplica un efecto pixel art *en el lugar* conservando el ancho y alto exactos
/// de la imagen (necesario para que `Texture2D::update` en el avatar funcione
/// sin cambiar dimensiones).
///
/// Para cada bloque `pixel_size x pixel_size`, calcula el color promedio
/// ponderado por alfa, aplica cuantización opcional con [`COLOR_LEVELS`] y
/// rellena todo el bloque con ese color.
pub fn apply_to_image(img: &mut Image, pixel_size: u32) {
    if !ENABLED {
        return;
    }
    let block = pixel_size.max(1);
    let use_quant = COLOR_LEVELS > 1;
    if block == 1 && !use_quant {
        return;
    }

    let w = img.width as usize;
    let h = img.height as usize;
    if w == 0 || h == 0 {
        return;
    }

    let b = block as usize;
    let bytes = &mut img.bytes;

    let mut by = 0;
    while by < h {
        let y_end = (by + b).min(h);
        let mut bx = 0;
        while bx < w {
            let x_end = (bx + b).min(w);

            let mut sum_r: u64 = 0;
            let mut sum_g: u64 = 0;
            let mut sum_b: u64 = 0;
            let mut sum_a: u64 = 0;
            let mut count: u64 = 0;

            for y in by..y_end {
                let row = y * w;
                for x in bx..x_end {
                    let i = (row + x) * 4;
                    let a = bytes[i + 3] as u64;
                    sum_r += bytes[i] as u64 * a;
                    sum_g += bytes[i + 1] as u64 * a;
                    sum_b += bytes[i + 2] as u64 * a;
                    sum_a += a;
                    count += 1;
                }
            }

            let (mut r, mut g, mut bl, a_out) = if sum_a == 0 {
                (0u8, 0u8, 0u8, 0u8)
            } else {
                let avg_r = (sum_r / sum_a).min(255) as u8;
                let avg_g = (sum_g / sum_a).min(255) as u8;
                let avg_b = (sum_b / sum_a).min(255) as u8;
                let avg_a = (sum_a / count).min(255) as u8;
                (avg_r, avg_g, avg_b, avg_a)
            };

            if use_quant && a_out > 0 {
                r = quantize_channel(r, COLOR_LEVELS);
                g = quantize_channel(g, COLOR_LEVELS);
                bl = quantize_channel(bl, COLOR_LEVELS);
            }

            for y in by..y_end {
                let row = y * w;
                for x in bx..x_end {
                    let i = (row + x) * 4;
                    bytes[i] = r;
                    bytes[i + 1] = g;
                    bytes[i + 2] = bl;
                    bytes[i + 3] = a_out;
                }
            }

            bx += b;
        }
        by += b;
    }
}
