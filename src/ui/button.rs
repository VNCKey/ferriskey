use super::theme::{Colors, Spacing, Typography};
use eframe::egui::{self, CornerRadius, Response, Stroke};

/// Botón pequeño de acción para encabezados de tarjetas (ej. "Ver", "Config").
///
/// Reserva un tamaño exacto a partir del texto, de modo que no se encoge ni se
/// desplaza al pasar el ratón o pulsarlo.
pub fn btn_action_small(ui: &mut egui::Ui, text: &str) -> Response {
    const PADDING: egui::Vec2 = egui::vec2(10.0, 4.0);

    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        Typography::body_small(),
        Colors::accent_alt(),
    );
    let (rect, response) =
        ui.allocate_exact_size(galley.size() + PADDING * 2.0, egui::Sense::click());

    if ui.is_rect_visible(rect) {
        let is_hovered = response.hovered();
        let is_down = response.is_pointer_button_down_on();

        let fill = if is_down {
            Colors::nav_pressed()
        } else if is_hovered {
            Colors::nav_hover()
        } else {
            Colors::surface_alt()
        };
        let border = if is_hovered || is_down {
            Colors::accent_alt()
        } else {
            Colors::border()
        };
        ui.painter().rect(
            rect,
            CornerRadius::same(Spacing::ROUND_SM),
            fill,
            Stroke::new(1.0, border),
            egui::StrokeKind::Inside,
        );

        let text_pos = rect.center() - galley.size() / 2.0;
        let text_color = if is_hovered {
            Colors::text_strong()
        } else {
            Colors::accent_alt()
        };
        ui.painter().galley(text_pos, galley, text_color);
    }

    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Botón de la acción principal de una pantalla: fondo de acento.
pub fn btn_primary(ui: &mut egui::Ui, text: &str) -> Response {
    boton_relleno(ui, text, Colors::accent(), Colors::on_accent(), true)
}

/// Botón de una acción secundaria: fondo neutro.
pub fn btn_secondary(ui: &mut egui::Ui, text: &str) -> Response {
    boton_relleno(
        ui,
        text,
        Colors::surface_alt(),
        Colors::text_strong(),
        false,
    )
}

const RELLENO_PADDING_X: f32 = 18.0;
const RELLENO_ALTO: f32 = 40.0;

fn fuente_relleno(principal: bool) -> egui::FontId {
    let familia = if principal {
        super::fonts::bold()
    } else {
        super::fonts::medium()
    };
    egui::FontId::new(super::TextSize::BODY, familia)
}

/// Ancho que ocupará [`btn_primary`] (`principal`) o [`btn_secondary`] con
/// `text`. Sirve para centrar una fila de botones.
pub fn filled_button_width(ui: &egui::Ui, text: &str, principal: bool) -> f32 {
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_owned(), fuente_relleno(principal), Colors::text());
    galley.size().x + RELLENO_PADDING_X * 2.0
}

/// Botón de 40 px de alto con fondo de color y texto en peso Medium o Bold.
fn boton_relleno(
    ui: &mut egui::Ui,
    text: &str,
    fill: egui::Color32,
    text_color: egui::Color32,
    principal: bool,
) -> Response {
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_owned(), fuente_relleno(principal), text_color);
    let size = egui::vec2(galley.size().x + RELLENO_PADDING_X * 2.0, RELLENO_ALTO);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());

    if ui.is_rect_visible(rect) {
        let fill = if response.is_pointer_button_down_on() {
            fill.gamma_multiply(0.85)
        } else if response.hovered() {
            fill.gamma_multiply(1.1)
        } else {
            fill
        };
        ui.painter().rect_filled(rect, CornerRadius::same(10), fill);
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect.expand(2.0),
                CornerRadius::same(12),
                Stroke::new(2.0, Colors::accent_alt()),
                egui::StrokeKind::Outside,
            );
        }
        let pos = rect.center() - galley.size() / 2.0;
        ui.painter().galley(pos, galley, text_color);
    }

    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}
