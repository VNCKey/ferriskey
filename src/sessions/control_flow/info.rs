use crate::ui::Colors;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use crate::app::AppContext;
use crate::ui::card::card_frame_tutorial;
use eframe::egui;

pub fn mostrar_control_flujo_info(
    ui: &mut egui::Ui,
    _state: &mut AppContext,
    naranja: egui::Color32,
    cyan: egui::Color32,
    texto: egui::Color32,
) {
    ui.label(
        egui::RichText::new(
            "Información teórica y resumen comparativo de las construcciones de Control de Flujo en Rust.",
        )
        .color(texto),
    );
    ui.add_space(12.0);

    // 1. Conceptos Clave
    ui.label(
        egui::RichText::new("Conceptos Clave de Control de Flujo")
            .emphasis()
            .size(TextSize::SUBHEADING)
            .color(naranja),
    );
    ui.add_space(6.0);

    card_frame_tutorial().show(ui, |ui| {
        egui::Grid::new("tabla_control_flujo_conceptos_info")
            .striped(true)
            .spacing([20.0, 8.0])
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new("Concepto")
                        .emphasis()
                        .color(Colors::text_strong()),
                );
                ui.label(
                    egui::RichText::new("Ejemplo Sintáctico")
                        .emphasis()
                        .color(Colors::text_strong()),
                );
                ui.label(
                    egui::RichText::new("Descripción")
                        .emphasis()
                        .color(Colors::text_strong()),
                );
                ui.end_row();

                ui.label(
                    egui::RichText::new("Expresiones vs Sentencias")
                        .emphasis()
                        .color(texto),
                );
                ui.label(
                    egui::RichText::new("let x = if c { 5 } else { 10 };")
                        .monospace()
                        .color(cyan),
                );
                ui.label("En Rust 'if' y 'match' son expresiones que retornan un valor asignable.");
                ui.end_row();

                ui.label(
                    egui::RichText::new("Retorno desde loop")
                        .emphasis()
                        .color(texto),
                );
                ui.label(
                    egui::RichText::new("let res = loop { break 42; };")
                        .monospace()
                        .color(cyan),
                );
                ui.label("El comando break puede devolver un valor desde un bucle loop.");
                ui.end_row();

                ui.label(
                    egui::RichText::new("Exhaustividad en match")
                        .emphasis()
                        .color(texto),
                );
                ui.label(
                    egui::RichText::new("match val { ... _ => () }")
                        .monospace()
                        .color(cyan),
                );
                ui.label("El compilador exige evaluar absolutamente todas las variantes posibles.");
                ui.end_row();
            });
    });

    ui.add_space(16.0);

    // 2. Tabla Comparativa de Construcciones
    ui.label(
        egui::RichText::new("Tabla Comparativa de Construcciones")
            .emphasis()
            .size(TextSize::SUBHEADING)
            .color(naranja),
    );
    ui.add_space(6.0);

    card_frame_tutorial().show(ui, |ui| {
        egui::Grid::new("tabla_control_flujo_comp_info")
            .striped(true)
            .spacing([20.0, 8.0])
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new("Construcción")
                        .emphasis()
                        .color(Colors::text_strong()),
                );
                ui.label(
                    egui::RichText::new("Evaluación")
                        .emphasis()
                        .color(Colors::text_strong()),
                );
                ui.label(
                    egui::RichText::new("Retorno de Valor")
                        .emphasis()
                        .color(Colors::text_strong()),
                );
                ui.label(
                    egui::RichText::new("Caso de Uso Principal")
                        .emphasis()
                        .color(Colors::text_strong()),
                );
                ui.end_row();

                ui.label(egui::RichText::new("if / else").emphasis().color(naranja));
                ui.label("Condición Booleana");
                ui.label("Sí (en ramas idénticas)");
                ui.label("Bifurcación simple o múltiple basada en booleanos.");
                ui.end_row();

                ui.label(egui::RichText::new("loop").emphasis().color(naranja));
                ui.label("Infinita");
                ui.label("Sí (mediante break val)");
                ui.label("Reintento de operaciones, servidores o workers continuos.");
                ui.end_row();

                ui.label(egui::RichText::new("while").emphasis().color(naranja));
                ui.label("Condición Booleana");
                ui.label("No");
                ui.label("Repetición mientras una condición siga siendo verdadera.");
                ui.end_row();

                ui.label(egui::RichText::new("for").emphasis().color(naranja));
                ui.label("Iterador / Rango");
                ui.label("No");
                ui.label("Iteración segura y finita sobre rangos y colecciones.");
                ui.end_row();

                ui.label(egui::RichText::new("match").emphasis().color(naranja));
                ui.label("Pattern Matching");
                ui.label("Sí");
                ui.label("Desestructuración exhaustiva de patrones y tipos de datos.");
                ui.end_row();
            });
    });
}
