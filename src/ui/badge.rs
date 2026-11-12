use super::theme::Typography;
use crate::ui::Colors;
use crate::ui::RichTextExt;
use eframe::egui::{self, CornerRadius, Margin, RichText, Stroke};

/// Etiqueta / tag técnico estandarizado y uniforme (estilo sutil oscuro con borde de diseño)
pub fn tag_chip(ui: &mut egui::Ui, text: &str) {
    let mut frame = egui::Frame::new();
    frame.fill = Colors::surface_alt();
    frame.corner_radius = CornerRadius::same(4);
    frame.stroke = Stroke::new(1.0, Colors::border());
    frame.inner_margin = Margin::symmetric(7, 2);

    frame.show(ui, |ui| {
        ui.label(
            RichText::new(text)
                .font(Typography::code_small())
                .emphasis()
                .color(Colors::text()),
        );
    });
}
