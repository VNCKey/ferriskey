//! Barra izquierda del Code Lab: progreso de la sesión, lista de retos y
//! archivos del proyecto.

use eframe::egui;

use super::{CodeLab, StepInfo};
use crate::app::AppContext;
use crate::core::progress::Progress;
use crate::tools::project_explorer::panel::mostrar_project_explorer_drawer;
use crate::tools::project_explorer::selector::buscar_ruta_proyecto;
use crate::ui::{Colors, TextSize, fonts};

const WIDTH: f32 = 250.0;
const ROW_HEIGHT: f32 = 40.0;
const FILES_HEIGHT: f32 = 170.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Done,
    Current,
    Pending,
}

/// Dibuja la barra y devuelve el reto al que el estudiante quiere saltar.
pub fn show(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    lab: &CodeLab,
    key: &'static str,
    steps: &[StepInfo],
) -> Option<usize> {
    let mut goto = None;

    egui::Panel::left(egui::Id::new((key, "lab_steps")))
        .exact_size(WIDTH)
        .resizable(false)
        .frame(
            egui::Frame::new()
                .fill(Colors::bg_canvas())
                .inner_margin(egui::Margin::ZERO),
        )
        .show(ui, |ui| {
            header(ui, app, lab, key, steps.len());

            let list_height = (ui.available_height() - FILES_HEIGHT - 44.0).max(80.0);
            egui::ScrollArea::vertical()
                .id_salt((key, "lab_steps_scroll"))
                .max_height(list_height)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.add_space(8.0);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    for (index, step) in steps.iter().enumerate() {
                        let state = if index == lab.step {
                            State::Current
                        } else if app.progress.is_done(key, index) {
                            State::Done
                        } else {
                            State::Pending
                        };
                        let margin = egui::Margin::symmetric(10, 0);
                        let clicked = egui::Frame::new()
                            .inner_margin(margin)
                            .show(ui, |ui| row(ui, index, step, state).clicked())
                            .inner;
                        if clicked {
                            goto = Some(index);
                        }
                    }
                });

            files(ui, app, key);
        });

    goto
}

fn header(ui: &mut egui::Ui, app: &AppContext, lab: &CodeLab, key: &str, total: usize) {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(18, 16))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 8.0;

            let label = match app.ui.sesion_actual {
                Some((number, _)) => format!("SESIÓN {number:02} · CODE LAB"),
                None => "CODE LAB".to_owned(),
            };
            ui.label(
                egui::RichText::new(label)
                    .size(TextSize::CAPTION)
                    .color(Colors::text_dim()),
            );
            if let Some((_, name)) = app.ui.sesion_actual {
                ui.label(
                    egui::RichText::new(name)
                        .size(TextSize::SUBHEADING)
                        .font(egui::FontId::new(TextSize::SUBHEADING, fonts::bold()))
                        .color(Colors::text_strong()),
                );
            }
            progress_bar(ui, total, lab, &app.progress, key);

            let done = app.progress.done_count(key).min(total);
            ui.label(
                egui::RichText::new(format!("{done} de {total} completados"))
                    .size(TextSize::SMALL)
                    .color(if done == 0 {
                        Colors::text_dim()
                    } else {
                        Colors::success()
                    }),
            );
        });
    let line = ui.cursor().top();
    ui.painter().hline(
        ui.max_rect().x_range(),
        line,
        egui::Stroke::new(1.0, Colors::border()),
    );
}

/// Una pastilla por reto: verde si está hecho, acento si es el actual.
fn progress_bar(ui: &mut egui::Ui, total: usize, lab: &CodeLab, progress: &Progress, key: &str) {
    if total == 0 {
        return;
    }
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 4.0), egui::Sense::hover());
    let gap = 4.0;
    let width = (rect.width() - gap * (total as f32 - 1.0)) / total as f32;
    for index in 0..total {
        let x = rect.left() + index as f32 * (width + gap);
        let color = if progress.is_done(key, index) {
            Colors::success()
        } else if index == lab.step {
            Colors::accent()
        } else {
            Colors::border_strong()
        };
        ui.painter().rect_filled(
            egui::Rect::from_min_size(egui::pos2(x, rect.top()), egui::vec2(width, 4.0)),
            egui::CornerRadius::same(2),
            color,
        );
    }
}

