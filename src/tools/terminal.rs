use crate::ui::RichTextExt;
use crate::ui::TextSize;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use eframe::egui;

use crate::app::AppContext;
use crate::services::platform;
use crate::services::process::captured_text;
use crate::services::terminal::{
    command_updates_manifest, detect_cargo_new, is_cargo_run, run_shell_command,
};

pub fn mostrar_componente_terminal_3_modos(
    ui: &mut egui::Ui,
    _cmd_predeterminado: &str,
    app: &mut AppContext,
) {
    let mut term_frame = egui::Frame::new();
    term_frame.fill = egui::Color32::from_rgb(11, 15, 22);
    term_frame.inner_margin = egui::Margin::symmetric(14, 12);
    term_frame.corner_radius = egui::CornerRadius::same(4);
    term_frame.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(45, 65, 95));
    term_frame.shadow = egui::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: egui::Color32::from_black_alpha(180),
    };

    term_frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        let salida_progreso = ui.ctx().animate_bool(
            egui::Id::new("terminal_salida_expandida"),
            app.terminal.show_terminal_history,
        );
        let comando_en_ejecucion = app.terminal.term_command_running.load(Ordering::Relaxed)
            || app.terminal.task_manager.is_busy();

        // --- CABECERA DE LA TERMINAL FLOTANTE ---
        ui.horizontal(|ui| {
            let history_len = app
                .terminal
                .term_history
                .lock()
                .map(|h| h.len())
                .unwrap_or(0);
            // Botón Minimizar/mostrar salida (SVG con contador al lado)
            let (hist_rect, hist_resp) =
                ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
            let hist_hovered = hist_resp.hovered();
            let hist_tint = if app.terminal.show_terminal_history {
                egui::Color32::from_rgb(100, 200, 255)
            } else if hist_hovered {
                egui::Color32::WHITE
            } else {
                egui::Color32::from_rgb(160, 180, 205)
            };
            let img_hist = egui::Image::new(crate::assets::icons::SEMI_SELECT)
                .fit_to_exact_size(egui::vec2(18.0, 18.0))
                .tint(hist_tint);
            img_hist.paint_at(ui, hist_rect);
            if hist_resp.clicked() {
                app.terminal.show_terminal_history = !app.terminal.show_terminal_history;
            }
            hist_resp.on_hover_text(format!(
                "{} última salida con transición ({} líneas)",
                if app.terminal.show_terminal_history {
                    "Minimizar"
                } else {
                    "Mostrar"
                },
                history_len
            ));

            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(format!("({})", history_len))
                    .size(TextSize::CAPTION)
                    .color(egui::Color32::from_rgb(120, 145, 175)),
            );
            if comando_en_ejecucion {
                ui.add_space(8.0);
                ui.spinner();
                ui.label(
                    egui::RichText::new("Ejecutando...")
                        .size(TextSize::CAPTION)
                        .color(egui::Color32::from_rgb(255, 205, 80))
                        .monospace(),
                );
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // 1. Botón Cerrar Terminal (SVG)
                let (close_rect, close_resp) =
                    ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
                let close_hovered = close_resp.hovered();
                let close_tint = if close_hovered {
                    egui::Color32::from_rgb(255, 120, 120)
                } else {
                    egui::Color32::from_rgb(160, 175, 195)
                };
                let img_close = egui::Image::new(crate::assets::icons::CLOSE_CIRCLE)
                    .fit_to_exact_size(egui::vec2(18.0, 18.0))
                    .tint(close_tint);
                img_close.paint_at(ui, close_rect);
                if close_resp.clicked() {
                    app.ui.show_terminal_modal = false;
                }
                close_resp.on_hover_text("Cerrar Terminal (Ctrl + T)");

                ui.add_space(10.0);

                // 2. Botón Limpiar Terminal (clean.svg)
                let (clean_rect, clean_resp) =
                    ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
                let clean_hovered = clean_resp.hovered();
                let clean_tint = if clean_hovered {
                    egui::Color32::from_rgb(255, 140, 140)
                } else {
                    egui::Color32::from_rgb(160, 175, 195)
                };
                let img_clean = egui::Image::new(crate::assets::icons::CLEAN)
                    .fit_to_exact_size(egui::vec2(18.0, 18.0))
                    .tint(clean_tint);
                img_clean.paint_at(ui, clean_rect);
                if clean_resp.clicked()
                    && let Ok(mut history) = app.terminal.term_history.lock()
                {
                    history.clear();
                }
                clean_resp.on_hover_text("Limpiar terminal");

                ui.add_space(10.0);

                // 3. Botón Copiar Comando (copy-svgrepo-com.svg)
                let (copy_rect, copy_resp) =
                    ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::click());
                let copy_hovered = copy_resp.hovered();
                let copy_tint = if copy_hovered {
                    egui::Color32::from_rgb(100, 200, 255)
                } else {
                    egui::Color32::from_rgb(160, 175, 195)
                };
                let img_copy = egui::Image::new(crate::assets::icons::COPY)
                    .fit_to_exact_size(egui::vec2(18.0, 18.0))
                    .tint(copy_tint);
                img_copy.paint_at(ui, copy_rect);
                if copy_resp.clicked() {
                    let text_to_copy = if !app.terminal.term_input.trim().is_empty() {
                        app.terminal.term_input.trim().to_string()
                    } else {
                        _cmd_predeterminado.to_string()
                    };
                    ui.ctx().output_mut(|o| {
                        o.commands.push(egui::OutputCommand::CopyText(text_to_copy))
                    });
                }
                copy_resp.on_hover_text("Copiar comando al portapapeles");
            });
        });

        ui.add_space(4.0);

        // Línea de entrada limpia sin marcos ni cajas negras flotantes
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(platform::terminal_prompt(&app.terminal.term_cwd))
                    .emphasis()
                    .color(egui::Color32::from_rgb(255, 160, 50))
                    .monospace()
                    .size(TextSize::BODY),
            );

            let input_response = ui.add_enabled(
                !comando_en_ejecucion,
                egui::TextEdit::singleline(&mut app.terminal.term_input)
                    .frame(egui::Frame::NONE)
                    .font(egui::TextStyle::Monospace)
                    .desired_width(f32::INFINITY),
            );

            // Mantener el foco automático en la terminal continuamente
            if !comando_en_ejecucion {
                input_response.request_focus();
            }

            // Ejecutar comando al presionar Enter
            if !comando_en_ejecucion && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                let cmd_str = app.terminal.term_input.trim().to_string();
                if !cmd_str.is_empty() {
                    ejecutar_comando(app, ui.ctx(), &cmd_str);
                }
                // Mantener foco en el campo de texto tras presionar Enter
                input_response.request_focus();
            }
        });

        // La línea activa queda arriba; debajo se muestra solamente la salida.
        mostrar_historial_terminal(ui, app, salida_progreso);
    });
}

