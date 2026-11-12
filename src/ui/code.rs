use eframe::egui::{self, CornerRadius, Margin, RichText, Stroke};
use syntect::highlighting::Theme;
use syntect::parsing::SyntaxSet;

use super::theme::{Colors, Spacing, Typography};
use crate::ui::code_editor::syntax_layouter_with_font_size;

/// Margen interior de los chips de código.
const CHIP_PADDING: egui::Vec2 = egui::vec2(6.0, 2.0);

/// Dentro de una línea que se ajusta (`horizontal_wrapped`), salta a la línea
/// siguiente si un chip de `ancho` no cabe en lo que queda.
///
/// Un `Frame` se coloca donde esté el cursor sin consultar el ajuste de línea,
/// así que sin esta comprobación el chip empuja la fila fuera de la ventana.
fn reservar_linea_para_chip(ui: &mut egui::Ui, ancho_contenido: f32) {
    let ancho = ancho_contenido + CHIP_PADDING.x * 2.0 + 2.0;
    let al_inicio_de_linea = ui.cursor().left() <= ui.max_rect().left() + 0.5;
    if ui.layout().main_wrap && !al_inicio_de_linea && ui.available_size_before_wrap().x < ancho {
        ui.end_row();
    }
}

/// Ancho que ocupará `texto` con la fuente de código.
fn ancho_codigo(ui: &egui::Ui, texto: &str) -> f32 {
    ui.fonts_mut(|fonts| {
        fonts
            .layout_no_wrap(texto.to_owned(), Typography::code(), Colors::accent_alt())
            .size()
            .x
    })
}

/// Chip para palabras clave, tipos o expresiones cortas (ej. `String`, `&str`, `mod`)
pub fn inline_code_chip(ui: &mut egui::Ui, code: &str) {
    reservar_linea_para_chip(ui, ancho_codigo(ui, code));
    let mut frame = egui::Frame::new();
    frame.fill = Colors::code_inline_bg();
    frame.inner_margin = Margin::symmetric(6, 2);
    frame.corner_radius = CornerRadius::same(Spacing::ROUND_SM);
    frame.stroke = Stroke::new(1.0, Colors::border());

    frame.show(ui, |ui| {
        ui.add(
            egui::Label::new(
                RichText::new(code)
                    .font(Typography::code())
                    .color(Colors::accent_alt()),
            )
            .wrap_mode(egui::TextWrapMode::Extend),
        );
    });
}

/// Chip con color personalizado (por ejemplo naranja, verde o blanco)
pub fn inline_code_chip_color(ui: &mut egui::Ui, code: &str, color: egui::Color32) {
    reservar_linea_para_chip(ui, ancho_codigo(ui, code));
    let mut frame = egui::Frame::new();
    frame.fill = Colors::code_inline_bg();
    frame.inner_margin = Margin::symmetric(6, 2);
    frame.corner_radius = CornerRadius::same(Spacing::ROUND_SM);
    frame.stroke = Stroke::new(1.0, Colors::border());

    frame.show(ui, |ui| {
        ui.add(
            egui::Label::new(RichText::new(code).font(Typography::code()).color(color))
                .wrap_mode(egui::TextWrapMode::Extend),
        );
    });
}

