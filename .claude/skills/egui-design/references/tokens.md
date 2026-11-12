# Tokens de diseño

Los tokens son los únicos valores visuales que el código de vistas puede usar. Viven en `src/ui/theme.rs`. Aquí está el conjunto propuesto para FerrisPE, partiendo de los colores que la app ya usa más (lo midió `scripts/audit.py`).

## Color: por rol, no por tono

Nombra por **función**, no por apariencia (`SURFACE`, no `DARK_BLUE_2`). Así se puede cambiar el tono sin tocar las vistas.

| Rol | Uso | Valor actual más cercano |
|---|---|---|
| `BG_APP` | fondo de la ventana y barras | `(13, 15, 19)` |
| `BG_CANVAS` | fondo del panel central y del Code Lab | `(10, 14, 22)` / `(20, 22, 27)` |
| `SURFACE` | tarjetas, campos, bloques de código | `(14, 18, 26)` / `(22, 28, 38)` |
| `SURFACE_HOVER` | superficie con el cursor encima | `(24, 32, 46)` |
| `BORDER` | separadores y bordes en reposo | `(35, 48, 70)` / `(45, 60, 90)` |
| `TEXT` | cuerpo | `(205, 215, 230)` |
| `TEXT_MUTED` | apoyo, etiquetas | `(160, 180, 205)` |
| `TEXT_DIM` | pistas y deshabilitado | `(120, 135, 155)` |
| `ACCENT` | acción principal y elemento activo | naranja `(255, 160, 50)` |
| `ACCENT_ALT` | enlaces, información, selección | cian `(100, 200, 255)` |
| `SUCCESS` / `WARNING` / `DANGER` | estados | verde `(0, 200, 120)` y los del tema |

Reglas: un acento principal por pantalla; los estados siempre acompañan al color con un icono o un texto; todo texto sobre su fondo cumple 4.5:1 (el script lo calcula).

## Tipografía: escala corta con nombre

Implementada en `ui::TextSize` (antes había 19 tamaños; ahora 8):

| Token | px | Uso |
|---|---|---|
| `CAPTION` | 11.5 | pies, metadatos, chips, badges |
| `SMALL` | 12.5 | apoyo, celdas de tabla, código en línea |
| `BODY` | 13.5 | texto corrido |
| `LEAD` | 15 | entradilla, título de tarjeta, barra superior |
| `SUBHEADING` | 17 | subtítulos de sección |
| `HEADING` | 20 | títulos de sección y de reto |
| `TITLE` | 24 | título de sesión, logotipo |
| `DISPLAY` | 28 | portada |

Diferencia los niveles por tamaño **y** peso **y** color; un salto de 0.5 px no es jerarquía. Recuerda que `.strong()` en egui solo cambia el color.

## Espaciado

Escala de 4 px: `XS 4`, `SM 8`, `MD 12`, `LG 16`, `XL 24`. Los `add_space(7.0)` sueltos se redondean a la escala. Radios: `RADIUS_SM 4`, `RADIUS_MD 8`.

## Cómo migrar sin romper nada

1. Añade los tokens al tema **sin quitar** los antiguos.
2. Sustituye por pantalla, empezando por `ui/` y `app/layout/`; pasa `cargo test` en cada paso.
3. Fusiona un casi duplicado solo cuando veas la pantalla: si dos grises se parecen pero uno es un borde y otro un fondo, eran roles distintos y merecen tokens distintos.
4. Al terminar una zona, añádela a `MIGRADAS` en `tests/design_tokens.rs`. El objetivo final es que la lista sea simplemente `src/` (salvo `ui/theme.rs`).

## Estado de la migración

- Hecho: `src/app/mod.rs` y `src/app/layout/` (barra lateral, superior y de estado), con tokens de rol que conservan los valores originales.
- Pendiente de revisión visual: fusionar casi duplicados del armazón (`SHELL_DIVIDER` frente a `SHELL_DIVIDER_NAV`, `STATUS_VERSION` frente a `TEXT_DIM`, `STATUS_FILE` frente a `ORANGE_RUST`).
- Hecho: tamaños de texto en todo `src/` (escala `TextSize`), protegidos por test.
- Pendiente: colores de `src/ui/`, herramientas y sesiones; peso tipográfico real (negrita y cuerpo Regular).
