# Guía: cómo se construye la interfaz de FerrisPE

Lo aprendido al rediseñar la app (portada, teoría, Code Lab, configuración, profesor IA), en el orden en que conviene hacerlo. Está escrito para repetirlo en otra pantalla o en otro proyecto egui.

## 1. El orden de trabajo

1. **Maqueta antes que código.** Se dibuja en el lienzo de Design (HTML) y se elige entre 2-3 alternativas. Cambiar una maqueta cuesta minutos; cambiar una pantalla de egui, horas. Así se eligieron la portada «Ruta», el Code Lab «D» y el profesor A+B.
2. **Tokens.** Colores por rol (`Colors::text()`…) en `src/ui/theme.rs` y `palette.rs`, y escala de texto (`TextSize`). Sin literales `Color32::from_rgb` ni `.size(13.5)` en las vistas.
3. **Componentes en `src/ui/`.** Reciben datos y devuelven `Response`; no deciden colores. Las sesiones solo los componen.
4. **Shell** (`src/app/`): paneles fijos, router, modales.
5. **Pantallas.** Una a una, de la más reutilizada a la menos.
6. **Contenido como datos** (`challenges.rs`), no como código de UI: así 16 sesiones ganan el rediseño sin tocarlas.
7. **Pruebas que protegen el diseño** (sección 4) y **capturas** revisadas a ojo antes de commitear.
8. **Un commit por fase**, con `fmt`, `clippy -D warnings` y `test` en verde.

## 2. Lecciones de egui (modo inmediato)

- **No hay hoja de estilos.** La coherencia solo existe si se centraliza en tokens. Cada valor suelto es una decisión que nadie tomó.
- **El orden de los paneles importa.** Los paneles laterales, superior e inferior se declaran antes que el contenido central: reservan su espacio primero. Un `Panel::bottom` dentro de otro panel usa `.show(ui, …)`.
- **`ui.interact(rect, …)` después del contenido roba los clics** de los widgets de dentro (queda encima). Para tarjetas clicables, haz sensible solo la cabecera.
- **Zonas siempre oscuras** (Code Lab, terminal, portada): `palette::always_dark(ui, …)`. Los colores por rol se adaptan solos.
- **Nada bloqueante en el hilo de la UI.** `TaskManager::spawn` + un `Arc<Mutex<Option<T>>>` como buzón; al terminar, `ctx.request_repaint()`. La UI recoge el resultado en el siguiente frame. Mientras algo está en curso, `request_repaint_after(200 ms)`.
- **Cuidado con el repintado continuo:** animaciones o `request_repaint()` sin condición dejan la CPU al 100 %.
- **Persistencia compatible.** Todo campo nuevo de `session.json` lleva `#[serde(default)]`; si no, las sesiones guardadas antes dejan de cargar.
- **Ids de progreso estables.** El progreso se guarda por índice de reto: reordenar retos desincroniza lo guardado. Pendiente: guardarlo por id.
- **Emojis no.** Se dibujan con otra fuente y no heredan color. Iconos SVG tintados.
- **GPU.** En NVIDIA con wgpu hubo fallos intermitentes (`Xid 13/32`, ventana negra). `WGPU_BACKEND=gl cargo run` es el plan B.

## 3. Patrones de diseño que funcionaron

- **Jerarquía por tamaño, peso y color a la vez**, no por 1 px de diferencia.
- **Un acento por vista** (naranja). Verde solo para «hecho», rojo solo para error.
- **Tarjeta solo si se compara o se abre.** Lo demás, texto sobre fondo.
- **Estado sin borde lateral:** ✓ verde / círculo naranja relleno / vacío.
- **Columna de lectura ~760 px**, centrada, sin cajas.
- **Un solo header** en el Code Lab (archivo, Reiniciar, cargo check, Ejecutar, Comprobar).
- **Riel de iconos** de 56 px en el Code Lab y barra completa de 236 px en la teoría.
- **Editor tema «Brasa»** (syntect `.tmTheme`), paréntesis de colores, guías de sangría, diagnósticos en línea con subrayado ondulado.
- **Mensajes del compilador en español**, con enlace a la sesión que explica el error.
- **El profesor guía, no resuelve:** pistas graduales por defecto; el estudiante decide qué comparte (código, errores).

## 4. Pruebas que sostienen la UI

| Prueba | Qué garantiza |
|---|---|
| `tests/design_tokens.rs` | No vuelven los literales de color o tamaño en zonas migradas |
| `no_text_is_clipped_*` | Ningún texto se corta desde 800×600, con zoom |
| `tessellated_meshes_are_valid_at_any_window_size` | Ninguna malla inválida (índices, NaN) de 1×1 a 4K |
| `every_session_tab_renders` | Ninguna pestaña entra en pánico |
| `teacher_settings_and_chat_fit_at_min_size` | Ajustes y chat sin cortes con cada conexión |
| `assert_checkable_challenges` | Los retos «Comprobar» compilan con Cargo real |
| `cargo test capturas -- --ignored` | PNG en `target/capturas/` para revisar a ojo |

No puedo ver la ventana real, pero egui renderiza sin ventana: se genera la captura y se mira antes y después de cada cambio.

## 5. Lecciones de proceso

- **Verifica de verdad.** Un `clippy` con `| tail` ocultó un fallo (`is_multiple_of`): comprueba el código de salida.
- **Prueba las integraciones reales una vez.** Las CLIs `claude` y `codex` se probaron con consultas reales (tests `#[ignore]`); la API y Ollama no, y se dice.
- **Dilo cuando algo difiere de la maqueta** (la clave va en archivo 0600, no en el llavero).
- **Contenido correcto antes que bonito.** La revisión del curso encontró errores (LTO «por defecto», «10x–50x», EXE en lugar de PE).
- **Comprueba el contenido con el compilador**: cada reto con «Comprobar» tiene su prueba.

## 6. Repositorios de referencia

> Son referencias recomendadas para estudiar; **no las he clonado ni leído en esta sesión**, así que verifica sus detalles antes de copiar ideas.

| Referencia | Para qué mirarla |
|---|---|
| `emilk/egui` (`crates/egui_demo_app`, `egui_demo_lib`) | Catálogo oficial de widgets y patrones de layout |
| `emilk/eframe_template` | Estructura mínima de app, persistencia y arranque |
| `rerun-io/rerun` | App egui grande y real: paneles, temas, rendimiento |
| `egui_extras`, `egui_plot` | Tablas, imágenes/SVG, gráficos (ya los usamos) |
| `zed-industries/zed` | Inspiración visual del editor (usa GPUI, no egui) |
| `rust-lang/rustlings` y *Comprehensive Rust* | Estructura de ejercicios y orden didáctico |
| `trishume/syntect` | Resaltado y temas `.tmTheme` (base de «Brasa») |

Cuando adoptemos una idea de uno de ellos, conviene anotar aquí qué se tomó y de dónde.

## 7. Pendiente

- Progreso por id de reto.
- Conceptos (sesión 2) migrada a datos y quizzes unificados con `mostrar_evaluacion`.
- «Preguntar sobre la selección» en la teoría.
- Probar el profesor con API y Ollama reales.
- Reducir el repintado en reposo.
