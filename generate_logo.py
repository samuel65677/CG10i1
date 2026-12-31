#!/usr/bin/env python3
"""
Generador vectorial (SVG) del logo exacto del menu de "Casual Games 10 in 1".
Reproduce fielmente el lockup de `draw_game_logo()` en `src/main.rs`:
  - Linea 1: "CASUAL GAMES" en blanco (#FFFFFF)
  - Linea 2: "10 IN 1" en verde AERO_LIME (#5CE06B)
  - Sombra suave azul oscura (#031429) como en el menu
  - Opcionalmente la linea divisoria cian ACCENT (#3DCCFF) de debajo del logo
- 100% vectorial (SVG puro, sin pixel art, sin dependencias externas).
- Fondo transparente listo para portadas.

Uso:
    python generate_logo.py
    python generate_logo.py --out Assets/Logo_Cover.svg
    python generate_logo.py --no-line
    python generate_logo.py --bg --out Assets/Logo_Cover_Preview.svg
"""

import argparse
from pathlib import Path

# Colores exactos tomados de src/ui.rs y src/main.rs
WHITE = "#FFFFFF"
AERO_LIME = "#5CE06B"   # Color::new(0.36, 0.88, 0.42, 1.0)
ACCENT = "#3DCCFF"      # Color::new(0.24, 0.80, 1.00, 1.0)
SHADOW = "#031429"      # Color::new(0.01, 0.08, 0.16, 0.72)
BG_TOP = "#0B3A63"
BG_BOT = "#0F4778"


def build_svg(include_line: bool = True, include_bg: bool = False) -> str:
    # Proporciones exactas del menu: line1_size = 54, line2_size = 64 (escala x3 para portada nitida)
    width = 1600
    height = 560 if include_line else 500
    cx = width / 2

    line1_size = 162  # 54 * 3
    line2_size = 192  # 64 * 3
    line1_y = 215
    line2_y = line1_y + int(line2_size * 0.92)  # mismo espaciado que el menu

    # Desplazamiento proporcional de la sombra (2.5 * 3 = 7.5)
    sd = 7.5

    bg_xml = ""
    if include_bg:
        bg_xml = f"""
  <defs>
    <linearGradient id="menuBg" x1="0%" y1="0%" x2="0%" y2="100%">
      <stop offset="0%" stop-color="{BG_TOP}"/>
      <stop offset="100%" stop-color="{BG_BOT}"/>
    </linearGradient>
  </defs>
  <rect width="{width}" height="{height}" fill="url(#menuBg)"/>
"""

    line_xml = ""
    if include_line:
        line_w = 1020  # 340 * 3, mismo ancho relativo que en draw_home()
        line_x1 = cx - line_w / 2
        line_x2 = cx + line_w / 2
        line_y = line2_y + 72
        line_xml = f"""
  <!-- Linea divisoria cian ACCENT del menu -->
  <line x1="{line_x1:.1f}" y1="{line_y}" x2="{line_x2:.1f}" y2="{line_y}"
        stroke="{ACCENT}" stroke-width="5" stroke-linecap="round"/>
"""

    font_family = "'Segoe UI', 'Helvetica Neue', Arial, 'Liberation Sans', 'DejaVu Sans', sans-serif"

    return f"""<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg"
     viewBox="0 0 {width} {height}"
     width="{width}"
     height="{height}"
     role="img"
     aria-label="Casual Games 10 in 1">{bg_xml}
  <!-- Sombra proyectada exacta del menu -->
  <text x="{cx + sd:.1f}" y="{line1_y + sd:.1f}"
        text-anchor="middle"
        font-family="{font_family}"
        font-size="{line1_size}"
        font-weight="800"
        letter-spacing="2"
        fill="{SHADOW}"
        fill-opacity="0.72">CASUAL GAMES</text>
  <text x="{cx + sd:.1f}" y="{line2_y + sd:.1f}"
        text-anchor="middle"
        font-family="{font_family}"
        font-size="{line2_size}"
        font-weight="800"
        letter-spacing="3"
        fill="{SHADOW}"
        fill-opacity="0.72">10 IN 1</text>

  <!-- Texto principal vectorial (sin pixel art) -->
  <text x="{cx:.1f}" y="{line1_y}"
        text-anchor="middle"
        font-family="{font_family}"
        font-size="{line1_size}"
        font-weight="800"
        letter-spacing="2"
        fill="{WHITE}">CASUAL GAMES</text>
  <text x="{cx:.1f}" y="{line2_y}"
        text-anchor="middle"
        font-family="{font_family}"
        font-size="{line2_size}"
        font-weight="800"
        letter-spacing="3"
        fill="{AERO_LIME}">10 IN 1</text>
{line_xml}</svg>
"""


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Genera el logo vectorial SVG exacto del menu de Casual Games 10 in 1."
    )
    parser.add_argument(
        "--out",
        default="Assets/Logo_Cover.svg",
        help="Ruta del archivo SVG de salida (por defecto: Assets/Logo_Cover.svg)",
    )
    parser.add_argument(
        "--no-line",
        action="store_true",
        help="Omite la linea divisoria cian de debajo del titulo",
    )
    parser.add_argument(
        "--bg",
        action="store_true",
        help="Incluye el fondo azul del menu para previsualizacion",
    )
    args = parser.parse_args()

    out_path = Path(args.out)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(
        build_svg(include_line=not args.no_line, include_bg=args.bg),
        encoding="utf-8",
    )
    print(f"Logo vectorial del menu generado en: {out_path.resolve()}")


if __name__ == "__main__":
    main()
