use crate::app::AppContext;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use crate::ui::text::{codigo_resaltado_bloque, punto_lista};
use crate::ui::{
    Colors, EducationalTable, Typography, card, cell_centered, cell_centered_horizontal,
    centered_grid, inline_code_chip_color, inline_highlighted_code, section_heading, session_title,
    table_code_snippet, texto_con_chips_inline,
};
use eframe::egui;

fn codigo_rust_tabla(ui: &mut egui::Ui, codigo: &str, app: &AppContext) {
    table_code_snippet(
        ui,
        codigo,
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
}

fn mostrar_tabla_metodos(
    ui: &mut egui::Ui,
    app: &AppContext,
    id: &str,
    titulo: &str,
    introduccion: &str,
    filas: &[(&str, &str, &str, &str)],
) {
    ui.add_space(18.0);
    section_heading(ui, titulo);
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(introduccion)
            .font(Typography::body())
            .color(Colors::text())
            .line_height(Some(20.0)),
    );
    ui.add_space(8.0);

    EducationalTable::new(
        id,
        &["Método / operación", "Ejemplo", "Resultado", "Qué hace"],
    )
    .min_col_width(90.0)
    .spacing(18.0, 6.0)
    .show(ui, |body| {
        for (metodo, descripcion, ejemplo, resultado) in filas {
            body.row(|ui| {
                cell_centered(ui, |ui| {
                    inline_code_chip_color(ui, metodo, Colors::accent())
                });
                codigo_rust_tabla(ui, ejemplo, app);
                cell_centered(ui, |ui| {
                    inline_code_chip_color(ui, resultado, Colors::text())
                });
                texto_con_chips_inline(ui, descripcion, Colors::text(), Colors::accent_alt());
            });
        }
    });
}

fn mostrar_tabla_logica(
    ui: &mut egui::Ui,
    app: &AppContext,
    id: &str,
    titulo: &str,
    introduccion: &str,
    filas: &[(&str, &str, &str, &str, &str)],
) {
    ui.add_space(18.0);
    section_heading(ui, titulo);
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(introduccion)
            .font(Typography::body())
            .color(Colors::text())
            .line_height(Some(20.0)),
    );
    ui.add_space(8.0);

    EducationalTable::new(
        id,
        &["Operación", "Compuerta", "Ejemplo", "Resultado", "Qué hace"],
    )
    .min_col_width(90.0)
    .spacing(18.0, 6.0)
    .show(ui, |body| {
        for (operacion, compuerta, descripcion, ejemplo, resultado) in filas {
            body.row(|ui| {
                cell_centered(ui, |ui| {
                    inline_code_chip_color(ui, operacion, Colors::accent_alt())
                });
                cell_centered(ui, |ui| {
                    inline_code_chip_color(ui, compuerta, Colors::accent())
                });
                codigo_rust_tabla(ui, ejemplo, app);
                cell_centered(ui, |ui| {
                    inline_code_chip_color(ui, resultado, Colors::text())
                });
                texto_con_chips_inline(ui, descripcion, Colors::text(), Colors::accent_alt());
            });
        }
    });
}

fn mostrar_tabla_constantes(
    ui: &mut egui::Ui,
    app: &AppContext,
    id: &str,
    titulo: &str,
    introduccion: &str,
    filas: &[(&str, &str, &str, &str)],
) {
    ui.add_space(18.0);
    section_heading(ui, titulo);
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(introduccion)
            .font(Typography::body())
            .color(Colors::text())
            .line_height(Some(20.0)),
    );
    ui.add_space(8.0);

    EducationalTable::new(id, &["Constante", "Ejemplo", "Valor", "Qué representa"])
        .min_col_width(100.0)
        .spacing(18.0, 6.0)
        .show(ui, |body| {
            for (constante, descripcion, ejemplo, valor) in filas {
                body.row(|ui| {
                    cell_centered(ui, |ui| {
                        inline_code_chip_color(ui, constante, Colors::accent())
                    });
                    codigo_rust_tabla(ui, ejemplo, app);
                    cell_centered(ui, |ui| inline_code_chip_color(ui, valor, Colors::text()));
                    texto_con_chips_inline(ui, descripcion, Colors::text(), Colors::accent_alt());
                });
            }
        });
}

pub fn mostrar_categoria_enteros_interactiva(ui: &mut egui::Ui, app: &mut AppContext) {
    mostrar_enteros_interactivo(ui, app, true);
}

