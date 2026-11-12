use crate::services::projects::ProjectService;
use crate::tools::project_explorer::{FileTreeContext, build_file_tree, render_file_tree};
use crate::ui::RichTextExt;
use crate::ui::TextSize;

pub(crate) fn obtener_repos_base_dir(term_cwd: &std::path::Path) -> std::path::PathBuf {
    ProjectService::repositories_dir(term_cwd)
}

pub fn buscar_ruta_proyecto(base_path: &std::path::Path, proj_name: &str) -> std::path::PathBuf {
    ProjectService::resolve_project_dir(base_path, proj_name)
}

pub fn listar_proyectos_cargo(base_path: &std::path::Path) -> Vec<String> {
    ProjectService::list_projects(base_path)
}

pub fn listar_archivos_proyecto(proj_dir: &std::path::Path) -> Vec<String> {
    ProjectService::list_files(proj_dir)
}

/// Variante del selector que conserva el archivo activo del editor sin mostrar
/// un segundo selector de archivos en la barra de herramientas.
pub fn mostrar_selector_proyectos_estandar_con_archivo_activo(
    ui: &mut egui::Ui,
    selected_project: &mut Option<String>,
    active_file: Option<&str>,
    term_cwd: &mut std::path::PathBuf,
    combo_id: &str,
    code_target: &mut String,
) {
    mostrar_selector_proyectos_base(
        ui,
        selected_project,
        None,
        active_file,
        term_cwd,
        combo_id,
        code_target,
    );
}

pub fn pintar_icono_badge_tile(
    ui: &mut egui::Ui,
    img: egui::Image,
    activo: bool,
    color_hover: egui::Color32,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(32.0, 26.0), egui::Sense::click());
    let is_hovered = response.hovered();
    let is_down = response.is_pointer_button_down_on();

    // Fondo interactivo idéntico al resto de botones
    let bg_color = if is_down {
        egui::Color32::from_rgb(34, 46, 68)
    } else if activo {
        egui::Color32::from_rgb(26, 36, 54)
    } else if is_hovered {
        egui::Color32::from_rgb(24, 32, 48)
    } else {
        egui::Color32::from_rgb(16, 22, 32)
    };

    // Borde interactivo idéntico al resto de botones
    let border_stroke = if activo {
        egui::Stroke::new(1.0, color_hover)
    } else if is_hovered {
        egui::Stroke::new(1.0, egui::Color32::from_rgb(70, 95, 135))
    } else {
        egui::Stroke::new(1.0, egui::Color32::from_rgb(38, 54, 80))
    };

    // Color del icono SVG (tenue en reposo, se ilumina en Cyan con hover o activo)
    let icon_tint = if activo || is_hovered {
        color_hover
    } else {
        egui::Color32::from_rgb(160, 180, 205)
    };

    ui.painter().rect(
        rect,
        egui::CornerRadius::same(4),
        bg_color,
        border_stroke,
        egui::StrokeKind::Inside,
    );
    let icon_rect = egui::Rect::from_center_size(rect.center(), egui::vec2(15.0, 15.0));
    img.tint(icon_tint).paint_at(ui, icon_rect);

    response.on_hover_text(tooltip)
}

