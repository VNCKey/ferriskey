mod challenges;

use crate::app::AppContext;
use crate::ui::RichTextExt;
use crate::ui::*;
use eframe::egui::{self, RichText};

use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use challenges::CHALLENGES;

pub const ID: SessionId = SessionId("error_handling");

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Manejo de errores",
    title: "Error Handling",
    tabs: &[
        ("Overview", 0),
        ("panic!", 1),
        ("Result", 2),
        ("Operator ?", 3),
        ("Error Design", 4),
    ],
    code_lab_tab: 5,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct ErrorHandling {
    tab: usize,
    code_lab: CodeLab,
    quiz: [Option<usize>; 5],
    /// Interruptor del simulador de la pestaña Result.
    simular_err: bool,
}

impl Session for ErrorHandling {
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
                    mostrar_preguntas_errores(ui, &mut self.quiz, orange);
                });
            return;
        }

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(10.0);
                match self.tab {
                    0 => mostrar_overview(ui),
                    1 => mostrar_panic(ui, app),
                    2 => mostrar_result(ui, app, &mut self.simular_err),
                    3 => mostrar_operador_pregunta(ui, app),
                    4 => mostrar_diseno_errores(ui),
                    _ => mostrar_overview(ui),
                }
                ui.add_space(20.0);
            });
    }
}

