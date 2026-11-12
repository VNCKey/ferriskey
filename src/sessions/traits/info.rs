use crate::app::AppContext;
use crate::ui::Colors;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use crate::ui::card::card_frame_tutorial;
use eframe::egui;

pub fn mostrar_traits_info(
    ui: &mut egui::Ui,
    _state: &mut AppContext,
    naranja: egui::Color32,
    cyan: egui::Color32,
    texto: egui::Color32,
) {
    ui.label(
        egui::RichText::new(
            "Información teórica sobre polimorfismo y mecanismos de resolución de métodos en Rust: Static Dispatch vs Dynamic Dispatch.",
        )
        .color(texto),
    );
    ui.add_space(12.0);

    // 1. Static Dispatch vs Dynamic Dispatch
    ui.label(
        egui::RichText::new("Static Dispatch (Monomorfización) vs Dynamic Dispatch (dyn Trait)")
            .emphasis()
            .size(TextSize::SUBHEADING)
            .color(naranja),
    );
    ui.add_space(6.0);

    card_frame_tutorial().show(ui, |ui| {
        crate::ui::responsive_grid(ui, "tabla_info_traits_dispatch", 3, [18.0, 10.0]).show(ui, |ui| {
                ui.label(egui::RichText::new("Mecanismo").emphasis().color(Colors::text_strong()));
                ui.label(egui::RichText::new("Ejemplo de Sintaxis").emphasis().color(Colors::text_strong()));
                ui.label(egui::RichText::new("Rendimiento & Memoria").emphasis().color(Colors::text_strong()));
                ui.end_row();

                ui.label(egui::RichText::new("Static Dispatch").emphasis().color(texto));
                ui.label(egui::RichText::new("fn f<T: Trait>(val: T)").monospace().color(cyan));
                ui.label("Monomorfización en tiempo de compilación. Cero sobrecosto en ejecución (Zero-Cost).");
                ui.end_row();

                ui.label(egui::RichText::new("Dynamic Dispatch").emphasis().color(texto));
                ui.label(egui::RichText::new("Box<dyn Trait>").monospace().color(cyan));
                ui.label("Búsqueda en vtable en tiempo de ejecución. Permite heterogeneidad en colecciones.");
                ui.end_row();
            });
    });
}
