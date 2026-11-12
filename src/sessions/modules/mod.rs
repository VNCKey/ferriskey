mod challenges;
pub mod estructura;
pub mod overview;

use crate::app::AppContext;
use crate::ui::Colors;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use eframe::egui;

use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use challenges::CHALLENGES;

pub const ID: SessionId = SessionId("modules");

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Módulos y visibilidad",
    title: "Modules & Visibility",
    tabs: &[("Overview", 0), ("Structure & Best Practices", 1)],
    code_lab_tab: 2,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct Modules {
    tab: usize,
    code_lab: CodeLab,
    quiz: [Option<usize>; 5],
}

impl Session for Modules {
    fn meta(&self) -> &'static SessionMeta {
        &META
    }

    fn active_tab(&self) -> usize {
        self.tab
    }

    fn select_tab(&mut self, tab: usize) {
        self.tab = tab;
    }

    fn show(&mut self, ui: &mut egui::Ui, app: &mut AppContext) {
        if self.in_code_lab() {
            self.code_lab
                .show_with_quiz(ui, app, ID.0, CHALLENGES, |ui, _app, orange| {
                    mostrar_preguntas_modulos(ui, &mut self.quiz, orange);
                });
            return;
        }

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(10.0);
                match self.tab {
                    0 => overview::mostrar(ui),
                    1 => estructura::mostrar_teoria_modulos(ui, app),
                    _ => overview::mostrar(ui),
                }
                ui.add_space(20.0);
            });
    }
}

fn mostrar_preguntas_modulos(
    ui: &mut egui::Ui,
    respuestas: &mut [Option<usize>; 5],
    orange: egui::Color32,
) {
    let text_col = Colors::text();
    let preguntas = [
        (
            "1. ¿Qué palabra declara un módulo en Rust?",
            ["mod", "module", "namespace"],
            0,
        ),
        (
            "2. ¿Cómo son los ítems dentro de un módulo por defecto?",
            ["Públicos", "Privados", "Globales"],
            1,
        ),
        (
            "3. ¿Qué ruta comienza en la raíz del crate?",
            ["self::", "super::", "crate::"],
            2,
        ),
        (
            "4. ¿Para qué sirve use?",
            [
                "Para crear un acceso directo a una ruta",
                "Para convertir un módulo en público",
                "Para compilar en modo release",
            ],
            0,
        ),
        (
            "5. ¿Qué permite pub(crate)?",
            [
                "Exponer un ítem a todo el crate, pero no a usuarios externos",
                "Ocultar un ítem incluso dentro de su módulo",
                "Crear automáticamente un nuevo archivo",
            ],
            0,
        ),
    ];

    ui.add_space(4.0);
    ui.heading(
        egui::RichText::new("6. Questions")
            .size(TextSize::HEADING)
            .emphasis()
            .color(Colors::text_strong()),
    );
    ui.add_space(8.0);

    ui.horizontal_wrapped(|ui| {
        let mut category = egui::Frame::new();
        category.fill = Colors::surface_alt();
        category.inner_margin = egui::Margin::symmetric(8, 2);
        category.corner_radius = egui::CornerRadius::same(10);
        category.show(ui, |ui| {
            ui.label(
                egui::RichText::new("Evaluación")
                    .size(TextSize::CAPTION)
                    .emphasis()
                    .color(Colors::success()),
            );
        });

        for tag in ["mod", "Visibility", "Paths", "pub use"] {
            ui.add_space(4.0);
            let mut topic = egui::Frame::new();
            topic.fill = Colors::surface_alt();
            topic.inner_margin = egui::Margin::symmetric(8, 2);
            topic.corner_radius = egui::CornerRadius::same(10);
            topic.show(ui, |ui| {
                ui.label(
                    egui::RichText::new(tag)
                        .size(TextSize::CAPTION)
                        .color(Colors::text()),
                );
            });
        }
    });

    ui.add_space(12.0);
    ui.label(
        egui::RichText::new(
            "Comprueba si puedes reconocer las reglas básicas de organización, visibilidad y navegación entre módulos.",
        )
        .size(TextSize::BODY)
        .color(text_col)
        .line_height(Some(19.0)),
    );
    ui.add_space(14.0);

    crate::ui::text::titulo_seccion(ui, "Comprueba lo aprendido", orange);
    ui.add_space(8.0);

    for (index, (pregunta, opciones, correcta)) in preguntas.iter().enumerate() {
        ui.label(
            egui::RichText::new(*pregunta)
                .emphasis()
                .size(TextSize::BODY)
                .color(text_col),
        );
        ui.add_space(4.0);

        for (opcion_index, opcion) in opciones.iter().enumerate() {
            let seleccionada = respuestas[index] == Some(opcion_index);
            let (opcion_rect, respuesta) = ui
                .allocate_exact_size(egui::vec2(ui.available_width(), 25.0), egui::Sense::click());
            let hovered = respuesta.hovered();
            let opcion_fill = if seleccionada {
                Colors::with_alpha(Colors::accent(), 32)
            } else if hovered {
                Colors::with_alpha(Colors::accent(), 18)
            } else {
                Colors::surface()
            };
            let opcion_stroke = if seleccionada {
                orange
            } else if hovered {
                Colors::with_alpha(Colors::accent(), 150)
            } else {
                Colors::border()
            };
            ui.painter().rect(
                opcion_rect,
                egui::CornerRadius::same(4),
                opcion_fill,
                egui::Stroke::new(if seleccionada { 1.2 } else { 1.0 }, opcion_stroke),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                egui::pos2(opcion_rect.left() + 10.0, opcion_rect.center().y),
                egui::Align2::LEFT_CENTER,
                *opcion,
                egui::FontId::proportional(TextSize::SMALL),
                if seleccionada { orange } else { text_col },
            );
            if respuesta.clicked() {
                respuestas[index] = Some(opcion_index);
            }
            ui.add_space(3.0);
        }

        if let Some(respuesta) = respuestas[index] {
            let es_correcta = respuesta == *correcta;
            ui.label(
                egui::RichText::new(if es_correcta {
                    "Correcto"
                } else {
                    "Revisa este concepto y vuelve a intentarlo"
                })
                .size(TextSize::CAPTION)
                .color(if es_correcta {
                    Colors::success()
                } else {
                    Colors::danger()
                }),
            );
        }
        ui.add_space(10.0);
    }

    let respondidas = respuestas
        .iter()
        .filter(|respuesta| respuesta.is_some())
        .count();
    let correctas = preguntas
        .iter()
        .enumerate()
        .filter(|(index, (_, _, correcta))| respuestas[*index] == Some(*correcta))
        .count();
    let completada = respondidas == preguntas.len() && correctas == preguntas.len();

    crate::ui::text::titulo_seccion(
        ui,
        if completada {
            "Sesión completada"
        } else {
            "Progreso de la evaluación"
        },
        orange,
    );
    ui.label(
        egui::RichText::new(if completada {
            "¡Excelente! Has respondido correctamente las cinco preguntas.".to_owned()
        } else {
            format!("Respuestas correctas: {correctas}/5 · Respondidas: {respondidas}/5")
        })
        .size(TextSize::BODY)
        .color(if completada { orange } else { text_col }),
    );
}
