//! Ventanas flotantes globales.

mod code_viewer;
mod comandos;
mod compiladores;
mod railroad;
mod salida_cargo;
pub mod settings;
mod settings_ai;
mod terminal;

use eframe::egui;

use crate::app::AppContext;

/// Dibuja todos los modales que estén abiertos.
pub fn show_all(ctx: &egui::Context, app: &mut AppContext) {
    compiladores::mostrar_modal_comparacion_compiladores(ctx, app);
    salida_cargo::mostrar_modal_salida_cargo(ctx, app);
    terminal::mostrar_modal_terminal(ctx, app);
    settings::mostrar_modal_settings(ctx, app);
    railroad::mostrar_modal_railroad_let(ctx, app);
    code_viewer::mostrar_modal_codigo(ctx, app);
}