fn mostrar_selector_proyectos_base(
    ui: &mut egui::Ui,
    selected_project: &mut Option<String>,
    mut selected_file: Option<&mut Option<String>>,
    active_file: Option<&str>,
    term_cwd: &mut std::path::PathBuf,
    combo_id: &str,
    code_target: &mut String,
) {
    let proyectos_disponibles = listar_proyectos_cargo(term_cwd);

    let mut proj_dir_opt = None;
    let mut archivos_disponibles = Vec::new();

    if let Some(proj) = selected_project.as_ref() {
        let proj_dir = buscar_ruta_proyecto(term_cwd, proj);
        if selected_file.is_some() {
            archivos_disponibles = listar_archivos_proyecto(&proj_dir);
        }
        proj_dir_opt = Some(proj_dir);
    }

    // Asegurar que selected_file tenga un valor válido si hay archivos y se pasó selected_file
    if let Some(ref mut sf) = selected_file
        && sf.is_none()
        && !archivos_disponibles.is_empty()
    {
        if archivos_disponibles.contains(&"src/main.rs".to_string()) {
            **sf = Some("src/main.rs".to_string());
        } else {
            **sf = Some(archivos_disponibles[0].clone());
        }
    }

    // Cargar contenido inicial del proyecto si el búfer compartido está vacío
    if let Some(proj_dir) = proj_dir_opt.as_ref()
        && code_target.is_empty()
    {
        let target_file = if let Some(ref sf) = selected_file {
            let file_rel = sf.as_deref().unwrap_or("src/main.rs");
            proj_dir.join(file_rel)
        } else if let Some(file_rel) = active_file {
            proj_dir.join(file_rel)
        } else {
            let main_rs = proj_dir.join("src/main.rs");
            let lib_rs = proj_dir.join("src/lib.rs");
            if main_rs.exists() {
                main_rs
            } else if lib_rs.exists() {
                lib_rs
            } else {
                main_rs
            }
        };
        if target_file.exists()
            && let Ok(real_content) = std::fs::read_to_string(&target_file)
        {
            *code_target = real_content;
        }
    }

    ui.horizontal(|ui| {
        let cyan = egui::Color32::from_rgb(100, 200, 255);

        // 1. Botón Tile de Proyecto (Icono puro)
        let proj_popup_id = ui.make_persistent_id(format!("{}_proj_popup_menu", combo_id));
        let mut proj_popup_open =
            ui.data_mut(|d| d.get_temp::<bool>(proj_popup_id).unwrap_or(false));
        let proj_anim = ui.ctx().animate_bool(proj_popup_id, proj_popup_open);

        let img_folder = egui::Image::new(crate::assets::icons::FOLDER_OFF)
            .fit_to_exact_size(egui::Vec2::new(15.0, 15.0));
        let btn_proj = pintar_icono_badge_tile(
            ui,
            img_folder,
            proj_popup_open,
            cyan,
            "Seleccionar Proyecto Cargo",
        );

        if btn_proj.clicked() {
            proj_popup_open = !proj_popup_open;
            ui.data_mut(|d| d.insert_temp(proj_popup_id, proj_popup_open));
        }

        // Cierre al hacer clic fuera o presionar Escape
        let proj_rect_id = proj_popup_id.with("rect");
        let last_proj_rect = ui.data_mut(|d| {
            d.get_temp::<egui::Rect>(proj_rect_id)
                .unwrap_or(egui::Rect::NOTHING)
        });
        if proj_popup_open {
            let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));
            let click_outside = ui.input(|i| {
                if i.pointer.any_click() {
                    if let Some(pos) = i.pointer.interact_pos() {
                        !btn_proj.rect.contains(pos) && !last_proj_rect.contains(pos)
                    } else {
                        false
                    }
                } else {
                    false
                }
            });
            if escape || click_outside {
                ui.data_mut(|d| d.insert_temp(proj_popup_id, false));
            }
        }

        // Popup Dropdown de Proyectos animado con Area
        if proj_anim > 0.001 {
            let slide_y = (1.0 - proj_anim) * -6.0;
            let popup_pos = btn_proj.rect.left_bottom() + egui::vec2(0.0, 4.0 + slide_y);
            let mut close_popup = false;

            let alpha = (proj_anim * 255.0).clamp(0.0, 255.0) as u8;
            let bg_color = egui::Color32::from_rgba_unmultiplied(16, 22, 32, alpha);
            let border_color = egui::Color32::from_rgba_unmultiplied(45, 65, 95, alpha);

            egui::Area::new(proj_popup_id)
                .fixed_pos(popup_pos)
                .order(egui::Order::Foreground)
                .show(ui.ctx(), |ui| {
                    // Sincronizar opacidad en todos los estilos visuales (textos, hovers,
                    // separadores)
                    ui.style_mut().visuals.widgets.inactive.fg_stroke.color =
                        egui::Color32::from_rgba_unmultiplied(190, 205, 225, alpha);
                    ui.style_mut().visuals.widgets.hovered.fg_stroke.color =
                        egui::Color32::from_rgba_unmultiplied(100, 200, 255, alpha);
                    ui.style_mut().visuals.widgets.hovered.bg_fill =
                        egui::Color32::from_rgba_unmultiplied(30, 42, 60, alpha);
                    ui.style_mut().visuals.widgets.active.fg_stroke.color =
                        egui::Color32::from_rgba_unmultiplied(255, 255, 255, alpha);
                    ui.style_mut().visuals.widgets.active.bg_fill =
                        egui::Color32::from_rgba_unmultiplied(40, 58, 85, alpha);
                    ui.style_mut()
                        .visuals
                        .widgets
                        .noninteractive
                        .bg_stroke
                        .color = egui::Color32::from_rgba_unmultiplied(38, 54, 80, alpha);
                    ui.style_mut().visuals.selection.bg_fill =
                        egui::Color32::from_rgba_unmultiplied(30, 46, 70, alpha);
                    ui.style_mut().visuals.selection.stroke.color =
                        egui::Color32::from_rgba_unmultiplied(100, 200, 255, alpha);

                    egui::Frame::popup(ui.style())
                        .fill(bg_color)
                        .stroke(egui::Stroke::new(1.0, border_color))
                        .corner_radius(egui::CornerRadius::same(6))
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui| {
                            ui.data_mut(|d| d.insert_temp(proj_rect_id, ui.min_rect()));
                            ui.set_width(256.0);
                            ui.label(
                                egui::RichText::new("PROYECTOS CARGO")
                                    .size(TextSize::CAPTION)
                                    .emphasis()
                                    .color(egui::Color32::from_rgba_unmultiplied(
                                        120, 145, 175, alpha,
                                    )),
                            );
                            ui.separator();

                            egui::ScrollArea::vertical()
                                .max_height(150.0)
                                .auto_shrink([false, true])
                                .show(ui, |ui| {
                                    ui.style_mut().spacing.item_spacing.y = 2.0;

                                    let txt_libre = egui::RichText::new("Libre").color(
                                        if selected_project.is_none() {
                                            egui::Color32::from_rgba_unmultiplied(
                                                100, 200, 255, alpha,
                                            )
                                        } else {
                                            egui::Color32::from_rgba_unmultiplied(
                                                190, 205, 225, alpha,
                                            )
                                        },
                                    );

                                    if ui
                                        .selectable_label(selected_project.is_none(), txt_libre)
                                        .clicked()
                                    {
                                        *selected_project = None;
                                        if let Some(ref mut sf) = selected_file {
                                            **sf = None;
                                        }
                                        close_popup = true;
                                    }

                                    for proj in &proyectos_disponibles {
                                        let es_sel = selected_project.as_ref() == Some(proj);
                                        let txt_proj = egui::RichText::new(proj).color(if es_sel {
                                            egui::Color32::from_rgba_unmultiplied(
                                                100, 200, 255, alpha,
                                            )
                                        } else {
                                            egui::Color32::from_rgba_unmultiplied(
                                                190, 205, 225, alpha,
                                            )
                                        });

                                        if ui.selectable_label(es_sel, txt_proj).clicked() {
                                            *selected_project = Some(proj.clone());
                                            let proj_dir = buscar_ruta_proyecto(term_cwd, proj);
                                            *term_cwd = proj_dir.clone();

                                            let target = if let Some(ref mut sf) = selected_file {
                                                let nuevos_archivos =
                                                    listar_archivos_proyecto(&proj_dir);
                                                let main_rel = "src/main.rs".to_string();
                                                if nuevos_archivos.contains(&main_rel) {
                                                    **sf = Some(main_rel);
                                                } else if !nuevos_archivos.is_empty() {
                                                    **sf = Some(nuevos_archivos[0].clone());
                                                }

                                                if let Some(rel) = sf.as_ref() {
                                                    proj_dir.join(rel)
                                                } else {
                                                    proj_dir.join("src/main.rs")
                                                }
                                            } else {
                                                let main_rs = proj_dir.join("src/main.rs");
                                                let lib_rs = proj_dir.join("src/lib.rs");
                                                if main_rs.exists() {
                                                    main_rs
                                                } else if lib_rs.exists() {
                                                    lib_rs
                                                } else {
                                                    main_rs
                                                }
                                            };

                                            if let Ok(content) = std::fs::read_to_string(target) {
                                                *code_target = content;
                                            }
                                            close_popup = true;
                                        }
                                    }
                                });
                        });
                });

            if close_popup {
                ui.data_mut(|d| d.insert_temp(proj_popup_id, false));
            }
        }

        // 2. Botón Tile de Archivo (Icono puro al lado del proyecto) - SOLO si se solicitó
        // con_archivos (selected_file != None)
        if let Some(selected_file) = selected_file
            && selected_project.is_some()
            && !archivos_disponibles.is_empty()
        {
            ui.add_space(2.0);

            let file_popup_id = ui.make_persistent_id(format!("{}_file_popup_menu", combo_id));
            let mut file_popup_open =
                ui.data_mut(|d| d.get_temp::<bool>(file_popup_id).unwrap_or(false));
            let file_anim = ui.ctx().animate_bool(file_popup_id, file_popup_open);

            let img_file = egui::Image::new(crate::assets::icons::FILE)
                .fit_to_exact_size(egui::Vec2::new(15.0, 15.0));
            let btn_file = pintar_icono_badge_tile(
                ui,
                img_file,
                file_popup_open,
                cyan,
                "Seleccionar Archivo del Proyecto",
            );

            if btn_file.clicked() {
                file_popup_open = !file_popup_open;
                ui.data_mut(|d| d.insert_temp(file_popup_id, file_popup_open));
            }

            // Cierre al hacer clic fuera o presionar Escape
            let file_rect_id = file_popup_id.with("rect");
            let last_file_rect = ui.data_mut(|d| {
                d.get_temp::<egui::Rect>(file_rect_id)
                    .unwrap_or(egui::Rect::NOTHING)
            });
            if file_popup_open {
                let escape = ui.input(|i| i.key_pressed(egui::Key::Escape));
                let click_outside = ui.input(|i| {
                    if i.pointer.any_click() {
                        if let Some(pos) = i.pointer.interact_pos() {
                            !btn_file.rect.contains(pos) && !last_file_rect.contains(pos)
                        } else {
                            false
                        }
                    } else {
                        false
                    }
                });
                if escape || click_outside {
                    ui.data_mut(|d| d.insert_temp(file_popup_id, false));
                }
            }

            // Popup Dropdown de Archivos animado con Area
            if file_anim > 0.001 {
                let slide_y = (1.0 - file_anim) * -6.0;
                let popup_pos = btn_file.rect.left_bottom() + egui::vec2(0.0, 4.0 + slide_y);
                let mut close_file_popup = false;

                let alpha = (file_anim * 255.0).clamp(0.0, 255.0) as u8;
                let bg_color = egui::Color32::from_rgba_unmultiplied(16, 22, 32, alpha);
                let border_color = egui::Color32::from_rgba_unmultiplied(45, 65, 95, alpha);

                egui::Area::new(file_popup_id)
                    .fixed_pos(popup_pos)
                    .order(egui::Order::Foreground)
                    .show(ui.ctx(), |ui| {
                        // Sincronizar opacidad en todos los estilos visuales (textos, hovers,
                        // separadores)
                        ui.style_mut().visuals.widgets.inactive.fg_stroke.color =
                            egui::Color32::from_rgba_unmultiplied(190, 205, 225, alpha);
                        ui.style_mut().visuals.widgets.hovered.fg_stroke.color =
                            egui::Color32::from_rgba_unmultiplied(100, 200, 255, alpha);
                        ui.style_mut().visuals.widgets.hovered.bg_fill =
                            egui::Color32::from_rgba_unmultiplied(30, 42, 60, alpha);
                        ui.style_mut().visuals.widgets.active.fg_stroke.color =
                            egui::Color32::from_rgba_unmultiplied(255, 255, 255, alpha);
                        ui.style_mut().visuals.widgets.active.bg_fill =
                            egui::Color32::from_rgba_unmultiplied(40, 58, 85, alpha);
                        ui.style_mut()
                            .visuals
                            .widgets
                            .noninteractive
                            .bg_stroke
                            .color = egui::Color32::from_rgba_unmultiplied(38, 54, 80, alpha);
                        ui.style_mut().visuals.selection.bg_fill =
                            egui::Color32::from_rgba_unmultiplied(30, 46, 70, alpha);
                        ui.style_mut().visuals.selection.stroke.color =
                            egui::Color32::from_rgba_unmultiplied(100, 200, 255, alpha);

                        egui::Frame::popup(ui.style())
                            .fill(bg_color)
                            .stroke(egui::Stroke::new(1.0, border_color))
                            .corner_radius(egui::CornerRadius::same(6))
                            .inner_margin(egui::Margin::same(6))
                            .show(ui, |ui| {
                                ui.data_mut(|d| d.insert_temp(file_rect_id, ui.min_rect()));
                                ui.set_width(256.0);
                                ui.label(
                                    egui::RichText::new("ARCHIVOS DEL PROYECTO")
                                        .size(TextSize::CAPTION)
                                        .emphasis()
                                        .color(egui::Color32::from_rgba_unmultiplied(
                                            120, 145, 175, alpha,
                                        )),
                                );
                                ui.separator();

                                egui::ScrollArea::vertical()
                                    .max_height(150.0)
                                    .auto_shrink([false, true])
                                    .show(ui, |ui| {
                                        ui.style_mut().spacing.item_spacing.y = 2.0;

                                        let tree = build_file_tree(&archivos_disponibles);
                                        let mut tree_context = FileTreeContext {
                                            selected_file,
                                            project_dir: proj_dir_opt.as_deref(),
                                            code_target,
                                            close_popup: &mut close_file_popup,
                                            alpha,
                                            combo_id,
                                        };
                                        render_file_tree(ui, &tree, &mut tree_context, 0);
                                    });
                            });
                    });

                if close_file_popup {
                    ui.data_mut(|d| d.insert_temp(file_popup_id, false));
                }
            }
        }
    });
}