pub(crate) fn mostrar_enteros_interactivo(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    mostrar_encabezado: bool,
) {
    let syntax_theme = &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()];

    if mostrar_encabezado {
        session_title(ui, "Tipos Primitivos: Enteros");
        ui.add_space(8.0);
    }
    ui.label(
        egui::RichText::new(
            "Un entero es un tipo de dato primitivo que representa números exactos sin fracciones ni parte decimal.",
        )
        .font(Typography::body())
        .color(Colors::text())
        .line_height(Some(20.0)),
    );
    ui.add_space(8.0);

    ui.horizontal_wrapped(|ui| {
        punto_lista(ui, Colors::accent());
        inline_code_chip_color(ui, "i", Colors::accent());
        ui.label(
            egui::RichText::new(":")
                .emphasis()
                .size(TextSize::BODY)
                .color(Colors::accent()),
        );
        ui.label(
            egui::RichText::new(
                "Representa un entero con signo que admite valores negativos, cero y positivos.",
            )
            .font(Typography::body())
            .color(Colors::text()),
        );
    });
    ui.add_space(3.0);

    ui.horizontal_wrapped(|ui| {
        punto_lista(ui, Colors::accent_alt());
        inline_code_chip_color(ui, "u", Colors::accent_alt());
        ui.label(
            egui::RichText::new(":")
                .emphasis()
                .size(TextSize::BODY)
                .color(Colors::accent_alt()),
        );
        ui.label(
            egui::RichText::new(
                "Representa un entero sin signo que solo admite el cero y valores positivos.",
            )
            .font(Typography::body())
            .color(Colors::text()),
        );
    });
    ui.add_space(14.0);

    // 2 Tablas lado a lado: Enteros i a la izquierda, Enteros u a la derecha
    crate::ui::columns(ui, 2, |columns| {
        // --- COLUMNA 1 (IZQUIERDA): ENTEROS i ---
        columns[0].vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Enteros con signo")
                        .font(Typography::card_title())
                        .emphasis()
                        .color(Colors::accent()),
                );
                inline_code_chip_color(ui, "i", Colors::accent());
            });
            ui.add_space(6.0);

            card(ui, |ui| {
                centered_grid(ui, "grid_enteros_con_signo_layout", |ui| {
                    egui::Grid::new("grid_enteros_con_signo")
                        .striped(true)
                        .spacing([14.0, 9.0])
                        .show(ui, |ui| {
                            for encabezado in ["Tipo", "Bits", "Rango Mínimo .. Máximo"] {
                                cell_centered(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(encabezado)
                                            .emphasis()
                                            .size(TextSize::SMALL)
                                            .color(Colors::text_strong()),
                                    );
                                });
                            }
                            ui.end_row();

                            let datos_con_signo = [
                                ("i8", "8", "-128 .. 127"),
                                ("i16", "16", "-32,768 .. 32,767"),
                                ("i32", "32", "-2,147,483,648 .. 2,147,483,647 (default)"),
                                ("i64", "64", "-9.22×10¹⁸ .. 9.22×10¹⁸"),
                                ("i128", "128", "-1.70×10³⁸ .. 1.70×10³⁸"),
                                ("isize", "32/64", "Depende de la CPU (punteros)"),
                            ];

                            for (tipo, bits, rango) in datos_con_signo {
                                cell_centered(ui, |ui| {
                                    inline_code_chip_color(ui, tipo, Colors::accent())
                                });
                                cell_centered(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(bits)
                                            .monospace()
                                            .size(TextSize::SMALL)
                                            .color(Colors::text_muted()),
                                    );
                                });
                                codigo_rust_tabla(ui, rango, app);
                                ui.end_row();
                            }
                        })
                });
            });
        });

        // --- COLUMNA 2 (DERECHA): ENTEROS u ---
        columns[1].vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Enteros sin signo")
                        .font(Typography::card_title())
                        .emphasis()
                        .color(Colors::accent_alt()),
                );
                inline_code_chip_color(ui, "u", Colors::accent_alt());
            });
            ui.add_space(6.0);

            card(ui, |ui| {
                centered_grid(ui, "grid_enteros_sin_signo_layout", |ui| {
                    egui::Grid::new("grid_enteros_sin_signo")
                        .striped(true)
                        .spacing([14.0, 9.0])
                        .show(ui, |ui| {
                            for encabezado in ["Tipo", "Bits", "Rango Mínimo .. Máximo"] {
                                cell_centered(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(encabezado)
                                            .emphasis()
                                            .size(TextSize::SMALL)
                                            .color(Colors::text_strong()),
                                    );
                                });
                            }
                            ui.end_row();

                            let datos_sin_signo = [
                                ("u8", "8", "0 .. 255 (bytes, ASCII)"),
                                ("u16", "16", "0 .. 65,535"),
                                ("u32", "32", "0 .. 4,294,967,295"),
                                ("u64", "64", "0 .. 1.84×10¹⁹"),
                                ("u128", "128", "0 .. 3.40×10³⁸"),
                                ("usize", "32/64", "0 .. Max memoria CPU (índices)"),
                            ];

                            for (tipo, bits, rango) in datos_sin_signo {
                                cell_centered(ui, |ui| {
                                    inline_code_chip_color(ui, tipo, Colors::accent_alt())
                                });
                                cell_centered(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(bits)
                                            .monospace()
                                            .size(TextSize::SMALL)
                                            .color(Colors::text_muted()),
                                    );
                                });
                                codigo_rust_tabla(ui, rango, app);
                                ui.end_row();
                            }
                        })
                });
            });
        });
    });

    ui.add_space(10.0);

    card(ui, |ui| {
        ui.label(
            egui::RichText::new("Nota: Inferencia de Tipo por Defecto")
                .font(Typography::card_title())
                .emphasis()
                .color(Colors::accent()),
        );
        ui.add_space(5.0);

        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new("En Rust, cuando escribes un número entero literal sin especificar su tipo como en")
                    .font(Typography::body())
                    .color(Colors::text()),
            );
            inline_highlighted_code(ui, "let x = 5;", &app.editor.syntax_set, syntax_theme, "rs");
            ui.label(
                egui::RichText::new(", el compilador lo infiere automáticamente como")
                    .font(Typography::body())
                    .color(Colors::text()),
            );
            inline_highlighted_code(ui, "i32", &app.editor.syntax_set, syntax_theme, "rs");
            ui.label(
                egui::RichText::new("por defecto (equivalente a")
                    .font(Typography::body())
                    .color(Colors::text()),
            );
            inline_highlighted_code(
                ui,
                "let x: i32 = 5;",
                &app.editor.syntax_set,
                syntax_theme,
                "rs",
            );
            ui.label(
                egui::RichText::new("), por ser el tipo más eficiente y equilibrado en la mayoría de procesadores modernos.")
                    .font(Typography::body())
                    .color(Colors::text()),
            );
        });
    });

    ui.add_space(18.0);
    section_heading(ui, "Formas de Definir y Escribir Enteros");
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(
            "Rust ofrece gran flexibilidad sintáctica para declarar enteros mediante anotaciones de tipo, sufijos literales, separadores visuales y diferentes bases numéricas:",
        )
        .font(Typography::body())
        .color(Colors::text())
        .line_height(Some(20.0)),
    );
    ui.add_space(8.0);

    EducationalTable::new(
        "grid_formas_definir_enteros",
        &[
            "Forma de Definición",
            "Ejemplo de Código",
            "Tipo / Valor",
            "Descripción",
        ],
    )
    .min_col_width(110.0)
    .spacing(18.0, 6.0)
    .show(ui, |body| {
        let formas_enteros: [(&str, Option<&str>, &str, &str, &str); 7] = [
            (
                "Tipo explícito",
                None,
                "let x: u32 = 1000;",
                "u32 (1000)",
                "Anotación de tipo tradicional después del nombre.",
            ),
            (
                "Sufijo de tipo",
                None,
                "let x = 1000u32;",
                "u32 (1000)",
                "El tipo se añade directamente al final del número como `57u8` o `100i64`.",
            ),
            (
                "Separador visual",
                Some("_"),
                "let x = 1_000_000;",
                "i32 (1000000)",
                "Los guiones bajos mejoran la legibilidad sin alterar el valor numérico.",
            ),
            (
                "Hexadecimal",
                Some("0x"),
                "let x = 0xff;",
                "i32 (255)",
                "Base 16, ideal para representar direcciones, colores o máscaras de bytes.",
            ),
            (
                "Octal",
                Some("0o"),
                "let x = 0o77;",
                "i32 (63)",
                "Base 8, común en configuración de permisos de archivos Unix.",
            ),
            (
                "Binario",
                Some("0b"),
                "let x = 0b1111_0000;",
                "i32 (240)",
                "Base 2, esencial para operaciones a nivel de bits (bitwise flags).",
            ),
            (
                "Literal de Byte",
                Some("b'...'"),
                "let x = b'A';",
                "u8 (65)",
                "Representa el valor numérico ASCII de un caracter como byte `u8`.",
            ),
        ];

        for (forma, chip_tag, ej_codigo, valor, desc) in formas_enteros {
            body.row(|ui| {
                if let Some(tag) = chip_tag {
                    cell_centered_horizontal(ui, |ui| {
                        ui.label(
                            egui::RichText::new(forma)
                                .emphasis()
                                .size(TextSize::SMALL)
                                .color(Colors::accent()),
                        );
                        inline_code_chip_color(ui, tag, Colors::accent());
                    });
                } else {
                    cell_centered(ui, |ui| {
                        ui.label(
                            egui::RichText::new(forma)
                                .emphasis()
                                .size(TextSize::SMALL)
                                .color(Colors::accent()),
                        );
                    });
                }
                codigo_rust_tabla(ui, ej_codigo, app);
                codigo_rust_tabla(ui, valor, app);
                texto_con_chips_inline(ui, desc, Colors::text(), Colors::accent_alt());
            });
        }
    });

    ui.add_space(18.0);
    section_heading(ui, "Operaciones Aritméticas Básicas");
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(
            "Rust proporciona los operadores aritméticos estándar para realizar cálculos entre números enteros:",
        )
        .font(Typography::body())
        .color(Colors::text())
        .line_height(Some(20.0)),
    );
    ui.add_space(8.0);

    EducationalTable::new(
        "grid_aritmetica_enteros",
        &[
            "Operación",
            "Operador",
            "Ejemplo de Código",
            "Resultado",
            "Descripción",
        ],
    )
    .min_col_width(90.0)
    .spacing(18.0, 6.0)
    .show(ui, |body| {
        let operaciones = [
            (
                "Suma",
                "+",
                "let x = 10 + 5;",
                "15",
                "Suma aritmética de ambos operandos.",
            ),
            (
                "Resta",
                "-",
                "let x = 20 - 7;",
                "13",
                "Resta o diferencia entre dos valores.",
            ),
            (
                "Multiplicación",
                "*",
                "let x = 6 * 7;",
                "42",
                "Producto aritmético de los factores.",
            ),
            (
                "División entera",
                "/",
                "let x = 14 / 4;",
                "3",
                "Trunca hacia cero; descarta cualquier parte decimal.",
            ),
            (
                "Módulo / Resto",
                "%",
                "let x = 14 % 4;",
                "2",
                "Obtiene el resto o residuo de la división entera.",
            ),
            (
                "Negación unaria",
                "-",
                "let x = -10i32;",
                "-10",
                "Invierte el signo (solo en tipos con signo `i8` a `i128`).",
            ),
        ];

        for (op, simbolo, ej, res, desc) in operaciones {
            body.row(|ui| {
                cell_centered(ui, |ui| {
                    ui.label(
                        egui::RichText::new(op)
                            .emphasis()
                            .size(TextSize::SMALL)
                            .color(Colors::accent()),
                    );
                });
                cell_centered(ui, |ui| {
                    inline_code_chip_color(ui, simbolo, Colors::accent())
                });
                codigo_rust_tabla(ui, ej, app);
                cell_centered(ui, |ui| inline_code_chip_color(ui, res, Colors::text()));
                texto_con_chips_inline(ui, desc, Colors::text(), Colors::accent_alt());
            });
        }
    });

    ui.add_space(18.0);
    section_heading(ui, "Métodos Útiles de los Enteros");
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(
            "Además de almacenar números, los tipos enteros ofrecen métodos para realizar cálculos, comparaciones, operaciones a nivel de bits y conversiones de bytes:",
        )
        .font(Typography::body())
        .color(Colors::text())
        .line_height(Some(20.0)),
    );
    ui.add_space(8.0);

    EducationalTable::new(
        "grid_metodos_enteros",
        &["Categoría", "Método", "Ejemplo", "Resultado", "Qué hace"],
    )
    .min_col_width(100.0)
    .spacing(18.0, 6.0)
    .show(ui, |body| {
        let metodos: [(&str, &str, &str, &str, &str); 15] = [
            (
                "Matemáticas",
                "pow",
                "Calcula una potencia con un exponente entero.",
                "3u32.pow(4)",
                "81",
            ),
            (
                "Matemáticas",
                "abs",
                "Obtiene el valor absoluto de un entero con signo.",
                "(-8i32).abs()",
                "8",
            ),
            (
                "Matemáticas",
                "signum",
                "Devuelve `-1`, `0` o `1` según el signo del entero.",
                "(-8i32).signum()",
                "-1",
            ),
            (
                "Matemáticas",
                "min / max",
                "Devuelve el menor o el mayor entre dos valores.",
                "10u8.max(20)",
                "20",
            ),
            (
                "Matemáticas",
                "clamp",
                "Limita un valor dentro de un mínimo y un máximo.",
                "50u8.clamp(0, 10)",
                "10",
            ),
            (
                "Matemáticas",
                "div_euclid",
                "Realiza una división euclidiana, útil con negativos.",
                "(-7i32).div_euclid(3)",
                "-3",
            ),
            (
                "Matemáticas",
                "rem_euclid",
                "Obtiene el resto euclidiano no negativo.",
                "(-7i32).rem_euclid(3)",
                "2",
            ),
            (
                "Matemáticas",
                "is_power_of_two",
                "Indica si el entero es una potencia de dos.",
                "16u32.is_power_of_two()",
                "true",
            ),
            (
                "Matemáticas",
                "next_power_of_two",
                "Obtiene la siguiente potencia de dos igual o mayor.",
                "10u32.next_power_of_two()",
                "16",
            ),
            (
                "Matemáticas",
                "ilog2 / ilog10",
                "Calcula el logaritmo entero en base 2 o 10.",
                "100u32.ilog10()",
                "2",
            ),
            (
                "Comparaciones",
                "is_positive",
                "Indica si el entero es estrictamente positivo.",
                "8i32.is_positive()",
                "true",
            ),
            (
                "Comparaciones",
                "is_negative",
                "Indica si el entero es estrictamente negativo.",
                "(-8i32).is_negative()",
                "true",
            ),
            (
                "Bits",
                "count_ones",
                "Cuenta cuántos bits están en 1.",
                "0b1011u8.count_ones()",
                "3",
            ),
            (
                "Bits",
                "leading_zeros",
                "Cuenta los ceros al comienzo de la representación binaria.",
                "8u8.leading_zeros()",
                "5",
            ),
            (
                "Bytes",
                "to_le_bytes",
                "Convierte el entero en bytes little-endian.",
                "0x1234u16.to_le_bytes()",
                "[0x34, 0x12]",
            ),
        ];

        for (categoria, metodo, descripcion, ejemplo, resultado) in metodos {
            body.row(|ui| {
                cell_centered(ui, |ui| {
                    ui.label(
                        egui::RichText::new(categoria)
                            .size(TextSize::SMALL)
                            .color(Colors::text_muted()),
                    );
                });
                cell_centered(ui, |ui| {
                    inline_code_chip_color(ui, metodo, Colors::accent())
                });
                codigo_rust_tabla(ui, ejemplo, app);
                cell_centered(ui, |ui| {
                    inline_code_chip_color(ui, resultado, Colors::text())
                });
                texto_con_chips_inline(ui, descripcion, Colors::text(), Colors::accent_alt());
            });
        }
    });

    mostrar_tabla_constantes(
        ui,
        app,
        "grid_constantes_enteros",
        "Constantes Asociadas a los Enteros",
        "Cada tipo entero conoce sus propios límites y características:",
        &[
            (
                "MIN",
                "El valor mínimo que puede representar el tipo.",
                "i8::MIN",
                "-128",
            ),
            (
                "MAX",
                "El valor máximo que puede representar el tipo.",
                "u8::MAX",
                "255",
            ),
            (
                "BITS",
                "Cantidad de bits utilizados por el tipo.",
                "u32::BITS",
                "32",
            ),
        ],
    );
}

