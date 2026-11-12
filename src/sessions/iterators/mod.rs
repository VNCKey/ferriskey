pub mod adaptadores;
mod challenges;
pub mod consumidores;
pub mod info;
pub mod modos;
pub mod overview;

use crate::app::AppContext;
use crate::ui::RichTextExt;
use crate::ui::*;
use eframe::egui::{self, RichText};

use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use challenges::CHALLENGES;

pub const ID: SessionId = SessionId("iterators");

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Iteradores",
    title: "Iteradores y Pipelines",
    tabs: &[
        ("Overview", 0),
        ("Modos de Iteración", 1),
        ("Adaptadores", 2),
        ("Consumidores", 3),
        ("Info & Buenas Prácticas", 4),
    ],
    code_lab_tab: 5,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct Iterators {
    tab: usize,
    code_lab: CodeLab,
    quiz: [Option<usize>; 5],
}

impl Session for Iterators {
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
                    mostrar_preguntas_iteradores(ui, &mut self.quiz, orange);
                });
            return;
        }

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(10.0);
                match self.tab {
                    0 => overview::mostrar(ui),
                    1 => modos::mostrar_tab_modos(ui, app),
                    2 => adaptadores::mostrar_tab_adaptadores(ui, app),
                    3 => consumidores::mostrar_tab_consumidores(ui, app),
                    4 => info::mostrar_iteradores_info(ui, app),
                    _ => overview::mostrar(ui),
                }
                ui.add_space(20.0);
            });
    }
}

pub(crate) fn grupo_iteradores(
    ui: &mut egui::Ui,
    izquierda: (&str, &str, &str),
    derecha: (&str, &str, &str),
    app: &AppContext,
) {
    let syntax_set = &app.editor.syntax_set;
    let theme = &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()];

    crate::ui::columns(ui, 2, |columns| {
        columns[0].label(
            RichText::new(izquierda.0)
                .font(Typography::card_title())
                .emphasis()
                .color(Colors::accent()),
        );
        columns[0].add_space(6.0);
        texto_con_chips_inline(
            &mut columns[0],
            izquierda.1,
            Colors::text(),
            Colors::accent_alt(),
        );

        columns[1].label(
            RichText::new(derecha.0)
                .font(Typography::card_title())
                .emphasis()
                .color(Colors::accent()),
        );
        columns[1].add_space(6.0);
        texto_con_chips_inline(
            &mut columns[1],
            derecha.1,
            Colors::text(),
            Colors::accent_alt(),
        );
    });
    ui.add_space(10.0);

    crate::ui::columns(ui, 2, |columns| {
        highlighted_code_block(&mut columns[0], izquierda.2, syntax_set, theme, "rs");
        highlighted_code_block(&mut columns[1], derecha.2, syntax_set, theme, "rs");
    });
}

fn mostrar_preguntas_iteradores(
    ui: &mut egui::Ui,
    respuestas: &mut [Option<usize>; 5],
    orange: egui::Color32,
) {
    let text_col = Colors::text();
    let preguntas: [(&str, [&str; 3], usize); 5] = [
        (
            "1. ¿Qué hace `.iter()`?",
            [
                "Presta referencias sin consumir la colección",
                "Modifica siempre los elementos",
                "Elimina la colección",
            ],
            0,
        ),
        (
            "2. ¿Qué permite `.iter_mut()`?",
            [
                "Transferir Ownership",
                "Modificar elementos mediante referencias mutables",
                "Crear un HashSet",
            ],
            1,
        ),
        (
            "3. ¿Qué ocurre normalmente con `.into_iter()`?",
            [
                "Consume la colección y entrega sus valores",
                "Solo lee los índices",
                "Ordena automáticamente los datos",
            ],
            0,
        ),
        (
            "4. ¿Cuándo se ejecuta un adaptador como `.map()`?",
            [
                "Al escribir el método",
                "Cuando un consumidor avanza el iterador",
                "Solo al compilar",
            ],
            1,
        ),
        (
            "5. ¿Para qué sirve `.collect()`?",
            [
                "Materializa el resultado en una colección u otro tipo compatible",
                "Convierte todo en String",
                "Detiene siempre el programa",
            ],
            0,
        ),
    ];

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
        for tag in ["iter", "iter_mut", "into_iter", "map", "collect"] {
            ui.add_space(4.0);
            inline_code_chip_color(ui, tag, Colors::text());
        }
    });
    ui.add_space(12.0);
    ui.label(
        RichText::new("Comprueba si puedes distinguir entre prestar, modificar, consumir y materializar un pipeline.")
            .size(TextSize::BODY)
            .color(text_col)
            .line_height(Some(19.0)),
    );
    ui.add_space(14.0);
    crate::ui::text::titulo_seccion(ui, "Comprueba lo aprendido", orange);
    ui.add_space(8.0);

    for (index, (pregunta, opciones, correcta)) in preguntas.iter().enumerate() {
        ui.label(
            RichText::new(*pregunta)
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
                RichText::new(if es_correcta {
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
        RichText::new(if completada {
            "¡Excelente! Has respondido correctamente las cinco preguntas.".to_owned()
        } else {
            format!("Respuestas correctas: {correctas}/5 · Respondidas: {respondidas}/5")
        })
        .size(TextSize::BODY)
        .color(if completada { orange } else { text_col }),
    );
}
