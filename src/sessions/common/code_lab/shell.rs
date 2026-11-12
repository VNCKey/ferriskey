use crate::app::AppContext;
use crate::services::runner::ejecutar_codigo_cargo_run;
use crate::sessions::common::code_lab::drawer::mostrar_drawer_codelab;
use crate::sessions::common::code_lab::toolbar::{
    boton_guardar_toolbar, boton_guia_destacado, boton_icono_toolbar, boton_icono_toolbar_estado,
};
use crate::tools::project_explorer::selector::{
    buscar_ruta_proyecto, mostrar_selector_proyectos_estandar_con_archivo_activo,
    pintar_icono_badge_tile,
};
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use crate::ui::code_editor::syntax_layouter;
use crate::ui::console::formatear_salida_consola;
use eframe::egui;
use std::path::Path;

/// Parámetros con los que una sesión abre el shell del Code Lab.
pub struct CodeLabConfig {
    /// Prefijo único de la sesión para los identificadores de egui.
    pub key: &'static str,
    pub drawer_open: bool,
    pub drawer_tab: usize,
    pub output_open: bool,
    pub navigation_step: usize,
    pub navigation_total: usize,
}

/// Lo que el usuario cambió en el shell durante este frame.
#[derive(Clone, Copy)]
pub struct CodeLabState {
    pub drawer_open: bool,
    pub drawer_tab: usize,
    pub output_open: bool,
    pub navigation_delta: i8,
}