pub fn mostrar_categoria_flotantes(ui: &mut egui::Ui, app: &AppContext) {
    let syntax_theme = &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()];

    session_title(ui, "Tipos Primitivos: Decimales (Flotantes)");
    ui.add_space(8.0);
    ui.label(
        egui::RichText::new(
            "Los tipos de coma flotante representan números reales con parte decimal bajo el estándar IEEE-754.",
        )
        .font(Typography::body())
        .color(Colors::text())
        .line_height(Some(20.0)),
    );
    ui.add_space(8.0);

    ui.horizontal_wrapped(|ui| {
        punto_lista(ui, Colors::accent());
        inline_code_chip_color(ui, "f32", Colors::accent());
        ui.label(
            egui::RichText::new(":")
                .emphasis()
                .size(TextSize::BODY)
                .color(Colors::accent()),
        );
        ui.label(
            egui::RichText::new(
                "Ideal para gráficos 3D, simulaciones físicas y ahorro de memoria.",
            )
            .font(Typography::body())
            .color(Colors::text()),
        );
    });
    ui.add_space(3.0);

    ui.horizontal_wrapped(|ui| {
        punto_lista(ui, Colors::accent_alt());
        inline_code_chip_color(ui, "f64", Colors::accent_alt());
        ui.label(
            egui::RichText::new(":")
                .emphasis()
                .size(TextSize::BODY)
                .color(Colors::accent_alt()),
        );
        ui.label(
            egui::RichText::new(
                "Tipo por defecto en Rust para decimales. Alta precisión matemática.",
            )
            .font(Typography::body())
            .color(Colors::text()),
        );
    });
    ui.add_space(14.0);

    EducationalTable::new(
        "grid_tipos_flotantes",
        &["Tipo", "Precisión", "Tamaño", "Ejemplo de Código"],
    )
    .min_col_width(90.0)
    .spacing(18.0, 6.0)
    .show(ui, |body| {
        let datos_flotantes = [
            (
                "f32",
                "Simple (~6-9 dígitos)",
                "32 bits (4 bytes)",
                "let pi: f32 = 3.14159;",
            ),
            (
                "f64",
                "Doble (~15-17 dígitos)",
                "64 bits (8 bytes)",
                "let pi: f64 = 3.141592653589793;",
            ),
        ];

        for (tipo, precision, tamano, ej) in datos_flotantes {
            body.row(|ui| {
                let col = if tipo == "f32" {
                    Colors::accent()
                } else {
                    Colors::accent_alt()
                };
                cell_centered(ui, |ui| inline_code_chip_color(ui, tipo, col));
                cell_centered(ui, |ui| {
                    ui.label(
                        egui::RichText::new(precision)
                            .size(TextSize::SMALL)
                            .color(Colors::text_muted()),
                    );
                });
                cell_centered(ui, |ui| {
                    ui.label(
                        egui::RichText::new(tamano)
                            .monospace()
                            .size(TextSize::SMALL)
                            .color(Colors::text_muted()),
                    );
                });
                codigo_rust_tabla(ui, ej, app);
            });
        }
    });

    ui.add_space(10.0);

    card(ui, |ui| {
        ui.label(
            egui::RichText::new("Nota: Inferencia de f64 por Defecto")
                .font(Typography::card_title())
                .emphasis()
                .color(Colors::accent()),
        );
        ui.add_space(5.0);

        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new("En Rust, cuando escribes un número decimal literal sin especificar su tipo como en")
                    .font(Typography::body())
                    .color(Colors::text()),
            );
            inline_highlighted_code(
                ui,
                "let x = 3.14;",
                &app.editor.syntax_set,
                syntax_theme,
                "rs",
            );
        });
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new(", el compilador lo infiere automáticamente como")
                    .font(Typography::body())
                    .color(Colors::text()),
            );
            inline_highlighted_code(ui, "f64", &app.editor.syntax_set, syntax_theme, "rs");
            ui.label(
                egui::RichText::new("por defecto (equivalente a")
                    .font(Typography::body())
                    .color(Colors::text()),
            );
        });
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            inline_highlighted_code(
                ui,
                "let x: f64 = 3.14;",
                &app.editor.syntax_set,
                syntax_theme,
                "rs",
            );
            ui.label(
                egui::RichText::new(
                    "), ya que en CPUs modernas ofrece mayor precisión con un rendimiento prácticamente idéntico a",
                )
                .font(Typography::body())
                .color(Colors::text()),
            );
            inline_highlighted_code(ui, "f32", &app.editor.syntax_set, syntax_theme, "rs");
            ui.label(
                egui::RichText::new(".")
                    .font(Typography::body())
                    .color(Colors::text()),
            );
        });
    });

    ui.add_space(18.0);
    section_heading(ui, "Formas de Definir y Escribir Decimales");
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(
            "Rust permite definir flotantes mediante anotaciones de tipo, sufijos literales, separadores visuales y notación científica:",
        )
        .font(Typography::body())
        .color(Colors::text())
        .line_height(Some(20.0)),
    );
    ui.add_space(8.0);

    EducationalTable::new(
        "grid_formas_definir_flotantes",
        &[
            "Forma de Definición",
            "Ejemplo de Código",
            "Tipo / Valor",
            "Descripción",
        ],
    )
    .min_col_width(110.0)
    .spacing(18.0, 6.0)
    .show(ui, |body| {
        let formas_flotantes: [(&str, Option<&str>, &str, &str, &str); 5] = [
            (
                "Tipo explícito",
                None,
                "let x: f64 = 3.1415;",
                "f64 (3.1415)",
                "Anotación de tipo tradicional después del nombre.",
            ),
            (
                "Sufijo de tipo",
                None,
                "let x = 3.14f32;",
                "f32 (3.14)",
                "El tipo se añade directamente al final del número como `f32` o `f64`.",
            ),
            (
                "Separador visual",
                Some("_"),
                "let x = 1_000.500_25;",
                "f64 (1000.50025)",
                "Los guiones bajos mejoran la legibilidad sin alterar el valor numérico.",
            ),
            (
                "Notación científica",
                Some("e / E"),
                "let x = 2.5e3;",
                "f64 (2500.0)",
                "Exponente en base 10 (`2.5 * 10³`). También admite exponentes negativos como `1e-4`.",
            ),
            (
                "Punto flotante implícito",
                Some("."),
                "let x = 5.0;",
                "f64 (5.0)",
                "El punto decimal indica al compilador que se trata de un número flotante.",
            ),
        ];

        for (forma, chip_tag, ej_codigo, valor, desc) in formas_flotantes {
            body.row(|ui| {
                if let Some(tag) = chip_tag {
                    cell_centered_horizontal(ui, |ui| {
                        ui.label(
                            egui::RichText::new(forma)
                                .emphasis()
                                .size(TextSize::SMALL)
                                .color(Colors::accent()),
                        );
                        inline_code_chip_color(ui, tag, Colors::accent());
                    });
                } else {
                    cell_centered(ui, |ui| {
                        ui.label(
                            egui::RichText::new(forma)
                                .emphasis()
                                .size(TextSize::SMALL)
                                .color(Colors::accent()),
                        );
                    });
                }
                codigo_rust_tabla(ui, ej_codigo, app);
                codigo_rust_tabla(ui, valor, app);
                texto_con_chips_inline(ui, desc, Colors::text(), Colors::accent_alt());
            });
        }
    });

    ui.add_space(14.0);

    card(ui, |ui| {
        ui.label(
            egui::RichText::new("Operaciones y División Entera vs Flotante")
                .font(Typography::card_title())
                .emphasis()
                .color(Colors::accent()),
        );
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            punto_lista(ui, Colors::text_muted());
            ui.label(
                egui::RichText::new("División entera (truncada):")
                    .font(Typography::body())
                    .color(Colors::text()),
            );
            inline_code_chip_color(ui, "5 / 2", Colors::text());
            ui.label(
                egui::RichText::new("evalúa a")
                    .font(Typography::body())
                    .color(Colors::text()),
            );
            inline_code_chip_color(ui, "2", Colors::text());
        });
        ui.add_space(3.0);
        ui.horizontal_wrapped(|ui| {
            punto_lista(ui, Colors::text_muted());
            ui.label(
                egui::RichText::new("División flotante exacta:")
                    .font(Typography::body())
                    .color(Colors::text()),
            );
            inline_code_chip_color(ui, "5.0 / 2.0", Colors::text());
            ui.label(
                egui::RichText::new("evalúa a")
                    .font(Typography::body())
                    .color(Colors::text()),
            );
            inline_code_chip_color(ui, "2.5", Colors::text());
        });
        ui.add_space(3.0);
        ui.horizontal_wrapped(|ui| {
            punto_lista(ui, Colors::text_muted());
            ui.label(
                egui::RichText::new("No se pueden mezclar tipos directamente; requiere casting:")
                    .font(Typography::body())
                    .color(Colors::text()),
            );
            inline_code_chip_color(ui, "(5 as f64) / 2.0", Colors::text());
        });
    });

    mostrar_tabla_metodos(
        ui,
        app,
        "grid_metodos_flotantes",
        "Métodos Útiles de los Flotantes",
        "Estos métodos ayudan a redondear, calcular y comprobar propiedades de f32 y f64:",
        &[
            (
                "abs",
                "Obtiene el valor absoluto.",
                "(-3.5f64).abs()",
                "3.5",
            ),
            (
                "floor",
                "Redondea hacia abajo al entero inferior.",
                "3.8f64.floor()",
                "3.0",
            ),
            (
                "ceil",
                "Redondea hacia arriba al entero superior.",
                "3.2f64.ceil()",
                "4.0",
            ),
            (
                "round",
                "Redondea al entero más cercano.",
                "3.5f64.round()",
                "4.0",
            ),
            (
                "trunc",
                "Elimina la parte fraccionaria.",
                "3.8f64.trunc()",
                "3.0",
            ),
            (
                "fract",
                "Obtiene la parte fraccionaria.",
                "3.8f64.fract()",
                "0.8",
            ),
            ("sqrt", "Calcula la raíz cuadrada.", "16.0f64.sqrt()", "4.0"),
            (
                "powi",
                "Calcula potencia con exponente entero.",
                "2.0f64.powi(3)",
                "8.0",
            ),
            (
                "powf",
                "Calcula potencia con exponente flotante.",
                "2.0f64.powf(0.5)",
                "1.4142",
            ),
            (
                "min / max",
                "Devuelve el menor o el mayor valor.",
                "2.0f64.max(5.0)",
                "5.0",
            ),
            (
                "clamp",
                "Limita el valor entre mínimo y máximo.",
                "10.0f64.clamp(0.0, 5.0)",
                "5.0",
            ),
            (
                "is_nan",
                "Indica si el valor es NaN (no es un número).",
                "(0.0f64 / 0.0).is_nan()",
                "true",
            ),
            (
                "is_finite",
                "Indica si no es infinito ni NaN.",
                "3.0f64.is_finite()",
                "true",
            ),
            (
                "to_radians",
                "Convierte grados a radianes.",
                "180.0f64.to_radians()",
                "3.14159",
            ),
        ],
    );

    mostrar_tabla_constantes(
        ui,
        app,
        "grid_constantes_flotantes",
        "Constantes Asociadas a los Flotantes",
        "Los tipos f32 y f64 definen valores especiales para límites numéricos, precisión e infinitos:",
        &[
            (
                "MIN / MAX",
                "Límites de valores finitos representables.",
                "f64::MAX",
                "1.797e+308",
            ),
            (
                "MIN_POSITIVE",
                "Menor valor positivo normalizado.",
                "f32::MIN_POSITIVE",
                "1.175e-38",
            ),
            (
                "EPSILON",
                "Diferencia entre 1.0 y el siguiente representable.",
                "f64::EPSILON",
                "2.220e-16",
            ),
            (
                "INFINITY",
                "Valor de infinito positivo.",
                "f32::INFINITY",
                "inf",
            ),
            (
                "NAN",
                "Valor que representa un resultado no numérico.",
                "f64::NAN",
                "NaN",
            ),
        ],
    );
}

