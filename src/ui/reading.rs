//! Componentes de la teoría: una columna de lectura sin cajas, con títulos
//! por tamaño y peso y el acento reservado para lo importante.

use eframe::egui;

use super::fonts;
use super::theme::{Colors, TextSize};

/// Ancho de la columna de lectura.
pub const COLUMN_WIDTH: f32 = 760.0;
/// Por debajo de este ancho, la ficha lateral pasa debajo del texto.
const ASIDE_BREAKPOINT: f32 = 620.0;

/// Centra el contenido en una columna de como mucho [`COLUMN_WIDTH`].
pub fn column(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    let available = ui.available_rect_before_wrap();
    if available.width() <= COLUMN_WIDTH {
        add_contents(ui);
        return;
    }
    let left = available.center().x - COLUMN_WIDTH / 2.0;
    let rect = egui::Rect::from_min_size(
        egui::pos2(left, available.top()),
        egui::vec2(COLUMN_WIDTH, available.height()),
    );
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), add_contents);
}

/// Cabecera de la página: etiqueta, título, entradilla y datos de lectura.
pub fn page_header(ui: &mut egui::Ui, label: &str, title: &str, lead: &str, meta: &[&str]) {
    ui.add_space(24.0);
    ui.label(
        egui::RichText::new(label.to_uppercase())
            .size(TextSize::SMALL)
            .font(egui::FontId::new(TextSize::SMALL, fonts::bold()))
            .color(Colors::accent()),
    );
    ui.add_space(10.0);
    ui.add(
        egui::Label::new(
            egui::RichText::new(title)
                .font(egui::FontId::new(TextSize::HERO, fonts::bold()))
                .color(Colors::text_strong())
                .line_height(Some(52.0)),
        )
        .wrap(),
    );
    ui.add_space(14.0);
    ui.add(
        egui::Label::new(
            egui::RichText::new(lead)
                .size(TextSize::SUBHEADING)
                .color(Colors::text_muted())
                .line_height(Some(28.0)),
        )
        .wrap(),
    );
    ui.add_space(14.0);
    ui.label(
        egui::RichText::new(meta.join("  ·  "))
            .size(TextSize::BODY)
            .color(Colors::text_dim()),
    );
    rule(ui, 36.0);
}

/// Línea fina que separa secciones, con aire por encima y por debajo.
pub fn rule(ui: &mut egui::Ui, space: f32) {
    ui.add_space(space);
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, Colors::border());
    ui.add_space(space);
}

/// Título de sección: grande y blanco; el acento no se gasta en títulos.
pub fn section_title(ui: &mut egui::Ui, title: &str) {
    ui.label(
        egui::RichText::new(title)
            .font(egui::FontId::new(TextSize::DISPLAY, fonts::bold()))
            .color(Colors::text_strong()),
    );
    ui.add_space(12.0);
}

/// Párrafo de lectura. Lo que va entre acentos graves se pinta como código.
pub fn paragraph(ui: &mut egui::Ui, text: &str) {
    paragraph_colored(ui, text, Colors::text());
}

/// Párrafo secundario, en un tono más suave.
pub fn paragraph_muted(ui: &mut egui::Ui, text: &str) {
    paragraph_colored(ui, text, Colors::text_muted());
}

fn paragraph_colored(ui: &mut egui::Ui, text: &str, color: egui::Color32) {
    let mut job = egui::text::LayoutJob::default();
    job.wrap.max_width = ui.available_width().max(100.0);
    let plain = egui::TextFormat {
        font_id: egui::FontId::proportional(TextSize::LEAD),
        color,
        line_height: Some(27.0),
        valign: egui::Align::Center,
        ..Default::default()
    };
    let code = egui::TextFormat {
        font_id: egui::FontId::monospace(TextSize::SMALL),
        color: Colors::accent_alt(),
        background: Colors::code_inline_bg(),
        line_height: Some(27.0),
        valign: egui::Align::Center,
        ..Default::default()
    };
    for (index, part) in text.split('`').enumerate() {
        if part.is_empty() {
            continue;
        }
        if index % 2 == 1 {
            job.append(&format!(" {part} "), 0.0, code.clone());
        } else {
            job.append(part, 0.0, plain.clone());
        }
    }
    ui.add(egui::Label::new(job).wrap());
    ui.add_space(14.0);
}

