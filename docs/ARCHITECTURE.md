# Arquitectura de FerrisPE

FerrisPE es una aplicación `egui`/`eframe` organizada en seis módulos. La idea
central: **cada sesión del curso es un módulo autocontenido** que implementa el
trait `Session`, y el resto de la aplicación solo conoce ese contrato.

```text
src/
├── main.rs      arranca `ferrispe::run()`
├── lib.rs       registro (tracing), ventana, fuentes y migración de datos
├── assets.rs    todos los recursos embebidos (`include_bytes!`, `include_image!`)
├── app/         shell de la aplicación
│   ├── mod.rs        `App`: une el contexto con el registro de sesiones
│   ├── context.rs    `AppContext`: estado compartido
│   ├── router.rs     `Route { Landing, Session(SessionId), ComingSoon }`
│   ├── shortcuts.rs  atajos de teclado globales
│   ├── state/        piezas de `AppContext` (ui, proyecto, editor, terminal, búferes)
│   ├── layout/       barra lateral, barra superior y barra de estado
│   └── modals/       ventanas flotantes
├── sessions/    el currículo
│   ├── mod.rs        trait `Session`, `SessionMeta` y `SessionRegistry`
│   ├── common/       Code Lab compartido y `CodeBuffer`
│   └── <sesión>/     `mod.rs` (struct + `impl Session`), `challenges.rs`, pestañas
├── tools/       herramientas reutilizables por cualquier sesión
├── ui/          sistema de diseño (tema, tarjetas, tablas, código, editor)
├── core/        tipos y validaciones puras
└── services/    disco, procesos y red
```

## Reglas de dependencia

| Módulo | Puede usar | No usa |
|---|---|---|
| `core` | `std`, `serde` | egui, disco, red |
| `services` | `core` | egui |
| `ui` | egui, `assets` | `app`, `sessions`, `tools` |
| `tools` | `ui`, `core`, `services`, `AppContext` | `sessions` |
| `sessions` | `ui`, `tools`, `core`, `services`, `AppContext` | otras sesiones |
| `app` | todo | — |

Lo único que una sesión recibe del exterior es `&mut AppContext`: navegación,
proyecto abierto, editor y terminal. Su estado propio (pestaña activa, paso del
Code Lab, respuestas, simuladores) vive dentro de su struct.

## El contrato de una sesión

```rust
pub trait Session {
    fn meta(&self) -> &'static SessionMeta;   // id, textos, pestañas, Code Lab
    fn active_tab(&self) -> usize;
    fn select_tab(&mut self, tab: usize);
    fn show(&mut self, ui: &mut egui::Ui, app: &mut AppContext);

    // Con implementación por defecto:
    fn show_top_nav(&mut self, ui: &mut egui::Ui, app: &mut AppContext);
    fn in_code_lab(&self) -> bool;
}
```

`SessionRegistry::new()` lista las sesiones **en el orden del curso**. De esa
lista salen la barra lateral, la barra superior y el enrutado.

### Añadir una sesión

1. Crear `src/sessions/<nombre>/mod.rs` con un `pub const ID`, un
   `static META: SessionMeta`, el struct de estado y su `impl Session`.
2. Declarar `pub mod <nombre>;` en `src/sessions/mod.rs` y añadir una línea a
   `SessionRegistry::new()`.

No hay que tocar la barra lateral, el router ni el shell.

## Code Lab

`sessions/common/code_lab` contiene el banco de prácticas (editor, terminal,
panel lateral). Una sesión guarda un `CodeLab` y describe sus retos como datos:

```rust
pub const CHALLENGES: &[Challenge] = &[Challenge {
    title: "Borrowing",
    kind: ChallengeKind::Guided(Guide { intro: "…", steps: &[/* … */] }),
    // …
}];

self.code_lab.show(ui, app, ID.0, CHALLENGES);
```

Las sesiones con instrucciones interactivas propias (Foundations, Conceptos)
usan `CodeLab::show_custom` y dibujan cada paso ellas mismas.

## Trabajo en segundo plano

La interfaz nunca espera a un proceso ni a la red:

- Los comandos de la terminal y `cargo run` se lanzan con
  `services::tasks::TaskManager` y escriben su salida en un `SharedOutput`.
- El explorador de crates.io pide los datos con `services::crates_api` en un
  hilo y recibe el resultado por un canal (`mpsc`) que consulta en cada frame.

## Persistencia y datos del usuario

- Proyectos creados desde la terminal: `Documentos/FerrisPE/Projects`.
- Última sesión (proyecto y archivo abiertos): carpeta de configuración del
  sistema, en `session.json`.

Al arrancar se migran los proyectos de la carpeta antigua
`Documentos/FerrisKey/Projects` (sin sobrescribir nada) y, si todavía no hay
sesión guardada con el nombre nuevo, se lee la de FerrisKey.

## Pruebas

`cargo test` incluye una prueba de humo (`app::tests`) que dibuja sin ventana
todas las pestañas de todas las sesiones y falla si alguna entra en pánico.