fn mostrar_historial_terminal(ui: &mut egui::Ui, app: &AppContext, progreso: f32) {
    if progreso > 0.001
        && let Ok(history) = app.terminal.term_history.lock()
        && !history.is_empty()
    {
        egui::ScrollArea::vertical()
            // La salida corta ocupa solo lo que necesita; las salidas
            // largas siguen teniendo un límite y usan scroll vertical.
            .max_height(260.0 * progreso)
            .auto_shrink([false, true])
            .id_salt("scroll_terminal_history")
            .stick_to_bottom(true)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                for (idx, line) in history.iter().enumerate() {
                    ui.push_id(idx, |ui| {
                        if line == SEPARADOR {
                            // Divisor real y adaptable al ancho de la
                            // terminal, en lugar de una cadena fija de
                            // caracteres que se corta o queda corta.
                            let (separator_rect, _) = ui.allocate_exact_size(
                                egui::vec2(ui.available_width(), 8.0),
                                egui::Sense::hover(),
                            );
                            let y = separator_rect.center().y;
                            ui.painter().line_segment(
                                [
                                    egui::pos2(separator_rect.left() + 8.0, y),
                                    egui::pos2(separator_rect.right() - 8.0, y),
                                ],
                                egui::Stroke::new(
                                    1.0,
                                    egui::Color32::from_rgba_unmultiplied(255, 160, 50, 135),
                                ),
                            );
                        } else {
                            ui.label(
                                egui::RichText::new(line)
                                    .monospace()
                                    .size(TextSize::SMALL)
                                    .color(egui::Color32::from_rgb(200, 230, 255)),
                            );
                        }
                    });
                }
            });
        ui.add_space(6.0);
    }
}

