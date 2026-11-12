//! Portada: presentación del curso y la ruta de las 18 sesiones.
//!
//! Sigue el modo claro/oscuro como el resto de la app. El fondo es un campo de
//! estrellas animado con un halo del color de acento detrás del título. A la
//! derecha del título hay una ventana de la app (siempre oscura) y debajo, la
//! ruta con un nodo por sesión: verde las terminadas, naranja por donde seguir.

use crate::app::AppContext;
use crate::app::router::Route;
use crate::core::preferences::ThemeMode;
use crate::sessions::{CourseEntry, Level, SessionId};
use crate::ui::button::{btn_primary, btn_secondary};
use crate::ui::{Colors, RichTextExt, TextSize, fonts, palette};
use eframe::egui::{self, Align, Layout, Rect, Sense, UiBuilder, pos2, vec2};

/// Ancho máximo del contenido de la portada.
const MAX_WIDTH: f32 = 1120.0;
/// Ancho máximo de la descripción, para que no pase de ~75 caracteres por línea.
const MAX_DESCRIPTION_WIDTH: f32 = 470.0;
/// Por debajo de este ancho, la ventana de la app pasa debajo del titular.
const SIDE_BY_SIDE_FROM: f32 = 860.0;
/// Por debajo de este ancho, el título usa un paso menor de la escala.
const COMPACT_TITLE_BELOW: f32 = 960.0;
/// Por debajo de este ancho, la ruta se parte en dos filas.
const ROUTE_ONE_ROW_FROM: f32 = 640.0;
/// Radio de cada nodo de la ruta.
const NODE_RADIUS: f32 = 17.0;

const REPO_URL: &str = "https://github.com/VNCKey/ferriskey";

/// Código de la ventana de demostración.
const DEMO_CODE: &str = "// Imprime ¡Hola, FerrisPE!
fn main() {
    println!(\"¡Hola, FerrisPE!\");
}
";

/// Lo que el usuario eligió en la portada. Lo resuelve el shell, que es quien
/// tiene acceso a las sesiones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accion {
    /// Abrir una sesión por su teoría.
    Abrir(SessionId),
    /// Abrir una sesión directamente en su Code Lab.
    AbrirCodeLab(SessionId),
}

/// La sesión por la que seguir: la empezada y sin terminar o, si no hay, la
/// primera pendiente. `None` si el estudiante terminó todo el curso.
pub(crate) fn siguiente_sesion(app: &AppContext, curso: &[CourseEntry]) -> Option<CourseEntry> {
    let id = app
        .progress
        .next_session(curso.iter().map(|entry| entry.meta.id.0))?;
    curso.iter().find(|entry| entry.meta.id.0 == id).copied()
}

pub fn mostrar_landing_page(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    curso: &[CourseEntry],
) -> Option<Accion> {
    let area = ui.max_rect();
    pintar_fondo(ui, area);

    let siguiente = siguiente_sesion(app, curso);
    let mut accion = None;
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            let margen = (area.width() * 0.05).clamp(16.0, 64.0);
            columna_centrada(ui, MAX_WIDTH + margen * 2.0, |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(margen as i8, 0))
                    .show(ui, |ui| {
                        cabecera(ui, app);
                        ui.add_space((area.height() * 0.06).clamp(20.0, 72.0));
                        accion = hero(ui, app, curso, siguiente);
                        ui.add_space((area.height() * 0.07).clamp(28.0, 72.0));
                        accion = ruta(ui, app, curso, siguiente).or(accion);
                        ui.add_space(32.0);
                    });
            });
        });
    accion
}

// --- Cabecera ---------------------------------------------------------------

fn cabecera(ui: &mut egui::Ui, app: &mut AppContext) {
    ui.add_space(16.0);
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 36.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.label(
                egui::RichText::new("Ferris")
                    .size(TextSize::HEADING)
                    .bold()
                    .color(Colors::accent()),
            );
            ui.label(
                egui::RichText::new("PE")
                    .size(TextSize::HEADING)
                    .bold()
                    .color(Colors::text_strong()),
            );

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                // El botón dice a qué modo se cambia, no el actual.
                let tema = match app.ui.theme {
                    ThemeMode::NocheRust => "Modo claro",
                    ThemeMode::Papel => "Modo oscuro",
                };
                if enlace_cabecera(ui, tema).clicked() {
                    app.alternar_tema();
                }
                menu_comunidad(ui);
                if enlace_cabecera(ui, "Mi progreso").clicked() {
                    app.ui.ruta_actual = Route::Panel;
                }
            });
        },
    );
    ui.add_space(12.0);
    let linea = ui.available_rect_before_wrap();
    ui.painter().hline(
        linea.x_range(),
        linea.top(),
        egui::Stroke::new(1.0, Colors::border()),
    );
}

