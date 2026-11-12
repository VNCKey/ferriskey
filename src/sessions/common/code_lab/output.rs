//! Panel de salida del Code Lab: resultado de `cargo run`.

use eframe::egui;

use crate::app::AppContext;
use crate::ui::console::formatear_salida_consola;
use crate::ui::{Colors, TextSize, fonts};

const HEADER_HEIGHT: f32 = 38.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Empty,
    Running,
    Failed,
    Finished,
}

fn status_of(output: &str) -> Status {
    if output.is_empty() {
        Status::Empty
    } else if output.starts_with("Compilando") || output == "Ejecutando..." {
        Status::Running
    } else if output.contains("error[E")
        || output.contains("error:")
        || output.starts_with("Error")
        || output.contains("Error ejecutando")
    {
        Status::Failed
    } else {
        Status::Finished
    }
}

pub fn show(ui: &mut egui::Ui, app: &mut AppContext, key: &'static str) {
    let output = app.obtener_output_activo();
    let text = output.lock().map(|text| text.clone()).unwrap_or_default();
    let mut open = app.ui.mostrar_console_drawer;
    let mut close = false;
    let mut clear = false;

    egui::Panel::bottom(egui::Id::new((key, "lab_output")))
        .default_size(190.0)
        .size_range(110.0..=480.0)
        .resizable(true)
        .frame(
            egui::Frame::new()
                .fill(Colors::surface_sunken())
                .inner_margin(egui::Margin::ZERO),
        )
        .show_collapsible(ui, &mut open, |ui| {
            header(ui, &text, &mut close, &mut clear);
            body(ui, key, &text);
        });

    if clear && let Ok(mut output) = output.lock() {
        output.clear();
    }
    app.ui.mostrar_console_drawer = open && !close;
}

fn header(ui: &mut egui::Ui, text: &str, close: &mut bool, clear: &mut bool) {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(16, 0))
        .show(ui, |ui| {
            ui.set_height(HEADER_HEIGHT);
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                ui.label(
                    egui::RichText::new("Salida")
                        .size(TextSize::SMALL)
                        .font(egui::FontId::new(TextSize::SMALL, fonts::bold()))
                        .color(Colors::text_strong()),
                );
                status_badge(ui, status_of(text));

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if text_button(ui, "Cerrar").clicked() {
                        *close = true;
                    }
                    if text_button(ui, "Limpiar").clicked() {
                        *clear = true;
                    }
                    if text_button(ui, "Copiar").clicked() {
                        ui.ctx().copy_text(text.to_owned());
                    }
                });
            });
        });
    let y = ui.cursor().top();
    ui.painter().hline(
        ui.max_rect().x_range(),
        y,
        egui::Stroke::new(1.0, Colors::border()),
    );
}

fn status_badge(ui: &mut egui::Ui, status: Status) {
    let (color, label) = match status {
        Status::Empty => return,
        Status::Running => (Colors::warning(), "Compilando…"),
        Status::Failed => (Colors::danger(), "Con errores"),
        Status::Finished => (Colors::success(), "Terminado"),
    };
    let (dot, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
    ui.painter().circle_filled(dot.center(), 4.0, color);
    ui.label(
        egui::RichText::new(label)
            .size(TextSize::SMALL)
            .color(color),
    );
}

fn text_button(ui: &mut egui::Ui, label: &str) -> egui::Response {
    ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .size(TextSize::SMALL)
                .color(Colors::text_muted()),
        )
        .frame(false),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn body(ui: &mut egui::Ui, key: &'static str, text: &str) {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(16, 10))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt((key, "lab_output_scroll"))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if text.is_empty() {
                        ui.label(
                            egui::RichText::new(
                                "Pulsa Ejecutar o Ctrl+Enter para ver aquí la salida de tu programa.",
                            )
                            .size(TextSize::SMALL)
                            .color(Colors::text_dim()),
                        );
                    } else if let Some(index) = text.find("[Errores/Warnings]:\n") {
                        let (stdout, stderr) = text.split_at(index);
                        if !stdout.is_empty() {
                            ui.label(formatear_salida_consola(stdout, false));
                            ui.add_space(6.0);
                        }
                        let errors = stderr
                            .strip_prefix("[Errores/Warnings]:\n")
                            .unwrap_or(stderr);
                        ui.label(formatear_salida_consola(errors, true));
                    } else {
                        let is_error = status_of(text) == Status::Failed;
                        ui.label(formatear_salida_consola(text, is_error));
                    }
                });
        });
}