pub fn mostrar_categoria_booleanos(ui: &mut egui::Ui, app: &mut AppContext) {
    let syntax_theme = &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()];

    session_title(ui, "Tipos Primitivos: Booleanos (bool)");
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new("El tipo booleano representa una verdad lógica simple. En Rust solo existen dos valores posibles:")
        .font(Typography::body())
        .color(Colors::text())
        .line_height(Some(20.0))
    );
    ui.horizontal_wrapped(|ui| {
        inline_highlighted_code(ui, "true", &app.editor.syntax_set, syntax_theme, "rs");
        ui.label(
            egui::RichText::new("y")
                .font(Typography::body())
                .color(Colors::text()),
        );
        inline_highlighted_code(ui, "false", &app.editor.syntax_set, syntax_theme, "rs");
        ui.label(
            egui::RichText::new(", ocupando 1 byte en memoria.")
                .font(Typography::body())
                .color(Colors::text()),
        );
    });
    ui.add_space(10.0);

    EducationalTable::new(
        "grid_tipos_booleanos",
        &[
            "Tipo",
            "Valores Posibles",
            "Tamaño",
            "Ejemplo de Código",
            "Descripción",
        ],
    )
    .min_col_width(90.0)
    .spacing(18.0, 6.0)
    .show(ui, |body| {
        body.row(|ui| {
            cell_centered(ui, |ui| {
                inline_code_chip_color(ui, "bool", Colors::accent())
            });
            cell_centered_horizontal(ui, |ui| {
                inline_code_chip_color(ui, "true", Colors::text());
                ui.label(egui::RichText::new("|").color(Colors::text_muted()));
                inline_code_chip_color(ui, "false", Colors::text());
            });
            cell_centered(ui, |ui| {
                ui.label(
                    egui::RichText::new("1 byte (8 bits)")
                        .monospace()
                        .size(TextSize::SMALL)
                        .color(Colors::text_muted()),
                );
            });
            codigo_rust_tabla(ui, "let es_activo: bool = true;", app);
            texto_con_chips_inline(
                ui,
                "Base del control de flujo en condiciones `if` y bucles `while`.",
                Colors::text(),
                Colors::accent_alt(),
            );
        });
    });

    ui.add_space(18.0);
    section_heading(ui, "Operadores de Comparación");
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(
            "Casi todos los valores booleanos en tus programas nacerán al evaluar relaciones entre datos:",
        )
        .font(Typography::body())
        .color(Colors::text()),
    );
    ui.add_space(8.0);

    EducationalTable::new(
        "grid_operadores_comparacion",
        &["Operador", "Nombre", "Ejemplo", "Resultado"],
    )
    .min_col_width(90.0)
    .spacing(18.0, 6.0)
    .show(ui, |body| {
        let comps = [
            ("==", "Igual a", "1 == 2", "false"),
            ("!=", "Distinto de", "1 != 2", "true"),
            ("<", "Menor que", "1 < 2", "true"),
            (">", "Mayor que", "1 > 2", "false"),
            ("<=", "Menor o igual", "1 <= 2", "true"),
            (">=", "Mayor o igual", "1 >= 2", "false"),
        ];

        for (simbolo, nombre, ej, res) in comps {
            body.row(|ui| {
                cell_centered(ui, |ui| {
                    inline_code_chip_color(ui, simbolo, Colors::accent())
                });
                cell_centered(ui, |ui| {
                    ui.label(
                        egui::RichText::new(nombre)
                            .size(TextSize::SMALL)
                            .color(Colors::text_muted()),
                    );
                });
                codigo_rust_tabla(ui, ej, app);
                cell_centered(ui, |ui| inline_code_chip_color(ui, res, Colors::text()));
            });
        }
    });

    mostrar_tabla_logica(
        ui,
        app,
        "grid_metodos_booleanos",
        "Operaciones Lógicas de bool",
        "Operadores booleanos fundamentales para combinar expresiones lógicas:",
        &[
            (
                "!valor",
                "NOT",
                "Invierte true a false y false a true.",
                "!true",
                "false",
            ),
            (
                "a && b",
                "AND",
                "Verdadero solo si ambos son true con cortocircuito.",
                "true && false",
                "false",
            ),
            (
                "a || b",
                "OR",
                "Verdadero si al menos uno es true con cortocircuito.",
                "true || false",
                "true",
            ),
            (
                "a ^ b",
                "XOR",
                "Verdadero si los valores son diferentes.",
                "true ^ false",
                "true",
            ),
        ],
    );

    ui.add_space(18.0);
    section_heading(ui, "Simulador Lógico Interactivo");
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new("Interactúa con las compuertas lógicas alternando las entradas A y B:")
            .font(Typography::body())
            .color(Colors::text()),
    );
    ui.add_space(8.0);

    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("Entrada A:")
                .font(Typography::body())
                .emphasis()
                .color(Colors::text_strong()),
        );
        if ui
            .selectable_label(
                app.ui.bool_sim_a,
                egui::RichText::new(if app.ui.bool_sim_a { "TRUE" } else { "FALSE" })
                    .emphasis()
                    .color(Colors::text()),
            )
            .clicked()
        {
            app.ui.bool_sim_a = !app.ui.bool_sim_a;
        }

        ui.add_space(20.0);

        ui.label(
            egui::RichText::new("Entrada B:")
                .font(Typography::body())
                .emphasis()
                .color(Colors::text_strong()),
        );
        if ui
            .selectable_label(
                app.ui.bool_sim_b,
                egui::RichText::new(if app.ui.bool_sim_b { "TRUE" } else { "FALSE" })
                    .emphasis()
                    .color(Colors::text()),
            )
            .clicked()
        {
            app.ui.bool_sim_b = !app.ui.bool_sim_b;
        }
    });

    ui.add_space(14.0);

    let a = app.ui.bool_sim_a;
    let b = app.ui.bool_sim_b;

    let resultados = [
        (
            "A && B",
            "AND",
            "Verdadero solo si ambas son verdaderas.",
            a && b,
        ),
        (
            "A || B",
            "OR",
            "Verdadero si al menos una es verdadera.",
            a || b,
        ),
        (
            "A ^ B",
            "XOR",
            "Verdadero si son diferentes entre sí.",
            a ^ b,
        ),
        ("!A", "NOT", "Invierte el valor de A.", !a),
    ];

    EducationalTable::new(
        "grid_simulador_logico",
        &["Operación", "Compuerta", "Resultado", "Descripción"],
    )
    .min_col_width(90.0)
    .spacing(18.0, 6.0)
    .show(ui, |body| {
        for (op, compuerta, desc, res) in resultados {
            body.row(|ui| {
                cell_centered(ui, |ui| {
                    inline_code_chip_color(ui, op, Colors::accent_alt())
                });
                cell_centered(ui, |ui| {
                    inline_code_chip_color(ui, compuerta, Colors::accent())
                });

                let res_text = if res { "TRUE" } else { "FALSE" };

                cell_centered(ui, |ui| {
                    inline_code_chip_color(ui, res_text, Colors::text())
                });
                texto_con_chips_inline(ui, desc, Colors::text(), Colors::accent_alt());
            });
        }
    });
}

