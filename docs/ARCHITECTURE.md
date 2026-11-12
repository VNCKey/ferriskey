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
│   ├── router.rs     `Route { Landing, Panel, Session(SessionId), ComingSoon }`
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

`sessions/common/code_lab` es el banco de prácticas que comparten todas las
sesiones. Una sesión guarda un `CodeLab` y describe sus retos como datos; el
shell lo dibuja ella no:

```rust
pub const CHALLENGES: &[Challenge] = &[Challenge {
    title: "Tu primer programa",
    kind: ChallengeKind::Guided(Guide { intro: "…", steps: &[/* … */] }),
    support: Support {
        hints: &["…"],                 // pestaña Pistas
        solution: Some("…"),           // pestaña Solución (tras las pistas)
        criteria: &["Compila sin errores"],
        starter_code: "fn main() {}",  // se carga si el editor está vacío
        expects: Some("¡Hola!"),       // salida que valida Comprobar
        ..Support::NONE
    },
    // …
}];

self.code_lab.show_with_quiz(ui, app, ID.0, CHALLENGES, |ui, _app, accent| {
    mostrar_evaluacion(ui, &mut self.quiz, &preguntas(), &["tags"], "intro", accent);
});
```

Todo lo de `support` es opcional: sin pistas no hay pestaña Pistas. `extra`
añade contenido interactivo propio bajo el enunciado (analizador de binarios,
botón «Mostrar Cargo.toml»…). `show_custom` queda para sesiones con contenido
aún sin migrar a datos (hoy, Conceptos).

Piezas del shell (`code_lab/`): `shell` (maquetación), `header` (encabezado
único), `steps` (lista de retos y progreso), `side_panel` (Enunciado, Pistas y
Solución), `output` (Salida y Problemas) y `editor` (números de línea, línea
actual, guías de sangría, marcas de problemas). La barra principal se pliega a
un riel de iconos mientras `UiState::in_code_lab` es `true`. El Code Lab es
siempre oscuro y su resaltado usa el tema **Brasa**
(`assets/syntaxes/Brasa.tmTheme`, `ui::code_editor::cargar_temas`).

### Comprobación del código

`cargo check --message-format=json` se ejecuta en un hilo
(`services::check::check_code`, sobre el proyecto abierto o uno temporal) y
`core::diagnostic::parse_cargo_json` lo convierte en `Diagnostic` con el
mensaje en español de los errores más comunes y la sesión que los explica. El
estado vive en `AppContext::check`; el botón **Comprobar** lo usa para decidir
si un reto queda superado. `assert_checkable_challenges` (solo tests) verifica
con Cargo que la solución de cada reto con `expects` lo supera y su código
inicial no.

### Progreso

`core::progress::Progress` guarda los retos superados por id de sesión y viaja
en `session.json` junto a las `EditorOptions` (`#[serde(default)]`: las
sesiones guardadas antes siguen cargando).

## Teoría

`ui::reading` reúne los componentes de las páginas de teoría: columna de
lectura de 760 px, cabecera, ficha de datos, pilares, línea de pasos, lista
de herramientas e idea central. La teoría de la sesión 1
(`sessions/foundations/entorno.rs`) es el ejemplo a seguir.

## Trabajo en segundo plano

La interfaz nunca espera a un proceso ni a la red:

- Los comandos de la terminal, `cargo run` y `cargo check` se lanzan con
  `services::tasks::TaskManager` y escriben su salida en un `SharedOutput`.
- El explorador de crates.io pide los datos con `services::crates_api` en un
  hilo y recibe el resultado por un canal (`mpsc`) que consulta en cada frame.

## Persistencia y datos del usuario

- Proyectos creados desde la terminal: `Documentos/FerrisPE/Projects`.
- Última sesión (proyecto y archivo abiertos), tema, progreso del curso y
  opciones del editor: carpeta de configuración del sistema, en `session.json`.

Al arrancar se migran los proyectos de la carpeta antigua
`Documentos/FerrisKey/Projects` (sin sobrescribir nada) y, si todavía no hay
sesión guardada con el nombre nuevo, se lee la de FerrisKey.

## Pruebas

`cargo test` incluye una prueba de humo (`app::tests`) que dibuja sin ventana
todas las pestañas de todas las sesiones y falla si alguna entra en pánico.