fn mostrar_overview(ui: &mut egui::Ui) {
    session_title(ui, "Error Handling");
    session_intro(
        ui,
        "Esta sesión explica cómo Rust hace visibles los fallos y obliga al programa a decidir qué hacer con ellos, sin ocultar errores detrás de excepciones inesperadas.",
    );
    codelab_notice(ui);

    section_heading(ui, "Recorrido de la sesión");
    texto_con_chips_inline(
        ui,
        "Primero diferenciaremos un fallo irrecuperable con `panic!` de un error que el programa puede tratar. Después conoceremos `Result`, sus caminos `Ok` y `Err`, y la forma de elegir una respuesta con `match`. Finalmente usaremos el operador `?` para propagar un error sin repetir el mismo patrón en cada línea.",
        Colors::text(),
        Colors::accent_alt(),
    );

    ui.add_space(18.0);
    section_heading(ui, "Pilares conceptuales");
    crate::ui::columns(ui, 2, |columns| {
        card_overview(
            &mut columns[0],
            "panic!",
            "Detiene la ejecución cuando continuar sería inseguro o el estado del programa es imposible.",
        );
        columns[0].add_space(8.0);
        card_overview(
            &mut columns[0],
            "Result",
            "Representa una operación con dos caminos: éxito mediante Ok o fallo recuperable mediante Err.",
        );

        card_overview(
            &mut columns[1],
            "match y ?",
            "match permite decidir explícitamente; ? propaga un error a la función que llamó sin escribir un match repetido.",
        );
        columns[1].add_space(8.0);
        card_overview(
            &mut columns[1],
            "Decisión del programa",
            "Un error no es solo un mensaje: es información que puedes mostrar, registrar, corregir o propagar.",
        );
    });

    ui.add_space(18.0);
    section_heading(ui, "Idea central");
    texto_con_chips_inline(
        ui,
        "Rust te obliga a hacer visible el camino del error. Así puedes distinguir entre detener el programa porque el estado es imposible y continuar con una respuesta controlada cuando una operación puede fallar.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_panic(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "panic!");
    session_intro(
        ui,
        "`panic!` representa un fallo irrecuperable: el programa no puede continuar de forma segura desde ese estado.",
    );

    section_heading(ui, "Cuándo aparece");
    texto_con_chips_inline(
        ui,
        "Puedes provocar un `panic!` de forma explícita o llegar a él mediante una operación que no puede cumplir sus reglas. Úsalo para estados imposibles, no como respuesta normal a datos que pueden estar mal escritos.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(14.0);

    crate::ui::columns(ui, 2, |columns| {
        columns[0].label(
            RichText::new("Fallo explícito")
                .font(Typography::card_title())
                .color(Colors::accent()),
        );
        columns[0].add_space(6.0);
        texto_con_chips_inline(
            &mut columns[0],
            "La macro `panic!` detiene el flujo y muestra el mensaje indicado.",
            Colors::text(),
            Colors::accent_alt(),
        );
        columns[0].add_space(8.0);
        highlighted_code_block(
            &mut columns[0],
            "panic!(\"El estado no puede continuar\");",
            &app.editor.syntax_set,
            &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
            "rs",
        );

        columns[1].label(
            RichText::new("Condición que debía cumplirse")
                .font(Typography::card_title())
                .color(Colors::accent()),
        );
        columns[1].add_space(6.0);
        texto_con_chips_inline(
            &mut columns[1],
            "`assert!` detiene el programa cuando una condición importante resulta falsa.",
            Colors::text(),
            Colors::accent_alt(),
        );
        columns[1].add_space(8.0);
        highlighted_code_block(
            &mut columns[1],
            "let edad = 20;
assert!(edad >= 18, \"La edad no permite continuar\");",
            &app.editor.syntax_set,
            &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
            "rs",
        );
    });

    ui.add_space(18.0);
    section_heading(ui, "Regla práctica");
    texto_con_chips_inline(
        ui,
        "Si el usuario, un archivo o una red pueden producir el fallo, normalmente no conviene usar `panic!`: es mejor devolver un `Result` y decidir cómo recuperarse.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_result(ui: &mut egui::Ui, app: &AppContext, simular_err: &mut bool) {
    session_title(ui, "Result");
    session_intro(
        ui,
        "`Result` permite representar una operación que puede terminar bien o fallar de forma controlada.",
    );

    section_heading(ui, "Dos caminos explícitos");
    texto_con_chips_inline(
        ui,
        "El camino `Ok` contiene el resultado correcto. El camino `Err` contiene información sobre el fallo. Rust no te permite olvidar que la operación puede haber fallado.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "let lectura = std::fs::read_to_string(\"config.txt\");

match lectura {
    Ok(contenido) => println!(\"{contenido}\"),
    Err(error) => println!(\"No se pudo leer: {error}\"),
}",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );

    ui.add_space(16.0);
    section_heading(ui, "Simula el resultado");
    ui.checkbox(simular_err, "Simular que la operación termina con Err");
    ui.add_space(8.0);
    let (estado, descripcion) = if *simular_err {
        (
            "Err",
            "La operación falló y el programa puede decidir qué respuesta ofrecer.",
        )
    } else {
        (
            "Ok",
            "La operación terminó correctamente y el programa puede utilizar su valor.",
        )
    };
    ui.horizontal_wrapped(|ui| {
        inline_code_chip_color(ui, estado, Colors::accent());
        ui.label(
            RichText::new(descripcion)
                .font(Typography::body())
                .color(Colors::text()),
        );
    });

    ui.add_space(16.0);
    section_heading(ui, "No ignores el error");
    texto_con_chips_inline(
        ui,
        "Cuando recibas un `Result`, decide si mostrarás un mensaje, usarás un valor alternativo, volverás a intentar la operación o propagarás el error.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_operador_pregunta(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Operator ?");
    session_intro(
        ui,
        "El operador `?` reduce el código repetido cuando una función solo debe continuar si cada operación termina correctamente.",
    );

    section_heading(ui, "El recorrido corto");
    texto_con_chips_inline(
        ui,
        "Cuando la expresión produce `Ok`, `?` extrae el valor. Cuando produce `Err`, `?` termina pronto la función actual y entrega ese error a quien la llamó.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "let contenido = std::fs::read_to_string(\"config.txt\")?;
println!(\"{contenido}\");",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );

    ui.add_space(14.0);
    crate::ui::columns(ui, 2, |columns| {
        card_overview(
            &mut columns[0],
            "Si llega Ok",
            "La variable recibe el contenido y la siguiente línea puede ejecutarse.",
        );
        card_overview(
            &mut columns[1],
            "Si llega Err",
            "La función termina pronto y el error continúa hacia su llamador.",
        );
    });

    ui.add_space(16.0);
    section_heading(ui, "Requisito importante");
    texto_con_chips_inline(
        ui,
        "La función que utiliza `?` debe poder devolver un resultado compatible. Aquí nos concentramos en entender el flujo; más adelante veremos cómo escribir firmas más completas.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_diseno_errores(ui: &mut egui::Ui) {
    session_title(ui, "Error Design");
    session_intro(
        ui,
        "Manejar errores no consiste solo en hacer que el programa compile: también implica elegir una respuesta útil para cada situación.",
    );

    section_heading(ui, "Cómo decidir");
    crate::ui::columns(ui, 2, |columns| {
        card_overview(
            &mut columns[0],
            "¿Puede recuperarse?",
            "Si un archivo falta o una entrada no es válida, devuelve un error controlado para que el llamador decida.",
        );
        columns[0].add_space(8.0);
        card_overview(
            &mut columns[0],
            "¿Es un estado imposible?",
            "Si una condición interna demuestra que el programa está en un estado inválido, `panic!` puede hacer visible el problema.",
        );

        card_overview(
            &mut columns[1],
            "Mensaje útil",
            "Explica qué operación falló y qué dato puede ayudar a corregirla. Un mensaje claro reduce el tiempo de diagnóstico.",
        );
        columns[1].add_space(8.0);
        card_overview(
            &mut columns[1],
            "Propagación",
            "El código que conoce el contexto debe decidir la respuesta; las funciones internas pueden entregar el error sin ocultarlo.",
        );
    });

    ui.add_space(18.0);
    section_heading(ui, "Idea central");
    texto_con_chips_inline(
        ui,
        "Un buen diseño de errores conserva la información, separa la operación de la decisión y evita que un fallo esperado cierre el programa innecesariamente.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_preguntas_errores(
    ui: &mut egui::Ui,
    respuestas: &mut [Option<usize>; 5],
    orange: egui::Color32,
) {
    let text_col = Colors::text();
    let preguntas: [(&str, [&str; 3], usize); 5] = [
        (
            "1. ¿Cuándo representa panic! una buena decisión?",
            [
                "Cuando un dato del usuario puede corregirse",
                "Cuando el programa llega a un estado imposible",
                "Para evitar revisar un Result",
            ],
            1,
        ),
        (
            "2. ¿Qué caminos representa Result?",
            ["Ok y Err", "Start y Stop", "True y False"],
            0,
        ),
        (
            "3. ¿Qué contiene normalmente Ok?",
            [
                "El valor correcto de la operación",
                "Siempre un mensaje de error",
                "Una macro de compilación",
            ],
            0,
        ),
        (
            "4. ¿Qué hace ? cuando recibe Err?",
            [
                "Ignora el error",
                "Termina pronto y lo propaga",
                "Convierte todo en String",
            ],
            1,
        ),
        (
            "5. ¿Qué permite match con un Result?",
            [
                "Separar el camino Ok del camino Err",
                "Eliminar la necesidad de tipos",
                "Crear una variable global",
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
        for tag in ["panic!", "Result", "Ok", "Err", "?"] {
            ui.add_space(4.0);
            inline_code_chip(ui, tag);
        }
    });
    ui.add_space(12.0);
    ui.label(
        RichText::new("Comprueba si puedes distinguir un fallo irrecuperable de un error que el programa puede tratar.")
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