pub fn mostrar_categoria_caracteres(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Tipos Primitivos: Caracteres (char)");
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(
            "En Rust, un char es un valor escalar Unicode de 4 bytes (32 bits), lo que significa que soporta ASCII, tildes, alfabetos globales y emojis nativamente.",
        )
        .font(Typography::body())
        .color(Colors::text())
        .line_height(Some(20.0)),
    );
    ui.add_space(10.0);

    EducationalTable::new(
        "grid_tipos_caracteres",
        &[
            "Tipo",
            "Sintaxis",
            "Tamaño",
            "Ejemplo de Código",
            "Características",
        ],
    )
    .min_col_width(90.0)
    .spacing(18.0, 6.0)
    .show(ui, |body| {
        body.row(|ui| {
            cell_centered(ui, |ui| {
                inline_code_chip_color(ui, "char", Colors::accent())
            });
            cell_centered(ui, |ui| {
                ui.label(
                    egui::RichText::new("Comillas simples ''")
                        .size(TextSize::SMALL)
                        .color(Colors::text_muted()),
                );
            });
            cell_centered(ui, |ui| {
                ui.label(
                    egui::RichText::new("4 bytes (32 bits)")
                        .monospace()
                        .size(TextSize::SMALL)
                        .color(Colors::text_muted()),
                );
            });
            codigo_rust_tabla(ui, "let letra: char = '🦀';", app);
            texto_con_chips_inline(
                ui,
                "Soporta Unicode completo `U+0000` a `U+D7FF` y `U+E000` a `U+10FFFF`.",
                Colors::text(),
                Colors::accent_alt(),
            );
        });
    });

    mostrar_tabla_metodos(
        ui,
        app,
        "grid_metodos_char",
        "Métodos Útiles de char",
        "Los métodos de char ayudan a clasificar caracteres Unicode y transformar texto:",
        &[
            (
                "is_alphabetic",
                "Indica si el carácter es una letra.",
                "'ñ'.is_alphabetic()",
                "true",
            ),
            (
                "is_numeric",
                "Indica si representa un dígito numérico.",
                "'7'.is_numeric()",
                "true",
            ),
            (
                "is_alphanumeric",
                "Indica si es una letra o un número.",
                "'A'.is_alphanumeric()",
                "true",
            ),
            (
                "is_whitespace",
                "Indica si es un espacio, salto o tabulación.",
                "' '.is_whitespace()",
                "true",
            ),
            (
                "is_uppercase",
                "Comprueba si está en mayúscula.",
                "'A'.is_uppercase()",
                "true",
            ),
            (
                "is_lowercase",
                "Comprueba si está en minúscula.",
                "'a'.is_lowercase()",
                "true",
            ),
            (
                "is_ascii",
                "Indica si pertenece al conjunto ASCII (0..=127).",
                "'A'.is_ascii()",
                "true",
            ),
            (
                "to_ascii_uppercase",
                "Convierte un carácter ASCII a mayúscula.",
                "'a'.to_ascii_uppercase()",
                "'A'",
            ),
            (
                "to_ascii_lowercase",
                "Convierte un carácter ASCII a minúscula.",
                "'A'.to_ascii_lowercase()",
                "'a'",
            ),
            (
                "len_utf8",
                "Indica cuántos bytes UTF-8 ocupa en memoria.",
                "'🦀'.len_utf8()",
                "4",
            ),
        ],
    );

    mostrar_tabla_constantes(
        ui,
        app,
        "grid_constantes_char",
        "Constantes Asociadas a char",
        "El tipo char incluye constantes para los límites de rangos Unicode y caracteres de sustitución:",
        &[
            (
                "MIN",
                "Primer valor escalar Unicode válido.",
                "char::MIN",
                "'\\0'",
            ),
            (
                "MAX",
                "Último valor escalar Unicode válido.",
                "char::MAX",
                "'\\u{10FFFF}'",
            ),
            (
                "REPLACEMENT_CHARACTER",
                "Carácter usado para sustituir secuencias inválidas.",
                "char::REPLACEMENT_CHARACTER",
                "'\\u{FFFD}'",
            ),
        ],
    );

    ui.add_space(18.0);
    section_heading(ui, "Representación Unicode en Memoria (Bajo el Capó)");
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(
            "Cada char representa un carácter Unicode. Podemos convertirlo a u32 para consultar su código numérico en decimal y hexadecimal:",
        )
        .font(Typography::body())
        .color(Colors::text()),
    );
    ui.add_space(8.0);

    let codigo_unicode = "let letra: char = '🦀';\nlet codigo = letra as u32;\n\nprintln!(\"Decimal: {codigo}\");\nprintln!(\"Hexadecimal: U+{codigo:X}\");";
    let theme = &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()];
    codigo_resaltado_bloque(ui, codigo_unicode, &app.editor.syntax_set, theme, "rs");
}

