use crate::ui::Colors;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use crate::app::AppContext;
use crate::ui::card::card_frame_tutorial;
use eframe::egui;

pub fn mostrar_genericos_info(
    ui: &mut egui::Ui,
    _state: &mut AppContext,
    naranja: egui::Color32,
    _cyan: egui::Color32,
    texto: egui::Color32,
) {
    ui.label(
        egui::RichText::new(
            "Información teórica sobre cómo el compilador de Rust optimiza el código genérico mediante el proceso de Monomorfización.",
        )
        .color(texto),
    );
    ui.add_space(12.0);

    // 1. Monomorfización
    ui.label(
        egui::RichText::new("Monomorfización (Monomorphization)")
            .emphasis()
            .size(TextSize::SUBHEADING)
            .color(naranja),
    );
    ui.add_space(6.0);

    card_frame_tutorial().show(ui, |ui| {
        egui::Grid::new("tabla_info_genericos_mono")
            .striped(true)
            .spacing([18.0, 10.0])
            .show(ui, |ui| {
                ui.label(egui::RichText::new("Fase").emphasis().color(Colors::text_strong()));
                ui.label(egui::RichText::new("Mecanismo del Compilador").emphasis().color(Colors::text_strong()));
                ui.label(egui::RichText::new("Impacto en Rendimiento").emphasis().color(Colors::text_strong()));
                ui.end_row();

                ui.label(egui::RichText::new("Compilación").emphasis().color(texto));
                ui.label("rustc analiza todos los tipos concretos (i32, String) usados con el genérico.");
                ui.label("Genera una copia optimizada del código máquina para cada tipo concreto.");
                ui.end_row();

                ui.label(egui::RichText::new("Ejecución").emphasis().color(texto));
                ui.label("No hay sobrecosto de búsqueda de métodos en tiempo de ejecución.");
                ui.label("Zero-Cost Abstractions: el código genérico corre tan rápido como el código escrito a mano.");
                ui.end_row();
            });
    });
}
