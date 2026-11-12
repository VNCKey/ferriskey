use crate::app::AppContext;
use crate::services::process::{captured_text, run_cargo};
use crate::tools::project_explorer::selector::{buscar_ruta_proyecto, obtener_repos_base_dir};
use std::sync::Arc;
use std::sync::atomic::Ordering;

pub fn ejecutar_cargo_run_proyecto(app: &mut AppContext, ctx: &egui::Context) {
    let proj_dir = if let Some(ref proj) = app.project.selected_project {
        buscar_ruta_proyecto(&app.terminal.term_cwd, proj)
    } else {
        obtener_repos_base_dir(&app.terminal.term_cwd)
    };

    let main_rs = proj_dir.join("src/main.rs");
    let lib_rs = proj_dir.join("src/lib.rs");
    let target_file = if main_rs.exists() {
        main_rs
    } else if lib_rs.exists() {
        lib_rs
    } else {
        main_rs.clone()
    };

    // Obtener el código y el búfer de salida de la lección activa
    let codigo_activo = if app.editor.project_editor_path.as_deref() == Some("src/main.rs") {
        app.editor.project_editor_code.clone()
    } else {
        app.obtener_codigo_activo().to_string()
    };
    let output_arc = app.obtener_output_activo();

    if app.project.selected_project.is_some() && target_file.parent().is_some_and(|p| p.exists()) {
        let _ = std::fs::write(&target_file, &codigo_activo);
    }

    if let Ok(mut out) = output_arc.lock() {
        *out = "Compilando y ejecutando con Cargo (cargo run)...".to_string();
    }

    // Abrir inmediatamente la ventana modal flotante centrada en la pantalla
    app.ui
        .show_cargo_output_modal
        .store(true, Ordering::Relaxed);

    let history_arc = Arc::clone(&app.terminal.term_history);
    let ctx_clone = ctx.clone();
    let is_proj = app.project.selected_project.is_some();
    let output_error = Arc::clone(&output_arc);

    let task_result = app.terminal.task_manager.spawn("cargo-run", move || {
        let run_dir = if is_proj && proj_dir.exists() {
            proj_dir.clone()
        } else {
            obtener_repos_base_dir(&proj_dir)
        };
        let output = run_cargo(&["run"], &run_dir);

        match output {
            Ok(out) => {
                let stdout = captured_text(&out.stdout);
                let stderr = captured_text(&out.stderr);
                let mut combined = stdout;
                if !stderr.is_empty() {
                    if !combined.is_empty() {
                        combined.push_str("\n\n");
                    }
                    combined.push_str("[Compilador / Warnings / Errores]:\n");
                    combined.push_str(&stderr);
                }
                if combined.is_empty() {
                    combined = "El programa terminó exitosamente sin salidas.".to_string();
                }
                if let Ok(mut out_lock) = output_arc.lock() {
                    *out_lock = combined;
                }
                if let Ok(mut history) = history_arc.lock() {
                    history.push(format!("$ cargo run (en {})", proj_dir.display()));
                }
            }
            Err(err) => {
                if let Ok(mut out_lock) = output_arc.lock() {
                    *out_lock = format!("Error al ejecutar cargo run: {}", err);
                }
            }
        }
        ctx_clone.request_repaint();
    });
    if let Err(error) = task_result
        && let Ok(mut output) = output_error.lock()
    {
        *output = format!("No se pudo iniciar cargo run: {error}");
    }
}
