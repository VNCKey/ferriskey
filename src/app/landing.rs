//! Portada: presentación del curso, acceso rápido y temario por niveles.
//!
//! Sigue el modo claro/oscuro como el resto de la app. El fondo es un campo de
//! estrellas animado con un halo del color de acento detrás del título.

use crate::app::AppContext;
use crate::core::preferences::ThemeMode;
use crate::sessions::{CourseEntry, Level, SessionId, foundations};
use crate::ui::button::{btn_primary, btn_secondary, filled_button_width};
use crate::ui::{Colors, RichTextExt, TextSize};
use eframe::egui::{self, Align, Layout, Rect, Sense, UiBuilder, pos2, vec2};

/// Ancho máximo del contenido de la portada.
const MAX_WIDTH: f32 = 1120.0;
/// Ancho máximo de la descripción, para que no pase de ~75 caracteres por línea.
const MAX_DESCRIPTION_WIDTH: f32 = 620.0;
/// Por debajo de este ancho, las tarjetas de nivel se apilan.
const STACK_BELOW: f32 = 760.0;
/// Por debajo de este ancho, el título usa un paso menor de la escala.
const COMPACT_TITLE_BELOW: f32 = 960.0;

const REPO_URL: &str = "https://github.com/VNCKey/ferriskey";

/// Lo que el usuario eligió en la portada. Lo resuelve el shell, que es quien
/// tiene acceso a las sesiones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accion {
    /// Abrir una sesión por su teoría.
    Abrir(SessionId),
    /// Abrir una sesión directamente en su Code Lab.
    AbrirCodeLab(SessionId),
}

/// Clave donde la portada deja las sesiones terminadas para sus piezas.
const TERMINADAS_ID: &str = "portada_sesiones_terminadas";

