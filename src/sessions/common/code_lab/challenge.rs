//! Retos del Code Lab: los datos que describen un reto y cómo se dibujan.

use crate::ui::RichTextExt;
use crate::ui::TextSize;
use eframe::egui;
use syntect::highlighting::Theme;
use syntect::parsing::SyntaxSet;

use crate::app::AppContext;
use crate::ui::text::{codigo_resaltado_bloque, titulo_seccion};

/// Un paso práctico del Code Lab.
#[derive(Debug)]
pub struct Challenge {
    pub title: &'static str,
    pub category: &'static str,
    pub subtitle: &'static str,
    /// Explicación del reto. Si hay [`Guide`], cada párrafo (separado por una
    /// línea en blanco) acompaña al paso que ocupa la misma posición.
    pub explanation: &'static str,
    /// Lo que el estudiante debe hacer en el editor.
    pub task: &'static str,
    /// Código de referencia que se muestra bajo la práctica.
    pub example: &'static str,
    /// Etiquetas temáticas; si está vacío se muestra el subtítulo.
    pub tags: &'static [&'static str],
    pub kind: ChallengeKind,
}

#[derive(Debug)]
pub enum ChallengeKind {
    /// Explicación libre seguida de la práctica.
    Practice,
    /// Explicación guiada paso a paso seguida de la práctica.
    Guided(Guide),
    /// Evaluación final: la dibuja la propia sesión.
    Quiz,
}

/// Recorrido guiado de un reto: una introducción y varios pasos.
#[derive(Debug)]
pub struct Guide {
    pub intro: &'static str,
    pub steps: &'static [GuideStep],
}

#[derive(Debug)]
pub struct GuideStep {
    pub heading: &'static str,
    pub example: Option<&'static str>,
}

const COLOR_TEXTO: egui::Color32 = egui::Color32::from_rgb(205, 215, 230);

/// Dibuja el enunciado completo de un reto en el panel lateral del Code Lab.
pub fn show_challenge(
    ui: &mut egui::Ui,
    app: &AppContext,
    number: usize,
    challenge: &Challenge,
    orange: egui::Color32,
    cyan: egui::Color32,
) {
    let theme = &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()];
    let syntax_set = &app.editor.syntax_set;

    ui.add_space(4.0);
    ui.heading(
        egui::RichText::new(format!("{number}. {}", challenge.title))
            .size(TextSize::HEADING)
            .emphasis()
            .color(egui::Color32::WHITE),
    );
    ui.add_space(8.0);

    ui.horizontal_wrapped(|ui| {
        chip(
            ui,
            egui::RichText::new(challenge.category).emphasis(),
            egui::Color32::from_rgb(20, 38, 28),
            egui::Color32::from_rgb(0, 200, 120),
        );

        let tags = if challenge.tags.is_empty() {
            std::slice::from_ref(&challenge.subtitle)
        } else {
            challenge.tags
        };
        for tag in tags {
            ui.add_space(4.0);
            chip(
                ui,
                egui::RichText::new(*tag),
                egui::Color32::from_rgb(22, 28, 38),
                egui::Color32::from_rgb(160, 185, 220),
            );
        }
    });

    ui.add_space(10.0);

    if let ChallengeKind::Guided(guide) = &challenge.kind {
        texto_codelab_con_codigo(ui, guide.intro, COLOR_TEXTO, syntax_set, theme);
        ui.add_space(14.0);

        let mut parrafos = challenge.explanation.split("\n\n");
        for (indice, step) in guide.steps.iter().enumerate() {
            titulo_seccion(ui, step.heading, cyan);
            ui.indent(("code_lab_step", challenge.title, indice), |ui| {
                ui.add_space(4.0);
                if let Some(parrafo) = parrafos.next() {
                    texto_codelab_con_codigo(ui, parrafo, COLOR_TEXTO, syntax_set, theme);
                }
                ui.add_space(6.0);
                if let Some(example) = step.example {
                    codigo_resaltado_bloque(ui, example, syntax_set, theme, "rs");
                }
                ui.add_space(12.0);
            });
        }
    } else {
        texto_codelab_con_codigo(ui, challenge.explanation, COLOR_TEXTO, syntax_set, theme);
    }

    ui.add_space(14.0);
    titulo_seccion(ui, "Tu práctica", orange);
    ui.add_space(8.0);
    texto_codelab_con_codigo(ui, challenge.task, COLOR_TEXTO, syntax_set, theme);
    ui.add_space(12.0);
    codigo_resaltado_bloque(ui, challenge.example, syntax_set, theme, "rs");
}

/// Etiqueta redondeada de una sola línea.
fn chip(ui: &mut egui::Ui, text: egui::RichText, fill: egui::Color32, color: egui::Color32) {
    egui::Frame::new()
        .fill(fill)
        .inner_margin(egui::Margin::symmetric(8, 2))
        .corner_radius(egui::CornerRadius::same(10))
        .show(ui, |ui| {
            ui.label(text.size(TextSize::CAPTION).color(color));
        });
}

/// Renderiza una explicación del Code Lab y convierte los fragmentos entre
/// backticks en chips de código inline. Así los términos Rust conservan el
/// mismo borde, fondo y resaltado que el resto de la aplicación.
fn texto_codelab_con_codigo(
    ui: &mut egui::Ui,
    texto: &str,
    text_col: egui::Color32,
    syntax_set: &SyntaxSet,
    theme: &Theme,
) {
    for (indice_parrafo, parrafo) in texto.split("\n\n").enumerate() {
        if indice_parrafo > 0 {
            ui.add_space(4.0);
        }

        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;

            for (indice_fragmento, fragmento) in parrafo.split('`').enumerate() {
                if fragmento.is_empty() {
                    continue;
                }

                if indice_fragmento % 2 == 1 {
                    crate::ui::inline_highlighted_code(ui, fragmento, syntax_set, theme, "rs");
                } else {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(fragmento)
                                .size(TextSize::BODY)
                                .color(text_col)
                                .line_height(Some(19.0)),
                        )
                        .wrap_mode(egui::TextWrapMode::Wrap),
                    );
                }
            }
        });
    }
}
