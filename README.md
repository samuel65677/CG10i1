# Casual Games 10 in 1 (CG10i1)

Colección de 10 juegos clásicos en Rust con gráficos y sonidos sintetizados, construida con `macroquad`.

## Juegos incluidos
1. **Tetris**: Bolsa de 7 piezas, pieza fantasma, guardar pieza (`C`/`Shift`), vista de siguientes 3 piezas, niveles y récord.
2. **Solitario (Klondike)**: Cartas dibujadas por código, arrastrar y soltar, doble clic o clic derecho para enviar a la base, deshacer (`Z`) y botón de auto-completar.
3. **Buscaminas**: 3 dificultades (Fácil 9×9, Medio 16×16, Experto 24×16), primer clic siempre seguro, banderas con clic derecho y apertura en acorde.
4. **Dr. Cápsula** *(variante estilo Dr. Mario)*: Frasco 8×16, cápsulas bicolores, virus animados de 3 colores, eliminación de 4 en línea, gravedad en cascada y combos, niveles 1–20.
5. **Block Blast**: Tablero 8×8 con colocación de bloques, líneas horizontales/verticales y combos.
6. **Chess**: Ajedrez contra IA.
7. **Checkers**: Damas contra IA.
8. **Pong**: Clásico Pong contra IA.
9. **Breakout**: Rompeladrillos con niveles.
10. **Space Invaders**: Oleadas de invasores espaciales.

## Cómo ejecutarlo
En esta carpeta, abre una terminal (PowerShell) y ejecuta:

```powershell
cargo run --release
```

## Controles globales
- `1`–`4`: Abrir un juego desde el menú principal.
- `M`: Activar / silenciar sonido procedural.
- `Esc`: Volver al menú principal.
- `R`: Reiniciar la partida actual.
