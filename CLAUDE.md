# FerrisPE

Aplicación de escritorio (Rust + egui/eframe 0.35) para aprender Rust: 18 sesiones con teoría, Code Lab y evaluación. Todo el contenido y la comunicación con el usuario van en **español**.

## Comandos

```bash
cargo run                                   # abrir la app
cargo fmt --check                           # formato (lo exige la CI)
cargo clippy --all-targets -- -D warnings   # lints (lo exige la CI)
cargo test                                  # incluye la prueba de humo de todas las pantallas
python3 .claude/skills/egui-design/scripts/audit.py   # auditoría de diseño
cargo test capturas -- --ignored            # capturas de pantalla en target/capturas/
```

Antes de dar un cambio por terminado, deben pasar los tres comandos de verificación.

## Arquitectura

Detalle completo en `docs/ARCHITECTURE.md`. Lo imprescindible:

- `app/` shell · `sessions/` currículo · `tools/` herramientas · `ui/` sistema de diseño · `core/` tipos puros · `services/` disco, procesos y red.
- Cada sesión implementa el trait `Session` y se registra en `SessionRegistry::new()` (ese orden es el del curso). No toques la barra lateral ni el router para añadir una sesión.
- Una sesión recibe solo `&mut AppContext`; su estado propio vive en su struct. Una sesión no importa de otra.
- Los retos del Code Lab son datos (`challenges.rs`), no código de UI. Pistas, solución, criterios y salida esperada van en `Challenge::support`; la teoría usa los componentes de `ui::reading`.
- El profesor IA (`core/ai.rs`, `services/ai.rs`, `app/chat.rs`) se conecta por la CLI del estudiante (`claude`/`codex`), una clave API (Anthropic/OpenAI) u Ollama. La clave va en `services/secrets.rs` (archivo 0600), nunca en `session.json`.
- Nada de red ni procesos en el hilo de la interfaz: `services::tasks::TaskManager` o un hilo con canal.

## Diseño

- Usa la skill `egui-design` para cualquier cambio visual.
- Dos modos: Noche Rust (oscuro, por defecto) y Papel (claro), en `src/ui/palette.rs`. Colores siempre por rol (`Colors::text()`…); nunca `Color32::WHITE` ni literales fuera de las zonas siempre oscuras (Code Lab, terminal, portada).
- Colores de `ui::Colors` y tamaños de `ui::TextSize` (`src/ui/theme.rs`). `tests/design_tokens.rs` falla ante literales de color (zonas migradas) o de tamaño (todo `src/`).
- `cargo test no_text_is_clipped` garantiza que ningún texto se corta desde `MIN_WINDOW_SIZE` (800×600) hacia arriba, zoom incluido.
- No ves la ventana, pero puedes renderizarla: genera capturas y míralas antes y después de un cambio visual.

## Otros

- `legacy/` es código apartado que **no se compila**; no lo uses como referencia de estilo.
- El repo y la carpeta local aún se llaman `ferriskey`; el paquete es `ferrispe`.
