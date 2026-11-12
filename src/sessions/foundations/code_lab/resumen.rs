use crate::ui::Colors;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use crate::ui::text::{codigo_inline_chip, punto_lista, titulo_seccion};
use eframe::egui;

pub(crate) fn mostrar_reto_6_resumen(
    ui: &mut egui::Ui,
    respuestas: &mut [Option<usize>; 5],
    orange: egui::Color32,
    cyan: egui::Color32,
    text_col: egui::Color32,
    bullet_col: egui::Color32,
) {
    ui.heading(
        egui::RichText::new("6. Resumen final")
            .size(TextSize::HEADING)
            .emphasis()
            .color(egui::Color32::WHITE),
    );
    ui.add_space(8.0);

    ui.horizontal(|ui| {
        let tag_frame = egui::Frame::new()
            .fill(egui::Color32::from_rgb(38, 30, 16))
            .inner_margin(egui::Margin::symmetric(8, 2))
            .corner_radius(egui::CornerRadius::same(10));
        tag_frame.show(ui, |ui| {
            ui.label(
                egui::RichText::new("Cierre")
                    .size(TextSize::CAPTION)
                    .emphasis()
                    .color(orange),
            );
        });
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Rust Foundations · Cargo")
                .size(TextSize::CAPTION)
                .color(egui::Color32::from_rgb(160, 185, 220)),
        );
    });

    ui.add_space(12.0);
    ui.label(
        egui::RichText::new(
            "Antes de continuar, comprueba que puedes explicar el recorrido completo de un proyecto Rust.",
        )
        .size(TextSize::BODY)
        .color(text_col)
        .line_height(Some(19.0)),
    );
    ui.add_space(14.0);

    titulo_seccion(ui, "Lo que aprendiste", cyan);
    ui.indent("reto_6_resumen_conceptos", |ui| {
        ui.add_space(4.0);
        for (concepto, descripcion) in [
            ("rustup", "instala y administra los toolchains de Rust."),
            (
                "cargo new",
                "crea un package con su crate binario o de librería.",
            ),
            (
                "Cargo.toml",
                "define metadata, dependencias y perfiles de compilación.",
            ),
            (
                "Compile time / Run time",
                "distingue entre construir el programa y ejecutarlo.",
            ),
            (
                "cargo check / build / run",
                "comprueba, compila y ejecuta el proyecto.",
            ),
            (
                "dev / release",
                "elige entre iterar rápido o compilar con optimizaciones.",
            ),
            (
                "rust-toolchain.toml",
                "declara el toolchain que debe usar el proyecto.",
            ),
        ] {
            ui.horizontal_wrapped(|ui| {
                punto_lista(ui, bullet_col);
                codigo_inline_chip(ui, concepto);
                ui.label(
                    egui::RichText::new(descripcion)
                        .size(TextSize::SMALL)
                        .color(text_col),
                );
            });
            ui.add_space(3.0);
        }
        ui.add_space(10.0);
    });

    titulo_seccion(ui, "Comprueba lo aprendido", orange);
    ui.indent("reto_6_preguntas", |ui| {
        ui.add_space(4.0);
        let preguntas = [
            (
                "1. ¿Qué herramienta administra los toolchains de Rust?",
                ["Cargo", "rustup", "rustc"],
                1,
            ),
            (
                "2. ¿Qué crea cargo new mi_app por defecto?",
                [
                    "Un package con crate binario",
                    "Solo una librería",
                    "Un archivo Cargo.lock vacío",
                ],
                0,
            ),
            (
                "3. ¿Dónde se declaran las dependencias del proyecto?",
                ["En src/main.rs", "En target/", "En Cargo.toml"],
                2,
            ),
            (
                "4. ¿Qué hace cargo check?",
                [
                    "Comprueba el código sin generar un binario final",
                    "Publica el crate en crates.io",
                    "Cambia el toolchain activo",
                ],
                0,
            ),
            (
                "5. ¿Qué archivo puede fijar el toolchain del proyecto?",
                ["Cargo.lock", "rust-toolchain.toml", "build.rs"],
                1,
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
                let (opcion_rect, respuesta) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width(), 25.0),
                    egui::Sense::click(),
                );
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
    });

    let respondidas = respuestas
        .iter()
        .filter(|respuesta| respuesta.is_some())
        .count();
    let correctas = respuestas
        .iter()
        .zip([1, 0, 2, 0, 1])
        .filter(|(respuesta, correcta)| respuesta == &&Some(*correcta))
        .count();
    let completado = respondidas == respuestas.len() && correctas == 5;

    ui.add_space(4.0);
    titulo_seccion(
        ui,
        if completado {
            "Sesión completada"
        } else {
            "Progreso de la sesión"
        },
        orange,
    );
    ui.indent("reto_6_estado", |ui| {
        ui.add_space(4.0);
        let estado = if completado {
            "¡Listo! Ya puedes pasar al siguiente módulo."
        } else {
            "Responde las cinco preguntas correctamente para completar la sesión."
        };
        let estado_texto = if completado {
            estado.to_string()
        } else {
            format!("{estado}  ({correctas}/5 correctas)")
        };
        ui.label(
            egui::RichText::new(estado_texto)
                .size(TextSize::BODY)
                .color(if completado {
                    egui::Color32::from_rgb(255, 180, 80)
                } else {
                    text_col
                }),
        );
        ui.add_space(8.0);
    });
}
