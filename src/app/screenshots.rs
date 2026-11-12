//! Capturas de pantalla de la aplicación, renderizadas con la GPU y sin ventana.
//!
//! Sirven para revisar el diseño de cada pantalla (y para que una IA, que no ve
//! la ventana, pueda hacerlo). No comparan contra una referencia: solo generan
//! las imágenes.
//!
//! ```text
//! cargo test capturas -- --ignored
//! ```
//!
//! Las imágenes quedan en `target/capturas/`.

use std::path::PathBuf;

use eframe::egui;
use egui_kittest::Harness;

use super::{App, Route};
use crate::core::preferences::ThemeMode;
use crate::sessions::{SessionId, foundations};

/// Frames que se dibujan antes de capturar, para que carguen imágenes y
/// terminen las animaciones de entrada.
const FRAMES_PREVIOS: usize = 40;

fn carpeta() -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/capturas");
    std::fs::create_dir_all(&dir).expect("se puede crear target/capturas");
    dir
}

/// Dibuja la app en `route` (y en la pestaña `tab` si es una sesión) y guarda la imagen.
/// Preparación extra del estado antes de capturar (abrir un modal, etc.).
type Preparar<'a> = &'a dyn Fn(&mut App);

fn capturar(nombre: &str, size: egui::Vec2, route: Route, tab: Option<usize>) {
    capturar_con(nombre, size, route, tab, &|_| {});
}

fn capturar_con(
    nombre: &str,
    size: egui::Vec2,
    route: Route,
    tab: Option<usize>,
    preparar: Preparar,
) {
    for theme in [ThemeMode::NocheRust, ThemeMode::Papel] {
        let sufijo = match theme {
            ThemeMode::NocheRust => "oscuro",
            ThemeMode::Papel => "claro",
        };
        capturar_en(
            &format!("{nombre}_{sufijo}"),
            size,
            route,
            tab,
            theme,
            preparar,
        );
    }
}

fn capturar_en(
    nombre: &str,
    size: egui::Vec2,
    route: Route,
    tab: Option<usize>,
    theme: ThemeMode,
    preparar: Preparar,
) {
    let mut app = App::fresh();
    preparar(&mut app);
    app.ctx.ui.theme = theme;
    app.ctx.ui.ruta_actual = route;
    if let (Some(id), Some(tab)) = (route.session(), tab) {
        app.sessions
            .get_mut(id)
            .expect("la sesión está registrada")
            .select_tab(tab);
    }

    // El arnés dibuja un primer frame al crearse. Las fuentes de la app aún no
    // existen en ese momento: se instalan ahí y se empieza a dibujar después.
    let mut preparado = false;
    let mut harness = Harness::builder().with_size(size).wgpu().build_ui_state(
        move |ui, app: &mut App| {
            if preparado {
                app.draw(ui);
            } else {
                crate::preparar_contexto(ui.ctx());
                preparado = true;
            }
        },
        app,
    );

    for _ in 0..FRAMES_PREVIOS {
        harness.step();
        // Da tiempo a los cargadores de imágenes, que trabajan en otro hilo.
        std::thread::sleep(std::time::Duration::from_millis(15));
    }

    let imagen = harness.render().expect("render con wgpu");
    let ruta = carpeta().join(format!("{nombre}.png"));
    imagen.save(&ruta).expect("se puede guardar la captura");
    println!("{}", ruta.display());
}

fn sesion(id: SessionId) -> Route {
    Route::Session(id)
}

/// Solo la ventana de configuración: `cargo test capturas_configuracion -- --ignored`.
#[test]
#[ignore = "genera imágenes en target/capturas"]
fn capturas_configuracion() {
    let normal = egui::vec2(1440.0, 900.0);
    let ruta = sesion(crate::sessions::lifetimes::ID);
    let secciones = [
        (
            "11_config_apariencia",
            super::modals::settings::TAB_APARIENCIA,
        ),
        ("12_config_atajos", super::modals::settings::TAB_ATAJOS),
        ("13_config_comandos", super::modals::settings::TAB_COMANDOS),
        ("15_config_editor", super::modals::settings::TAB_EDITOR),
        ("16_config_progreso", super::modals::settings::TAB_PROGRESO),
    ];
    for (nombre, seccion) in secciones {
        capturar_con(nombre, normal, ruta, Some(0), &move |app| {
            app.ctx.ui.show_settings_modal = true;
            app.ctx.ui.settings_tab = seccion;
        });
    }
    capturar_con(
        "14_config_pequena",
        egui::vec2(800.0, 600.0),
        ruta,
        Some(0),
        &|app| {
            app.ctx.ui.show_settings_modal = true;
            app.ctx.ui.settings_tab = super::modals::settings::TAB_ATAJOS;
        },
    );
}

