use crate::app::AppContext;
use crate::sessions::concepts::TAB_DATA_TYPES;
use crate::ui::Colors;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use crate::ui::text::{
    codigo_inline_chip, codigo_resaltado_bloque, codigo_terminal_bloque, punto_lista,
    titulo_seccion,
};

pub(crate) fn mostrar_retos_conceptos_drawer(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    current: usize,
    tab: &mut usize,
    respuestas: &mut [Option<usize>; 15],
    orange: egui::Color32,
    cyan: egui::Color32,
) {
    let retos = retos_conceptos();
    let (title, subtitle, explanation, code) = retos[current];
    let (section_title, task) = match current {
        0 => (
            "Variables paso a paso",
            "Practica el recorrido: let, let mut y shadowing.",
        ),
        1 => ("Macros", "Entender println! y las macros"),
        2 => (
            "Blocks & Scope",
            "Crea un Block y observa qué variables puedes utilizar dentro y fuera de él.",
        ),
        3 => ("Statements & Expressions", "Statement y Expression"),
        4 => ("Data Types", "Consulta y practica Data Types"),
        5 => (
            "Comments & Docs",
            "Escribe comentarios y genera documentación con cargo doc.",
        ),
        6 => ("Functions", "Declara y utiliza Functions paso a paso."),
        _ => ("Questions", "Comprueba lo aprendido en 15 preguntas."),
    };
    let bullet_col = egui::Color32::from_rgb(140, 160, 190);
    let text_col = egui::Color32::from_rgb(205, 215, 230);
    let theme = app.editor.theme_set.themes[crate::ui::palette::syntax_theme()].clone();

    // El encabezado, las etiquetas y la lectura vertical siguen el mismo
    // patrón que Foundations; solo cambia la lección que vive dentro.
    ui.heading(
        egui::RichText::new(format!("{}. {}", current + 1, title))
            .size(TextSize::HEADING)
            .emphasis()
            .color(egui::Color32::WHITE),
    );
    ui.add_space(8.0);

    ui.horizontal(|ui| {
        let mut tag_frame = egui::Frame::new();
        tag_frame.fill = egui::Color32::from_rgb(20, 38, 28);
        tag_frame.inner_margin = egui::Margin::symmetric(8, 2);
        tag_frame.corner_radius = egui::CornerRadius::same(10);
        tag_frame.show(ui, |ui| {
            ui.label(
                egui::RichText::new("Fundamental")
                    .size(TextSize::CAPTION)
                    .emphasis()
                    .color(egui::Color32::from_rgb(0, 200, 120)),
            );
        });

        ui.add_space(4.0);
        if current == 0 {
            for tag in ["let", "let mut", "shadowing"] {
                let tag_topic = egui::Frame::new()
                    .fill(egui::Color32::from_rgb(22, 28, 38))
                    .inner_margin(egui::Margin::symmetric(8, 2))
                    .corner_radius(egui::CornerRadius::same(10));
                tag_topic.show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(tag)
                            .size(TextSize::CAPTION)
                            .color(egui::Color32::from_rgb(160, 185, 220)),
                    );
                });
                ui.add_space(4.0);
            }
        } else if current == 1 {
            for tag in ["Macros", "println!"] {
                let tag_topic = egui::Frame::new()
                    .fill(egui::Color32::from_rgb(22, 28, 38))
                    .inner_margin(egui::Margin::symmetric(8, 2))
                    .corner_radius(egui::CornerRadius::same(10));
                tag_topic.show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(tag)
                            .size(TextSize::CAPTION)
                            .color(egui::Color32::from_rgb(160, 185, 220)),
                    );
                });
                ui.add_space(4.0);
            }
        } else if current == 2 {
            for tag in ["Block", "Scope"] {
                let tag_topic = egui::Frame::new()
                    .fill(egui::Color32::from_rgb(22, 28, 38))
                    .inner_margin(egui::Margin::symmetric(8, 2))
                    .corner_radius(egui::CornerRadius::same(10));
                tag_topic.show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(tag)
                            .size(TextSize::CAPTION)
                            .color(egui::Color32::from_rgb(160, 185, 220)),
                    );
                });
                ui.add_space(4.0);
            }
        } else if current == 3 {
            for tag in ["Statement", "Expression"] {
                let tag_topic = egui::Frame::new()
                    .fill(egui::Color32::from_rgb(22, 28, 38))
                    .inner_margin(egui::Margin::symmetric(8, 2))
                    .corner_radius(egui::CornerRadius::same(10));
                tag_topic.show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(tag)
                            .size(TextSize::CAPTION)
                            .color(egui::Color32::from_rgb(160, 185, 220)),
                    );
                });
                ui.add_space(4.0);
            }
        } else if current == 5 {
            for tag in ["Comments", "Doc Comments", "cargo doc"] {
                let tag_topic = egui::Frame::new()
                    .fill(egui::Color32::from_rgb(22, 28, 38))
                    .inner_margin(egui::Margin::symmetric(8, 2))
                    .corner_radius(egui::CornerRadius::same(10));
                tag_topic.show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(tag)
                            .size(TextSize::CAPTION)
                            .color(egui::Color32::from_rgb(160, 185, 220)),
                    );
                });
                ui.add_space(4.0);
            }
        } else if current == 6 {
            for tag in ["fn", "Parameters", "Return value"] {
                let tag_topic = egui::Frame::new()
                    .fill(egui::Color32::from_rgb(22, 28, 38))
                    .inner_margin(egui::Margin::symmetric(8, 2))
                    .corner_radius(egui::CornerRadius::same(10));
                tag_topic.show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(tag)
                            .size(TextSize::CAPTION)
                            .color(egui::Color32::from_rgb(160, 185, 220)),
                    );
                });
                ui.add_space(4.0);
            }
        } else if current == 7 {
            for tag in ["15 Questions", "Review"] {
                let tag_topic = egui::Frame::new()
                    .fill(egui::Color32::from_rgb(22, 28, 38))
                    .inner_margin(egui::Margin::symmetric(8, 2))
                    .corner_radius(egui::CornerRadius::same(10));
                tag_topic.show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(tag)
                            .size(TextSize::CAPTION)
                            .color(egui::Color32::from_rgb(160, 185, 220)),
                    );
                });
                ui.add_space(4.0);
            }
        } else {
            let tag_topic = egui::Frame::new()
                .fill(egui::Color32::from_rgb(22, 28, 38))
                .inner_margin(egui::Margin::symmetric(8, 2))
                .corner_radius(egui::CornerRadius::same(10));
            tag_topic.show(ui, |ui| {
                ui.label(
                    egui::RichText::new(subtitle)
                        .size(TextSize::CAPTION)
                        .color(egui::Color32::from_rgb(160, 185, 220)),
                );
            });
        }
    });

    ui.add_space(12.0);
    if current == 0 {
        ui.label(
            egui::RichText::new(
                "En esta parte aprenderás qué son las variables, cómo declararlas y cómo utilizarlas. Después verás qué ocurre cuando necesitas modificar un valor y cómo diferenciar varias formas de declarar valores. Avanzaremos paso a paso con ejemplos pequeños.",
            )
            .size(TextSize::BODY)
            .color(text_col)
            .line_height(Some(19.0)),
        );
    } else if current == 1 {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new("En Rust, una macro se reconoce por el signo")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
            codigo_inline_chip(ui, "!");
            ui.label(
                egui::RichText::new(". ")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
            codigo_inline_chip(ui, "println!");
            ui.label(
                egui::RichText::new("es una macro que muestra información en la terminal. Primero veremos cómo se usa y después por qué no es una función común.")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
        });
    } else if current == 2 {
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("Un").size(TextSize::BODY).color(text_col));
            codigo_inline_chip(ui, "Block");
            ui.label(egui::RichText::new("agrupa instrucciones entre llaves. Su").size(TextSize::BODY).color(text_col));
            codigo_inline_chip(ui, "Scope");
            ui.label(egui::RichText::new("indica en qué parte del programa una variable puede utilizarse y cuándo deja de estar disponible.").size(TextSize::BODY).color(text_col));
        });
    } else if current == 3 {
        ui.label(
            egui::RichText::new(
                "En esta parte aprenderás cómo el código puede realizar acciones y cómo también puede producir resultados. Primero veremos instrucciones sencillas y después fragmentos de código que calculan o devuelven un valor.",
            )
            .size(TextSize::BODY)
            .color(text_col)
            .line_height(Some(19.0)),
        );
    } else if current == 4 {
        ui.horizontal_wrapped(|ui| {
            codigo_inline_chip(ui, "Data Types");
            ui.label(egui::RichText::new("indican qué clase de valor puede guardar una variable y qué operaciones son válidas. Aquí veremos un ejemplo breve; la pestaña").size(TextSize::BODY).color(text_col));
            codigo_inline_chip(ui, "Data Types");
            ui.label(egui::RichText::new("contiene las tablas y la explicación completa de cada tipo.").size(TextSize::BODY).color(text_col));
        });
    } else if current == 5 {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new("En esta parte aprenderás a dejar")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
            codigo_inline_chip(ui, "Comments");
            ui.label(
                egui::RichText::new(
                    "útiles en el código y a convertir explicaciones de tus APIs en",
                )
                .size(TextSize::BODY)
                .color(text_col),
            );
            codigo_inline_chip(ui, "Doc Comments");
            ui.label(
                egui::RichText::new(
                    "consultables. Terminaremos generando documentación del proyecto.",
                )
                .size(TextSize::BODY)
                .color(text_col),
            );
        });
    } else if current == 6 {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new("Una")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
            codigo_inline_chip(ui, "Function");
            ui.label(
                egui::RichText::new("reúne instrucciones bajo un nombre. Avanzaremos desde una")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
            codigo_inline_chip(ui, "Function");
            ui.label(
                egui::RichText::new("sencilla hasta sus")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
            codigo_inline_chip(ui, "Parameters");
            ui.label(
                egui::RichText::new("y el valor que puede")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
            codigo_inline_chip(ui, "Return");
            ui.label(
                egui::RichText::new(".")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
        });
    } else if current == 7 {
        ui.label(
            egui::RichText::new(
                "Esta evaluación repasa los conceptos principales de la sesión. Lee cada pregunta, elige una respuesta y revisa el resultado antes de continuar.",
            )
            .size(TextSize::BODY)
            .color(text_col)
            .line_height(Some(19.0)),
        );
    } else {
        ui.label(
            egui::RichText::new(explanation)
                .size(TextSize::BODY)
                .color(text_col)
                .line_height(Some(19.0)),
        );
    }
    ui.add_space(14.0);

    if current == 0 {
        titulo_seccion(ui, "1. Declarar una variable con let", cyan);
        ui.indent("conceptos_variable_let", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Usa").size(TextSize::BODY).color(text_col));
                ui.add_space(4.0);
                codigo_inline_chip(ui, "let");
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(
                        "para crear una variable y darle un valor inicial. En Rust, su valor queda protegido por defecto, por lo que no puede cambiar por accidente. Más adelante veremos cómo permitir cambios de manera explícita.",
                    )
                        .size(TextSize::BODY)
                        .color(text_col),
                );
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(ui, "let x = 5;", &app.editor.syntax_set, &theme, "rs");
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "2. Cambiar un valor con let mut", cyan);
        ui.indent("conceptos_variable_mut", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Las variables son inmutables por defecto. Usa")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "let mut");
                ui.label(
                    egui::RichText::new("cuando necesites cambiar su valor.")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "let mut x = 5;\nx = 10;",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "3. Crear una nueva variable con Shadowing", cyan);
        ui.indent("conceptos_shadowing_nueva_declaracion", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Con Shadowing vuelves a escribir")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "let");
                ui.label(
                    egui::RichText::new(
                        "con el mismo nombre. La nueva variable oculta la anterior.",
                    )
                    .size(TextSize::BODY)
                    .color(text_col),
                );
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "let pasos = 1;\nlet pasos = pasos + 1;\nlet pasos = pasos + 1;",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "4. Shadowing y reasignación no son lo mismo", cyan);
        ui.indent("conceptos_shadowing_comparacion", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Shadowing crea otra variable usando")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "let");
                ui.label(
                    egui::RichText::new(".")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "let pasos = 1;\nlet pasos = pasos + 1;",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Para poder reasignar el valor, declara la variable con")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "let mut");
                ui.label(
                    egui::RichText::new(".")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "let mut pasos = 1;\npasos = pasos + 1;",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "5. Indicar que una variable no se utilizará", cyan);
        ui.indent("conceptos_variable_prefijo_guion_bajo", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Si una variable comienza con")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "_");
                ui.label(
                    egui::RichText::new(", Rust entiende que probablemente no utilizarás su valor y no muestra la advertencia correspondiente.")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "let _resultado = 10;",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(5.0);
            ui.label(
                egui::RichText::new("El nombre sigue siendo una variable; el prefijo indica tu intención de no utilizarla por ahora.")
                    .size(TextSize::SMALL)
                    .color(text_col),
            );
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "6. const: un valor fijo", cyan);
        ui.indent("conceptos_const_intro", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Una")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "const");
                ui.label(
                    egui::RichText::new(
                        "representa un valor que no cambia y debe conocerse durante el",
                    )
                    .size(TextSize::BODY)
                    .color(text_col),
                );
                codigo_inline_chip(ui, "Compile time");
                ui.label(
                    egui::RichText::new(
                        ". A diferencia de una variable común, siempre necesita un",
                    )
                    .size(TextSize::BODY)
                    .color(text_col),
                );
                codigo_inline_chip(ui, "Data Type");
                ui.label(
                    egui::RichText::new("explícito.")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "const MAX_INTENTOS: u32 = 3;",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "7. static: un valor global", cyan);
        ui.indent("conceptos_static_intro", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                codigo_inline_chip(ui, "static");
                ui.label(egui::RichText::new("declara un valor global que permanece disponible durante toda la ejecución del programa. Por ahora basta con reconocer su duración y su ubicación global.").size(TextSize::BODY).color(text_col));
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "static PUERTO_SERVICIO: u16 = 8080;",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "8. type: un alias legible", cyan);
        ui.indent("conceptos_type_intro", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                codigo_inline_chip(ui, "type");
                ui.label(egui::RichText::new("crea un nombre alternativo para un").size(TextSize::BODY).color(text_col));
                codigo_inline_chip(ui, "Data Type");
                ui.label(egui::RichText::new("existente. No crea un tipo nuevo; ayuda a expresar mejor la intención del código.").size(TextSize::BODY).color(text_col));
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "type Puntos = u32;\nlet total: Puntos = 100;",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "9. Comparar let, let mut, const y static", orange);
        ui.indent("conceptos_variables_comparacion", |ui| {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Todos pueden guardar valores, pero no significan lo mismo. La siguiente comparación resume su función.")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "let intentos = 3;\nlet mut contador = 0;\nconst MAX_INTENTOS: u32 = 3;\nstatic PUERTO_SERVICIO: u16 = 8080;",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(6.0);
            for (nombre, descripcion) in [
                ("let", "variable inmutable por defecto"),
                ("let mut", "variable que puede cambiar"),
                ("const", "valor fijo conocido en Compile time"),
                ("static", "valor global disponible durante la ejecución"),
            ] {
                ui.horizontal_wrapped(|ui| {
                    codigo_inline_chip(ui, nombre);
                    ui.label(
                        egui::RichText::new(descripcion)
                            .size(TextSize::SMALL)
                            .color(text_col),
                    );
                });
                ui.add_space(3.0);
            }
            ui.add_space(12.0);
        });
    } else if current == 1 {
        titulo_seccion(ui, "1. Declarative macros", cyan);
        ui.indent("conceptos_macros_definicion", |ui| {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "También se conocen como macros por reglas. Funcionan buscando patrones y sustituyéndolos por código antes de compilar.",
                )
                .size(TextSize::BODY)
                .color(text_col),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Se crean normalmente con")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                ui.add_space(4.0);
                codigo_inline_chip(ui, "macro_rules!");
                ui.label(egui::RichText::new(".").size(TextSize::BODY).color(text_col));
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "println!(\"Hola, Rust!\");",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.label(
                egui::RichText::new(
                    "println! es una macro declarativa de la biblioteca estándar. El signo ! indica que no llamamos a una función normal, sino a una macro.",
                )
                .size(TextSize::BODY)
                .color(text_col),
            );
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "println!(\"Hola\");\nprintln!(\"Resultado: {}\", 2 + 3);",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "2. Compiler Attributes (Lint Attributes)", cyan);
        ui.indent("conceptos_macros_compiler_attributes", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Los Compiler Attributes usan la sintaxis")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "#[...]");
                ui.label(
                    egui::RichText::new("para dar instrucciones al compilador y controlar algunas advertencias.")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
            });
            ui.add_space(6.0);
            for (atributo, descripcion) in [
                (
                    "#[allow(unused_variables)]",
                    "permite variables que todavía no se utilizan sin mostrar esa advertencia.",
                ),
                (
                    "#[allow(dead_code)]",
                    "permite código declarado que aún no se utiliza.",
                ),
                (
                    "#[allow(unused_imports)]",
                    "permite imports que todavía no se utilizan.",
                ),
            ] {
                ui.horizontal_wrapped(|ui| {
                    codigo_inline_chip(ui, atributo);
                    ui.label(
                        egui::RichText::new(descripcion)
                            .size(TextSize::SMALL)
                            .color(text_col),
                    );
                });
                ui.add_space(3.0);
            }
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("No son macros: son instrucciones integradas del compilador, aunque usan una sintaxis parecida.")
                    .size(TextSize::SMALL)
                    .color(text_col),
            );
            ui.add_space(12.0);
        });
    } else if current == 2 {
        titulo_seccion(ui, "1. Block: agrupar instrucciones", cyan);
        ui.indent("conceptos_blocks_definicion", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Un")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "Block");
                ui.label(
                    egui::RichText::new("es una zona de código delimitada por")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "{ }");
                ui.label(
                    egui::RichText::new(". Dentro puede contener variables e instrucciones.")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "{\n    let interior = 20;\n}",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "2. Scope: alcance de una variable", cyan);
        ui.indent("conceptos_scope_alcance", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Un").size(TextSize::BODY).color(text_col));
                codigo_inline_chip(ui, "Scope");
                ui.label(egui::RichText::new("indica dónde puede utilizarse una variable. Es una regla del lenguaje.").size(TextSize::BODY).color(text_col));
            });
            ui.add_space(7.0);
            codigo_resaltado_bloque(
                ui,
                "let exterior = 10;\n\n{\n    let interior = 20;\n\n    println!(\"{}\", exterior); // válido\n    println!(\"{}\", interior); // válido\n}\n\nprintln!(\"{}\", exterior); // válido\n// println!(\"{}\", interior); // error: está fuera de su Scope",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(
                    "El Block interior puede utilizar exterior porque fue creada afuera. En cambio, interior solo está disponible entre sus llaves; después del Block, su nombre queda fuera de su Scope.",
                )
                .size(TextSize::BODY)
                .color(text_col),
            );
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "3. RAII: limpiar al salir del Scope", cyan);
        ui.indent("conceptos_raii_scope", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                codigo_inline_chip(ui, "RAII");
                ui.label(egui::RichText::new("indica que un valor adquiere su recurso al crearse y Rust lo limpia automáticamente cuando sale de su").size(TextSize::BODY).color(text_col));
                codigo_inline_chip(ui, "Scope");
                ui.label(egui::RichText::new(". Más adelante relacionaremos esta regla con").size(TextSize::BODY).color(text_col));
                codigo_inline_chip(ui, "Ownership");
                ui.label(egui::RichText::new(".").size(TextSize::BODY).color(text_col));
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "{\n    let recurso = String::from(\"Hola\");\n} // Rust limpia el recurso al salir del Scope",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(12.0);
        });
    } else if current == 3 {
        titulo_seccion(ui, "Statement: una instrucción", cyan);
        ui.indent("conceptos_statements_definicion", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Un")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "Statement");
                ui.label(
                    egui::RichText::new(
                        "realiza una acción, como declarar una variable. Normalmente termina con",
                    )
                    .size(TextSize::BODY)
                    .color(text_col),
                );
                codigo_inline_chip(ui, ";");
                ui.label(
                    egui::RichText::new(".")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "let base = 6;\nlet doble = base * 2;",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "Expression: una expresión con valor", cyan);
        ui.indent("conceptos_expressions_definicion", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Una").size(TextSize::BODY).color(text_col));
                codigo_inline_chip(ui, "Expression");
                ui.label(egui::RichText::new("se evalúa y produce un valor. La última expresión de un bloque puede devolver ese resultado si no lleva").size(TextSize::BODY).color(text_col));
                codigo_inline_chip(ui, ";");
                ui.label(egui::RichText::new(".").size(TextSize::BODY).color(text_col));
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "let total = {\n    let base = 6;\n    base * 2\n};",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(12.0);
        });
    } else if current == 4 {
        titulo_seccion(ui, "1. Data Types: describir un valor", cyan);
        ui.indent("conceptos_data_types_intro", |ui| {
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "Una variable puede guardar distintos tipos de valores. La anotación de tipo ayuda a Rust a comprobar que el valor y las operaciones son correctos.",
                )
                .size(TextSize::BODY)
                .color(text_col),
            );
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "let edad: u32 = 26;\nlet temperatura: i32 = -5;",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(
                    "Para consultar todos los tipos, sus rangos y sus usos, abre la pestaña de referencia Data Types.",
                )
                .size(TextSize::SMALL)
                .color(egui::Color32::from_rgb(160, 180, 205)),
            );
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "2. Type annotation y Type inference", cyan);
        ui.indent("conceptos_data_types_formas", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Puedes indicar el").size(TextSize::BODY).color(text_col));
                codigo_inline_chip(ui, "Data Type");
                ui.label(egui::RichText::new("de forma explícita o dejar que Rust lo deduzca a partir del valor. Ambas formas pertenecen al lenguaje y el compilador comprueba que sean coherentes.").size(TextSize::BODY).color(text_col));
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "let edad: u32 = 26;",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(5.0);
            codigo_resaltado_bloque(
                ui,
                "let puntos = 100;",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(
                    "En el primer ejemplo el tipo está escrito; en el segundo, Rust lo infiere automáticamente.",
                )
                .size(TextSize::SMALL)
                .color(egui::Color32::from_rgb(160, 180, 205)),
            );
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "3. Consulta Data Types", orange);
        ui.indent("conceptos_data_types_referencia", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("La pestaña").size(TextSize::BODY).color(text_col));
                codigo_inline_chip(ui, "Data Types");
                ui.label(egui::RichText::new("contiene las tablas, rangos y ejemplos completos de cada tipo. Úsala como referencia mientras pruebas tus propios valores en el editor.").size(TextSize::BODY).color(text_col));
            });
            ui.add_space(10.0);
            if boton_abrir_data_types(ui, cyan) {
                *tab = TAB_DATA_TYPES;
                app.ui.mostrar_explorer_drawer = false;
                app.ui.codelab_drawer_tab = 0;
            }
            ui.add_space(14.0);
        });
    } else if current == 5 {
        titulo_seccion(ui, "1. Comments: dejar una nota", cyan);
        ui.indent("conceptos_comments", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Un").size(TextSize::BODY).color(text_col));
                codigo_inline_chip(ui, "Comment");
                ui.label(egui::RichText::new("ayuda a explicar una decisión o una parte del código para que otra persona pueda entenderla más fácilmente.").size(TextSize::BODY).color(text_col));
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "// Explica qué hace esta parte del código.",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "2. Doc Comments: documentar una API", cyan);
        ui.indent("conceptos_doc_comments", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(egui::RichText::new("Un").size(TextSize::BODY).color(text_col));
                codigo_inline_chip(ui, "Doc Comment");
                ui.label(egui::RichText::new("empieza con").size(TextSize::BODY).color(text_col));
                codigo_inline_chip(ui, "///");
                ui.label(egui::RichText::new("y se coloca justo encima del elemento que quieres documentar. Por ahora observa su forma; en la siguiente sesión lo aplicaremos a").size(TextSize::BODY).color(text_col));
                codigo_inline_chip(ui, "Functions");
                ui.label(egui::RichText::new(".").size(TextSize::BODY).color(text_col));
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "/// Describe el propósito de este elemento del proyecto.",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "3. cargo doc: generar documentación", orange);
        ui.indent("conceptos_cargo_doc", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Cargo recoge los")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "Doc Comments");
                ui.label(
                    egui::RichText::new(
                        "y genera una página HTML que puedes consultar en el navegador.",
                    )
                    .size(TextSize::BODY)
                    .color(text_col),
                );
            });
            ui.add_space(6.0);
            codigo_terminal_bloque(ui, "cargo doc --open");
            ui.add_space(12.0);
        });
    } else if current == 6 {
        titulo_seccion(ui, "1. Declarar una Function", cyan);
        ui.indent("conceptos_functions_declarar", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Usa")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "fn");
                ui.label(
                    egui::RichText::new("para declarar una")
                    .size(TextSize::BODY)
                    .color(text_col),
                );
                codigo_inline_chip(ui, "Function");
                ui.label(
                    egui::RichText::new(". Su nombre indica qué tarea realiza y sus llaves contienen las instrucciones.")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "fn saludar() {\n    println!(\"Hola, Rust!\");\n}",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "2. Ejecutar una Function", cyan);
        ui.indent("conceptos_functions_llamada", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Declarar una")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "Function");
                ui.label(
                    egui::RichText::new(
                        "no la ejecuta. Para utilizarla, escribe su nombre seguido de paréntesis.",
                    )
                    .size(TextSize::BODY)
                    .color(text_col),
                );
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(ui, "saludar();", &app.editor.syntax_set, &theme, "rs");
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "3. Recibir datos con Parameters", cyan);
        ui.indent("conceptos_functions_parameters", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Los")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "Parameters");
                ui.label(
                    egui::RichText::new("permiten que una")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "Function");
                ui.label(
                    egui::RichText::new("reciba valores. Cada")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "Parameter");
                ui.label(
                    egui::RichText::new("tiene un nombre y un")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "Data Type");
                ui.label(
                    egui::RichText::new(".")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "fn mostrar_edad(edad: u32) {\n    println!(\"Edad: {}\", edad);\n}",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(12.0);
        });

        titulo_seccion(ui, "4. Return value", cyan);
        ui.indent("conceptos_functions_return", |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Una")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "Function");
                ui.label(
                    egui::RichText::new(
                        "puede devolver un valor. Después de la flecha se escribe el",
                    )
                    .size(TextSize::BODY)
                    .color(text_col),
                );
                codigo_inline_chip(ui, "Data Type");
                ui.label(
                    egui::RichText::new("del resultado; la última")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "Expression");
                ui.label(
                    egui::RichText::new("del")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "Block");
                ui.label(
                    egui::RichText::new("se convierte en ese")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
                codigo_inline_chip(ui, "Return value");
                ui.label(
                    egui::RichText::new("cuando no termina en punto y coma.")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(
                ui,
                "fn sumar(a: i32, b: i32) -> i32 {\n    a + b\n}",
                &app.editor.syntax_set,
                &theme,
                "rs",
            );
            ui.add_space(12.0);
        });
    } else if current == 7 {
        titulo_seccion(ui, "Comprueba lo aprendido", orange);
        mostrar_preguntas_conceptos(ui, respuestas, orange, text_col);
    } else {
        titulo_seccion(ui, section_title, cyan);
        ui.indent(format!("conceptos_reto_{current}"), |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                punto_lista(ui, bullet_col);
                ui.label(
                    egui::RichText::new("Ejemplo para experimentar en el editor:")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
            });
            ui.add_space(6.0);
            codigo_resaltado_bloque(ui, code, &app.editor.syntax_set, &theme, "rs");
            ui.add_space(7.0);
            ui.horizontal_wrapped(|ui| {
                punto_lista(ui, bullet_col);
                ui.label(
                    egui::RichText::new("Concepto clave:")
                        .emphasis()
                        .size(TextSize::BODY)
                        .color(orange),
                );
                ui.label(
                    egui::RichText::new(subtitle)
                        .size(TextSize::BODY)
                        .color(text_col),
                );
            });
            ui.add_space(12.0);
        });
    }

    if current != 7 {
        titulo_seccion(ui, "Tu práctica", orange);
        ui.indent(format!("conceptos_tarea_{current}"), |ui| {
            ui.add_space(6.0);
            if current == 0 {
                for paso in [
                    "1. Declara una variable usando let.",
                    "2. Declara otra variable con let mut y reasigna su valor.",
                    "3. Declara nuevamente un nombre con let para practicar Shadowing.",
                    "4. Declara una const y escribe su Data Type.",
                    "5. Declara un static usando un entero.",
                    "6. Explica con tus palabras la diferencia entre let, let mut, const y static.",
                ] {
                    ui.label(egui::RichText::new(paso).size(TextSize::BODY).color(text_col));
                    ui.add_space(4.0);
                }
            } else {
                ui.label(egui::RichText::new(task).size(TextSize::BODY).color(text_col));
            }
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                punto_lista(ui, bullet_col);
                ui.label(
                    egui::RichText::new("Escribe o adapta el ejemplo en el editor central y ejecútalo cuando tengas un proyecto Cargo seleccionado.")
                        .size(TextSize::BODY)
                        .color(text_col),
                );
            });
            ui.add_space(10.0);
        });
    }
}