/// Línea que separa en el historial la salida de un comando de la siguiente.
const SEPARADOR: &str = "────────────────────────────────────────";
const SIN_SALIDA: &str = "El comando terminó sin salidas.";
const NOTA_CARGO_EXPAND: &str = "\n\n💡 Nota: 'cargo expand' requiere la herramienta externa. \
     Puedes instalarla ejecutando:\ncargo install cargo-expand";

/// Añade `lines` al historial compartido y lo cierra con un separador.
fn registrar_en_historial(history: &Mutex<Vec<String>>, lines: impl IntoIterator<Item = String>) {
    if let Ok(mut history) = history.lock() {
        history.extend(lines);
        history.push(SEPARADOR.to_owned());
    }
}

/// Procesa el comando que el usuario acaba de confirmar con Enter.
fn ejecutar_comando(app: &mut AppContext, ctx: &egui::Context, cmd: &str) {
    app.ui
        .show_cargo_output_modal
        .store(false, Ordering::Relaxed);
    app.terminal.show_terminal_history = true;

    // En el Code Lab, solo cargo run abre el panel inferior SALIDA para
    // mostrar el resultado del programa.
    if is_cargo_run(cmd) && app.ui.in_code_lab {
        app.ui.mostrar_console_drawer = true;
        app.ui.show_terminal_modal = false;
    }

    // La terminal funciona como una vista de la última ejecución: el comando
    // actual queda en el prompt y su nueva salida reemplaza la anterior.
    if let Ok(mut history) = app.terminal.term_history.lock() {
        history.clear();
    }

    if cmd == "cd" || cmd.starts_with("cd ") {
        cambiar_directorio(app, cmd[2..].trim());
    } else {
        lanzar_en_segundo_plano(app, ctx, cmd);
    }
}

/// `cd` se resuelve aquí en lugar de en el shell para que el directorio de
/// trabajo persista entre comandos.
fn cambiar_directorio(app: &mut AppContext, target: &str) {
    let cwd = &app.terminal.term_cwd;
    let new_path = match target {
        "" | "~" => platform::home_dir(),
        ".." => cwd.parent().map_or_else(|| cwd.clone(), Path::to_path_buf),
        _ => {
            let candidate = cwd.join(target);
            candidate.canonicalize().unwrap_or(candidate)
        }
    };

    let mensaje = if new_path.is_dir() {
        app.terminal.term_cwd = new_path;
        None
    } else {
        Some(format!("cd: {target}: No existe el directorio"))
    };
    registrar_en_historial(&app.terminal.term_history, mensaje);
}

