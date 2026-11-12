//! Panel de progreso: dónde seguir, cuánto llevas y el estado de cada nivel.

use crate::app::AppContext;
use crate::app::landing::{Accion, columna_centrada, siguiente_sesion};
use crate::sessions::{CourseEntry, Level};
use crate::ui::button::{btn_primary, btn_secondary};
use crate::ui::{Colors, RichTextExt, TextSize, fonts};
use eframe::egui::{self, Align, Layout, Sense, vec2};

/// Ancho máximo del contenido.
const MAX_WIDTH: f32 = 1120.0;
/// Por debajo de este ancho, las tarjetas de nivel se apilan.
const STACK_BELOW: f32 = 760.0;

/// Estado de una sesión en el panel.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Estado {
    Terminada,
    Actual,
    Pendiente,
}

pub fn mostrar(ui: &mut egui::Ui, app: &mut AppContext, curso: &[CourseEntry]) -> Option<Accion> {
    let siguiente = siguiente_sesion(app, curso);
    let mut accion = None;

    egui::ScrollArea::vertical()
        .id_salt("panel_progreso_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            columna_centrada(ui, MAX_WIDTH, |ui| {
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.add_space(8.0);
                    cabecera(ui, app);
                    ui.add_space(24.0);
                    accion = continuar(ui, app, siguiente);
                    ui.add_space(24.0);
                    accion = niveles(ui, app, curso, siguiente).or(accion);
                    ui.add_space(32.0);
                });
            });
        });
    accion
}

fn cabecera(ui: &mut egui::Ui, app: &AppContext) {
    /// Ancho reservado a las dos cifras de la derecha.
    const CIFRAS: f32 = 330.0;
    let empezado = app.progress.total_done() > 0;
    let total = ui.available_width();

    let titulo = |ui: &mut egui::Ui| {
        ui.label(
            egui::RichText::new(if empezado {
                "BIENVENIDO DE NUEVO"
            } else {
                "TU PANEL"
            })
            .size(TextSize::SMALL)
            .font(egui::FontId::new(TextSize::SMALL, fonts::bold()))
            .color(Colors::text_dim()),
        );
        ui.add_space(6.0);
        ui.add(
            egui::Label::new(
                egui::RichText::new(if empezado {
                    "Sigue donde lo dejaste"
                } else {
                    "Empieza tu ruta"
                })
                .font(egui::FontId::new(TextSize::HERO, fonts::bold()))
                .color(Colors::text_strong()),
            )
            .wrap(),
        );
    };
    let cifras = |ui: &mut egui::Ui| {
        ui.spacing_mut().item_spacing.x = 32.0;
        let retos = app.progress.total_done();
        cifra(
            ui,
            retos,
            if retos == 1 {
                "reto superado"
            } else {
                "retos superados"
            },
        );
        let sesiones = app.progress.finished_count();
        cifra(
            ui,
            sesiones,
            if sesiones == 1 {
                "sesión terminada"
            } else {
                "sesiones terminadas"
            },
        );
    };

    if total < 720.0 {
        ui.vertical(titulo);
        ui.add_space(14.0);
        ui.horizontal(cifras);
        return;
    }
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            vec2(total - CIFRAS, 0.0),
            Layout::top_down(Align::Min),
            titulo,
        );
        ui.add_space(24.0);
        ui.vertical(|ui| {
            ui.add_space(14.0);
            ui.horizontal(cifras);
        });
    });
}

fn cifra(ui: &mut egui::Ui, valor: usize, etiqueta: &str) {
    ui.vertical(|ui| {
        ui.label(
            egui::RichText::new(valor.to_string())
                .font(egui::FontId::new(TextSize::DISPLAY, fonts::bold()))
                .color(Colors::text_strong()),
        );
        ui.label(
            egui::RichText::new(etiqueta)
                .size(TextSize::SMALL)
                .color(Colors::text_muted()),
        );
    });
}

