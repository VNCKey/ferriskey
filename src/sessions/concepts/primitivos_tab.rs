use crate::app::AppContext;
use crate::app::layout::navigation::underline_tab;
use crate::sessions::concepts::primitivos::{
    mostrar_categoria_booleanos, mostrar_categoria_caracteres, mostrar_categoria_casting,
    mostrar_categoria_enteros_interactiva, mostrar_categoria_flotantes,
};
use crate::ui::Colors;
use crate::ui::TextSize;

pub(crate) fn mostrar_contenido_tipos_primitivos(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    categoria: &mut usize,
) {
    let orange = crate::ui::Colors::accent();
    let categorias = [
        (0, "Enteros"),
        (1, "Decimales"),
        (2, "Booleanos"),
        (3, "Caracteres"),
        (4, "Casting (as)"),
    ];

    // Centrar horizontalmente los tabs de Data Types
    let font_id = egui::FontId::proportional(TextSize::BODY);
    let h_padding = 10.0;
    let item_spacing = ui.spacing().item_spacing.x;
    let mut total_w = 0.0;
    for (i, (_, cat_label)) in categorias.iter().enumerate() {
        let galley = ui.painter().layout_no_wrap(
            cat_label.to_string(),
            font_id.clone(),
            Colors::text_strong(),
        );
        total_w += galley.size().x + h_padding * 2.0;
        if i > 0 {
            total_w += item_spacing;
        }
    }

    let available_w = ui.available_width();
    let left_margin = ((available_w - total_w) / 2.0).max(0.0);

    ui.horizontal(|ui| {
        ui.add_space(left_margin);
        for (cat_idx, cat_label) in categorias {
            let es_sel = *categoria == cat_idx;
            if underline_tab(ui, cat_label, es_sel, orange).clicked() {
                *categoria = cat_idx;
            }
        }
    });

    ui.add_space(12.0);

    // Las tablas de Data Types pueden superar la altura disponible del panel
    // central. El selector queda fijo y solo el contenido educativo se
    // desplaza, para que las categorías sigan accesibles mientras se lee.
    egui::ScrollArea::vertical()
        .id_salt("conceptos_data_types_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| match *categoria {
            0 => mostrar_categoria_enteros_interactiva(ui, app),
            1 => mostrar_categoria_flotantes(ui, app),
            2 => mostrar_categoria_booleanos(ui, app),
            3 => mostrar_categoria_caracteres(ui, app),
            _ => mostrar_categoria_casting(ui, app),
        });
}