pub fn mostrar_code_lab_shell<F>(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    mut config: CodeLabConfig,
    content: F,
) -> CodeLabState
where
    F: FnOnce(&mut egui::Ui, &mut AppContext, egui::Color32, egui::Color32),
{
    let orange = egui::Color32::from_rgb(255, 180, 80);
    let cyan = egui::Color32::from_rgb(100, 200, 255);
    let mut drawer_open = config.drawer_open;
    let mut drawer_tab = config.drawer_tab.min(1);
    let mut output_open = config.output_open;

    let syntax_set = app.editor.syntax_set.clone();
    let theme = app.editor.theme_set.themes[crate::ui::palette::syntax_theme()].clone();

    // --- CONTENEDOR PRINCIPAL A PANTALLA COMPLETA 100% EDGE-TO-EDGE ---
    let mut main_frame = egui::Frame::new();
    main_frame.fill = egui::Color32::from_rgb(10, 14, 22);
    main_frame.stroke = egui::Stroke::NONE;
    main_frame.corner_radius = egui::CornerRadius::ZERO;
    main_frame.inner_margin = egui::Margin {
        left: 0,  // 0px para que los paneles (terminal) vayan de borde a borde exacto
        right: 0, // Pegado 100% al borde derecho para el scrollbar
        top: 6,
        bottom: 0, // Al ras del footer (status_bar) sin margen inferior
    };

    main_frame.show(ui, |ui| {
        ui.set_width(ui.available_width());

        let mut run_clicked = false;

        // 1. TOOLBAR SUPERIOR DEL EDITOR (Selector + Ejecutar + Consola + Explorador)
        ui.horizontal(|ui| {
            ui.add_space(10.0);
            ui.spacing_mut().item_spacing.x = 8.0;

            // Selector de Proyecto y Archivos a la izquierda
            let active_file = app.project.selected_file.clone();
            // El shell decide el buffer según la ruta activa. Así todas las
            // sesiones comparten el mismo selector sin compartir contenido.
            mostrar_selector_proyectos_estandar_con_archivo_activo(
                ui,
                &mut app.project.selected_project,
                active_file.as_deref(),
                &mut app.terminal.term_cwd,
                &format!("combo_proyectos_{}_codelab", config.key),
                &mut app.buffers.get_mut(app.ui.ruta_actual).code,
            );

            // Botón de Archivos / Explorador de Proyecto: SIEMPRE VISIBLE para abrir la barra
            // lateral derecha (Explorador)
            ui.add_space(2.0);
            let explorador_abierto = drawer_open && drawer_tab == 1;
            let img_file = egui::Image::new(crate::assets::icons::FILE)
                .fit_to_exact_size(egui::Vec2::new(15.0, 15.0));
            let btn_file = pintar_icono_badge_tile(
                ui,
                img_file,
                explorador_abierto,
                cyan,
                "Abrir Explorador de Archivos en Panel Lateral",
            );

            if btn_file.clicked() {
                if explorador_abierto {
                    drawer_open = false;
                } else {
                    drawer_open = true;
                    drawer_tab = 1; // Seleccionar pestaña Explorador
                }
            }

            // 1. Botón Ejecutar (play-svgrepo-com.svg con iluminación interactiva Cyan en hover)
            let img_play = egui::Image::new(crate::assets::icons::PLAY)
                .fit_to_exact_size(egui::Vec2::new(14.0, 14.0));
            let cargo_project_available =
                app.project
                    .selected_project
                    .as_deref()
                    .is_some_and(|project| {
                        let project_dir = buscar_ruta_proyecto(&app.terminal.term_cwd, project);
                        project_dir.is_dir() && project_dir.join("Cargo.toml").is_file()
                    });
            let btn_run = boton_icono_toolbar_estado(
                ui,
                img_play,
                false,
                cyan,
                cargo_project_available,
                if cargo_project_available {
                    "Ejecutar Código (F5 / Ctrl+Enter)"
                } else {
                    "Selecciona un proyecto Cargo para ejecutar"
                },
            );

            if cargo_project_available && btn_run.clicked() {
                run_clicked = true;
                output_open = true;
            }

            ui.add_space(2.0);

            // 2. Botón de Salida (terminal-svgrepo-com.svg con iluminación interactiva Cyan en
            // hover)
            let console_abierta = output_open;
            let img_terminal = egui::Image::new(crate::assets::icons::TERMINAL)
                .fit_to_exact_size(egui::Vec2::new(15.0, 15.0));
            let btn_console = boton_icono_toolbar(
                ui,
                img_terminal,
                console_abierta,
                cyan,
                if console_abierta {
                    "Ocultar Salida"
                } else {
                    "Mostrar Salida"
                },
            );

            if btn_console.clicked() {
                output_open = !output_open;
            }

            // Guardado explícito del archivo que está abierto en el editor.
            ui.add_space(2.0);
            let guardar_habilitado = app.project.selected_project.is_some();
            let guardar_resp = boton_guardar_toolbar(ui, guardar_habilitado, orange)
                .on_hover_text("Guardar archivo activo (Ctrl + S)");
            if guardar_resp.clicked() {
                app.guardar_proyecto_activo();
            }

            if !app.editor.project_editor_status.is_empty() {
                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new(&app.editor.project_editor_status)
                        .size(TextSize::CAPTION)
                        .color(egui::Color32::from_rgb(255, 190, 90)),
                );
            }

            // --- Espaciador elástico seguro hacia la derecha ---
            let drawer_activo = drawer_open;
            let available_w = ui.available_width();
            let needed_for_btn = 32.0 + 10.0;
            if available_w > needed_for_btn {
                ui.add_space(available_w - needed_for_btn);
            }

            // Botón único en el extremo derecho para abrir/cerrar el Panel Lateral (con las
            // pestañas de Reto y Explorador)
            let img_panel = egui::Image::new(
                crate::assets::icons::DESIGN_DISTRIBUTION_OF_ELEMENTS_OF_AN_ARTICLE,
            )
            .fit_to_exact_size(egui::Vec2::new(15.0, 15.0));
            let btn_panel = if drawer_activo {
                boton_icono_toolbar(ui, img_panel, true, cyan, "Ocultar Panel Lateral")
            } else {
                boton_guia_destacado(
                    ui,
                    img_panel,
                    orange,
                    "Abrir Panel Lateral (Instrucciones del Reto y Explorador)",
                )
            };

            if btn_panel.clicked() {
                drawer_open = !drawer_open;
            }
        });

        ui.add_space(5.0);
        let sep_y = ui.cursor().top();
        ui.data_mut(|d| d.insert_temp(egui::Id::new((config.key, "editor_toolbar_sep_y")), sep_y));
        let frame_rect = ui.max_rect();
        // Línea divisoria horizontal de borde a borde exterior exacto
        ui.painter().line_segment(
            [
                egui::pos2(frame_rect.min.x, sep_y),
                egui::pos2(frame_rect.max.x, sep_y),
            ],
            egui::Stroke::new(1.0, egui::Color32::from_rgb(45, 65, 95)),
        );
        ui.add_space(5.0);

        // 2. EJECUCIÓN DEL CÓDIGO CON CARGO RUN
        let output_arc = app.obtener_output_activo();

        if run_clicked {
            *output_arc.lock().unwrap() =
                "Compilando y ejecutando con Cargo (cargo run)...".to_string();
            output_open = true;

            let proj_dir = app.project.selected_project.as_deref().map(|proj| {
                crate::tools::project_explorer::selector::buscar_ruta_proyecto(
                    &app.terminal.term_cwd,
                    proj,
                )
            });

            let code_clone = app.obtener_codigo_activo().to_string();
            let out_clone = std::sync::Arc::clone(&output_arc);
            let out_error = std::sync::Arc::clone(&output_arc);
            let ctx = ui.ctx().clone();
            let task_result = app
                .terminal
                .task_manager
                .spawn("cargo-run-codelab", move || {
                    let res = ejecutar_codigo_cargo_run(&code_clone, proj_dir.as_deref());
                    *out_clone.lock().unwrap() = res;
                    ctx.request_repaint();
                });
            if let Err(error) = task_result
                && let Ok(mut output) = out_error.lock()
            {
                *output = format!("No se pudo iniciar cargo run: {error}");
            }
        }

        let editor_extension = app
            .project
            .selected_file
            .as_deref()
            .and_then(|file| Path::new(file).extension().and_then(|ext| ext.to_str()))
            .unwrap_or("rs")
            .to_string();
        let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap_width: f32| {
            syntax_layouter(
                ui,
                text.as_str(),
                wrap_width,
                &syntax_set,
                &theme,
                &editor_extension,
            )
        };

        let output_text = output_arc.lock().unwrap().clone();
        // La visibilidad depende del usuario, no de si la salida tiene texto:
        // limpiar el resultado no debe cerrar ni encoger el panel.
        let mut console_open = output_open;
        let prev_console_open = console_open;
        let mut cerrar_console = false;

        // 2. PANEL DE SALIDA DEL CODE LAB (ANIMACIÓN NATIVA SHOW_COLLAPSIBLE)
        egui::Panel::bottom(egui::Id::new((config.key, "terminal_panel")))
            .frame(
                egui::Frame::new()
                    .fill(egui::Color32::from_rgb(9, 12, 17))
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(38, 52, 75)))
                    .inner_margin(egui::Margin::ZERO)
                    .corner_radius(egui::CornerRadius::ZERO),
            )
            .default_size(200.0)
            .size_range(100.0..=480.0)
            .resizable(true)
            .show_collapsible(ui, &mut console_open, |ui| {
                let header_h = 30.0;

                // Cabecera integrada tipo terminal estilo VS Code (Centrado vertical flex)
                let header_frame = egui::Frame::new()
                    .fill(egui::Color32::from_rgb(13, 17, 24))
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(26, 36, 52)))
                    .inner_margin(egui::Margin {
                        left: 14,
                        right: 8,
                        top: 0,
                        bottom: 0,
                    });

                header_frame.show(ui, |ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(ui.available_width(), header_h),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            // Título del panel de resultados (centrado vertical exacto)
                            ui.label(
                                egui::RichText::new("SALIDA")
                                    .emphasis()
                                    .size(TextSize::CAPTION)
                                    .color(egui::Color32::from_rgb(190, 205, 225)),
                            );

                            ui.add_space(8.0);

                            // Badge pill de estado integrado
                            let es_ejecutando = output_text.starts_with("Compilando")
                                || output_text == "Ejecutando...";
                            let es_error = output_text.contains("error[E")
                                || output_text.contains("error:")
                                || output_text.contains("Error ejecutando")
                                || output_text.contains("Error creando")
                                || output_text.contains("Error guardando");
                            let mostrar_badge = es_ejecutando || es_error;

                            let (
                                badge_bg,
                                badge_stroke,
                                badge_text,
                                badge_color,
                                dot_core_color,
                                dot_halo_color,
                            ) = if es_ejecutando {
                                (
                                    egui::Color32::from_rgb(38, 28, 10),
                                    egui::Color32::from_rgb(85, 60, 20),
                                    "Compilando...",
                                    egui::Color32::from_rgb(255, 205, 80),
                                    egui::Color32::from_rgb(255, 210, 90),
                                    egui::Color32::from_rgba_unmultiplied(255, 205, 80, 50),
                                )
                            } else if es_error {
                                (
                                    egui::Color32::from_rgb(42, 16, 18),
                                    egui::Color32::from_rgb(95, 32, 36),
                                    "Salida con errores",
                                    egui::Color32::from_rgb(255, 115, 115),
                                    egui::Color32::from_rgb(255, 110, 110),
                                    egui::Color32::from_rgba_unmultiplied(255, 90, 90, 50),
                                )
                            } else {
                                // FerrisPE Signature Rust Orange Palette
                                (
                                    egui::Color32::from_rgb(34, 18, 8),
                                    egui::Color32::from_rgb(95, 48, 16),
                                    "",
                                    egui::Color32::from_rgb(255, 180, 80),
                                    egui::Color32::from_rgb(255, 155, 45),
                                    egui::Color32::from_rgba_unmultiplied(255, 150, 40, 50),
                                )
                            };

                            let badge_frame = egui::Frame::new()
                                .fill(badge_bg)
                                .stroke(egui::Stroke::new(1.0, badge_stroke))
                                .corner_radius(egui::CornerRadius::same(3))
                                .inner_margin(egui::Margin::symmetric(7, 3));

                            if mostrar_badge {
                                badge_frame.show(ui, |ui| {
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(ui.available_width(), 16.0),
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            ui.spacing_mut().item_spacing.x = 6.0;
                                            let (dot_rect, _) = ui.allocate_exact_size(
                                                egui::vec2(8.0, 8.0),
                                                egui::Sense::hover(),
                                            );
                                            // Halo suave exterior
                                            ui.painter().circle_filled(
                                                dot_rect.center(),
                                                4.0,
                                                dot_halo_color,
                                            );
                                            // Núcleo brillante
                                            ui.painter().circle_filled(
                                                dot_rect.center(),
                                                2.8,
                                                dot_core_color,
                                            );

                                            ui.label(
                                                egui::RichText::new(badge_text)
                                                    .size(TextSize::CAPTION)
                                                    .emphasis()
                                                    .color(badge_color),
                                            );
                                        },
                                    );
                                });
                            }

                            // Acciones a la derecha
                            ui.scope_builder(
                                egui::UiBuilder::new()
                                    .id(egui::Id::new("terminal_header_actions"))
                                    .layout(egui::Layout::right_to_left(egui::Align::Center)),
                                |ui| {
                                    ui.add_space(4.0);

                                    // 1. Botón Cerrar (close-bold-svgrepo-com.svg)
                                    let (close_rect, close_resp) = ui.allocate_exact_size(
                                        egui::vec2(22.0, 22.0),
                                        egui::Sense::click(),
                                    );
                                    let close_hovered = close_resp.hovered();
                                    if close_hovered {
                                        ui.painter().rect_filled(
                                            close_rect,
                                            egui::CornerRadius::same(3),
                                            egui::Color32::from_rgba_unmultiplied(
                                                255, 255, 255, 22,
                                            ),
                                        );
                                    }
                                    let close_color = if close_hovered {
                                        egui::Color32::WHITE
                                    } else {
                                        egui::Color32::from_rgb(150, 165, 185)
                                    };
                                    let img_close =
                                        egui::Image::new(crate::assets::icons::CLOSE_BOLD)
                                            .fit_to_exact_size(egui::vec2(12.0, 12.0))
                                            .tint(close_color);
                                    img_close.paint_at(
                                        ui,
                                        egui::Rect::from_center_size(
                                            close_rect.center(),
                                            egui::vec2(12.0, 12.0),
                                        ),
                                    );
                                    if close_resp.on_hover_text("Cerrar terminal").clicked() {
                                        cerrar_console = true;
                                    }

                                    ui.add_space(2.0);

                                    // 2. Botón Minimizar (semi-select-svgrepo-com.svg)
                                    let (min_rect, min_resp) = ui.allocate_exact_size(
                                        egui::vec2(22.0, 22.0),
                                        egui::Sense::click(),
                                    );
                                    let min_hovered = min_resp.hovered();
                                    if min_hovered {
                                        ui.painter().rect_filled(
                                            min_rect,
                                            egui::CornerRadius::same(3),
                                            egui::Color32::from_rgba_unmultiplied(
                                                255, 255, 255, 22,
                                            ),
                                        );
                                    }
                                    let min_color = if min_hovered {
                                        egui::Color32::WHITE
                                    } else {
                                        egui::Color32::from_rgb(150, 165, 185)
                                    };
                                    let img_min =
                                        egui::Image::new(crate::assets::icons::SEMI_SELECT)
                                            .fit_to_exact_size(egui::vec2(12.0, 12.0))
                                            .tint(min_color);
                                    img_min.paint_at(
                                        ui,
                                        egui::Rect::from_center_size(
                                            min_rect.center(),
                                            egui::vec2(12.0, 12.0),
                                        ),
                                    );
                                    if min_resp
                                        .on_hover_text("Minimizar terminal con transición")
                                        .clicked()
                                    {
                                        cerrar_console = true;
                                    }

                                    ui.add_space(6.0);

                                    // 3. Botón Copiar salida (copy-document-svgrepo-com.svg)
                                    let (copy_rect, copy_resp) = ui.allocate_exact_size(
                                        egui::vec2(22.0, 22.0),
                                        egui::Sense::click(),
                                    );
                                    let copy_hovered = copy_resp.hovered();
                                    if copy_hovered {
                                        ui.painter().rect_filled(
                                            copy_rect,
                                            egui::CornerRadius::same(3),
                                            egui::Color32::from_rgba_unmultiplied(
                                                255, 255, 255, 22,
                                            ),
                                        );
                                    }
                                    let copy_color = if copy_hovered {
                                        egui::Color32::WHITE
                                    } else {
                                        egui::Color32::from_rgb(150, 165, 185)
                                    };
                                    let img_copy =
                                        egui::Image::new(crate::assets::icons::COPY_DOCUMENT)
                                            .fit_to_exact_size(egui::vec2(13.0, 13.0))
                                            .tint(copy_color);
                                    img_copy.paint_at(
                                        ui,
                                        egui::Rect::from_center_size(
                                            copy_rect.center(),
                                            egui::vec2(13.0, 13.0),
                                        ),
                                    );
                                    if copy_resp
                                        .on_hover_text("Copiar salida al portapapeles")
                                        .clicked()
                                    {
                                        ui.ctx().copy_text(output_text.clone());
                                    }

                                    ui.add_space(2.0);

                                    // 4. Botón Limpiar consola (coffee-svgrepo-com.svg)
                                    let (clear_rect, clear_resp) = ui.allocate_exact_size(
                                        egui::vec2(22.0, 22.0),
                                        egui::Sense::click(),
                                    );
                                    let clear_hovered = clear_resp.hovered();
                                    if clear_hovered {
                                        ui.painter().rect_filled(
                                            clear_rect,
                                            egui::CornerRadius::same(3),
                                            egui::Color32::from_rgba_unmultiplied(
                                                255, 255, 255, 22,
                                            ),
                                        );
                                    }
                                    let clear_color = if clear_hovered {
                                        egui::Color32::WHITE
                                    } else {
                                        egui::Color32::from_rgb(150, 165, 185)
                                    };
                                    let img_coffee = egui::Image::new(crate::assets::icons::COFFEE)
                                        .fit_to_exact_size(egui::vec2(13.0, 13.0))
                                        .tint(clear_color);
                                    img_coffee.paint_at(
                                        ui,
                                        egui::Rect::from_center_size(
                                            clear_rect.center(),
                                            egui::vec2(13.0, 13.0),
                                        ),
                                    );
                                    if clear_resp
                                        .on_hover_text("Limpiar únicamente la salida")
                                        .clicked()
                                    {
                                        *output_arc.lock().unwrap() = String::new();
                                    }
                                },
                            );
                        },
                    );
                });

                // Cuerpo de la terminal con salida scrolleable
                egui::Frame::new()
                    .inner_margin(egui::Margin {
                        left: 14,
                        right: 10,
                        top: 8,
                        bottom: 8,
                    })
                    .show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                if output_text == "Ejecutando..." || output_text == "Compilando..."
                                {
                                    ui.label(
                                        egui::RichText::new(&output_text)
                                            .color(egui::Color32::YELLOW)
                                            .monospace(),
                                    );
                                } else if let Some(idx) = output_text.find("[Errores/Warnings]:\n")
                                {
                                    let (stdout, stderr) = output_text.split_at(idx);
                                    if !stdout.is_empty() {
                                        ui.label(formatear_salida_consola(stdout, false));
                                        ui.add_space(4.0);
                                        ui.separator();
                                        ui.add_space(4.0);
                                    }
                                    let solo_error = stderr
                                        .strip_prefix("[Errores/Warnings]:\n")
                                        .unwrap_or(stderr);
                                    ui.label(formatear_salida_consola(solo_error, true));
                                } else if output_text.starts_with("Error") {
                                    ui.label(formatear_salida_consola(&output_text, true));
                                } else {
                                    ui.label(formatear_salida_consola(&output_text, false));
                                }
                            });
                    });
            });

        if cerrar_console || console_open != prev_console_open {
            output_open = console_open && !cerrar_console;
        }

        let drawer_is_open = drawer_open;

        // 3. CUERPO DEL EDITOR DE CÓDIGO (OCUPA EL ESPACIO DISPONIBLE RESTANTE)
        let (code_ref, _) = app.obtener_editor_activo_mut();
        let code_max_h = ui.available_height();

        // Personalización de la barra de scroll (Pegada al ras en el extremo derecho, 0px margen)
        let old_style = (**ui.style()).clone();
        ui.style_mut().spacing.scroll.floating = false;
        ui.style_mut().spacing.scroll.bar_width = 8.0;
        ui.style_mut().spacing.scroll.bar_inner_margin = 0.0;
        ui.style_mut().spacing.scroll.bar_outer_margin = 0.0;
        ui.style_mut().visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(45, 60, 85);
        ui.style_mut().visuals.widgets.inactive.bg_stroke = egui::Stroke::NONE;
        ui.style_mut().visuals.widgets.inactive.corner_radius = egui::CornerRadius::ZERO;
        ui.style_mut().visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(60, 85, 120);
        ui.style_mut().visuals.widgets.hovered.bg_stroke = egui::Stroke::NONE;
        ui.style_mut().visuals.widgets.hovered.corner_radius = egui::CornerRadius::ZERO;
        ui.style_mut().visuals.widgets.active.bg_fill = egui::Color32::from_rgb(80, 115, 160);
        ui.style_mut().visuals.widgets.active.bg_stroke = egui::Stroke::NONE;
        ui.style_mut().visuals.widgets.active.corner_radius = egui::CornerRadius::ZERO;

        let pointer_over_drawer = drawer_is_open
            && ui.ctx().pointer_latest_pos().is_some_and(|pos| {
                let bounds = ui.max_rect();
                let default_w = 650.0_f32;
                let drawer_width_id = egui::Id::new(format!("{}_drawer_custom_width", config.key));
                let target_drawer_width =
                    ui.data_mut(|d| d.get_temp::<f32>(drawer_width_id).unwrap_or(default_w));
                pos.x >= (bounds.max.x - target_drawer_width)
            });

        egui::ScrollArea::vertical()
            .id_salt((config.key, "codelab_editor"))
            .vscroll(!pointer_over_drawer)
            .max_height(code_max_h)
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .show(ui, |ui| {
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
                    ui.add_space(10.0);
                    // Generación dinámica de la columna de números de línea
                    let num_lines = code_ref.split('\n').count().max(1);
                    let mut line_numbers = String::new();
                    for i in 1..=num_lines {
                        use std::fmt::Write;
                        let _ = writeln!(line_numbers, "{:>2}", i);
                    }

                    // Columna de numeración (Gutter)
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(line_numbers.trim_end())
                                .font(egui::FontId::monospace(TextSize::BODY))
                                .color(egui::Color32::from_rgb(85, 105, 135)),
                        )
                        .selectable(false),
                    );

                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(4.0);

                    ui.add(
                        egui::TextEdit::multiline(code_ref)
                            .frame(egui::Frame::NONE)
                            .layouter(&mut layouter)
                            .code_editor()
                            .desired_width(ui.available_width())
                            .lock_focus(true),
                    );
                });
            });

        ui.set_style(old_style);

        // El atajo se procesa dentro del editor para que funcione aunque el
        // TextEdit tenga el foco y el evento de teclado ya esté siendo usado.
        let guardar_por_atajo = ui.ctx().input_mut(|input| {
            input.consume_shortcut(&egui::KeyboardShortcut::new(
                egui::Modifiers::CTRL,
                egui::Key::S,
            ))
        });
        if guardar_por_atajo && app.project.selected_project.is_some() {
            app.guardar_proyecto_activo();
        }
    });

    config.drawer_open = drawer_open;
    config.drawer_tab = drawer_tab;
    let (drawer_open, drawer_tab, navigation_delta) =
        mostrar_drawer_codelab(ui, app, config, content);

    CodeLabState {
        drawer_open,
        drawer_tab,
        output_open,
        navigation_delta,
    }
}
