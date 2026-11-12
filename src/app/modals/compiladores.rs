use crate::app::AppContext;
use eframe::egui;

pub fn mostrar_modal_comparacion_compiladores(ctx: &egui::Context, app: &mut AppContext) {
    crate::ui::mostrar_modal_diagrama(
        ctx,
        &mut app.ui.show_rustc_compilador_modal,
        "modal_pipeline_rustc",
        "bytes://compilacion_rustc.svg",
        crate::assets::diagrams::COMPILACION_RUSTC,
        Some([480.0, 780.0]),
    );
}
