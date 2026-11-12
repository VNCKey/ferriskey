mod challenges;
use crate::app::AppContext;
use crate::ui::RichTextExt;
use crate::ui::*;
use eframe::egui::{self, RichText};

use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use challenges::CHALLENGES;

pub const ID: SessionId = SessionId("generics");

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Genéricos",
    title: "Generics",
    tabs: &[
        ("Overview", 0),
        ("Generic Functions", 1),
        ("Generic Structs", 2),
        ("impl Trait", 3),
        ("Info & Limits", 4),
    ],
    code_lab_tab: 5,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct Generics {
    tab: usize,
    code_lab: CodeLab,
    quiz: [Option<usize>; 5],
}

impl Session for Generics {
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
                    mostrar_preguntas_genericos(ui, &mut self.quiz, orange);
                });
            return;
        }

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(10.0);
                match self.tab {
                    0 => mostrar_overview(ui),
                    1 => mostrar_funciones_genericas(ui, app),
                    2 => mostrar_structs_genericas(ui, app),
                    3 => mostrar_impl_trait(ui, app),
                    4 => mostrar_info_genericos(ui),
                    _ => mostrar_overview(ui),
                }
                ui.add_space(20.0);
            });
    }
}

fn mostrar_overview(ui: &mut egui::Ui) {
    session_title(ui, "Generics");
    session_intro(
        ui,
        "Esta sesión explica cómo escribir código reutilizable para distintos tipos sin perder la comprobación de tipos de Rust.",
    );
    codelab_notice(ui);

    section_heading(ui, "Recorrido de la sesión");
    texto_con_chips_inline(
        ui,
        "Primero crearemos `Generic Functions` que reciben valores de distintos tipos. Después construiremos `Generic Structs` para guardar datos adaptables. Finalmente conoceremos `impl Trait` como una forma breve de pedir un comportamiento y revisaremos cómo funciona la `Type Inference`.",
        Colors::text(),
        Colors::accent_alt(),
    );

    ui.add_space(18.0);
    section_heading(ui, "Pilares conceptuales");
    crate::ui::columns(ui, 2, |columns| {
        card_overview(
            &mut columns[0],
            "Generic Functions",
            "Una sola función puede recibir distintos tipos mediante un parámetro como `T`.",
        );
        columns[0].add_space(8.0);
        card_overview(
            &mut columns[0],
            "Generic Structs",
            "Una definición de `Struct` puede reutilizarse con diferentes tipos de datos.",
        );

        card_overview(
            &mut columns[1],
            "impl Trait",
            "Permite pedir un comportamiento sin escribir el tipo concreto en el parámetro de una función.",
        );
        columns[1].add_space(8.0);
        card_overview(
            &mut columns[1],
            "Type Inference",
            "El compilador completa el tipo cuando la información de la llamada ya es suficiente.",
        );
    });

    ui.add_space(18.0);
    section_heading(ui, "Idea central");
    texto_con_chips_inline(
        ui,
        "Los Generics permiten reutilizar una forma de código. El tipo concreto cambia en cada uso, pero las reglas de Rust siguen comprobando que todo sea correcto.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_funciones_genericas(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Generic Functions");
    session_intro(
        ui,
        "Una función genérica describe una operación que puede utilizarse con más de un tipo.",
    );

    section_heading(ui, "Parámetro de tipo");
    texto_con_chips_inline(
        ui,
        "La letra `T` es un nombre temporal para el tipo que recibirá la función. No es un tipo concreto: en cada llamada Rust sustituye `T` por el tipo real del valor.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "fn identidad<T>(valor: T) -> T {
    valor
}

let numero = identidad(5);
let texto = identidad(\"Rust\");",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );

    ui.add_space(16.0);
    section_heading(ui, "Una función, varios usos");
    texto_con_chips_inline(
        ui,
        "La misma definición trabaja con el entero y con el texto porque solo devuelve el valor recibido. Rust conserva un tipo concreto diferente en cada llamada.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_structs_genericas(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Generic Structs");
    session_intro(
        ui,
        "Una `Struct` genérica puede guardar distintos tipos de datos sin repetir toda su definición.",
    );

    section_heading(ui, "Declarar e instanciar");
    texto_con_chips_inline(
        ui,
        "El parámetro `T` se declara junto al nombre de la `Struct` y se utiliza en el campo adaptable. Cada instancia concreta indica el tipo mediante el valor que guarda.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "struct Caja<T> {
    valor: T,
}

let numero = Caja { valor: 10 };
let texto = Caja { valor: \"Rust\" };",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );

    ui.add_space(16.0);
    section_heading(ui, "La forma se reutiliza");
    texto_con_chips_inline(
        ui,
        "`Caja<i32>` y `Caja<&str>` representan instancias distintas de la misma idea. En esta etapa nos enfocamos en la declaración y la creación; todavía no necesitamos agregar métodos genéricos.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_impl_trait(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "impl Trait");
    session_intro(
        ui,
        "`impl Trait` permite recibir un valor por el comportamiento que ofrece, sin escribir el tipo concreto en la firma corta de una función.",
    );

    section_heading(ui, "Pedir comportamiento");
    texto_con_chips_inline(
        ui,
        "El `Trait` define el contrato. La expresión `impl Trait` indica que el parámetro puede ser cualquier tipo que cumpla ese contrato.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "trait Describible {
    fn describir(&self);
}

struct Mensaje;

impl Describible for Mensaje {
    fn describir(&self) {
        println!(\"Mensaje de Rust\");
    }
}

fn mostrar(item: impl Describible) {
    item.describir();
}",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );

    ui.add_space(16.0);
    section_heading(ui, "Alcance de esta introducción");
    texto_con_chips_inline(
        ui,
        "Aquí aprenderás la forma sencilla como parámetro. Los `Trait Bounds` combinados, `where` y los casos avanzados de `impl Trait` se dejarán para una etapa posterior.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_info_genericos(ui: &mut egui::Ui) {
    session_title(ui, "Info & Limits");
    session_intro(
        ui,
        "Los Generics son una herramienta amplia. Esta pestaña marca qué conceptos ya puedes usar y cuáles conviene reservar para después.",
    );

    section_heading(ui, "Lo que ya puedes reconocer");
    crate::ui::columns(ui, 2, |columns| {
        card_overview(
            &mut columns[0],
            "<T>",
            "Un parámetro de tipo que representa un tipo concreto en cada uso.",
        );
        columns[0].add_space(8.0);
        card_overview(
            &mut columns[0],
            "Type Inference",
            "La capacidad del compilador para deducir el tipo a partir de los valores usados.",
        );

        card_overview(
            &mut columns[1],
            "impl Trait",
            "Una forma breve de pedir un comportamiento en un parámetro.",
        );
        columns[1].add_space(8.0);
        card_overview(
            &mut columns[1],
            "Siguiente etapa",
            "Trait Bounds, múltiples restricciones, where y métodos sobre tipos genéricos.",
        );
    });

    ui.add_space(18.0);
    section_heading(ui, "Idea importante");
    texto_con_chips_inline(
        ui,
        "No necesitas aprender toda la sintaxis genérica en una sola sesión. Primero entiende cómo se reemplaza `T`; después podrás agregar reglas cuando una operación necesite capacidades específicas.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_preguntas_genericos(
    ui: &mut egui::Ui,
    respuestas: &mut [Option<usize>; 5],
    orange: egui::Color32,
) {
    let text_col = Colors::text();
    let preguntas: [(&str, [&str; 3], usize); 5] = [
        (
            "1. ¿Qué representa T en una función genérica?",
            [
                "Un tipo temporal que se concreta en cada uso",
                "Una variable global",
                "Un valor fijo",
            ],
            0,
        ),
        (
            "2. ¿Qué permite una Generic Struct?",
            [
                "Guardar distintos tipos usando una misma definición",
                "Eliminar todos los campos",
                "Evitar la compilación",
            ],
            0,
        ),
        (
            "3. ¿Qué puede inferir Rust?",
            [
                "El tipo concreto de una llamada cuando hay información suficiente",
                "El nombre de cualquier archivo",
                "La intención del usuario",
            ],
            0,
        ),
        (
            "4. ¿Qué expresa impl Trait en esta sesión?",
            [
                "Un parámetro que cumple un comportamiento",
                "Una variable mutable",
                "Un lifetime",
            ],
            0,
        ),
        (
            "5. ¿Qué estudiaremos después?",
            [
                "Trait Bounds y restricciones combinadas",
                "Cómo eliminar los tipos",
                "Cómo evitar toda función",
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
        for tag in ["<T>", "Struct<T>", "impl Trait", "Inference"] {
            ui.add_space(4.0);
            inline_code_chip(ui, tag);
        }
    });
    ui.add_space(12.0);
    ui.label(
        RichText::new("Comprueba si puedes reconocer la función de cada forma genérica sin mezclar todavía restricciones avanzadas.")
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
