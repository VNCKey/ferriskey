use crate::ui::Colors;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use eframe::egui;
use syntect::highlighting::Theme;
use syntect::parsing::SyntaxSet;

pub(crate) fn titulo_seccion(ui: &mut egui::Ui, titulo: &str, accent: egui::Color32) {
    egui::Frame::new()
        .fill(Colors::surface_alt())
        .stroke(egui::Stroke::new(1.0, Colors::border()))
        .corner_radius(egui::CornerRadius::same(5))
        .inner_margin(egui::Margin {
            left: 6,
            right: 8,
            top: 5,
            bottom: 5,
        })
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (accent_rect, _) =
                    ui.allocate_exact_size(egui::vec2(3.0, 18.0), egui::Sense::hover());
                ui.painter()
                    .rect_filled(accent_rect, egui::CornerRadius::same(2), accent);
                ui.add_space(8.0);
                ui.label(
                    egui::RichText::new(titulo)
                        .size(TextSize::LEAD)
                        .bold()
                        .color(Colors::text_strong()),
                );
            });
        });
}

pub(crate) fn punto_lista(ui: &mut egui::Ui, color: egui::Color32) {
    let (dot_rect, _) = ui.allocate_exact_size(egui::vec2(8.0, 18.0), egui::Sense::hover());
    ui.painter().circle_filled(
        egui::pos2(dot_rect.left() + 3.0, dot_rect.center().y),
        2.5,
        color,
    );
}

pub(crate) fn codigo_terminal_bloque(ui: &mut egui::Ui, codigo: &str) {
    egui::Frame::new()
        .fill(Colors::surface())
        .stroke(egui::Stroke::new(
            1.0,
            Colors::with_alpha(Colors::accent(), 72),
        ))
        .corner_radius(egui::CornerRadius::same(5))
        .inner_margin(egui::Margin {
            left: 12,
            right: 12,
            top: 9,
            bottom: 9,
        })
        .show(ui, |ui| {
            // Forzar que el bloque se extienda por toda la columna del
            // Codelab, aunque el texto sea corto.
            ui.set_min_width(ui.available_width());
            ui.add(
                egui::Label::new(
                    egui::RichText::new(codigo)
                        .monospace()
                        .size(TextSize::SMALL)
                        .color(Colors::accent()),
                )
                .wrap(),
            );
        });
}

pub(crate) fn codigo_resaltado_bloque(
    ui: &mut egui::Ui,
    codigo: &str,
    syntax_set: &SyntaxSet,
    theme: &Theme,
    extension: &str,
) {
    crate::ui::highlighted_code_block(ui, codigo, syntax_set, theme, extension);
}

pub(crate) fn codigo_toml_bloque(
    ui: &mut egui::Ui,
    codigo: &str,
    syntax_set: &SyntaxSet,
    theme: &Theme,
) {
    codigo_resaltado_bloque(ui, codigo, syntax_set, theme, "toml");
}

pub(crate) fn codigo_inline_chip(ui: &mut egui::Ui, code: &str) {
    let mut chip = egui::Frame::new();
    chip.fill = Colors::surface_alt();
    chip.stroke = egui::Stroke::new(1.0, Colors::border());
    chip.corner_radius = egui::CornerRadius::same(3);
    chip.inner_margin = egui::Margin::symmetric(6, 2);

    chip.show(ui, |ui| {
        ui.add(
            egui::Label::new(
                egui::RichText::new(code)
                    .monospace()
                    .size(TextSize::SMALL)
                    .color(Colors::accent()),
            )
            .extend(),
        );
    });
}
