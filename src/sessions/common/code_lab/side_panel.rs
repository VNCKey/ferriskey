//! Panel derecho del Code Lab: enunciado, pistas y solución del reto actual.

use eframe::egui;

use super::challenge::texto_codelab_con_codigo;
use super::{CodeLab, SideTab, StepInfo};
use crate::app::AppContext;
use crate::ui::text::codigo_resaltado_bloque;
use crate::ui::{Colors, TextSize, btn_primary, btn_secondary, fonts};

const DEFAULT_WIDTH: f32 = 420.0;
const TAB_HEIGHT: f32 = 44.0;

/// Avance pedido con los botones del pie: -1 anterior, 1 siguiente.
pub type Navigation = Option<i8>;

pub fn show(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    lab: &mut CodeLab,
    key: &'static str,
    steps: &[StepInfo],
    content: impl FnOnce(&mut egui::Ui, &mut AppContext, usize),
) -> Navigation {
    let mut open = app.ui.mostrar_explorer_drawer;
    let mut navigation = None;
    let mut close = false;
    if std::mem::take(&mut app.ui.abrir_profesor) {
        lab.tab = SideTab::Teacher;
    }
    let step = lab.step;
    let support = steps
        .get(step)
        .map(|info| info.support)
        .unwrap_or(super::Support::NONE);

    egui::Panel::right(egui::Id::new((key, "lab_side")))
        .default_size(DEFAULT_WIDTH)
        .size_range(320.0..=620.0)
        .resizable(true)
        .frame(
            egui::Frame::new()
                .fill(Colors::bg_canvas())
                .inner_margin(egui::Margin::ZERO),
        )
        .show_collapsible(ui, &mut open, |ui| {
            close = tabs(ui, app, lab, &support);
            navigation = footer(ui, key, steps, step);

            if lab.tab == SideTab::Teacher {
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(16, 12))
                    .show(ui, |ui| {
                        let place = match (app.ui.sesion_actual, steps.get(step)) {
                            (Some((n, label)), Some(info)) => {
                                format!("Sesión {n} · {label} · reto: {}", info.title)
                            }
                            (Some((n, label)), None) => format!("Sesión {n} · {label}"),
                            _ => String::new(),
                        };
                        crate::app::chat::mostrar(
                            ui,
                            app,
                            &crate::app::chat::Lugar {
                                descripcion: place,
                                con_codigo: true,
                            },
                        );
                    });
                return;
            }
            egui::ScrollArea::vertical()
                .id_salt((key, "lab_side_scroll"))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 20,
                            right: 22,
                            top: 18,
                            bottom: 24,
                        })
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            match lab.tab {
                                SideTab::Statement => content(ui, app, step),
                                SideTab::Hints => hints(ui, app, lab, &support),
                                SideTab::Solution => solution(ui, app, lab, &support),
                                SideTab::Teacher => {}
                            }
                        });
                });
        });

    app.ui.mostrar_explorer_drawer = open && !close;
    navigation
}

/// Barra de pestañas. Devuelve `true` si se pidió cerrar el panel.
fn tabs(ui: &mut egui::Ui, app: &AppContext, lab: &mut CodeLab, support: &super::Support) -> bool {
    let mut close = false;
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(12, 0))
        .show(ui, |ui| {
            ui.set_height(TAB_HEIGHT);
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if tab(ui, "Enunciado", lab.tab == SideTab::Statement).clicked() {
                    lab.tab = SideTab::Statement;
                }
                if !support.hints.is_empty() {
                    let label = format!("Pistas · {}", support.hints.len());
                    if tab(ui, &label, lab.tab == SideTab::Hints).clicked() {
                        lab.tab = SideTab::Hints;
                    }
                }
                if support.solution.is_some()
                    && tab(ui, "Solución", lab.tab == SideTab::Solution).clicked()
                {
                    lab.tab = SideTab::Solution;
                }

                if app.ai.enabled && tab(ui, "Profesor", lab.tab == SideTab::Teacher).clicked() {
                    lab.tab = SideTab::Teacher;
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let hide = ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new("Ocultar")
                                    .size(TextSize::SMALL)
                                    .color(Colors::text_muted()),
                            )
                            .frame(false),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    close = hide.clicked();
                });
            });
        });
    let y = ui.cursor().top();
    ui.painter().hline(
        ui.max_rect().x_range(),
        y,
        egui::Stroke::new(1.0, Colors::border()),
    );
    close
}