/// Texto clicable de la cabecera, sin fondo hasta pasar el ratón.
fn enlace_cabecera(ui: &mut egui::Ui, texto: &str) -> egui::Response {
    ui.add(
        egui::Button::new(
            egui::RichText::new(texto)
                .size(TextSize::BODY)
                .color(Colors::text_muted()),
        )
        .frame_when_inactive(false),
    )
}

fn menu_comunidad(ui: &mut egui::Ui) {
    let boton = egui::Button::new(
        egui::RichText::new("Comunidad ⏷")
            .size(TextSize::BODY)
            .color(Colors::text_muted()),
    )
    .frame_when_inactive(false);
    egui::containers::menu::MenuButton::from_button(boton).ui(ui, |ui| {
        ui.set_min_width(170.0);
        let enlaces = [
            ("Repositorio en GitHub", REPO_URL),
            ("Discord", "https://discord.com"),
            ("Telegram", "https://telegram.org"),
        ];
        for (texto, url) in enlaces {
            if ui.button(texto).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(url));
            }
        }
    });
}

// --- Presentación -------------------------------------------------------------

fn hero(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    curso: &[CourseEntry],
    siguiente: Option<CourseEntry>,
) -> Option<Accion> {
    if ui.available_width() < SIDE_BY_SIDE_FROM {
        let accion = hero_texto(ui, app, curso, siguiente);
        ui.add_space(28.0);
        ventana_demo(ui, app);
        return accion;
    }

    let mut accion = None;
    ui.spacing_mut().item_spacing.x = 56.0;
    crate::ui::layout::columns(ui, 2, |columnas| {
        accion = hero_texto(&mut columnas[0], app, curso, siguiente);
        columnas[1].add_space(8.0);
        ventana_demo(&mut columnas[1], app);
    });
    accion
}

/// Titular, descripción y botones.
fn hero_texto(
    ui: &mut egui::Ui,
    app: &AppContext,
    curso: &[CourseEntry],
    siguiente: Option<CourseEntry>,
) -> Option<Accion> {
    let mut accion = None;
    let tamano = if ui.available_width() < COMPACT_TITLE_BELOW / 2.0 {
        TextSize::DISPLAY
    } else {
        TextSize::HERO
    };
    let formato = |color| egui::TextFormat {
        font_id: egui::FontId::new(tamano, fonts::bold()),
        color,
        line_height: Some(tamano * 1.15),
        ..Default::default()
    };
    let mut titulo = egui::text::LayoutJob::default();
    titulo.append(
        "Diviértete\naprendiendo ",
        0.0,
        formato(Colors::text_strong()),
    );
    titulo.append("Rust", 0.0, formato(Colors::accent()));
    ui.add(egui::Label::new(titulo).wrap());

    ui.add_space(18.0);
    ui.scope(|ui| {
        ui.set_max_width(MAX_DESCRIPTION_WIDTH);
        ui.add(
            egui::Label::new(
                egui::RichText::new(
                    "Lee un poco, escribe código de verdad y comprueba el resultado al instante. Todo en español y sin salir de la app.",
                )
                .size(TextSize::SUBHEADING)
                .color(Colors::text_muted())
                .line_height(Some(27.0)),
            )
            .wrap(),
        );
    });

    ui.add_space(22.0);
    let primera = curso.first().map(|entry| entry.meta.id);
    let empezada = siguiente.filter(|entry| app.progress.done_count(entry.meta.id.0) > 0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(12.0, 10.0);
        match (empezada, siguiente.or(curso.first().copied())) {
            (Some(entry), _) => {
                let texto = format!("Continuar · Sesión {}", entry.number);
                if btn_primary(ui, &texto).clicked() {
                    accion = Some(Accion::AbrirCodeLab(entry.meta.id));
                }
            }
            (None, _) => {
                if btn_primary(ui, "Comenzar el curso").clicked() {
                    accion = primera.map(Accion::Abrir);
                }
            }
        }
        if btn_secondary(ui, "Ir al Code Lab").clicked() {
            accion = siguiente
                .map(|entry| entry.meta.id)
                .or(primera)
                .map(Accion::AbrirCodeLab);
        }
    });

    ui.add_space(14.0);
    let terminadas = app.progress.finished_count();
    let progreso = if terminadas > 0 {
        format!("  ·  {terminadas} completadas")
    } else {
        String::new()
    };
    ui.label(
        egui::RichText::new(format!(
            "{} sesiones  ·  3 niveles  ·  Teoría, Code Lab y evaluación{progreso}",
            curso.len()
        ))
        .size(TextSize::SMALL)
        .color(Colors::text_dim()),
    );
    accion
}