pub fn mostrar_landing_page(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    curso: &[CourseEntry],
) -> Option<Accion> {
    let area = ui.max_rect();
    pintar_fondo(ui, area);

    // Las sesiones con todos los retos superados, para marcarlas más abajo.
    let terminadas: Vec<&'static str> = curso
        .iter()
        .filter(|entry| app.progress.is_finished(entry.meta.id.0))
        .map(|entry| entry.meta.id.0)
        .collect();
    ui.data_mut(|datos| datos.insert_temp(egui::Id::new(TERMINADAS_ID), terminadas));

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
                        ui.add_space((area.height() * 0.09).clamp(24.0, 96.0));
                        if let Some(elegida) = hero(ui, curso) {
                            accion = Some(elegida);
                        }
                        ui.add_space((area.height() * 0.08).clamp(32.0, 88.0));
                        if let Some(elegida) = temario(ui, curso) {
                            accion = Some(elegida);
                        }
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

fn hero(ui: &mut egui::Ui, curso: &[CourseEntry]) -> Option<Accion> {
    let mut accion = None;
    let estrecho = ui.available_width() < COMPACT_TITLE_BELOW;

    etiqueta_superior(ui, "Curso interactivo de Rust en español");
    ui.add_space(20.0);

    let tamano = if estrecho {
        TextSize::DISPLAY
    } else {
        TextSize::HERO
    };
    let titulo = |texto: &str, color| {
        egui::RichText::new(texto)
            .size(tamano)
            .bold()
            .color(color)
            .line_height(Some(tamano * 1.15))
    };
    texto_centrado(
        ui,
        ui.available_width(),
        titulo("Diviértete conociendo", Colors::text_strong()),
    );
    texto_centrado(
        ui,
        ui.available_width(),
        titulo("y aprendiendo Rust", Colors::accent()),
    );

    ui.add_space(16.0);
    texto_centrado(
        ui,
        MAX_DESCRIPTION_WIDTH,
        egui::RichText::new(
            "FerrisPE te guía paso a paso desde los conceptos más básicos hasta los más \
             avanzados, con explicaciones interactivas, ejemplos visuales y desafíos de \
             código que compilas y ejecutas con Cargo.",
        )
        .size(TextSize::LEAD)
        .color(Colors::text_muted())
        .line_height(Some(TextSize::LEAD * 1.6)),
    );

    ui.add_space(28.0);
    const COMENZAR: &str = "Comenzar el curso";
    const CODE_LAB: &str = "Ir al Code Lab";
    let separacion = 12.0;
    let ancho_fila = filled_button_width(ui, COMENZAR, true)
        + separacion
        + filled_button_width(ui, CODE_LAB, false);
    let primera = curso.first().map_or(foundations::ID, |entry| entry.meta.id);
    ui.allocate_ui_with_layout(
        vec2(ancho_fila, 40.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = separacion;
            if btn_primary(ui, COMENZAR).clicked() {
                accion = Some(Accion::Abrir(primera));
            }
            if btn_secondary(ui, CODE_LAB).clicked() {
                accion = Some(Accion::AbrirCodeLab(primera));
            }
        },
    );

    ui.add_space(16.0);
    let niveles = curso
        .iter()
        .map(|entry| entry.level)
        .fold(Vec::new(), |mut vistos, nivel| {
            if !vistos.contains(&nivel) {
                vistos.push(nivel);
            }
            vistos
        })
        .len();
    let terminadas = ui
        .data(|datos| datos.get_temp::<Vec<&'static str>>(egui::Id::new(TERMINADAS_ID)))
        .map_or(0, |sesiones| sesiones.len());
    let progreso = if terminadas > 0 {
        format!("  ·  {terminadas} completadas")
    } else {
        String::new()
    };
    ui.label(
        egui::RichText::new(format!(
            "{} sesiones  ·  {niveles} niveles  ·  Teoría, Code Lab y evaluación{progreso}",
            curso.len()
        ))
        .size(TextSize::SMALL)
        .color(Colors::text_dim()),
    );
    accion
}

/// Pastilla con un punto de acento que presenta el título.
fn etiqueta_superior(ui: &mut egui::Ui, texto: &str) {
    const PADDING: egui::Vec2 = vec2(12.0, 6.0);
    const PUNTO: f32 = 6.0;

    let galley = ui.painter().layout_no_wrap(
        texto.to_owned(),
        egui::FontId::new(TextSize::SMALL, crate::ui::fonts::medium()),
        Colors::accent(),
    );
    let size = galley.size() + PADDING * 2.0 + vec2(PUNTO + 8.0, 0.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same((rect.height() / 2.0) as u8),
        Colors::with_alpha(Colors::accent(), 22),
        egui::Stroke::new(1.0, Colors::with_alpha(Colors::accent(), 90)),
        egui::StrokeKind::Inside,
    );
    painter.circle_filled(
        pos2(rect.left() + PADDING.x + PUNTO / 2.0, rect.center().y),
        PUNTO / 2.0,
        Colors::accent(),
    );
    let pos = pos2(
        rect.left() + PADDING.x + PUNTO + 8.0,
        rect.center().y - galley.size().y / 2.0,
    );
    painter.galley(pos, galley, Colors::accent());
}

// --- Temario ------------------------------------------------------------------

fn temario(ui: &mut egui::Ui, curso: &[CourseEntry]) -> Option<Accion> {
    let mut accion = None;

    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 28.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.label(
                egui::RichText::new("Temario")
                    .size(TextSize::HEADING)
                    .bold()
                    .color(Colors::text_strong()),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(
                    egui::RichText::new("Elige un nivel o ve directo a una sesión")
                        .size(TextSize::SMALL)
                        .color(Colors::text_dim()),
                );
            });
        },
    );
    ui.add_space(12.0);

    let niveles = [Level::Fundamentos, Level::Intermedio, Level::Avanzado];
    let sesiones = |nivel: Level| -> Vec<CourseEntry> {
        curso
            .iter()
            .filter(|entry| entry.level == nivel)
            .copied()
            .collect()
    };

    if ui.available_width() < STACK_BELOW {
        for (indice, nivel) in niveles.into_iter().enumerate() {
            let tarjeta = tarjeta_nivel(ui, indice + 1, nivel, &sesiones(nivel), 0.0);
            accion = accion.or(tarjeta.accion);
            ui.add_space(12.0);
        }
    } else {
        // Las tarjetas de una fila miden lo que la más alta. Esa altura solo se
        // conoce después de dibujarlas, así que se aplica en el frame siguiente.
        let id_alto = ui.id().with("alto_tarjetas_nivel");
        let alto_previo = ui.data(|d| d.get_temp::<f32>(id_alto)).unwrap_or(0.0);
        let mut alto_max: f32 = 0.0;

        ui.spacing_mut().item_spacing.x = 16.0;
        crate::ui::layout::columns(ui, niveles.len(), |columnas| {
            for (indice, (columna, nivel)) in columnas.iter_mut().zip(niveles).enumerate() {
                let tarjeta =
                    tarjeta_nivel(columna, indice + 1, nivel, &sesiones(nivel), alto_previo);
                accion = accion.or(tarjeta.accion);
                alto_max = alto_max.max(tarjeta.alto_natural);
            }
        });

        ui.data_mut(|d| d.insert_temp(id_alto, alto_max));
        if (alto_max - alto_previo).abs() > 0.5 {
            ui.ctx()
                .request_discard("igualar el alto de las tarjetas de nivel");
        }
    }
    accion
}

struct Tarjeta {
    accion: Option<Accion>,
    /// Alto del contenido sin el relleno añadido para igualar la fila.
    alto_natural: f32,
}

fn descripcion_nivel(nivel: Level) -> &'static str {
    match nivel {
        Level::Fundamentos => "Lo esencial del lenguaje y su modelo de memoria.",
        Level::Intermedio => "Cómo se organiza un programa real en Rust.",
        Level::Avanzado => "Abstracciones, pruebas y programas concurrentes.",
    }
}