/// Texto principal a la izquierda y una ficha de datos a la derecha; en
/// ventanas estrechas la ficha pasa debajo.
pub fn with_aside(
    ui: &mut egui::Ui,
    main: impl FnOnce(&mut egui::Ui),
    aside: impl FnOnce(&mut egui::Ui),
) {
    let width = ui.available_width();
    if width < ASIDE_BREAKPOINT {
        main(ui);
        aside(ui);
        return;
    }
    let aside_width = 220.0;
    let gap = 44.0;
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(width - aside_width - gap, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            main,
        );
        ui.add_space(gap);
        ui.allocate_ui_with_layout(
            egui::vec2(aside_width, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.add_space(6.0);
                aside(ui);
            },
        );
    });
}

/// Ficha de datos: cada dato lleva su nombre en tenue y su valor debajo.
pub fn fact_list(ui: &mut egui::Ui, facts: &[(&str, &str)]) {
    ui.spacing_mut().item_spacing.y = 2.0;
    for (name, value) in facts {
        ui.label(
            egui::RichText::new(*name)
                .size(TextSize::BODY)
                .color(Colors::text_dim()),
        );
        ui.label(
            egui::RichText::new(*value)
                .size(TextSize::BODY)
                .color(Colors::text_strong()),
        );
        ui.add_space(12.0);
    }
}

/// Idea corta con título en negrita; van varias en columnas.
pub struct Pillar {
    pub title: &'static str,
    pub text: &'static str,
}

/// Tres ideas en columnas (o apiladas en ventanas estrechas).
pub fn pillars(ui: &mut egui::Ui, pillars: &[Pillar]) {
    let width = ui.available_width();
    let columns = if width < ASIDE_BREAKPOINT {
        1
    } else {
        pillars.len().max(1)
    };
    let gap = 32.0;
    let column_width = (width - gap * (columns as f32 - 1.0)) / columns as f32;

    for chunk in pillars.chunks(columns) {
        ui.horizontal_top(|ui| {
            for (index, pillar) in chunk.iter().enumerate() {
                if index > 0 {
                    ui.add_space(gap);
                }
                ui.allocate_ui_with_layout(
                    egui::vec2(column_width, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.spacing_mut().item_spacing.y = 6.0;
                        ui.label(
                            egui::RichText::new(pillar.title)
                                .size(TextSize::LEAD)
                                .font(egui::FontId::new(TextSize::LEAD, fonts::bold()))
                                .color(Colors::text_strong()),
                        );
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(pillar.text)
                                    .size(TextSize::BODY)
                                    .color(Colors::text_muted())
                                    .line_height(Some(21.0)),
                            )
                            .wrap(),
                        );
                    },
                );
            }
        });
        ui.add_space(8.0);
    }
}

/// Un paso de la línea de pasos.
pub struct Step {
    /// Nombre en monoespaciado (`rustc`, `src/main.rs`…).
    pub name: &'static str,
    /// Quién lo hace (`tú`, `compilador`…).
    pub role: &'static str,
    pub text: &'static str,
    /// Etiquetas bajo el texto (solo el último paso suele llevarlas).
    pub badges: &'static [&'static str],
}

/// Línea vertical de pasos; el último punto se pinta con el acento.
pub fn step_line(ui: &mut egui::Ui, steps: &[Step]) {
    let last = steps.len().saturating_sub(1);
    for (index, step) in steps.iter().enumerate() {
        let response = ui.horizontal_top(|ui| {
            ui.add_space(46.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(step.name)
                            .font(egui::FontId::monospace(TextSize::LEAD))
                            .color(Colors::text_strong()),
                    );
                    let role_color = if index == last {
                        Colors::accent()
                    } else {
                        Colors::text_dim()
                    };
                    ui.label(
                        egui::RichText::new(step.role)
                            .size(TextSize::SMALL)
                            .color(role_color),
                    );
                });
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(step.text)
                            .size(TextSize::BODY)
                            .color(Colors::text_muted())
                            .line_height(Some(22.0)),
                    )
                    .wrap(),
                );
                if !step.badges.is_empty() {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for badge in step.badges {
                            badge_pill(ui, badge);
                        }
                    });
                }
                if index != last {
                    ui.add_space(22.0);
                }
            });
        });

        let rect = response.response.rect;
        let dot = egui::pos2(rect.left() + 14.0, rect.top() + 11.0);
        if index != last {
            ui.painter().vline(
                dot.x,
                (dot.y + 8.0)..=rect.bottom(),
                egui::Stroke::new(2.0, Colors::border()),
            );
        }
        if index == last {
            ui.painter().circle_filled(dot, 7.0, Colors::accent());
        } else {
            ui.painter()
                .circle_stroke(dot, 6.0, egui::Stroke::new(2.0, Colors::text_dim()));
        }
    }
}

