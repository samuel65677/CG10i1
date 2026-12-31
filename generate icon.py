from PIL import Image, ImageDraw

# Tamaño nativo del sprite (cuadrícula pixel art) y salida final 4K
GRID_SIZE = 128
OUTPUT_SIZE = 4096
SCALE = OUTPUT_SIZE // GRID_SIZE  # 32x por píxel

# Paleta retro (inspirada en controles clásicos)
PALETTE = {
    "bg_dark": (24, 26, 38, 255),
    "bg_grid": (32, 35, 50, 255),
    "outline": (14, 15, 22, 255),
    "shell": (214, 214, 224, 255),
    "shell_hi": (238, 238, 246, 255),
    "shell_sh": (162, 164, 180, 255),
    "panel": (62, 66, 92, 255),
    "panel_sh": (42, 45, 66, 255),
    "dpad": (36, 38, 52, 255),
    "dpad_hi": (58, 62, 82, 255),
    "btn_a": (218, 56, 78, 255),
    "btn_b": (236, 178, 48, 255),
    "btn_x": (68, 128, 232, 255),
    "btn_y": (58, 184, 112, 255),
    "start_sel": (118, 122, 144, 255),
    "cable": (48, 50, 68, 255),
    "cable_hi": (82, 86, 112, 255),
}


def rect_px(draw: ImageDraw.ImageDraw, x0: int, y0: int, x1: int, y1: int, color):
    """Dibuja un rectángulo inclusivo en coordenadas de píxel."""
    draw.rectangle([x0, y0, x1, y1], fill=color)


def draw_rounded_shell(draw: ImageDraw.ImageDraw):
    # Cable superior saliendo del centro
    rect_px(draw, 61, 4, 66, 24, PALETTE["outline"])
    rect_px(draw, 62, 4, 65, 24, PALETTE["cable"])
    rect_px(draw, 63, 4, 63, 24, PALETTE["cable_hi"])

    # Cuerpo principal (bordes escalonados)
    x0, y0, x1, y1 = 14, 38, 113, 90
    rect_px(draw, x0 + 4, y0 - 2, x1 - 4, y1 + 2, PALETTE["outline"])
    rect_px(draw, x0 + 2, y0, x1 - 2, y1, PALETTE["outline"])
    rect_px(draw, x0, y0 + 3, x1, y1 - 3, PALETTE["outline"])

    # Relleno de carcasa
    rect_px(draw, x0 + 4, y0, x1 - 4, y1, PALETTE["shell"])
    rect_px(draw, x0 + 2, y0 + 2, x1 - 2, y1 - 2, PALETTE["shell"])
    rect_px(draw, x0 + 1, y0 + 4, x1 - 1, y1 - 4, PALETTE["shell"])

    # Bisel superior (luz)
    rect_px(draw, x0 + 4, y0 + 1, x1 - 4, y0 + 3, PALETTE["shell_hi"])
    rect_px(draw, x0 + 3, y0 + 3, x1 - 3, y0 + 4, PALETTE["shell_hi"])

    # Sombra inferior
    rect_px(draw, x0 + 3, y1 - 3, x1 - 3, y1 - 1, PALETTE["shell_sh"])
    rect_px(draw, x0 + 5, y1 - 1, x1 - 5, y1, PALETTE["shell_sh"])

    # Panel central oscuro (Select / Start)
    rect_px(draw, 50, 50, 77, 77, PALETTE["panel_sh"])
    rect_px(draw, 51, 51, 76, 75, PALETTE["panel"])


def draw_dpad(draw: ImageDraw.ImageDraw, cx: int = 33, cy: int = 64):
    # Sombra base
    rect_px(draw, cx - 4, cy - 13, cx + 4, cy + 13, PALETTE["outline"])
    rect_px(draw, cx - 13, cy - 4, cx + 13, cy + 4, PALETTE["outline"])

    # Cuerpo de la cruceta
    rect_px(draw, cx - 3, cy - 12, cx + 3, cy + 12, PALETTE["dpad"])
    rect_px(draw, cx - 12, cy - 3, cx + 12, cy + 3, PALETTE["dpad"])

    # Resaltado sutil
    rect_px(draw, cx - 2, cy - 11, cx + 2, cy - 9, PALETTE["dpad_hi"])
    rect_px(draw, cx - 11, cy - 2, cx - 9, cy + 2, PALETTE["dpad_hi"])
    rect_px(draw, cx - 2, cy - 2, cx + 2, cy + 2, PALETTE["dpad_hi"])


def draw_circle_button(draw: ImageDraw.ImageDraw, cx: int, cy: int, color):
    # Contorno
    rect_px(draw, cx - 4, cy - 5, cx + 4, cy + 5, PALETTE["outline"])
    rect_px(draw, cx - 5, cy - 4, cx + 5, cy + 4, PALETTE["outline"])
    # Botón
    rect_px(draw, cx - 4, cy - 4, cx + 4, cy + 4, color)
    # Brillo especular
    rect_px(draw, cx - 3, cy - 3, cx - 1, cy - 2, (255, 255, 255, 190))


def draw_start_select(draw: ImageDraw.ImageDraw):
    for x in (54, 67):
        rect_px(draw, x, 64, x + 7, 68, PALETTE["outline"])
        rect_px(draw, x + 1, 65, x + 6, 67, PALETTE["start_sel"])


def main():
    canvas = Image.new("RGBA", (GRID_SIZE, GRID_SIZE), PALETTE["bg_dark"])
    draw = ImageDraw.Draw(canvas)

    # Fondo sutil de cuadrícula retro
    for y in range(0, GRID_SIZE, 8):
        draw.line([(0, y), (GRID_SIZE, y)], fill=PALETTE["bg_grid"])
    for x in range(0, GRID_SIZE, 8):
        draw.line([(x, 0), (x, GRID_SIZE)], fill=PALETTE["bg_grid"])

    draw_rounded_shell(draw)
    draw_dpad(draw, 33, 64)
    draw_start_select(draw)

    # Grupo de 4 botones (X, Y, A, B en rombo)
    draw_circle_button(draw, 94, 53, PALETTE["btn_x"])
    draw_circle_button(draw, 84, 63, PALETTE["btn_y"])
    draw_circle_button(draw, 104, 63, PALETTE["btn_a"])
    draw_circle_button(draw, 94, 73, PALETTE["btn_b"])

    # Escalado exacto sin interpolación para conservar bordes nítidos
    final_img = canvas.resize((OUTPUT_SIZE, OUTPUT_SIZE), Image.Resampling.NEAREST)
    output_path = "control_videojuegos_4096x4096.png"
    final_img.save(output_path, format="PNG", optimize=True)
    print(f"Guardado: {output_path} ({final_img.size[0]}x{final_img.size[1]})")


if __name__ == "__main__":
    main()