//! Barra de acciones fija al pie de la teoría de cada sesión.

use eframe::egui;

use crate::sessions::{SessionId, SessionMeta};
use crate::ui::{Colors, btn_primary, btn_secondary};

/// Lo que el usuario pidió desde la barra.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Abrir el Code Lab de la sesión actual.
    OpenCodeLab,
    /// Ir a otra sesión.
    Go(SessionId),
}

/// Dibuja la barra dentro de un panel inferior (`egui::Panel::bottom`).
pub fn show(ui: &mut egui::Ui, siguiente: Option<&'static SessionMeta>) -> Option<Action> {
    let mut accion = None;
    // Línea que separa la barra del contenido que se desplaza por encima.
    let (linea, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(linea, 0.0, Colors::border());
    ui.add_space(10.0);
    ui.horizontal_wrapped(|ui| {
        ui.set_min_height(44.0);
        if btn_primary(ui, "Ir al Code Lab").clicked() {
            accion = Some(Action::OpenCodeLab);
        }
        if let Some(meta) = siguiente {
            ui.add_space(4.0);
            // Sin flecha: la fuente no incluye el glifo "→".
            let texto = format!("Siguiente: {}", meta.label);
            if btn_secondary(ui, &texto)
                .on_hover_text("Ir a la siguiente sesión del curso")
                .clicked()
            {
                accion = Some(Action::Go(meta.id));
            }
        }
    });
    ui.add_space(2.0);
    accion
}