fn mostrar_preguntas_conceptos(
    ui: &mut egui::Ui,
    respuestas: &mut [Option<usize>; 15],
    orange: egui::Color32,
    text_col: egui::Color32,
) {
    let preguntas = [
        (
            "1. ¿Qué palabra declara una variable en Rust?",
            ["let", "var", "define"],
            0,
        ),
        (
            "2. ¿Qué permite let mut?",
            [
                "Cambiar el valor de una variable",
                "Crear una constante global",
                "Generar documentación",
            ],
            0,
        ),
        (
            "3. ¿Qué sucede con Shadowing?",
            [
                "Se crea una nueva variable con el mismo nombre",
                "Se borra todo el Block",
                "Se cambia el sistema operativo",
            ],
            0,
        ),
        (
            "4. ¿Qué describe mejor una const?",
            [
                "Un valor fijo conocido durante Compile time",
                "Un valor que cambia en cada llamada",
                "Una función sin Parameters",
            ],
            0,
        ),
        (
            "5. ¿Qué caracteriza a static?",
            [
                "Es un valor global disponible durante la ejecución",
                "Solo existe dentro de un Block",
                "Es una macro de impresión",
            ],
            0,
        ),
        (
            "6. ¿Para qué sirve type?",
            [
                "Para crear un alias legible de un Data Type",
                "Para ejecutar una Function",
                "Para cerrar un Scope",
            ],
            0,
        ),
        (
            "7. ¿Qué indica un Scope?",
            [
                "Dónde puede utilizarse una variable",
                "Cuánto pesa el ejecutable",
                "Qué versión de Cargo está instalada",
            ],
            0,
        ),
        (
            "8. ¿Qué explica RAII?",
            [
                "Los recursos se limpian al salir de su Scope",
                "Las macros se ejecutan después del programa",
                "Los Data Types no necesitan comprobación",
            ],
            0,
        ),
        (
            "9. ¿Qué indica el signo ! en println!?",
            [
                "Que se está invocando una macro",
                "Que la línea es un Comment",
                "Que la variable es mutable",
            ],
            0,
        ),
        (
            "10. ¿Qué hace un Statement?",
            [
                "Realiza una acción",
                "Siempre devuelve un String",
                "Solo documenta una API",
            ],
            0,
        ),
        (
            "11. ¿Qué produce una Expression?",
            [
                "Un valor que puede utilizarse",
                "Un archivo Cargo.lock",
                "Un nuevo toolchain",
            ],
            0,
        ),
        (
            "12. ¿Qué es una Type annotation?",
            [
                "Escribir explícitamente el Data Type de un valor",
                "Cambiar el nombre de una Function",
                "Añadir un Comment al final de una línea",
            ],
            0,
        ),
        (
            "13. ¿Qué símbolo inicia un Comment de una línea?",
            ["//", "///", "##"],
            0,
        ),
        (
            "14. ¿Qué permite cargo doc?",
            [
                "Generar documentación HTML desde los Doc Comments",
                "Cambiar una variable a mutable",
                "Crear un Block automáticamente",
            ],
            0,
        ),
        (
            "15. ¿Qué palabra declara una Function?",
            ["fn", "func", "method"],
            0,
        ),
    ];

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
                egui::Color32::from_rgba_unmultiplied(255, 160, 50, 32)
            } else if hovered {
                egui::Color32::from_rgba_unmultiplied(255, 160, 50, 18)
            } else {
                egui::Color32::from_rgb(15, 20, 30)
            };
            let opcion_stroke = if seleccionada {
                orange
            } else if hovered {
                egui::Color32::from_rgba_unmultiplied(255, 180, 80, 150)
            } else {
                egui::Color32::from_rgb(35, 48, 70)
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

    titulo_seccion(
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
            "¡Excelente! Has respondido correctamente las 15 preguntas.".to_owned()
        } else {
            format!("Respuestas correctas: {correctas}/15 · Respondidas: {respondidas}/15")
        })
        .size(TextSize::BODY)
        .color(if completada { orange } else { text_col }),
    );
}