/// Progreso de ejemplo: una sesión terminada y otra a medias.
fn con_progreso(app: &mut App) {
    for reto in 0..6 {
        app.ctx.progress.mark_done("foundations", reto, 6);
    }
    for reto in 0..3 {
        app.ctx.progress.mark_done("concepts", reto, 8);
    }
}

#[test]
#[ignore = "genera imágenes en target/capturas: cargo test capturas -- --ignored"]
fn capturas() {
    let normal = egui::vec2(1440.0, 900.0);
    capturar("01_portada", normal, Route::Landing, None);
    capturar(
        "01_portada_pequena",
        egui::vec2(800.0, 600.0),
        Route::Landing,
        None,
    );
    capturar_con(
        "01_portada_progreso",
        normal,
        Route::Landing,
        None,
        &con_progreso,
    );
    capturar_con("20_panel", normal, Route::Panel, None, &con_progreso);
    capturar_con(
        "20_panel_pequeno",
        egui::vec2(800.0, 600.0),
        Route::Panel,
        None,
        &con_progreso,
    );
    capturar("02_foundations", normal, sesion(foundations::ID), Some(0));
    capturar(
        "03_foundations_code_lab",
        normal,
        sesion(foundations::ID),
        Some(1),
    );
    capturar(
        "04_conceptos_core",
        normal,
        sesion(crate::sessions::concepts::ID),
        Some(7),
    );
    capturar(
        "05_conceptos_tipos",
        normal,
        sesion(crate::sessions::concepts::ID),
        Some(4),
    );
    capturar(
        "06_memoria",
        normal,
        sesion(crate::sessions::memory::ID),
        Some(1),
    );
    capturar(
        "07_traits_tabla",
        normal,
        sesion(crate::sessions::traits::ID),
        Some(1),
    );
    capturar(
        "08_lifetimes",
        normal,
        sesion(crate::sessions::lifetimes::ID),
        Some(0),
    );
    capturar(
        "09_lifetimes_code_lab",
        normal,
        sesion(crate::sessions::lifetimes::ID),
        Some(5),
    );
    capturar(
        "10_pequena_800x600",
        egui::vec2(800.0, 600.0),
        sesion(crate::sessions::closures::ID),
        Some(0),
    );
}

/// Código con lo que el editor sabe resaltar: lifetimes, macros, tipos y anidamiento.
const CODIGO_EJEMPLO: &str = "// Devuelve el texto más largo
fn mas_largo<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

struct Jugador {
    nombre: String,
    vidas: u8,
}

