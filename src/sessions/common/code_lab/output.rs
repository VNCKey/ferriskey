//! Panel de salida del Code Lab: resultado de `cargo run`.

use eframe::egui;

use crate::app::AppContext;
use crate::app::state::OutputTab;
use crate::core::diagnostic::{Diagnostic, Severity};
use crate::sessions::SessionId;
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
    let diagnostics: Vec<Diagnostic> = app
        .check
        .fresh_diagnostics(app.obtener_codigo_activo())
        .to_vec();
    let mut open = app.ui.mostrar_console_drawer;
    let mut tab = app.ui.output_tab;
    let mut close = false;
    let mut clear = false;
    let mut open_session = None;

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
            let view = Header {
                text: &text,
                problems: diagnostics.len(),
                running: app.check.running,
            };
            header(ui, &view, &mut tab, &mut close, &mut clear);
            match tab {
                OutputTab::Output => body(ui, key, &text),
                OutputTab::Problems => {
                    open_session = problems(ui, key, &diagnostics, app.check.compiled);
                }
            }
        });

    if clear && let Ok(mut output) = output.lock() {
        output.clear();
    }
    app.ui.mostrar_console_drawer = open && !close;
    app.ui.output_tab = tab;

    if let Some(session) = open_session {
        // La teoría de esa sesión se abre en su primera pestaña.
        app.ui.ruta_actual = crate::app::router::Route::Session(SessionId(session));
        app.ui.volver_a_teoria = true;
        app.ui.anim_trigger = ui.input(|input| input.time);
    }
}

/// Lo que la cabecera necesita saber del estado actual.
struct Header<'a> {
    text: &'a str,
    problems: usize,
    running: bool,
}

fn header(
    ui: &mut egui::Ui,
    view: &Header,
    tab: &mut OutputTab,
    close: &mut bool,
    clear: &mut bool,
) {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(16, 0))
        .show(ui, |ui| {
            ui.set_height(HEADER_HEIGHT);
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                if tab_button(ui, "Salida", *tab == OutputTab::Output).clicked() {
                    *tab = OutputTab::Output;
                }
                let label = if view.problems == 0 {
                    "Problemas".to_owned()
                } else {
                    format!("Problemas · {}", view.problems)
                };
                if tab_button(ui, &label, *tab == OutputTab::Problems).clicked() {
                    *tab = OutputTab::Problems;
                }
                if view.running {
                    status_badge(ui, Status::Running);
                } else if *tab == OutputTab::Output {
                    status_badge(ui, status_of(view.text));
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    if text_button(ui, "Cerrar").clicked() {
                        *close = true;
                    }
                    if *tab == OutputTab::Output {
                        if text_button(ui, "Limpiar").clicked() {
                            *clear = true;
                        }
                        if text_button(ui, "Copiar").clicked() {
                            ui.ctx().copy_text(view.text.to_owned());
                        }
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

/// Pestaña de texto con subrayado de acento cuando está activa.
fn tab_button(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    let family = if active {
        fonts::bold()
    } else {
        fonts::medium()
    };
    let color = if active {
        Colors::text_strong()
    } else {
        Colors::text_muted()
    };
    let galley = ui.painter().layout_no_wrap(
        label.to_owned(),
        egui::FontId::new(TextSize::SMALL, family),
        color,
    );
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(galley.size().x, HEADER_HEIGHT),
        egui::Sense::click(),
    );
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, color);
    if active {
        ui.painter().hline(
            rect.x_range(),
            rect.bottom() - 1.0,
            egui::Stroke::new(2.0, Colors::accent()),
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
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

/// Lista de errores y avisos. Devuelve la sesión cuya teoría se quiere abrir.
fn problems(
    ui: &mut egui::Ui,
    key: &'static str,
    diagnostics: &[Diagnostic],
    compiled: Option<bool>,
) -> Option<&'static str> {
    let mut open_session = None;
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(16, 10))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt((key, "lab_problems_scroll"))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 6.0;
                    if diagnostics.is_empty() {
                        let (color, text) = match compiled {
                            Some(true) => (Colors::success(), "Sin problemas. El código compila."),
                            Some(false) => (
                                Colors::warning(),
                                "El código cambió desde la última comprobación.",
                            ),
                            None => (
                                Colors::text_dim(),
                                "Pulsa cargo check para buscar errores y avisos.",
                            ),
                        };
                        ui.label(egui::RichText::new(text).size(TextSize::SMALL).color(color));
                    }
                    for diagnostic in diagnostics {
                        if let Some(session) = problem_row(ui, diagnostic) {
                            open_session = Some(session);
                        }
                    }
                });
        });
    open_session
}

fn problem_row(ui: &mut egui::Ui, diagnostic: &Diagnostic) -> Option<&'static str> {
    let color = match diagnostic.severity {
        Severity::Error => Colors::danger(),
        Severity::Warning => Colors::warning(),
    };
    let mut open_session = None;
    egui::Frame::new()
        .fill(Colors::surface())
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (dot, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                ui.painter().circle_filled(dot.center(), 4.0, color);
                if let Some(code) = &diagnostic.code {
                    ui.label(
                        egui::RichText::new(code)
                            .font(egui::FontId::monospace(TextSize::CAPTION))
                            .color(color),
                    );
                }
                ui.label(
                    egui::RichText::new(&diagnostic.message)
                        .size(TextSize::SMALL)
                        .color(Colors::text()),
                );
                ui.label(
                    egui::RichText::new(format!(
                        "{}:{}:{}",
                        diagnostic.file, diagnostic.line, diagnostic.column
                    ))
                    .font(egui::FontId::monospace(TextSize::CAPTION))
                    .color(Colors::text_dim()),
                );
                if let Some(session) = diagnostic.session
                    && ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new("Ver en la teoría")
                                    .size(TextSize::SMALL)
                                    .color(Colors::accent_alt()),
                            )
                            .frame(false),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                {
                    open_session = Some(session);
                }
            });
        });
    open_session
}