/// Ventana de la app con un reto superado. Siempre oscura, como el Code Lab.
fn ventana_demo(ui: &mut egui::Ui, app: &AppContext) {
    let tema = app.editor.theme_set.themes[palette::syntax_theme_dark()].clone();
    palette::always_dark(ui, |ui| {
        egui::Frame::new()
            .fill(Colors::code_bg())
            .stroke(egui::Stroke::new(1.0, Colors::border_strong()))
            .corner_radius(egui::CornerRadius::same(16))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = 0.0;

                egui::Frame::new()
                    .fill(Colors::bg_canvas())
                    .inner_margin(egui::Margin::symmetric(14, 9))
                    .corner_radius(egui::CornerRadius {
                        nw: 16,
                        ne: 16,
                        sw: 0,
                        se: 0,
                    })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 7.0;
                            for _ in 0..3 {
                                let (punto, _) =
                                    ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
                                ui.painter().circle_filled(
                                    punto.center(),
                                    5.0,
                                    Colors::border_strong(),
                                );
                            }
                            ui.add_space(6.0);
                            ui.label(
                                egui::RichText::new("Tu primer programa")
                                    .font(egui::FontId::monospace(TextSize::SMALL))
                                    .color(Colors::text_muted()),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                egui::Frame::new()
                                    .fill(Colors::accent())
                                    .corner_radius(egui::CornerRadius::same(8))
                                    .inner_margin(egui::Margin::symmetric(11, 3))
                                    .show(ui, |ui| {
                                        ui.label(
                                            egui::RichText::new("Comprobar")
                                                .size(TextSize::SMALL)
                                                .bold()
                                                .color(Colors::on_accent()),
                                        );
                                    });
                            });
                        });
                    });

                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(8, 10))
                    .show(ui, |ui| {
                        crate::ui::highlighted_code_block(
                            ui,
                            DEMO_CODE,
                            &app.editor.syntax_set,
                            &tema,
                            "rs",
                        );
                    });

                let pie = egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(16, 11))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 9.0;
                            let (marca, _) =
                                ui.allocate_exact_size(vec2(18.0, 18.0), Sense::hover());
                            pintar_marca(ui.painter(), marca.center(), 9.0, Colors::success());
                            ui.label(
                                egui::RichText::new("¡Reto superado!")
                                    .size(TextSize::SMALL)
                                    .bold()
                                    .color(Colors::success()),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    egui::RichText::new("Compila y comprueba al instante")
                                        .size(TextSize::CAPTION)
                                        .color(Colors::text_dim()),
                                );
                            });
                        });
                    });
                ui.painter().hline(
                    pie.response.rect.x_range(),
                    pie.response.rect.top(),
                    egui::Stroke::new(1.0, Colors::border()),
                );
            });
    });
}

/// Círculo relleno con una marca de verificación dentro.
fn pintar_marca(painter: &egui::Painter, centro: egui::Pos2, radio: f32, color: egui::Color32) {
    painter.circle_filled(centro, radio, color);
    let escala = radio / 9.0;
    let trazo = egui::Stroke::new(1.8 * escala.max(0.8), Colors::bg_app());
    let a = centro + vec2(-3.6, 0.3) * escala;
    let b = centro + vec2(-1.0, 2.8) * escala;
    let c = centro + vec2(3.8, -2.6) * escala;
    painter.line_segment([a, b], trazo);
    painter.line_segment([b, c], trazo);
}