/// Pestaña de texto con línea inferior de acento cuando está activa.
fn tab(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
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
        egui::vec2(galley.size().x + 24.0, TAB_HEIGHT),
        egui::Sense::click(),
    );
    if ui.is_rect_visible(rect) {
        let color = if response.hovered() && !active {
            Colors::text()
        } else {
            color
        };
        let pos = rect.center() - galley.size() / 2.0;
        ui.painter().galley(pos, galley, color);
        if active {
            ui.painter().hline(
                rect.x_range().shrink(6.0),
                rect.bottom() - 1.0,
                egui::Stroke::new(2.0, Colors::accent()),
            );
        }
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Botones Anterior / Siguiente al pie del panel.
fn footer(ui: &mut egui::Ui, key: &'static str, steps: &[StepInfo], step: usize) -> Navigation {
    let mut navigation = None;
    let next = steps.get(step + 1);

    egui::Panel::bottom(egui::Id::new((key, "lab_side_footer")))
        .exact_size(68.0)
        .resizable(false)
        .frame(
            egui::Frame::new()
                .fill(Colors::bg_canvas())
                .inner_margin(egui::Margin::symmetric(20, 14)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                let previous = ui
                    .add_enabled_ui(step > 0, |ui| btn_secondary(ui, "Anterior"))
                    .inner;
                if previous.clicked() {
                    navigation = Some(-1);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (label, hover) = match next {
                        Some(next) => ("Siguiente reto", format!("Siguiente: {}", next.title)),
                        None => ("Terminar", "Marcar este reto como superado".to_owned()),
                    };
                    if btn_primary(ui, label).on_hover_text(hover).clicked() {
                        navigation = Some(1);
                    }
                });
            });
        });
    navigation
}

fn hints(ui: &mut egui::Ui, app: &AppContext, lab: &mut CodeLab, support: &super::Support) {
    let theme = &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()];
    ui.spacing_mut().item_spacing.y = 10.0;

    for (index, hint) in support.hints.iter().take(lab.hints_shown).enumerate() {
        egui::Frame::new()
            .fill(Colors::surface())
            .stroke(egui::Stroke::new(1.0, Colors::border()))
            .corner_radius(egui::CornerRadius::same(10))
            .inner_margin(egui::Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    egui::RichText::new(format!("Pista {}", index + 1))
                        .size(TextSize::SMALL)
                        .color(Colors::text_muted()),
                );
                ui.add_space(4.0);
                texto_codelab_con_codigo(ui, hint, Colors::text(), &app.editor.syntax_set, theme);
            });
    }

    if lab.hints_shown < support.hints.len() {
        let label = format!("Ver pista {}", lab.hints_shown + 1);
        let button = egui::Button::new(
            egui::RichText::new(label)
                .size(TextSize::BODY)
                .color(Colors::text_muted()),
        )
        .fill(egui::Color32::TRANSPARENT)
        .stroke(egui::Stroke::new(1.0, Colors::border_strong()))
        .corner_radius(egui::CornerRadius::same(10))
        .min_size(egui::vec2(ui.available_width(), 44.0));
        if ui.add(button).clicked() {
            lab.hints_shown += 1;
        }
    }

    let note = if support.solution.is_some() {
        "La solución se desbloquea después de pedir todas las pistas."
    } else {
        "Pide las pistas una a una: cada una da un poco más de ayuda."
    };
    ui.label(
        egui::RichText::new(note)
            .size(TextSize::SMALL)
            .color(Colors::text_dim()),
    );
}

fn solution(ui: &mut egui::Ui, app: &mut AppContext, lab: &CodeLab, support: &super::Support) {
    let Some(solution) = support.solution else {
        return;
    };
    let locked = lab.hints_shown < support.hints.len();
    if locked {
        ui.label(
            egui::RichText::new("La solución está bloqueada. Pide todas las pistas para verla.")
                .size(TextSize::BODY)
                .color(Colors::text_muted()),
        );
        return;
    }

    ui.spacing_mut().item_spacing.y = 12.0;
    ui.label(
        egui::RichText::new("Una solución posible. Compárala con la tuya antes de copiarla.")
            .size(TextSize::BODY)
            .color(Colors::text_muted()),
    );
    {
        let theme = &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()];
        codigo_resaltado_bloque(ui, solution, &app.editor.syntax_set, theme, "rs");
    }
    if btn_secondary(ui, "Copiar al editor").clicked() {
        let (code, _) = app.obtener_editor_activo_mut();
        *code = solution.to_owned();
    }
}