/// Chip inline con la misma superficie visual que el código inline, pero con
/// colores de sintaxis para fragmentos Rust cortos dentro de una explicación.
pub fn inline_highlighted_code(
    ui: &mut egui::Ui,
    code: &str,
    syntax_set: &SyntaxSet,
    theme: &Theme,
    extension: &str,
) {
    let galley =
        syntax_layouter_with_font_size(ui, code, f32::INFINITY, syntax_set, theme, extension, 12.0);
    reservar_linea_para_chip(ui, galley.size().x);

    let mut frame = egui::Frame::new();
    frame.fill = Colors::code_inline_bg();
    frame.inner_margin = Margin::symmetric(6, 2);
    frame.corner_radius = CornerRadius::same(Spacing::ROUND_SM);
    frame.stroke = Stroke::new(1.0, Colors::border());

    frame.show(ui, |ui| {
        ui.add(egui::Label::new(galley).selectable(true));
    });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodePresentation {
    Block,
    Compact,
}

/// Renderizador universal de código con el mismo resaltado de sintaxis y la
/// misma superficie visual en Code Lab y tablas.
pub fn highlighted_code(
    ui: &mut egui::Ui,
    code: &str,
    syntax_set: &SyntaxSet,
    theme: &Theme,
    extension: &str,
    presentation: CodePresentation,
) {
    let margin = match presentation {
        CodePresentation::Block => Margin {
            left: 12,
            right: 12,
            top: 9,
            bottom: 9,
        },
        CodePresentation::Compact => Margin::symmetric(7, 4),
    };

    let render_code = |ui: &mut egui::Ui| {
        egui::Frame::new()
            .fill(Colors::surface())
            .stroke(Stroke::new(1.0, Colors::with_alpha(Colors::accent(), 72)))
            .corner_radius(CornerRadius::same(5))
            .inner_margin(margin)
            .show(ui, |ui| {
                if presentation == CodePresentation::Block {
                    ui.set_min_width(ui.available_width());
                }

                let code_width = match presentation {
                    CodePresentation::Block => ui.available_width(),
                    CodePresentation::Compact => f32::INFINITY,
                };
                let font_size = match presentation {
                    CodePresentation::Block => 14.0,
                    CodePresentation::Compact => 12.0,
                };
                let galley = syntax_layouter_with_font_size(
                    ui, code, code_width, syntax_set, theme, extension, font_size,
                );
                ui.add(egui::Label::new(galley).selectable(true));
            });
    };

    if presentation == CodePresentation::Compact {
        // Espacio exterior al borde para que el bloque no toque los límites
        // superior e inferior de la franja de la tabla.
        egui::Frame::new()
            .inner_margin(Margin::symmetric(0, 3))
            .show(ui, render_code);
    } else {
        render_code(ui);
    }
}

pub fn highlighted_code_block(
    ui: &mut egui::Ui,
    code: &str,
    syntax_set: &SyntaxSet,
    theme: &Theme,
    extension: &str,
) {
    highlighted_code(
        ui,
        code,
        syntax_set,
        theme,
        extension,
        CodePresentation::Block,
    );
}

pub fn table_code_snippet(
    ui: &mut egui::Ui,
    code: &str,
    syntax_set: &SyntaxSet,
    theme: &Theme,
    extension: &str,
) {
    // En una celda de Grid el widget puede recibir todo el ancho de la
    // columna. Medimos primero el código para que el bloque conserve un ancho
    // proporcional al texto y solo se ajuste cuando realmente necesita
    // envolver una línea larga.
    let horizontal_padding = 14.0;
    let vertical_padding = 8.0;
    let outer_vertical_margin = 6.0;
    let available_width = ui.available_width().max(40.0);
    let natural_galley =
        syntax_layouter_with_font_size(ui, code, f32::INFINITY, syntax_set, theme, extension, 12.0);
    let max_content_width = (available_width - horizontal_padding).max(1.0);
    let galley = if natural_galley.size().x > max_content_width {
        syntax_layouter_with_font_size(
            ui,
            code,
            max_content_width,
            syntax_set,
            theme,
            extension,
            12.0,
        )
    } else {
        natural_galley
    };

    let block_size = egui::vec2(
        (galley.size().x + horizontal_padding).min(available_width),
        galley.size().y + vertical_padding,
    );
    let outer_size = egui::vec2(block_size.x, block_size.y + outer_vertical_margin);
    let (outer_rect, _) = ui.allocate_exact_size(outer_size, egui::Sense::hover());
    let block_rect = egui::Rect::from_min_size(
        egui::pos2(
            outer_rect.left(),
            outer_rect.top() + outer_vertical_margin * 0.5,
        ),
        block_size,
    );

    if ui.is_rect_visible(block_rect) {
        ui.painter().rect(
            block_rect,
            CornerRadius::same(5),
            Colors::surface(),
            Stroke::new(1.0, Colors::with_alpha(Colors::accent(), 72)),
            egui::StrokeKind::Inside,
        );
        ui.painter().galley(
            egui::pos2(
                block_rect.left() + horizontal_padding * 0.5,
                block_rect.top() + vertical_padding * 0.5,
            ),
            galley,
            Colors::text_strong(),
        );
    }
}