fn boton_abrir_data_types(ui: &mut egui::Ui, cyan: egui::Color32) -> bool {
    let (button_rect, response) =
        ui.allocate_exact_size(egui::vec2(190.0, 30.0), egui::Sense::click());
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();

    if hovered || pressed {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let button_fill = if pressed {
        egui::Color32::from_rgb(24, 67, 88)
    } else if hovered {
        egui::Color32::from_rgb(27, 82, 108)
    } else {
        egui::Color32::from_rgb(20, 58, 78)
    };
    let button_stroke = if hovered || pressed {
        cyan
    } else {
        egui::Color32::from_rgb(55, 125, 155)
    };
    let text_color = if hovered || pressed {
        egui::Color32::WHITE
    } else {
        egui::Color32::from_rgb(220, 235, 245)
    };

    ui.painter().rect(
        button_rect,
        egui::CornerRadius::same(5),
        button_fill,
        egui::Stroke::new(1.0, button_stroke),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        button_rect.center(),
        egui::Align2::CENTER_CENTER,
        "Abrir pestaña Data Types",
        egui::FontId::proportional(TextSize::SMALL),
        text_color,
    );

    response.clicked()
}

fn retos_conceptos() -> [(&'static str, &'static str, &'static str, &'static str); 8] {
    [
        (
            "Variables paso a paso",
            "Variables",
            "Primero declararás variables con let, después aprenderás a cambiar sus valores con let mut y al final conocerás el Shadowing.",
            "let x = 5;",
        ),
        (
            "Macros",
            "Declarative macros y Compiler Attributes",
            "Una Declarative Macro puede adaptar o generar código antes de compilar. También conocerás los Compiler Attributes, como #[allow(...)], que controlan advertencias del compilador.",
            "println!(\"Hola, Rust!\");",
        ),
        (
            "Blocks & Scope",
            "Block y Scope",
            "Un Block agrupa instrucciones entre llaves. Su Scope indica dónde existen sus variables y pueden utilizarse: desde su declaración hasta la llave de cierre. Los bloques interiores pueden leer variables creadas en bloques exteriores.",
            "let exterior = 10;\n{\n    let interior = 20;\n    let resultado = exterior + interior;\n}\n",
        ),
        (
            "Statements & Expressions",
            "Statement y Expression",
            "Un Statement ejecuta una acción, mientras una Expression se evalúa y produce un valor. La última expresión de un bloque puede convertirse en su resultado si no termina en punto y coma.",
            "let base = 6;\nlet total = {\n    base * 2\n};",
        ),
        (
            "Data Types",
            "Data Types",
            "Los Data Types indican qué clase de valor puede guardar una variable. Consulta la pestaña Data Types para revisar todos los tipos con detalle.",
            "let edad: u32 = 26;",
        ),
        (
            "Comments & Docs",
            "Comments, Doc Comments y cargo doc",
            "Los comentarios normales ayudan a leer el código. Los Doc Comments describen APIs y Cargo puede convertirlos en documentación HTML con Markdown.",
            "// Nota interna\n/// Describe el propósito de este elemento del proyecto.",
        ),
        (
            "Functions",
            "fn, Parameters y Return value",
            "Una Function reúne instrucciones bajo un nombre. Puede recibir Parameters y devolver un Return value para que otra parte del programa utilice el resultado.",
            "fn sumar(a: i32, b: i32) -> i32 {\n    a + b\n}",
        ),
        (
            "Questions",
            "15 Questions",
            "La evaluación repasa los conceptos principales de la sesión y se completa cuando respondes correctamente todas las preguntas.",
            "",
        ),
    ]
}
