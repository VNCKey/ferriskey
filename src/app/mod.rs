//! Shell de la aplicación: une el contexto compartido con las sesiones.

pub mod chat;
pub mod coming_soon;
pub mod context;
pub mod landing;
pub mod layout;
pub mod modals;
pub mod panel;
pub mod router;
#[cfg(test)]
mod screenshots;
pub mod shortcuts;
pub mod state;

use crate::ui::Colors;
use eframe::egui;

pub use context::AppContext;
pub use router::Route;

use crate::sessions::SessionRegistry;
use crate::ui::palette;
use layout::{footer, sidebar, statusbar};

/// Tamaño mínimo de la ventana. Por debajo de él no se garantiza que todo el
/// texto quepa (lo comprueba `no_text_is_clipped_at_supported_sizes`).
pub const MIN_WINDOW_SIZE: egui::Vec2 = egui::vec2(800.0, 600.0);

/// Tamaño de la ventana cuando no está maximizada.
pub const DEFAULT_WINDOW_SIZE: egui::Vec2 = egui::vec2(1280.0, 800.0);

pub struct App {
    ctx: AppContext,
    sessions: SessionRegistry,
}

impl App {
    /// Crea la aplicación y reabre el proyecto de la última sesión.
    pub fn new() -> Self {
        let mut app = Self::fresh();
        app.ctx.restaurar_sesion();
        app
    }

    /// Crea la aplicación sin leer la sesión guardada en disco.
    fn fresh() -> Self {
        let sessions = SessionRegistry::new();
        let ctx = AppContext::new(sessions.metas());
        Self { ctx, sessions }
    }

    /// Dibuja un frame completo: paneles fijos, sesión activa y modales.
    fn draw(&mut self, ui: &mut egui::Ui) {
        let Self { ctx: app, sessions } = self;

        app.sincronizar_proyecto_terminal();
        app.recoger_profesor();
        if app.chat.is_waiting() || app.chat.test_pending.is_some() {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(200));
        }
        if palette::mode() != app.ui.theme {
            palette::set_mode(ui.ctx(), app.ui.theme);
        }
        disable_debug_overlays(ui);
        shortcuts::handle_fullscreen(ui);
        app.ui.tutorial_time += f64::from(ui.ctx().input(|i| i.stable_dt));

        let route = app.ui.ruta_actual;
        if route != Route::Landing {
            statusbar::show(ui, app);
            sidebar::show(ui, app, sessions.entries());
        }

        let curso: Vec<_> = if matches!(route, Route::Landing | Route::Panel) {
            sessions.entries().collect()
        } else {
            Vec::new()
        };
        let mut accion_portada = None;

        let siguiente = route.session().and_then(|id| sessions.next_after(id));
        app.ui.sesion_actual = route
            .session()
            .and_then(|id| sessions.entries().find(|entry| entry.meta.id == id))
            .map(|entry| (entry.number, entry.meta.label));
        let mut session = route.session().and_then(|id| sessions.get_mut(id));
        // En el Code Lab el encabezado del propio laboratorio sustituye a la barra
        // de pestañas, y desde él se vuelve a la teoría.
        if let Some(session) = session.as_deref_mut() {
            if std::mem::take(&mut app.ui.volver_a_teoria) {
                session.select_tab(0);
            }
            if !session.in_code_lab() {
                session.show_top_nav(ui, app);
            }
        }
        app.ui.in_code_lab = session
            .as_deref()
            .is_some_and(|session| session.in_code_lab());
        let dark_zone = session
            .as_deref()
            .is_some_and(|session| session.always_dark());