/// Tarjeta de un nivel, de al menos `alto_min` de contenido. Toda la tarjeta
/// abre la primera sesión del nivel; cada chip abre su sesión.
fn tarjeta_nivel(
    ui: &mut egui::Ui,
    numero: usize,
    nivel: Level,
    sesiones: &[CourseEntry],
    alto_min: f32,
) -> Tarjeta {
    let (Some(primera), Some(ultima)) = (sesiones.first(), sesiones.last()) else {
        return Tarjeta {
            accion: None,
            alto_natural: 0.0,
        };
    };
    let mut accion = None;
    let mut alto_natural = 0.0;

    let respuesta = ui
        .scope_builder(UiBuilder::new().sense(Sense::click()), |ui| {
            let encima = ui.response().hovered();
            egui::Frame::new()
                .fill(Colors::with_alpha(Colors::surface(), 238))
                .stroke(egui::Stroke::new(
                    1.0,
                    if encima {
                        Colors::with_alpha(Colors::accent(), 160)
                    } else {
                        Colors::border()
                    },
                ))
                .corner_radius(egui::CornerRadius::same(12))
                .inner_margin(egui::Margin::same(20))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    // `set_min_height` reserva el alto desde el cursor: se llama
                    // antes de añadir nada para que cuente desde arriba.
                    let arriba = ui.cursor().top();
                    ui.set_min_height(alto_min);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("Nivel {numero}"))
                                .size(TextSize::CAPTION)
                                .emphasis()
                                .color(Colors::accent()),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Sesiones {}–{}",
                                    primera.number, ultima.number
                                ))
                                .size(TextSize::CAPTION)
                                .color(Colors::text_dim()),
                            );
                        });
                    });
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new(nivel.label())
                            .size(TextSize::HEADING)
                            .bold()
                            .color(Colors::text_strong()),
                    );
                    ui.add_space(2.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(descripcion_nivel(nivel))
                                .size(TextSize::BODY)
                                .color(Colors::text_muted()),
                        )
                        .wrap(),
                    );
                    ui.add_space(14.0);
                    let chips = ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                        for entry in sesiones {
                            if chip_sesion(ui, entry).clicked() {
                                accion = Some(Accion::Abrir(entry.meta.id));
                            }
                        }
                    });
                    alto_natural = chips.response.rect.bottom() - arriba;
                });
        })
        .response
        .on_hover_cursor(egui::CursorIcon::PointingHand);

    if accion.is_none() && respuesta.clicked() {
        accion = Some(Accion::Abrir(primera.meta.id));
    }
    Tarjeta {
        accion,
        alto_natural,
    }
}

/// Chip con el número y el nombre de una sesión.
fn chip_sesion(ui: &mut egui::Ui, entry: &CourseEntry) -> egui::Response {
    const PADDING: egui::Vec2 = vec2(9.0, 5.0);

    let mut job = egui::text::LayoutJob::default();
    let terminada = ui
        .data(|datos| datos.get_temp::<Vec<&'static str>>(egui::Id::new(TERMINADAS_ID)))
        .is_some_and(|sesiones| sesiones.contains(&entry.meta.id.0));
    let numero = egui::TextFormat {
        font_id: egui::FontId::new(TextSize::SMALL, crate::ui::fonts::medium()),
        color: if terminada {
            Colors::success()
        } else {
            Colors::text_dim()
        },
        ..Default::default()
    };
    let nombre = egui::TextFormat {
        font_id: egui::FontId::proportional(TextSize::SMALL),
        color: Colors::text(),
        ..Default::default()
    };
    job.append(&format!("{:02}", entry.number), 0.0, numero);
    job.append(entry.meta.label, 6.0, nombre);
    let galley = ui.painter().layout_job(job);

    let (rect, respuesta) = ui.allocate_exact_size(galley.size() + PADDING * 2.0, Sense::click());
    if ui.is_rect_visible(rect) {
        let fill = if respuesta.is_pointer_button_down_on() {
            Colors::nav_pressed()
        } else if respuesta.hovered() {
            Colors::nav_hover()
        } else {
            Colors::surface_alt()
        };
        let borde = if respuesta.hovered() {
            Colors::border_strong()
        } else {
            Colors::border()
        };
        ui.painter().rect(
            rect,
            egui::CornerRadius::same(6),
            fill,
            egui::Stroke::new(1.0, borde),
            egui::StrokeKind::Inside,
        );
        ui.painter()
            .galley(rect.min + PADDING, galley, Colors::text());
    }
    respuesta
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(entry.meta.title)
}

// --- Maquetación --------------------------------------------------------------

/// Centra el contenido en una columna de como mucho `max_width`.
fn columna_centrada(ui: &mut egui::Ui, max_width: f32, add_contents: impl FnOnce(&mut egui::Ui)) {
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

/// Texto centrado que salta de línea al llegar a `max_width`.
///
/// No se usa `ui.add_sized`: coloca el widget con un layout centrado y
/// justificado, y al partirse la línea aparecen huecos entre palabras.
fn texto_centrado(ui: &mut egui::Ui, max_width: f32, texto: egui::RichText) {
    ui.scope(|ui| {
        ui.set_max_width(max_width);
        ui.add(egui::Label::new(texto).wrap());
    });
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