/// Tarjeta grande con la sesión por la que seguir.
fn continuar(
    ui: &mut egui::Ui,
    app: &AppContext,
    siguiente: Option<CourseEntry>,
) -> Option<Accion> {
    let mut accion = None;
    let acento = Colors::accent();
    egui::Frame::new()
        .fill(Colors::with_alpha(acento, 18))
        .stroke(egui::Stroke::new(1.0, Colors::with_alpha(acento, 90)))
        .corner_radius(egui::CornerRadius::same(20))
        .inner_margin(egui::Margin::same(28))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let Some(entry) = siguiente else {
                ui.label(
                    egui::RichText::new("¡Has terminado todo el curso!")
                        .font(egui::FontId::new(TextSize::DISPLAY, fonts::bold()))
                        .color(Colors::text_strong()),
                );
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new("Repasa cualquier sesión desde la lista de abajo.")
                        .size(TextSize::BODY)
                        .color(Colors::text_muted()),
                );
                return;
            };

            let id = entry.meta.id;
            let hechos = app.progress.done_count(id.0);
            let total = app.progress.total_of(id.0);

            ui.label(
                egui::RichText::new(format!("CONTINUAR  ·  SESIÓN {:02}", entry.number))
                    .size(TextSize::SMALL)
                    .font(egui::FontId::new(TextSize::SMALL, fonts::bold()))
                    .color(acento),
            );
            ui.add_space(8.0);
            ui.label(
                egui::RichText::new(entry.meta.label)
                    .font(egui::FontId::new(TextSize::DISPLAY, fonts::bold()))
                    .color(Colors::text_strong()),
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(match total {
                    Some(total) if hechos < total => format!("Reto {} de {total}", hechos + 1),
                    Some(total) => format!("{total} retos superados"),
                    None => "Todavía no has empezado esta sesión".to_owned(),
                })
                .size(TextSize::LEAD)
                .color(Colors::text_muted()),
            );

            if let Some(total) = total.filter(|total| *total > 0) {
                ui.add_space(16.0);
                barra_segmentada(ui, hechos, total);
            }

            ui.add_space(18.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
                if btn_primary(ui, "Abrir el Code Lab").clicked() {
                    accion = Some(Accion::AbrirCodeLab(id));
                }
                if btn_secondary(ui, "Repasar la teoría").clicked() {
                    accion = Some(Accion::Abrir(id));
                }
            });
        });
    accion
}

/// Una pastilla por reto: verde los superados, acento el siguiente.
fn barra_segmentada(ui: &mut egui::Ui, hechos: usize, total: usize) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
    let hueco = 5.0;
    let ancho = (rect.width() - hueco * (total as f32 - 1.0)) / total as f32;
    for indice in 0..total {
        let color = if indice < hechos {
            Colors::success()
        } else if indice == hechos {
            Colors::accent()
        } else {
            Colors::border_strong()
        };
        let x = rect.left() + indice as f32 * (ancho + hueco);
        ui.painter().rect_filled(
            egui::Rect::from_min_size(egui::pos2(x, rect.top()), vec2(ancho, 6.0)),
            egui::CornerRadius::same(3),
            color,
        );
    }
}

fn niveles(
    ui: &mut egui::Ui,
    app: &AppContext,
    curso: &[CourseEntry],
    siguiente: Option<CourseEntry>,
) -> Option<Accion> {
    let niveles = [Level::Fundamentos, Level::Intermedio, Level::Avanzado];
    let mut accion = None;

    if ui.available_width() < STACK_BELOW {
        for nivel in niveles {
            accion = tarjeta_nivel(ui, app, curso, nivel, siguiente).or(accion);
            ui.add_space(14.0);
        }
    } else {
        ui.spacing_mut().item_spacing.x = 20.0;
        crate::ui::layout::columns(ui, niveles.len(), |columnas| {
            for (columna, nivel) in columnas.iter_mut().zip(niveles) {
                accion = tarjeta_nivel(columna, app, curso, nivel, siguiente).or(accion);
            }
        });
    }
    accion
}

