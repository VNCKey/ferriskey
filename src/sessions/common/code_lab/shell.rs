//! Maquetación del Code Lab: encabezado único arriba; lista de retos, editor
//! con su salida y panel del reto debajo.

use eframe::egui;

use super::side_panel::Navigation;
use super::{CodeLab, StepInfo, editor, header, output, side_panel, steps};
use crate::app::AppContext;
use crate::app::state::Target;
use crate::core::progress::Progress;
use crate::services::runner::ejecutar_codigo_cargo_run;
use crate::tools::project_explorer::selector::buscar_ruta_proyecto;

/// Ancho útil por debajo del cual se oculta la lista de retos.
const COMPACT_WIDTH: f32 = 960.0;

/// Dibuja el Code Lab completo. `content` pinta el enunciado del reto actual.
pub fn mostrar_code_lab_shell(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    lab: &mut CodeLab,
    key: &'static str,
    steps: &[StepInfo],
    content: impl FnOnce(&mut egui::Ui, &mut AppContext, usize),
) {
    let Some(current) = steps.get(lab.step) else {
        return;
    };

    // Los paneles se reservan de fuera hacia dentro; el editor ocupa el resto.
    load_starter_code(app, lab, current);
    app.recoger_comprobacion();
    if app.check.running {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(120));
    }

    let actions = header::show(ui, app, key, current);
    // Con poco ancho no caben lista de retos, editor y enunciado a la vez: la
    // lista se oculta y se navega con Anterior/Siguiente.
    let goto = if ui.available_width() < COMPACT_WIDTH {
        None
    } else {
        steps::show(ui, app, lab, key, steps)
    };
    let navigation = side_panel::show(ui, app, lab, key, steps, content);
    output::show(ui, app, key);
    editor::show(ui, app, key);

    if actions.run {
        launch_run(ui, app);
    }
    if actions.check {
        app.lanzar_comprobacion(ui.ctx(), None);
    }
    if actions.verify {
        let target = Target {
            session: key,
            step: lab.step,
            total: steps.len(),
            expects: current.support.expects,
        };
        app.lanzar_comprobacion(ui.ctx(), Some(target));
    }
    if actions.theory {
        app.ui.volver_a_teoria = true;
    }
    if let Some(index) = goto {
        lab.go_to(index.min(steps.len() - 1));
    }
    if apply_navigation(lab, &mut app.progress, key, navigation, steps.len()) {
        app.guardar_progreso();
    }
}

/// Al abrir un reto con código inicial, lo pone en el editor si está vacío.
/// Se hace una sola vez por visita para no volver a rellenarlo si el
/// estudiante borra el código a propósito.
fn load_starter_code(app: &mut AppContext, lab: &mut CodeLab, current: &StepInfo) {
    if lab.starter_for == Some(lab.step) {
        return;
    }
    lab.starter_for = Some(lab.step);
    let starter = current.support.starter_code;
    if !starter.is_empty() && app.obtener_codigo_activo().trim().is_empty() {
        let (code, _) = app.obtener_editor_activo_mut();
        *code = starter.to_owned();
    }
}

/// Mueve el reto actual y marca como superado el que se deja atrás al avanzar.
/// Devuelve `true` si el progreso cambió y conviene guardarlo.
fn apply_navigation(
    lab: &mut CodeLab,
    progress: &mut Progress,
    key: &str,
    navigation: Navigation,
    total: usize,
) -> bool {
    let last = total.saturating_sub(1);
    match navigation {
        Some(-1) => {
            lab.go_to(lab.step.saturating_sub(1));
            false
        }
        Some(1) => {
            let changed = progress.mark_done(key, lab.step, total);
            lab.go_to((lab.step + 1).min(last));
            changed
        }
        _ => false,
    }
}

/// Lanza `cargo run` en segundo plano y deja el resultado en la salida activa.
fn launch_run(ui: &egui::Ui, app: &mut AppContext) {
    let output = app.obtener_output_activo();
    if let Ok(mut text) = output.lock() {
        *text = "Compilando y ejecutando con Cargo (cargo run)...".to_owned();
    }
    app.ui.mostrar_console_drawer = true;

    let project_dir = app
        .project
        .selected_project
        .as_deref()
        .map(|project| buscar_ruta_proyecto(&app.terminal.term_cwd, project));
    let code = app.obtener_codigo_activo().to_owned();
    let result = std::sync::Arc::clone(&output);
    let on_error = std::sync::Arc::clone(&output);
    let ctx = ui.ctx().clone();

    let task = app
        .terminal
        .task_manager
        .spawn("cargo-run-codelab", move || {
            let text = ejecutar_codigo_cargo_run(&code, project_dir.as_deref());
            if let Ok(mut output) = result.lock() {
                *output = text;
            }
            ctx.request_repaint();
        });
    if let Err(error) = task
        && let Ok(mut output) = on_error.lock()
    {
        *output = format!("No se pudo iniciar cargo run: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::{CodeLab, Progress, apply_navigation};

    #[test]
    fn next_marks_the_step_done_and_previous_does_not() {
        let mut lab = CodeLab::default();
        let mut progress = Progress::default();
        assert!(apply_navigation(
            &mut lab,
            &mut progress,
            "demo",
            Some(1),
            3
        ));
        assert_eq!(lab.step, 1);
        assert!(progress.is_done("demo", 0));

        assert!(!apply_navigation(
            &mut lab,
            &mut progress,
            "demo",
            Some(-1),
            3
        ));
        assert_eq!(lab.step, 0);
        assert_eq!(progress.done_count("demo"), 1);
    }

    #[test]
    fn navigation_stays_within_the_steps() {
        let mut lab = CodeLab::default();
        let mut progress = Progress::default();
        apply_navigation(&mut lab, &mut progress, "demo", Some(-1), 2);
        assert_eq!(lab.step, 0);
        apply_navigation(&mut lab, &mut progress, "demo", Some(1), 2);
        apply_navigation(&mut lab, &mut progress, "demo", Some(1), 2);
        assert_eq!(lab.step, 1);
        assert!(progress.is_finished("demo"));
    }
}