/// Ejecuta `cmd` en un hilo aparte para no congelar la interfaz.
fn lanzar_en_segundo_plano(app: &mut AppContext, ctx: &egui::Context, cmd: &str) {
    let history = Arc::clone(&app.terminal.term_history);
    let output = app.obtener_output_activo();
    let running = Arc::clone(&app.terminal.term_command_running);
    let pending_project = Arc::clone(&app.terminal.term_pending_project);
    let pending_manifest = Arc::clone(&app.terminal.term_pending_manifest);
    let cwd = app.terminal.term_cwd.clone();
    let cmd = cmd.to_owned();
    let ctx = ctx.clone();
    let es_cargo = cmd.starts_with("cargo ");
    let cargo_new_event = detect_cargo_new(&cmd, &cwd);
    let reload_manifest = command_updates_manifest(&cmd);

    if es_cargo && let Ok(mut out) = output.lock() {
        *out = "Compilando con Cargo...".to_owned();
    }
    running.store(true, Ordering::Relaxed);

    let history_on_error = Arc::clone(&history);
    let running_on_error = Arc::clone(&running);
    let spawned = app
        .terminal
        .task_manager
        .spawn("terminal-command", move || {
            match run_shell_command(&cmd, &cwd) {
                Ok(result) => {
                    let succeeded = result.status.success();

                    if let Some((project_dir, project_name, is_lib)) = cargo_new_event {
                        let project_dir =
                            std::fs::canonicalize(&project_dir).unwrap_or(project_dir);
                        if succeeded
                            && project_dir.join("Cargo.toml").is_file()
                            && let Ok(mut pending) = pending_project.lock()
                        {
                            *pending = Some((project_dir, project_name, is_lib));
                        }
                    }

                    let manifest_path = cwd.join("Cargo.toml");
                    if reload_manifest
                        && succeeded
                        && manifest_path.is_file()
                        && let Ok(mut pending) = pending_manifest.lock()
                    {
                        *pending = Some(manifest_path);
                    }

                    let stdout = captured_text(&result.stdout);
                    let stderr = captured_text(&result.stderr);
                    let sin_salida = stdout.trim().is_empty() && stderr.trim().is_empty();
                    registrar_en_historial(
                        &history,
                        stdout
                            .lines()
                            .chain(stderr.lines())
                            .chain(sin_salida.then_some(SIN_SALIDA))
                            .map(str::to_owned),
                    );

                    // El cuadro de salida dedicado refleja los comandos de Cargo.
                    if es_cargo && let Ok(mut out) = output.lock() {
                        *out = salida_de_cargo(&cmd, stdout, &stderr);
                    }
                }
                Err(error) => {
                    registrar_en_historial(&history, [format!("Error ejecutando comando: {error}")])
                }
            }
            running.store(false, Ordering::Relaxed);
            ctx.request_repaint();
        });

    if let Err(error) = spawned {
        running_on_error.store(false, Ordering::Relaxed);
        registrar_en_historial(
            &history_on_error,
            [format!("No se pudo iniciar el comando: {error}")],
        );
    }
}

/// Texto que muestra el panel SALIDA tras un comando de Cargo.
fn salida_de_cargo(cmd: &str, stdout: String, stderr: &str) -> String {
    let mut combined = stdout;
    if !stderr.is_empty() {
        if !combined.is_empty() {
            combined.push_str("\n\n");
        }
        combined.push_str("[Errores/Warnings]:\n");
        combined.push_str(stderr);

        let falta_cargo_expand = cmd.starts_with("cargo expand")
            && (stderr.contains("no such command") || stderr.contains("not found"));
        if falta_cargo_expand {
            combined.push_str(NOTA_CARGO_EXPAND);
        }
    }
    if combined.is_empty() {
        combined.push_str(SIN_SALIDA);
    }
    combined
}

#[cfg(test)]
mod tests {
    use super::{NOTA_CARGO_EXPAND, SIN_SALIDA, salida_de_cargo};

    #[test]
    fn cargo_output_combines_stdout_and_stderr() {
        let salida = salida_de_cargo("cargo run", "hola".to_owned(), "warning: x");
        assert_eq!(salida, "hola\n\n[Errores/Warnings]:\nwarning: x");
    }

    #[test]
    fn empty_cargo_output_is_reported() {
        assert_eq!(
            salida_de_cargo("cargo check", String::new(), ""),
            SIN_SALIDA
        );
    }

    #[test]
    fn missing_cargo_expand_adds_install_hint() {
        let salida = salida_de_cargo("cargo expand", String::new(), "error: no such command");
        assert!(salida.ends_with(NOTA_CARGO_EXPAND));
    }
}