// --- Ruta ---------------------------------------------------------------------

fn descripcion_nivel(nivel: Level) -> &'static str {
    match nivel {
        Level::Fundamentos => "Herramientas, tipos, memoria y control de flujo",
        Level::Intermedio => "Closures, iteradores, errores, genéricos y traits",
        Level::Avanzado => "Lifetimes, testing, smart pointers y concurrencia",
    }
}

/// La ruta del curso: un nodo por sesión y, debajo, los tres niveles.
fn ruta(
    ui: &mut egui::Ui,
    app: &AppContext,
    curso: &[CourseEntry],
    siguiente: Option<CourseEntry>,
) -> Option<Accion> {
    let mut accion = None;
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("Tu ruta")
                .size(TextSize::HEADING)
                .bold()
                .color(Colors::text_strong()),
        );
        ui.add_space(10.0);
        ui.label(
            egui::RichText::new(format!(
                "{} sesiones en 3 niveles  ·  pasa el ratón para ver cada una",
                curso.len()
            ))
            .size(TextSize::SMALL)
            .color(Colors::text_dim()),
        );
    });
    ui.add_space(20.0);

    let ancho = ui.available_width();
    let por_fila = if ancho >= ROUTE_ONE_ROW_FROM {
        curso.len().max(1)
    } else {
        curso.len().div_ceil(2).max(1)
    };
    let actual = siguiente.and_then(|entry| curso.iter().position(|e| e.number == entry.number));

    for (fila, grupo) in curso.chunks(por_fila).enumerate() {
        if fila > 0 {
            ui.add_space(14.0);
        }
        let inicio = fila * por_fila;
        let (rect, _) =
            ui.allocate_exact_size(vec2(ancho, NODE_RADIUS * 2.0 + 2.0), Sense::hover());
        let y = rect.center().y;
        let izquierda = rect.left() + NODE_RADIUS;
        let paso = if grupo.len() > 1 {
            (ancho - NODE_RADIUS * 2.0) / (grupo.len() as f32 - 1.0)
        } else {
            0.0
        };

        let painter = ui.painter();
        painter.hline(
            izquierda..=rect.right() - NODE_RADIUS,
            y,
            egui::Stroke::new(2.0, Colors::border_strong()),
        );
        // El tramo recorrido llega hasta el nodo por el que se sigue.
        let hecho_hasta = match actual {
            Some(a) if a >= inicio + grupo.len() => Some(grupo.len() - 1),
            Some(a) if a > inicio => Some(a - inicio),
            None => Some(grupo.len() - 1),
            _ => None,
        };
        if let Some(hasta) = hecho_hasta {
            painter.hline(
                izquierda..=izquierda + hasta as f32 * paso,
                y,
                egui::Stroke::new(2.0, Colors::success()),
            );
        }

        for (indice, entry) in grupo.iter().enumerate() {
            let centro = pos2(izquierda + indice as f32 * paso, y);
            let zona = Rect::from_center_size(centro, vec2(NODE_RADIUS * 2.0, NODE_RADIUS * 2.0));
            let respuesta = ui.interact(
                zona,
                egui::Id::new(("portada_nodo", entry.number)),
                Sense::click(),
            );
            let terminada = app.progress.is_finished(entry.meta.id.0);
            let es_actual = siguiente.is_some_and(|s| s.number == entry.number);
            pintar_nodo(
                ui,
                centro,
                entry.number,
                terminada,
                es_actual,
                respuesta.hovered(),
            );

            let respuesta = respuesta
                .on_hover_text(format!("{:02} · {}", entry.number, entry.meta.label))
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            if respuesta.clicked() {
                accion = Some(Accion::Abrir(entry.meta.id));
            }
        }
    }

    ui.add_space(18.0);
    niveles(ui, siguiente);
    accion
}

