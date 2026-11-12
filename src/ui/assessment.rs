use crate::ui::Colors;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use eframe::egui::{self, RichText};

use super::{inline_code_chip, inline_code_chip_color};

/// Pregunta breve para las evaluaciones de las sesiones.
#[derive(Clone, Copy)]
pub struct SessionQuestion {
    pub prompt: &'static str,
    pub options: [&'static str; 3],
    pub correct: usize,
}

/// Renderiza una evaluación con el mismo lenguaje visual en todas las sesiones.
pub fn mostrar_evaluacion(
    ui: &mut egui::Ui,
    answers: &mut [Option<usize>; 5],
    questions: &[SessionQuestion; 5],
    tags: &[&str],
    introduction: &str,
    orange: egui::Color32,
) {
    let text_col = Colors::text();

    ui.add_space(4.0);
    ui.heading(
        RichText::new("5. Questions")
            .size(TextSize::HEADING)
            .emphasis()
            .color(Colors::text_strong()),
    );
    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        inline_code_chip_color(ui, "Evaluation", Colors::success());
        for tag in tags {
            ui.add_space(4.0);
            inline_code_chip(ui, tag);
        }
    });
    ui.add_space(12.0);
    ui.label(
        RichText::new(introduction)
            .size(TextSize::BODY)
            .color(text_col)
            .line_height(Some(19.0)),
    );
    ui.add_space(14.0);
    crate::ui::text::titulo_seccion(ui, "Comprueba lo aprendido", orange);
    ui.add_space(8.0);

    for (index, question) in questions.iter().enumerate() {
        ui.label(
            RichText::new(question.prompt)
                .emphasis()
                .size(TextSize::BODY)
                .color(text_col),
        );
        ui.add_space(4.0);

        for (option_index, option) in question.options.iter().enumerate() {
            let selected = answers[index] == Some(option_index);
            let (rect, response) = ui
                .allocate_exact_size(egui::vec2(ui.available_width(), 25.0), egui::Sense::click());
            let fill = if selected {
                Colors::with_alpha(Colors::accent(), 32)
            } else if response.hovered() {
                Colors::with_alpha(Colors::accent(), 18)
            } else {
                Colors::surface()
            };
            let stroke = if selected {
                orange
            } else if response.hovered() {
                Colors::with_alpha(Colors::accent(), 150)
            } else {
                Colors::border()
            };
            ui.painter().rect(
                rect,
                egui::CornerRadius::same(4),
                fill,
                egui::Stroke::new(if selected { 1.2 } else { 1.0 }, stroke),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                egui::pos2(rect.left() + 10.0, rect.center().y),
                egui::Align2::LEFT_CENTER,
                *option,
                egui::FontId::proportional(TextSize::SMALL),
                if selected { orange } else { text_col },
            );
            if response.clicked() {
                answers[index] = Some(option_index);
            }
            ui.add_space(3.0);
        }

        if let Some(answer) = answers[index] {
            let correct = answer == question.correct;
            ui.label(
                RichText::new(if correct {
                    "Correcto"
                } else {
                    "Revisa este concepto y vuelve a intentarlo"
                })
                .size(TextSize::CAPTION)
                .color(if correct {
                    Colors::success()
                } else {
                    Colors::danger()
                }),
            );
        }
        ui.add_space(10.0);
    }

    let answered = answers.iter().filter(|answer| answer.is_some()).count();
    let correct = questions
        .iter()
        .enumerate()
        .filter(|(index, question)| answers[*index] == Some(question.correct))
        .count();
    let completed = answered == questions.len() && correct == questions.len();

    crate::ui::text::titulo_seccion(
        ui,
        if completed {
            "Sesión completada"
        } else {
            "Progreso de la evaluación"
        },
        orange,
    );
    ui.label(
        RichText::new(if completed {
            "¡Excelente! Has respondido correctamente las cinco preguntas.".to_owned()
        } else {
            format!("Respuestas correctas: {correct}/5 · Respondidas: {answered}/5")
        })
        .size(TextSize::BODY)
        .color(if completed { orange } else { text_col }),
    );
}