fn row(ui: &mut egui::Ui, index: usize, step: &StepInfo, state: State) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), ROW_HEIGHT),
        egui::Sense::click(),
    );
    if !ui.is_rect_visible(rect) {
        return response;
    }

    let fill = match state {
        State::Current => Some(Colors::nav_selected()),
        _ if response.hovered() => Some(Colors::nav_hover()),
        _ => None,
    };
    if let Some(fill) = fill {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(10), fill);
    }

    let marker = egui::pos2(rect.left() + 21.0, rect.center().y);
    paint_marker(ui, marker, index, step.quiz, state);

    let (family, color) = match state {
        State::Current => (fonts::bold(), Colors::text_strong()),
        State::Done => (fonts::medium(), Colors::text_muted()),
        State::Pending => (fonts::medium(), Colors::text_dim()),
    };
    let max_width = rect.right() - marker.x - 11.0 - 10.0 - 10.0;
    let mut job = egui::text::LayoutJob::simple_singleline(
        step.title.clone(),
        egui::FontId::new(TextSize::BODY, family),
        color,
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width(max_width);
    let galley = ui.painter().layout_job(job);
    let pos = egui::pos2(
        marker.x + 11.0 + 10.0,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().galley(pos, galley, color);

    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn paint_marker(ui: &egui::Ui, center: egui::Pos2, index: usize, quiz: bool, state: State) {
    let painter = ui.painter();
    let radius = 11.0;
    let number_font = egui::FontId::new(TextSize::CAPTION, fonts::bold());
    let label = if quiz {
        "?".to_owned()
    } else {
        (index + 1).to_string()
    };

    match state {
        State::Done => {
            painter.circle_filled(center, radius, Colors::success());
            let ink = Colors::bg_app();
            let stroke = egui::Stroke::new(2.0, ink);
            let points = [
                center + egui::vec2(-4.0, 0.5),
                center + egui::vec2(-1.5, 3.0),
                center + egui::vec2(4.0, -3.0),
            ];
            painter.line_segment([points[0], points[1]], stroke);
            painter.line_segment([points[1], points[2]], stroke);
        }
        State::Current => {
            painter.circle_filled(center, radius, Colors::accent());
            painter.text(
                center,
                egui::Align2::CENTER_CENTER,
                label,
                number_font,
                Colors::on_accent(),
            );
        }
        State::Pending => {
            let stroke = egui::Stroke::new(2.0, Colors::border_strong());
            if quiz {
                painter.rect_stroke(
                    egui::Rect::from_center_size(center, egui::vec2(21.0, 21.0)),
                    egui::CornerRadius::same(6),
                    stroke,
                    egui::StrokeKind::Inside,
                );
            } else {
                painter.circle_stroke(center, radius - 1.0, stroke);
            }
            painter.text(
                center,
                egui::Align2::CENTER_CENTER,
                label,
                number_font,
                Colors::text_dim(),
            );
        }
    }
}

/// Árbol de archivos del proyecto abierto, al pie de la barra.
fn files(ui: &mut egui::Ui, app: &mut AppContext, key: &'static str) {
    let line = ui.cursor().top();
    ui.painter().hline(
        ui.max_rect().x_range(),
        line,
        egui::Stroke::new(1.0, Colors::border()),
    );
    egui::Frame::new()
        .inner_margin(egui::Margin {
            left: 14,
            right: 14,
            top: 10,
            bottom: 8,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("ARCHIVOS")
                    .size(TextSize::CAPTION)
                    .color(Colors::text_dim()),
            );
            ui.add_space(6.0);
            let has_project = app
                .project
                .selected_project
                .as_deref()
                .is_some_and(|project| {
                    buscar_ruta_proyecto(&app.terminal.term_cwd, project).exists()
                });
            if !has_project {
                ui.label(
                    egui::RichText::new(
                        "Sin proyecto abierto. Crea uno con cargo new en la terminal.",
                    )
                    .size(TextSize::SMALL)
                    .color(Colors::text_dim()),
                );
                return;
            }
            egui::ScrollArea::vertical()
                .id_salt((key, "lab_files_scroll"))
                .max_height(FILES_HEIGHT - 30.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    mostrar_project_explorer_drawer(
                        ui,
                        app,
                        Colors::accent(),
                        Colors::accent_alt(),
                    );
                });
        });
}
