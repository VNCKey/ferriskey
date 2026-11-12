//! Encabezado único del Code Lab: proyecto y archivo a la izquierda, acciones
//! a la derecha.

use eframe::egui;

use super::StepInfo;
use crate::app::AppContext;
use crate::tools::project_explorer::selector::mostrar_selector_proyectos_estandar_con_archivo_activo;
use crate::ui::{Colors, TextSize, Typography, btn_primary, btn_secondary};

const HEIGHT: f32 = 56.0;

/// Lo que el estudiante pidió en este frame.
#[derive(Default)]
pub struct Actions {
    pub run: bool,
    /// Buscar errores sin ejecutar.
    pub check: bool,
    /// Comprobar si el reto está superado.
    pub verify: bool,
    /// Volver a la teoría de la sesión.
    pub theory: bool,
}

pub fn show(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    key: &'static str,
    step: &StepInfo,
) -> Actions {
    let mut actions = Actions::default();
    let compact = ui.available_width() < 960.0;

    egui::Panel::top(egui::Id::new((key, "lab_header")))
        .exact_size(HEIGHT)
        .resizable(false)
        .frame(
            egui::Frame::new()
                .fill(Colors::bg_canvas())
                .inner_margin(egui::Margin::symmetric(16, 0)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                left(ui, app, key, &mut actions);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    right(ui, app, step, &mut actions, compact);
                });
            });
        });

    actions
}

fn left(ui: &mut egui::Ui, app: &mut AppContext, key: &'static str, actions: &mut Actions) {
    actions.theory |= btn_secondary(ui, "Teoría")
        .on_hover_text("Volver a la teoría de la sesión")
        .clicked();

    let active_file = app.project.selected_file.clone();
    mostrar_selector_proyectos_estandar_con_archivo_activo(
        ui,
        &mut app.project.selected_project,
        active_file.as_deref(),
        &mut app.terminal.term_cwd,
        &format!("combo_proyectos_{key}_codelab"),
        &mut app.buffers.get_mut(app.ui.ruta_actual).code,
    );

    if let Some(project) = app.project.selected_project.as_deref() {
        let file = app
            .project
            .selected_file
            .as_deref()
            .unwrap_or("src/main.rs");
        ui.label(
            egui::RichText::new(format!("{project}/{file}"))
                .font(Typography::code_small())
                .color(Colors::text_dim()),
        );
    }
    if !app.editor.project_editor_status.is_empty() {
        ui.label(
            egui::RichText::new(&app.editor.project_editor_status)
                .size(TextSize::CAPTION)
                .color(Colors::warning()),
        );
    }
}

/// Se añade de derecha a izquierda: el primer botón queda en el borde. Con poco
/// ancho se omiten los botones que tienen atajo de teclado.
fn right(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    step: &StepInfo,
    actions: &mut Actions,
    compact: bool,
) {
    let panel_open = app.ui.mostrar_explorer_drawer;
    if btn_secondary(ui, "Enunciado")
        .on_hover_text(if panel_open {
            "Ocultar el panel del reto"
        } else {
            "Mostrar el panel del reto"
        })
        .clicked()
    {
        app.ui.mostrar_explorer_drawer = !panel_open;
    }

    let checkable = step.support.is_checkable();
    let busy = app.check.running;
    if checkable {
        let verify = ui
            .add_enabled_ui(!busy, |ui| btn_primary(ui, "Comprobar"))
            .inner
            .on_hover_text("Compila tu código y comprueba si el reto está superado");
        actions.verify |= verify.clicked();
    }

    let run_hint = "Ejecutar con cargo run (Ctrl+Enter)";
    let run = ui
        .add_enabled_ui(!busy, |ui| {
            if checkable {
                btn_secondary(ui, "Ejecutar")
            } else {
                btn_primary(ui, "Ejecutar")
            }
        })
        .inner
        .on_hover_text(run_hint);
    actions.run |= run.clicked();

    if !compact {
        let check = ui
            .add_enabled_ui(!busy, |ui| btn_secondary(ui, "cargo check"))
            .inner
            .on_hover_text("Busca errores y avisos sin ejecutar el programa");
        actions.check |= check.clicked();

        let console_open = app.ui.mostrar_console_drawer;
        if btn_secondary(ui, "Salida").clicked() {
            app.ui.mostrar_console_drawer = !console_open;
        }

        let can_save = app.project.selected_project.is_some();
        let save = ui
            .add_enabled_ui(can_save, |ui| btn_secondary(ui, "Guardar"))
            .inner
            .on_hover_text("Guardar el archivo activo (Ctrl+S)");
        if save.clicked() {
            app.guardar_proyecto_activo();
        }
    }

    if !step.support.starter_code.is_empty() && btn_secondary(ui, "Reiniciar").clicked() {
        let (code, _) = app.obtener_editor_activo_mut();
        *code = step.support.starter_code.to_owned();
    }
}
