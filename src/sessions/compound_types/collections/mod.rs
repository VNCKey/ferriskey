pub mod hashmaps;
pub mod vectores;

use crate::app::AppContext;
use crate::ui::Colors;
use crate::ui::RichTextExt;
use eframe::egui;

/// Renderiza únicamente el contenido de Colecciones para reutilizarlo como
/// una pestaña dentro de Tipos Compuestos, sin crear otra sesión visual.
pub fn mostrar_contenido_colecciones(ui: &mut egui::Ui, app: &mut AppContext, tab: &mut usize) {
    let naranja = Colors::accent();
    let cyan = Colors::accent_alt();
    let gris_tab = Colors::text();
    let texto = Colors::text();

    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Colecciones:").small().color(gris_tab));
        for (indice, label) in [(0, "Vec<T>"), (1, "HashMap")] {
            let activo = *tab == indice;
            let color = if activo { naranja } else { gris_tab };
            if ui
                .add(
                    egui::Button::new(egui::RichText::new(label).emphasis().color(color))
                        .frame(activo),
                )
                .clicked()
            {
                *tab = indice;
            }
            ui.add_space(3.0);
        }
    });
    ui.add_space(10.0);

    match *tab {
        0 => vectores::mostrar_coleccion_vectores(ui, app, naranja, cyan, texto),
        _ => hashmaps::mostrar_coleccion_hashmap(ui, app, naranja, cyan, texto),
    }
}