fn tarjeta_nivel(
    ui: &mut egui::Ui,
    app: &AppContext,
    curso: &[CourseEntry],
    nivel: Level,
    siguiente: Option<CourseEntry>,
) -> Option<Accion> {
    let sesiones: Vec<&CourseEntry> = curso.iter().filter(|entry| entry.level == nivel).collect();
    let terminadas = sesiones
        .iter()
        .filter(|entry| app.progress.is_finished(entry.meta.id.0))
        .count();
    let en_curso = siguiente.is_some_and(|s| s.level == nivel);
    let mut accion = None;

    egui::Frame::new()
        .fill(Colors::surface())
        .stroke(egui::Stroke::new(1.0, Colors::border()))
        .corner_radius(egui::CornerRadius::same(18))
        .inner_margin(egui::Margin::symmetric(22, 20))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(nivel.label())
                        .size(TextSize::HEADING)
                        .bold()
                        .color(Colors::text_strong()),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (texto, color) = if terminadas == sesiones.len() && !sesiones.is_empty() {
                        ("terminado".to_owned(), Colors::success())
                    } else if en_curso {
                        ("en curso".to_owned(), Colors::accent())
                    } else {
                        (
                            format!("{terminadas} / {}", sesiones.len()),
                            Colors::text_dim(),
                        )
                    };
                    ui.label(
                        egui::RichText::new(texto)
                            .size(TextSize::SMALL)
                            .color(color),
                    );
                });
            });
            ui.add_space(10.0);
            barra_de_nivel(ui, terminadas, sesiones.len(), en_curso);
            ui.add_space(14.0);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for entry in sesiones {
                    let estado = if app.progress.is_finished(entry.meta.id.0) {
                        Estado::Terminada
                    } else if siguiente.is_some_and(|s| s.number == entry.number) {
                        Estado::Actual
                    } else {
                        Estado::Pendiente
                    };
                    if chip_sesion(ui, entry, estado).clicked() {
                        accion = Some(Accion::Abrir(entry.meta.id));
                    }
                }
            });
        });
    accion
}

/// Barra continua del nivel: lo terminado en verde.
fn barra_de_nivel(ui: &mut egui::Ui, terminadas: usize, total: usize, en_curso: bool) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 6.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(3), Colors::border_strong());
    if total == 0 {
        return;
    }
    let fraccion = terminadas as f32 / total as f32;
    // Un nivel empezado muestra un resto mínimo en acento para que se vea.
    let (fraccion, color) = if fraccion == 0.0 && en_curso {
        (0.06, Colors::accent())
    } else {
        (fraccion, Colors::success())
    };
    if fraccion > 0.0 {
        ui.painter().rect_filled(
            egui::Rect::from_min_size(rect.min, vec2(rect.width() * fraccion, 6.0)),
            egui::CornerRadius::same(3),
            color,
        );
    }
}

/// Chip con el número y el nombre de una sesión.
fn chip_sesion(ui: &mut egui::Ui, entry: &CourseEntry, estado: Estado) -> egui::Response {
    const PADDING: egui::Vec2 = vec2(10.0, 6.0);

    let color_numero = match estado {
        Estado::Terminada => Colors::success(),
        Estado::Actual => Colors::accent(),
        Estado::Pendiente => Colors::text_dim(),
    };
    let mut job = egui::text::LayoutJob::default();
    job.append(
        &format!("{:02}", entry.number),
        0.0,
        egui::TextFormat {
            font_id: egui::FontId::monospace(TextSize::SMALL),
            color: color_numero,
            ..Default::default()
        },
    );
    job.append(
        entry.meta.label,
        8.0,
        egui::TextFormat {
            font_id: egui::FontId::proportional(TextSize::SMALL),
            color: if estado == Estado::Pendiente {
                Colors::text_muted()
            } else {
                Colors::text()
            },
            ..Default::default()
        },
    );
    let galley = ui.painter().layout_job(job);

    let (rect, respuesta) = ui.allocate_exact_size(galley.size() + PADDING * 2.0, Sense::click());
    if ui.is_rect_visible(rect) {
        let relleno = match estado {
            Estado::Actual => Colors::with_alpha(Colors::accent(), 36),
            _ if respuesta.hovered() => Colors::nav_hover(),
            _ => Colors::surface_alt(),
        };
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(9), relleno);
        ui.painter()
            .galley(rect.min + PADDING, galley, Colors::text());
    }
    respuesta
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(entry.meta.title)
}