fn pintar_nodo(
    ui: &egui::Ui,
    centro: egui::Pos2,
    numero: usize,
    terminada: bool,
    actual: bool,
    encima: bool,
) {
    let painter = ui.painter();
    let fuente = egui::FontId::monospace(TextSize::SMALL);
    if terminada {
        pintar_marca(painter, centro, NODE_RADIUS, Colors::success());
    } else if actual {
        painter.circle_filled(
            centro,
            NODE_RADIUS + 6.0,
            Colors::with_alpha(Colors::accent(), 46),
        );
        painter.circle_filled(centro, NODE_RADIUS, Colors::accent());
        painter.text(
            centro,
            egui::Align2::CENTER_CENTER,
            numero,
            egui::FontId::new(TextSize::SMALL, fonts::bold()),
            Colors::on_accent(),
        );
    } else {
        let borde = if encima {
            Colors::text_dim()
        } else {
            Colors::border_strong()
        };
        painter.circle_filled(centro, NODE_RADIUS - 1.0, Colors::surface_alt());
        painter.circle_stroke(centro, NODE_RADIUS - 1.0, egui::Stroke::new(2.0, borde));
        painter.text(
            centro,
            egui::Align2::CENTER_CENTER,
            numero,
            fuente,
            Colors::text_dim(),
        );
    }
}

/// Los tres niveles bajo la ruta; el que contiene la sesión actual lleva la
/// línea superior en acento.
fn niveles(ui: &mut egui::Ui, siguiente: Option<CourseEntry>) {
    let niveles = [Level::Fundamentos, Level::Intermedio, Level::Avanzado];
    let pintar = |ui: &mut egui::Ui, nivel: Level| {
        let linea = if siguiente.is_some_and(|s| s.level == nivel) {
            Colors::accent()
        } else {
            Colors::border_strong()
        };
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 2.0), Sense::hover());
        ui.painter().rect_filled(rect, 1.0, linea);
        ui.add_space(10.0);
        ui.label(
            egui::RichText::new(nivel.label())
                .size(TextSize::LEAD)
                .bold()
                .color(Colors::text_strong()),
        );
        ui.add_space(3.0);
        ui.add(
            egui::Label::new(
                egui::RichText::new(descripcion_nivel(nivel))
                    .size(TextSize::BODY)
                    .color(Colors::text_muted()),
            )
            .wrap(),
        );
    };

    if ui.available_width() < ROUTE_ONE_ROW_FROM {
        for nivel in niveles {
            pintar(ui, nivel);
            ui.add_space(14.0);
        }
    } else {
        ui.spacing_mut().item_spacing.x = 16.0;
        crate::ui::layout::columns(ui, niveles.len(), |columnas| {
            for (columna, nivel) in columnas.iter_mut().zip(niveles) {
                pintar(columna, nivel);
            }
        });
    }
}

// --- Maquetación --------------------------------------------------------------

/// Centra el contenido en una columna de como mucho `max_width`.
pub(crate) fn columna_centrada(
    ui: &mut egui::Ui,
    max_width: f32,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let disponible = ui.available_rect_before_wrap();
    let ancho = disponible.width().min(max_width);
    let columna = Rect::from_min_size(
        pos2(disponible.center().x - ancho / 2.0, disponible.top()),
        vec2(ancho, disponible.height()),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(columna)
            .layout(Layout::top_down(Align::Center)),
        add_contents,
    );
}

// --- Fondo --------------------------------------------------------------------

fn pintar_fondo(ui: &egui::Ui, rect: Rect) {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, egui::CornerRadius::ZERO, Colors::bg_canvas());

    let oscuro = ui.visuals().dark_mode;
    let centro_halo = pos2(
        rect.center().x,
        rect.top() + (rect.height() * 0.34).min(320.0),
    );
    pintar_halo(
        &painter,
        centro_halo,
        vec2(rect.width() * 0.42, rect.height() * 0.34),
        Colors::with_alpha(Colors::accent(), if oscuro { 40 } else { 18 }),
    );

    let time = ui.input(|i| i.time) as f32;
    let puntero = ui.input(|i| i.pointer.hover_pos()).unwrap_or(rect.center());
    let parallax = vec2(
        ((puntero.x - rect.center().x) / rect.width().max(1.0)).clamp(-0.5, 0.5),
        ((puntero.y - rect.center().y) / rect.height().max(1.0)).clamp(-0.5, 0.5),
    );
    pintar_estrellas(
        &painter,
        rect,
        time,
        parallax,
        if oscuro { 1.0 } else { 0.45 },
    );

    ui.ctx().request_repaint();
}

