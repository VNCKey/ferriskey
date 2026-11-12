//! Utilidades de maquetación que corrigen comportamientos de egui por defecto.

use eframe::egui::{self, Align, Layout, Rect, UiBuilder, pos2, vec2};

/// Igual que [`egui::Ui::columns`], pero sin justificar el texto.
///
/// `Ui::columns` crea cada columna con `Layout::top_down_justified`, y en ese
/// layout las etiquetas de varias líneas se justifican: aparecen huecos
/// irregulares entre palabras ("Traduce  tu  código"). Aquí cada columna usa
/// `top_down` alineado a la izquierda y conserva su ancho completo.
pub fn columns<R>(
    ui: &mut egui::Ui,
    num_columns: usize,
    add_contents: impl FnOnce(&mut [egui::Ui]) -> R,
) -> R {
    let spacing = ui.spacing().item_spacing.x;
    let total_spacing = spacing * (num_columns as f32 - 1.0);
    let column_width = (ui.available_width() - total_spacing) / num_columns as f32;
    let top_left = ui.cursor().min;

    let mut cols: Vec<egui::Ui> = (0..num_columns)
        .map(|i| {
            let pos = top_left + vec2(i as f32 * (column_width + spacing), 0.0);
            let rect = Rect::from_min_max(
                pos,
                pos2(pos.x + column_width, ui.max_rect().right_bottom().y),
            );
            let mut col = ui.new_child(
                UiBuilder::new()
                    .max_rect(rect)
                    .layout(Layout::top_down(Align::LEFT)),
            );
            col.set_width(column_width);
            col
        })
        .collect();

    let result = add_contents(&mut cols);

    let max_height = cols
        .iter()
        .map(|col| col.min_size().y)
        .fold(0.0_f32, f32::max);
    let width = ui.available_width();
    ui.advance_cursor_after_rect(Rect::from_min_size(top_left, vec2(width, max_height)));
    result
}