        central_panel(route, app.ui.in_code_lab, dark_zone).show(ui, |ui| match route {
            Route::Landing => accion_portada = landing::mostrar_landing_page(ui, app, &curso),
            Route::Panel => accion_portada = panel::mostrar(ui, app, &curso),
            Route::ComingSoon => coming_soon::mostrar_proximamente(ui),
            Route::Session(_) => {
                if let Some(session) = session {
                    let mut accion = None;
                    // El Code Lab ocupa todo el ancho; la teoría, una columna de
                    // lectura con una barra de acciones fija al pie.
                    let mut contenido = |ui: &mut egui::Ui| {
                        if app.ui.in_code_lab {
                            session.show(ui, app);
                        } else {
                            reading_column(ui, |ui| {
                                // Un panel inferior reserva su espacio primero; el
                                // contenido desplazable ocupa el resto.
                                egui::Panel::bottom("session_footer")
                                    .frame(egui::Frame::NONE)
                                    .resizable(false)
                                    .show(ui, |ui| accion = footer::show(ui, siguiente));
                                session.show(ui, app);
                            });
                        }
                    };
                    if dark_zone {
                        palette::always_dark(ui, contenido);
                    } else {
                        contenido(ui);
                    }

                    match accion {
                        Some(footer::Action::OpenCodeLab) => {
                            session.select_tab(session.meta().code_lab_tab);
                        }
                        Some(footer::Action::Go(id)) => {
                            app.ui.ruta_actual = Route::Session(id);
                            app.ui.anim_trigger = ui.input(|i| i.time);
                        }
                        None => {}
                    }
                }
            }
        });

        if let Some(accion) = accion_portada {
            let (id, code_lab) = match accion {
                landing::Accion::Abrir(id) => (id, false),
                landing::Accion::AbrirCodeLab(id) => (id, true),
            };
            if let Some(session) = sessions.get_mut(id) {
                let tab = if code_lab {
                    session.meta().code_lab_tab
                } else {
                    0
                };
                session.select_tab(tab);
            }
            app.ui.ruta_actual = Route::Session(id);
            app.ui.anim_trigger = ui.input(|i| i.time);
        }

        // En la teoría el profesor es una ventana flotante; en el Code Lab vive
        // como pestaña del panel derecho.
        if let (Route::Session(_), false, true) = (route, app.ui.in_code_lab, app.ai.enabled) {
            let place = app
                .ui
                .sesion_actual
                .map(|(n, label)| format!("Sesión {n} · {label} · teoría"))
                .unwrap_or_default();
            chat::flotante(
                ui.ctx(),
                app,
                &chat::Lugar {
                    descripcion: place,
                    con_codigo: false,
                },
            );
        }

        shortcuts::handle_global(ui, app);
        modals::show_all(ui.ctx(), app);
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}

/// Ancho máximo del contenido teórico. Con líneas de más de ~130 caracteres
/// el ojo pierde el comienzo de la siguiente al saltar de línea.
const MAX_READING_WIDTH: f32 = 960.0;

/// Centra el contenido en una columna de como mucho [`MAX_READING_WIDTH`].
fn reading_column(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    let available = ui.available_rect_before_wrap();
    if available.width() <= MAX_READING_WIDTH {
        add_contents(ui);
        return;
    }
    let column = egui::Rect::from_center_size(
        egui::pos2(available.center().x, available.center().y),
        egui::vec2(MAX_READING_WIDTH, available.height()),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(column), add_contents);
}

fn central_panel(route: Route, in_code_lab: bool, dark_zone: bool) -> egui::CentralPanel {
    let lienzo = if dark_zone {
        palette::NOCHE_RUST.bg_canvas
    } else {
        Colors::bg_canvas()
    };
    let frame = if route == Route::Landing {
        // La portada pinta su propio fondo.
        egui::Frame::new().fill(Colors::bg_canvas())
    } else if in_code_lab {
        // El Code Lab es siempre oscuro (ver `palette::always_dark`).
        egui::Frame::default()
            .fill(palette::NOCHE_RUST.code_bg)
            .inner_margin(0.0)
    } else {
        egui::Frame::default()
            .fill(lienzo)
            .inner_margin(egui::Margin {
                left: 20,
                right: 20,
                top: 16,
                bottom: 24,
            })
    };
    egui::CentralPanel::default().frame(frame)
}