/// Degradado radial elíptico de `color` en el centro a transparente en el borde.
///
/// Se dibuja en varios anillos con una caída suave (smoothstep). Con un solo
/// abanico la caída es lineal y el borde de cada escalón de 8 bits se ve como
/// un anillo, sobre todo en el modo claro.
fn pintar_halo(
    painter: &egui::Painter,
    centro: egui::Pos2,
    radio: egui::Vec2,
    color: egui::Color32,
) {
    const SEGMENTOS: u32 = 72;
    const ANILLOS: u32 = 12;

    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(centro, color);
    for anillo in 1..=ANILLOS {
        let t = anillo as f32 / ANILLOS as f32;
        let caida = 1.0 - t * t * (3.0 - 2.0 * t);
        for i in 0..SEGMENTOS {
            let angulo = i as f32 / SEGMENTOS as f32 * std::f32::consts::TAU;
            let punto = centro + vec2(angulo.cos() * radio.x, angulo.sin() * radio.y) * t;
            mesh.colored_vertex(punto, color.gamma_multiply(caida));
        }
    }

    let vertice = |anillo: u32, i: u32| 1 + (anillo - 1) * SEGMENTOS + i % SEGMENTOS;
    for i in 0..SEGMENTOS {
        mesh.add_triangle(0, vertice(1, i), vertice(1, i + 1));
    }
    for anillo in 1..ANILLOS {
        for i in 0..SEGMENTOS {
            let (a, b) = (vertice(anillo, i), vertice(anillo, i + 1));
            let (c, d) = (vertice(anillo + 1, i), vertice(anillo + 1, i + 1));
            mesh.add_triangle(a, b, c);
            mesh.add_triangle(b, d, c);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Estrellas que se acercan al observador a velocidad constante, con una
/// estela corta. `intensidad` atenúa todo el campo (en modo claro).
fn pintar_estrellas(
    painter: &egui::Painter,
    rect: Rect,
    time: f32,
    parallax: egui::Vec2,
    intensidad: f32,
) {
    const ESTRELLAS: usize = 260;
    const PROFUNDIDAD: f32 = 1600.0;
    const VELOCIDAD: f32 = 120.0;
    const FOV: f32 = 460.0;
    const EXTENSION: f32 = 950.0;

    let centro = rect.center() + parallax * vec2(24.0, 16.0);
    let pseudo_aleatorio = |semilla: f32| (semilla.sin() * 43_758.547).fract();
    let (cerca, media, lejos) = (Colors::text_strong(), Colors::accent_alt(), Colors::info());

    for i in 0..ESTRELLAS {
        let semilla = i as f32 * 17.371;
        let x = pseudo_aleatorio(semilla * 12.9898 + 3.1) * EXTENSION * 2.0 - EXTENSION;
        let y = pseudo_aleatorio(semilla * 78.233 + 7.5) * EXTENSION * 1.5 - EXTENSION * 0.75;
        let z0 = pseudo_aleatorio(semilla * 43.123 + 1.9).abs() * PROFUNDIDAD;
        let z = (z0 - time * VELOCIDAD).rem_euclid(PROFUNDIDAD) + 25.0;

        let proyectar = |profundidad: f32| {
            let escala = FOV / profundidad;
            pos2(
                centro.x + (x + parallax.x * 80.0) * escala,
                centro.y + (y + parallax.y * 60.0) * escala,
            )
        };
        let cercania = (1.0 - z / PROFUNDIDAD).clamp(0.0, 1.0);
        let ahora = proyectar(z);
        let antes = proyectar(z + 30.0 * cercania.powf(1.35) + 4.0);
        if !rect.contains(ahora) {
            continue;
        }

        let alpha = ((cercania.powf(0.85) * 200.0 + 15.0) * intensidad) as u8;
        let base = if cercania > 0.82 {
            cerca
        } else if cercania > 0.42 {
            media
        } else {
            lejos
        };
        let grosor = (cercania * 1.8 + 0.5).min(2.6);
        painter.line_segment(
            [antes, ahora],
            egui::Stroke::new(grosor, Colors::with_alpha(base, alpha)),
        );
    }
}