fn main() {
    let jugador = Jugador { nombre: String::from(\"Ferris\"), vidas: 3 };
    let largo = mas_largo(&jugador.nombre, \"rustacean\");
    println!(\"{} tiene {} vidas\", largo, (jugador.vidas + 1));
}
";

/// Código con un error de ownership y variables sin usar.
const CODIGO_CON_ERRORES: &str = "fn main() {
    let sin_usar = 1;
    let texto = String::from(\"hola\");
    let otro = texto;
    println!(\"{}\", texto);
}
";

/// Code Lab con panel de retos y terminal abiertos: `cargo test capturas_code_lab -- --ignored`.
#[test]
#[ignore = "genera imágenes en target/capturas"]
fn capturas_code_lab() {
    let normal = egui::vec2(1440.0, 900.0);
    for (nombre, id, tab) in [
        ("15_code_lab_retos", crate::sessions::lifetimes::ID, 5),
        ("16_code_lab_foundations", foundations::ID, 1),
    ] {
        capturar_con(nombre, normal, sesion(id), Some(tab), &|app| {
            app.ctx.ui.mostrar_explorer_drawer = true;
            app.ctx.ui.mostrar_console_drawer = true;
            // Dos retos hechos en Lifetimes y una sesión terminada para ver las marcas.
            app.ctx.progress.mark_done("lifetimes", 0, 6);
            app.ctx.progress.mark_done("lifetimes", 1, 6);
            app.ctx.progress.mark_done("generics", 0, 1);
            app.ctx
                .buffers
                .get_mut(sesion(crate::sessions::lifetimes::ID))
                .code = CODIGO_EJEMPLO.to_owned();
        });
    }
    capturar_con(
        "19_code_lab_conceptos",
        normal,
        sesion(crate::sessions::concepts::ID),
        Some(0),
        &|app| {
            app.ctx.ui.mostrar_explorer_drawer = true;
        },
    );
    capturar_con(
        "17_code_lab_pequena",
        egui::vec2(800.0, 600.0),
        sesion(crate::sessions::lifetimes::ID),
        Some(5),
        &|app| {
            app.ctx.ui.mostrar_explorer_drawer = true;
            app.ctx.ui.mostrar_console_drawer = true;
        },
    );
}

/// Avisos reales de `cargo check` sobre el editor: `cargo test capturas_problemas -- --ignored`.
#[test]
#[ignore = "genera imágenes en target/capturas y ejecuta cargo"]
fn capturas_problemas() {
    let normal = egui::vec2(1440.0, 900.0);
    capturar_con(
        "18_code_lab_problemas",
        normal,
        sesion(crate::sessions::lifetimes::ID),
        Some(5),
        &|app| {
            app.ctx.ui.mostrar_explorer_drawer = true;
            app.ctx.ui.mostrar_console_drawer = true;
            app.ctx.ui.output_tab = super::state::OutputTab::Problems;
            let report = crate::services::check::check_code(CODIGO_CON_ERRORES, None, false);
            app.ctx
                .buffers
                .get_mut(sesion(crate::sessions::lifetimes::ID))
                .code = CODIGO_CON_ERRORES.to_owned();
            app.ctx.check.diagnostics = report.diagnostics;
            app.ctx.check.checked_code = CODIGO_CON_ERRORES.to_owned();
            app.ctx.check.compiled = Some(report.compiled);
        },
    );
}

/// Ajustes y chat del profesor IA: `cargo test capturas_profesor -- --ignored`.
#[test]
#[ignore = "genera imágenes en target/capturas"]
fn capturas_profesor() {
    use crate::core::ai::{ApiProvider, ChatMessage, Connection, Role};
    let normal = egui::vec2(1440.0, 900.0);
    let conversacion = |app: &mut App| {
        app.ctx.ai.connection = Some(Connection::Api(ApiProvider::Anthropic));
        app.ctx.chat.messages = vec![
            ChatMessage {
                role: Role::Student,
                text: "¿Por qué me dice que falta un lifetime?".into(),
            },
            ChatMessage {
                role: Role::Teacher,
                text: "La función devuelve una referencia pero recibe dos. ¿De cuál depende lo que devuelves?\n```rust\nfn mas_largo<'a>(a: &'a str, b: &'a str) -> &'a str\n```\nPrueba a completarlo.".into(),
            },
        ];
    };
    capturar_con(
        "21_profesor_ajustes",
        normal,
        sesion(crate::sessions::lifetimes::ID),
        Some(0),
        &|app| {
            app.ctx.ui.show_settings_modal = true;
            app.ctx.ui.settings_tab = super::modals::settings::TAB_PROFESOR;
            app.ctx.ai.connection = Some(Connection::Api(ApiProvider::Anthropic));
        },
    );
    capturar_con(
        "22_profesor_code_lab",
        normal,
        sesion(crate::sessions::lifetimes::ID),
        Some(5),
        &move |app| {
            app.ctx.ui.mostrar_explorer_drawer = true;
            app.ctx.ui.abrir_profesor = true;
            conversacion(app);
        },
    );
    capturar_con(
        "23_profesor_flotante",
        normal,
        sesion(crate::sessions::lifetimes::ID),
        Some(0),
        &move |app| {
            app.ctx.chat.floating_open = true;
            conversacion(app);
        },
    );
}