/// Apaga las ayudas visuales de depuración de egui (bordes rojos, etc.).
///
/// egui solo expone `Style::debug` en compilaciones Debug; por eso el cuerpo
/// está condicionado y en Release la función no hace nada.
#[cfg_attr(not(debug_assertions), allow(unused_variables))]
fn disable_debug_overlays(ui: &mut egui::Ui) {
    #[cfg(debug_assertions)]
    {
        let silence = |style: &mut egui::Style| {
            style.debug.debug_on_hover = false;
            style.debug.show_expand_width = false;
            style.debug.show_expand_height = false;
            style.debug.show_resize = false;
            style.debug.show_interactive_widgets = false;
            style.debug.warn_if_rect_changes_id = false;
        };
        silence(ui.style_mut());
        for theme in [egui::Theme::Dark, egui::Theme::Light] {
            ui.ctx().style_mut_of(theme, silence);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sessions::foundations;

    fn frame(ctx: &egui::Context, app: &mut App) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1440.0, 900.0),
            )),
            ..Default::default()
        };
        let _ = ctx.run_ui(input, |ui| app.draw(ui));
    }

    fn headless() -> (egui::Context, App) {
        let ctx = egui::Context::default();
        // Las mismas fuentes, estilos y cargadores que la app real.
        crate::preparar_contexto(&ctx);
        (ctx, App::fresh())
    }

    #[test]
    fn landing_and_coming_soon_render() {
        let (ctx, mut app) = headless();
        for route in [Route::Landing, Route::Panel, Route::ComingSoon] {
            app.ctx.ui.ruta_actual = route;
            frame(&ctx, &mut app);
            frame(&ctx, &mut app);
        }
    }

    /// Dibuja dos frames de cada pestaña de cada sesión. No comprueba el
    /// aspecto, pero detecta cualquier pánico al renderizar.
    #[test]
    fn every_session_tab_renders() {
        let (ctx, mut app) = headless();
        let metas: Vec<_> = app.sessions.metas().collect();

        for meta in metas {
            app.ctx.ui.ruta_actual = Route::Session(meta.id);
            let tabs = meta.tabs.iter().map(|&(_, tab)| tab);
            for tab in tabs.chain([meta.code_lab_tab]) {
                // El explorador de crates lanza peticiones a crates.io al dibujarse.
                if meta.id == foundations::ID && meta.tabs.contains(&("Crates", tab)) {
                    continue;
                }
                app.sessions
                    .get_mut(meta.id)
                    .expect("la sesión está registrada")
                    .select_tab(tab);
                frame(&ctx, &mut app);
                frame(&ctx, &mut app);
            }
        }
    }

    /// Textos cuyo dibujo sobresale por la derecha de su zona de recorte.
    fn textos_cortados(ctx: &egui::Context, app: &mut App, size: egui::Vec2) -> Vec<String> {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            ..Default::default()
        };
        let output = ctx.run_ui(input, |ui| app.draw(ui));
        output
            .shapes
            .iter()
            .filter_map(|clipped| {
                let egui::epaint::Shape::Text(text) = &clipped.shape else {
                    return None;
                };
                let exceso = text.visual_bounding_rect().right() - clipped.clip_rect.right();
                (exceso > 2.0).then(|| {
                    let inicio: String = text.galley.text().chars().take(40).collect();
                    format!("{exceso:.0}px de más en «{inicio}»")
                })
            })
            .collect()
    }

    /// Problemas de un lote de triángulos antes de enviarlo a la GPU. Un índice
    /// fuera de rango o una coordenada NaN puede provocar una excepción gráfica
    /// del driver (a veces con la ventana en negro).
    fn problemas_de_malla(mesh: &egui::epaint::Mesh) -> Vec<String> {
        let mut problemas = Vec::new();
        if !mesh.indices.len().is_multiple_of(3) {
            problemas.push(format!(
                "{} índices no forman triángulos",
                mesh.indices.len()
            ));
        }
        if let Some(indice) = mesh
            .indices
            .iter()
            .find(|&&indice| indice as usize >= mesh.vertices.len())
        {
            problemas.push(format!(
                "índice {indice} fuera de rango ({} vértices)",
                mesh.vertices.len()
            ));
        }
        if mesh.vertices.iter().any(|v| {
            !v.pos.x.is_finite()
                || !v.pos.y.is_finite()
                || !v.uv.x.is_finite()
                || !v.uv.y.is_finite()
        }) {
            problemas.push("vértices con coordenadas no finitas".to_owned());
        }
        problemas
    }

    /// Los triángulos que se envían a la GPU son válidos en todas las
    /// pantallas y a cualquier tamaño de ventana, incluso absurdos.
    #[test]
    fn tessellated_meshes_are_valid_at_any_window_size() {
        let (ctx, mut app) = headless();
        app.ctx.progress.mark_done("foundations", 0, 6);
        app.ctx.progress.mark_done("concepts", 0, 8);

        let mut rutas = vec![Route::Landing, Route::Panel, Route::ComingSoon];
        for meta in app.sessions.metas().collect::<Vec<_>>() {
            rutas.push(Route::Session(meta.id));
        }
        let tamanos = [
            egui::vec2(1.0, 1.0),
            egui::vec2(40.0, 40.0),
            egui::vec2(300.0, 200.0),
            egui::vec2(800.0, 600.0),
            egui::vec2(1440.0, 900.0),
            egui::vec2(3840.0, 2160.0),
        ];

        let mut hallazgos = Vec::new();
        for ruta in rutas {
            app.ctx.ui.ruta_actual = ruta;
            for size in tamanos {
                for fotograma in 0..2 {
                    let input = egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                        ..Default::default()
                    };
                    let output = ctx.run_ui(input, |ui| app.draw(ui));
                    let primitivas = ctx.tessellate(output.shapes, output.pixels_per_point);
                    for primitiva in primitivas {
                        if let egui::epaint::Primitive::Mesh(mesh) = primitiva.primitive {
                            for problema in problemas_de_malla(&mesh) {
                                hallazgos.push(format!(
                                    "{ruta:?} {}x{} (frame {fotograma}): {problema}",
                                    size.x, size.y
                                ));
                            }
                        }
                    }
                }
            }
        }
        hallazgos.dedup();
        assert!(hallazgos.is_empty(), "{}", hallazgos.join("\n"));
    }

    /// La portada y el panel (con progreso) no cortan texto ni en la ventana
    /// más pequeña ni en una grande.
    #[test]
    fn landing_and_panel_do_not_clip_text() {
        let (ctx, mut app) = headless();
        app.ctx.progress.mark_done("foundations", 0, 6);
        app.ctx.progress.mark_done("concepts", 0, 8);

        let mut hallazgos = Vec::new();
        for route in [Route::Landing, Route::Panel] {
            app.ctx.ui.ruta_actual = route;
            for size in [egui::vec2(800.0, 600.0), egui::vec2(1440.0, 900.0)] {
                // El primer frame fija el tamaño; el segundo ya es el estable.
                textos_cortados(&ctx, &mut app, size);
                hallazgos.extend(
                    textos_cortados(&ctx, &mut app, size)
                        .into_iter()
                        .map(|texto| format!("{route:?} {}x{}: {texto}", size.x, size.y)),
                );
            }
        }
        assert!(hallazgos.is_empty(), "{}", hallazgos.join("\n"));
    }

    /// Recorre todas las pestañas de todas las sesiones a cada tamaño y
    /// devuelve los textos cortados encontrados, con su pantalla.
    fn recorrer_tamanos(tamanos: &[egui::Vec2]) -> Vec<String> {
        let (ctx, mut app) = headless();
        let metas: Vec<_> = app.sessions.metas().collect();
        let mut hallazgos = Vec::new();
        for &size in tamanos {
            for meta in &metas {
                app.ctx.ui.ruta_actual = Route::Session(meta.id);
                let tabs = meta.tabs.iter().map(|&(_, tab)| tab);
                for tab in tabs.chain([meta.code_lab_tab]) {
                    // El explorador de crates lanza peticiones a crates.io al dibujarse.
                    if meta.id == foundations::ID && meta.tabs.contains(&("Crates", tab)) {
                        continue;
                    }
                    app.sessions
                        .get_mut(meta.id)
                        .expect("la sesión está registrada")
                        .select_tab(tab);
                    // El primer frame mide; el segundo ya refleja el layout estable.
                    let _ = textos_cortados(&ctx, &mut app, size);
                    for corte in textos_cortados(&ctx, &mut app, size) {
                        hallazgos.push(format!(
                            "{}x{} {} (pestaña {tab}): {corte}",
                            size.x, size.y, meta.id.0
                        ));
                    }
                }
            }
        }
        hallazgos
    }

    /// Contrato adaptativo: desde la ventana mínima ningún texto queda cortado.
    /// En egui el zoom (Ctrl + / Ctrl -) equivale a una ventana lógica más
    /// pequeña, así que esto también cubre el zoom.
    #[test]
    fn no_text_is_clipped_at_supported_sizes() {
        let hallazgos = recorrer_tamanos(&[
            MIN_WINDOW_SIZE,
            egui::vec2(1152.0, 720.0),
            egui::vec2(1920.0, 1080.0),
        ]);
        assert!(
            hallazgos.is_empty(),
            "Textos cortados por falta de ancho:\n{}",
            hallazgos.join("\n")
        );
    }

    /// La ventana de configuración tampoco corta texto en el tamaño mínimo,
    /// en ninguna sección ni en ningún modo.
    #[test]
    fn settings_modal_fits_at_min_size() {
        use crate::core::preferences::ThemeMode;
        let (ctx, mut app) = headless();
        let mut hallazgos = Vec::new();
        for theme in [ThemeMode::NocheRust, ThemeMode::Papel] {
            for seccion in [
                modals::settings::TAB_APARIENCIA,
                modals::settings::TAB_ATAJOS,
                modals::settings::TAB_COMANDOS,
            ] {
                app.ctx.ui.theme = theme;
                app.ctx.ui.show_settings_modal = true;
                app.ctx.ui.settings_tab = seccion;
                let _ = textos_cortados(&ctx, &mut app, MIN_WINDOW_SIZE);
                for corte in textos_cortados(&ctx, &mut app, MIN_WINDOW_SIZE) {
                    hallazgos.push(format!("{} sección {seccion}: {corte}", theme.label()));
                }
            }
        }
        assert!(hallazgos.is_empty(), "{}", hallazgos.join("\n"));
    }

    /// Ajustes y chat del profesor no cortan texto en el tamaño mínimo, con
    /// cada conexión y con una conversación abierta.
    #[test]
    fn teacher_settings_and_chat_fit_at_min_size() {
        use crate::core::ai::{ApiProvider, ChatMessage, CliTool, Connection, Role};
        let (ctx, mut app) = headless();
        let mut hallazgos = Vec::new();
        let conexiones = [
            None,
            Some(Connection::Cli(CliTool::Claude)),
            Some(Connection::Api(ApiProvider::OpenAi)),
            Some(Connection::Ollama),
        ];
        for conexion in conexiones {
            app.ctx.ai.connection = conexion;
            app.ctx.chat.messages = vec![
                ChatMessage {
                    role: Role::Student,
                    text: "¿Qué es un lifetime y por qué lo necesito en esta función?".into(),
                },
                ChatMessage {
                    role: Role::Teacher,
                    text: "Es el plazo de validez de una referencia.\n```rust\nfn f<'a>(x: &'a str) -> &'a str { x }\n```".into(),
                },
            ];
            app.ctx.chat.floating_open = true;
            app.ctx.ui.ruta_actual = Route::Session(crate::sessions::lifetimes::ID);
            app.ctx.ui.show_settings_modal = true;
            app.ctx.ui.settings_tab = modals::settings::TAB_PROFESOR;
            let _ = textos_cortados(&ctx, &mut app, MIN_WINDOW_SIZE);
            for corte in textos_cortados(&ctx, &mut app, MIN_WINDOW_SIZE) {
                hallazgos.push(format!("{conexion:?}: {corte}"));
            }
            app.ctx.ui.show_settings_modal = false;
            let _ = textos_cortados(&ctx, &mut app, MIN_WINDOW_SIZE);
            for corte in textos_cortados(&ctx, &mut app, MIN_WINDOW_SIZE) {
                hallazgos.push(format!("chat {conexion:?}: {corte}"));
            }
        }
        assert!(hallazgos.is_empty(), "{}", hallazgos.join("\n"));
    }

    /// Barrido completo de tamaños, para investigar a mano:
    /// `cargo test overflow_report -- --ignored --nocapture`
    #[test]
    #[ignore = "informe manual"]
    fn overflow_report() {
        let tamanos = [
            MIN_WINDOW_SIZE,
            egui::vec2(900.0, 600.0),
            egui::vec2(1024.0, 700.0),
            egui::vec2(1280.0, 800.0),
            egui::vec2(1440.0, 900.0),
            egui::vec2(2560.0, 1440.0),
        ];
        let hallazgos = recorrer_tamanos(&tamanos);
        for hallazgo in &hallazgos {
            println!("{hallazgo}");
        }
        println!("== {} textos cortados", hallazgos.len());
    }

    #[test]
    fn session_ids_are_unique() {
        let app = App::fresh();
        let mut ids: Vec<_> = app.sessions.metas().map(|meta| meta.id.0).collect();
        let total = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), total);
    }
}
