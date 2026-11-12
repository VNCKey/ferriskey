pub mod arrays;
mod challenges;
pub mod collections;
pub mod overview;
pub mod slices;
pub mod tuplas;

use crate::app::AppContext;
use crate::sessions::compound_types::collections::mostrar_contenido_colecciones;
use crate::ui::Colors;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use eframe::egui;

use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use challenges::CHALLENGES;

pub const ID: SessionId = SessionId("compound_types");

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Tipos compuestos",
    title: "Tipos Compuestos",
    tabs: &[
        ("Overview", 0),
        ("Arrays", 1),
        ("Tuplas", 2),
        ("Colecciones", 3),
        ("Slices", 4),
    ],
    code_lab_tab: 5,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct CompoundTypes {
    tab: usize,
    code_lab: CodeLab,
    quiz: [Option<usize>; 10],
    /// Subpestaña activa dentro de Colecciones (Vec / HashMap).
    collections_tab: usize,
}

impl Session for CompoundTypes {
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
                    mostrar_preguntas_tipos_compuestos(ui, &mut self.quiz, orange);
                });
            return;
        }

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let orange = Colors::accent();
                let cyan = Colors::accent_alt();
                let texto = Colors::text();
                ui.add_space(10.0);
                match self.tab {
                    0 => overview::mostrar(ui),
                    1 => arrays::mostrar_compuesto_array(ui, app, orange, cyan, texto),
                    2 => tuplas::mostrar_compuesto_tupla(ui, app, orange, cyan, texto),
                    3 => mostrar_contenido_colecciones(ui, app, &mut self.collections_tab),
                    4 => slices::mostrar_compuesto_slice(ui, app, orange, cyan, texto),
                    _ => overview::mostrar(ui),
                }
                ui.add_space(20.0);
            });
    }
}

fn mostrar_preguntas_tipos_compuestos(
    ui: &mut egui::Ui,
    respuestas: &mut [Option<usize>; 10],
    orange: egui::Color32,
) {
    let text_col = Colors::text();
    let preguntas: [(&str, [&str; 3], usize); 10] = [
        (
            "1. ¿Qué característica define a un Array?",
            [
                "Puede mezclar cualquier tipo sin límite",
                "Tiene elementos del mismo tipo y tamaño fijo",
                "Siempre relaciona una clave con un valor",
            ],
            1,
        ),
        (
            "2. ¿Cuál es el primer índice de un Array?",
            ["0", "1", "Depende del tipo"],
            0,
        ),
        (
            "3. ¿Qué significa [0; 4]?",
            [
                "Un rango de cero a cuatro",
                "Cuatro posiciones inicializadas con cero",
                "Una Tuple con cuatro ceros de tipos distintos",
            ],
            1,
        ),
        (
            "4. ¿Qué permite un Destructuring Pattern en un Array?",
            [
                "Separar posiciones en variables",
                "Cambiar el tamaño del Array",
                "Convertirlo automáticamente en un Vec",
            ],
            0,
        ),
        (
            "5. ¿Qué diferencia principal tiene una Tuple?",
            [
                "Todos sus elementos deben ser del mismo tipo",
                "Puede agrupar valores de tipos diferentes",
                "Siempre crece con push",
            ],
            1,
        ),
        (
            "6. ¿Cómo accedes al segundo elemento de una Tuple?",
            ["tuple.0", "tuple.1", "tuple[1]"],
            1,
        ),
        (
            "7. ¿Qué colección puede crecer durante la ejecución?",
            ["Array", "Vec", "Tuple"],
            1,
        ),
        (
            "8. ¿Qué organiza un HashMap?",
            [
                "Posiciones fijas de un mismo tipo",
                "Rangos de memoria sin copiar",
                "Relaciones entre claves y valores",
            ],
            2,
        ),
        (
            "9. En &datos[1..4], ¿qué posiciones incluye el Slice?",
            ["1, 2 y 3", "1, 2, 3 y 4", "Solo la posición 4"],
            0,
        ),
        (
            "10. ¿Qué permite un &mut [T]?",
            [
                "Modificar una parte del propietario original",
                "Cambiar el tipo de todos los elementos",
                "Crear una copia independiente automáticamente",
            ],
            0,
        ),
    ];

    ui.add_space(4.0);
    ui.heading(
        egui::RichText::new("5. Questions")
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
                egui::RichText::new("Evaluation")
                    .size(TextSize::CAPTION)
                    .emphasis()
                    .color(Colors::success()),
            );
        });

        for tag in ["Array", "Tuples", "Vec", "HashMap", "Slices"] {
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
            "Comprueba si puedes reconocer cuándo utilizar un Array, una Tuple, una Collection o un Slice.",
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
            "¡Excelente! Has respondido correctamente las diez preguntas.".to_owned()
        } else {
            format!("Respuestas correctas: {correctas}/10 · Respondidas: {respondidas}/10")
        })
        .size(TextSize::BODY)
        .color(if completada { orange } else { text_col }),
    );
}