pub fn mostrar_categoria_casting(ui: &mut egui::Ui, app: &AppContext) {
    let theme = &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()];

    session_title(ui, "Conversiones de Tipo (Casting con as)");
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(
            "En Rust no existe la coerción implícita de tipos. Para transformar y operar entre diferentes tipos primitivos se requiere una conversión explícita usando la palabra clave as.",
        )
        .font(Typography::body())
        .color(Colors::text())
        .line_height(Some(20.0)),
    );
    ui.add_space(10.0);

    EducationalTable::new(
        "grid_tipos_casting",
        &[
            "Conversión",
            "Sintaxis con 'as'",
            "Ejemplo",
            "Resultado",
            "Comportamiento",
        ],
    )
    .min_col_width(90.0)
    .spacing(18.0, 6.0)
    .show(ui, |body| {
        let castings = [
            (
                "Entero a Decimal",
                "i32 as f64",
                "Conversión exacta sin pérdida de datos.",
                "(10i32 as f64) + 0.5",
                "10.5",
            ),
            (
                "Decimal a Entero",
                "f64 as i32",
                "Trunca la parte decimal (redondeo hacia cero).",
                "3.99f64 as i32",
                "3",
            ),
            (
                "Entero a Índice",
                "u32 as usize",
                "Permite indexar arrays y slices con seguridad.",
                "array[pos as usize]",
                "array[2]",
            ),
            (
                "Caracter a Entero",
                "char as u32",
                "Obtiene el código de punto Unicode escalar.",
                "'🦀' as u32",
                "129408",
            ),
            (
                "Byte a Caracter",
                "u8 as char",
                "Convierte un byte ASCII a su carácter correspondiente.",
                "65u8 as char",
                "'A'",
            ),
        ];

        for (conversion, sintaxis, comp, ej, res) in castings {
            body.row(|ui| {
                cell_centered(ui, |ui| {
                    ui.label(
                        egui::RichText::new(conversion)
                            .emphasis()
                            .size(TextSize::SMALL)
                            .color(Colors::accent()),
                    );
                });
                cell_centered(ui, |ui| {
                    inline_code_chip_color(ui, sintaxis, Colors::accent())
                });
                codigo_rust_tabla(ui, ej, app);
                cell_centered(ui, |ui| inline_code_chip_color(ui, res, Colors::text()));
                texto_con_chips_inline(ui, comp, Colors::text(), Colors::accent_alt());
            });
        }
    });

    ui.add_space(18.0);

    // Tarjetas comparativas de Coerción vs Casting
    crate::ui::columns(ui, 2, |cols| {
        card(&mut cols[0], |ui| {
            ui.label(
                egui::RichText::new("Coerción Implícita (Prohibida)")
                    .font(Typography::card_title())
                    .emphasis()
                    .color(Colors::accent()),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new("Rust previene bugs sutiles exigiendo que ambos operandos compartan exactamente el mismo tipo:")
                    .font(Typography::body())
                    .color(Colors::text()),
            );
            ui.add_space(8.0);

            codigo_resaltado_bloque(
                ui,
                "let x: i32 = 10;\nlet y: f64 = 2.5;\n// let z = x + y; // ERROR: mismatched types",
                &app.editor.syntax_set,
                theme,
                "rs",
            );
        });

        card(&mut cols[1], |ui| {
            ui.label(
                egui::RichText::new("Casting Explícito con 'as' (Válido)")
                    .font(Typography::card_title())
                    .emphasis()
                    .color(Colors::accent_alt()),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new("Al indicar explícitamente la conversión, el desarrollador asume el control del tipo resultante:")
                    .font(Typography::body())
                    .color(Colors::text()),
            );
            ui.add_space(8.0);

            codigo_resaltado_bloque(
                ui,
                "let x: i32 = 10;\nlet y: f64 = 2.5;\nlet z = (x as f64) + y; // Válido: 12.5",
                &app.editor.syntax_set,
                theme,
                "rs",
            );
        });
    });
}