fn badge_pill(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new()
        .fill(Colors::surface_alt())
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(10, 3))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(text)
                    .size(TextSize::SMALL)
                    .color(Colors::text()),
            );
        });
}

/// Una herramienta de la lista: nombre, para qué sirve y un comando típico.
pub struct Tool {
    pub name: &'static str,
    pub purpose: &'static str,
    pub command: &'static str,
}

/// Lista de herramientas separada por líneas finas, con un título de grupo.
pub fn tool_group(ui: &mut egui::Ui, group: &str, tools: &[Tool]) {
    ui.add_space(20.0);
    ui.label(
        egui::RichText::new(group.to_uppercase())
            .size(TextSize::CAPTION)
            .color(Colors::text_dim()),
    );
    ui.add_space(8.0);

    let width = ui.available_width();
    let name_width = 130.0;
    let command_width = 150.0;
    let stacked = width < ASIDE_BREAKPOINT;

    for tool in tools {
        let (line, _) = ui.allocate_exact_size(egui::vec2(width, 1.0), egui::Sense::hover());
        ui.painter().rect_filled(line, 0.0, Colors::border());
        ui.add_space(12.0);

        let name = egui::RichText::new(tool.name)
            .font(egui::FontId::monospace(TextSize::LEAD))
            .color(Colors::text_strong());
        let purpose = egui::RichText::new(tool.purpose)
            .size(TextSize::BODY)
            .color(Colors::text_muted());
        let command = egui::RichText::new(tool.command)
            .font(egui::FontId::monospace(TextSize::SMALL))
            .color(Colors::accent_alt());

        if stacked {
            ui.label(name);
            ui.add(egui::Label::new(purpose).wrap());
            ui.label(command);
        } else {
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(name_width, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| ui.label(name),
                );
                let purpose_width = width - name_width - command_width - 40.0;
                ui.allocate_ui_with_layout(
                    egui::vec2(purpose_width, 0.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| ui.add(egui::Label::new(purpose).wrap()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    ui.label(command);
                });
            });
        }
        ui.add_space(12.0);
    }
    let (line, _) = ui.allocate_exact_size(egui::vec2(width, 1.0), egui::Sense::hover());
    ui.painter().rect_filled(line, 0.0, Colors::border());
}

/// Recuadro con la idea que debe quedarse el estudiante.
pub fn key_idea(ui: &mut egui::Ui, strong: &str, soft: &str) {
    egui::Frame::new()
        .fill(Colors::surface())
        .corner_radius(egui::CornerRadius::same(16))
        .inner_margin(egui::Margin::symmetric(32, 26))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("IDEA CENTRAL")
                    .size(TextSize::SMALL)
                    .font(egui::FontId::new(TextSize::SMALL, fonts::bold()))
                    .color(Colors::accent()),
            );
            ui.add_space(8.0);
            let mut job = egui::text::LayoutJob::default();
            job.wrap.max_width = ui.available_width();
            job.append(
                strong,
                0.0,
                egui::TextFormat {
                    font_id: egui::FontId::proportional(TextSize::HEADING),
                    color: Colors::text_strong(),
                    line_height: Some(31.0),
                    ..Default::default()
                },
            );
            job.append(
                &format!(" {soft}"),
                0.0,
                egui::TextFormat {
                    font_id: egui::FontId::proportional(TextSize::HEADING),
                    color: Colors::text_muted(),
                    line_height: Some(31.0),
                    ..Default::default()
                },
            );
            ui.add(egui::Label::new(job).wrap());
        });
}
