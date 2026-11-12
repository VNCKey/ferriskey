pub mod bucles;
mod challenges;
pub mod condicionales;
pub mod match_expr;
pub mod overview;

use crate::app::AppContext;
use crate::ui::Colors;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use eframe::egui;

use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use challenges::CHALLENGES;

pub const ID: SessionId = SessionId("control_flow");

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Control de flujo",
    title: "Control de Flujo",
    tabs: &[
        ("Overview", 0),
        ("Condicionales", 1),
        ("Bucles", 2),
        ("Match", 3),
    ],
    code_lab_tab: 4,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct ControlFlow {
    tab: usize,
    code_lab: CodeLab,
    quiz: [Option<usize>; 10],
}

impl Session for ControlFlow {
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
                    mostrar_preguntas_control_flujo(ui, &mut self.quiz, orange);
                });
            return;
        }

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(10.0);
                match self.tab {
                    0 => overview::mostrar(ui),
                    1 => condicionales::mostrar_tab_condicionales(ui, app),
                    2 => bucles::mostrar_tab_bucles(ui, app),
                    3 => match_expr::mostrar_tab_match(ui, app),
                    _ => overview::mostrar(ui),
                }
                ui.add_space(20.0);
            });
    }
}

fn mostrar_preguntas_control_flujo(
    ui: &mut egui::Ui,
    respuestas: &mut [Option<usize>; 10],
    orange: egui::Color32,
) {
    let text_col = Colors::text();
    let preguntas: [(&str, [&str; 3], usize); 10] = [
        (
            "1. ¿Qué tipo debe tener una condición de if?",
            ["bool", "String", "usize"],
            0,
        ),
        (
            "2. ¿Qué permite if como expresión?",
            [
                "Obtener un valor de sus ramas",
                "Cambiar el tipo de una variable automáticamente",
                "Crear un bucle infinito",
            ],
            0,
        ),
        (
            "3. ¿Qué operador exige que ambas condiciones sean verdaderas?",
            ["||", "&&", "!"],
            1,
        ),
        (
            "4. ¿Qué bucle continúa hasta encontrar break?",
            ["loop", "while", "for"],
            0,
        ),
        (
            "5. ¿Qué rango incluye el número final?",
            ["1..5", "1..=5", "1...5"],
            1,
        ),
        (
            "6. ¿Qué hace continue?",
            [
                "Termina todos los bucles",
                "Devuelve un valor",
                "Salta a la siguiente vuelta",
            ],
            2,
        ),
        (
            "7. ¿Qué exige Rust en un match?",
            [
                "Que tenga siempre un solo brazo",
                "Que cubra todos los casos posibles",
                "Que use únicamente números",
            ],
            1,
        ),
        (
            "8. ¿Qué patrón captura cualquier caso restante?",
            ["_", "..", "?"],
            0,
        ),
        (
            "9. ¿Qué añade un match guard?",
            [
                "Una condición if adicional",
                "Un nuevo módulo",
                "Una repetición automática",
            ],
            0,
        ),
        (
            "10. ¿Qué puede devolver un match?",
            ["Un valor mediante sus brazos", "Solo bool", "Nada nunca"],
            0,
        ),
    ];

    ui.add_space(4.0);
    ui.heading(
        egui::RichText::new("4. Questions")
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
        for tag in ["if", "loop", "for", "match"] {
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
            "Comprueba si puedes elegir la construcción correcta para cada decisión, repetición o coincidencia de patrones.",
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
            let (rect, respuesta) = ui
                .allocate_exact_size(egui::vec2(ui.available_width(), 25.0), egui::Sense::click());
            let hovered = respuesta.hovered();
            let fill = if seleccionada {
                Colors::with_alpha(Colors::accent(), 32)
            } else if hovered {
                Colors::with_alpha(Colors::accent(), 18)
            } else {
                Colors::surface()
            };
            let stroke = if seleccionada {
                orange
            } else if hovered {
                Colors::with_alpha(Colors::accent(), 150)
            } else {
                Colors::border()
            };
            ui.painter().rect(
                rect,
                egui::CornerRadius::same(4),
                fill,
                egui::Stroke::new(if seleccionada { 1.2 } else { 1.0 }, stroke),
                egui::StrokeKind::Inside,
            );
            ui.painter().text(
                egui::pos2(rect.left() + 10.0, rect.center().y),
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
            "¡Excelente! Has respondido correctamente las diez preguntas.".to_owned()
        } else {
            format!("Respuestas correctas: {correctas}/10 · Respondidas: {respondidas}/10")
        })
        .size(TextSize::BODY)
        .color(if completada { orange } else { text_col }),
    );
}
