use crate::app::AppContext;
use crate::sessions::common::code_lab::shell::CodeLabConfig;
use crate::sessions::common::code_lab::toolbar::boton_icono_toolbar;
use crate::tools::project_explorer::panel::mostrar_project_explorer_drawer;
use crate::ui::TextSize;
use eframe::egui;

/// Drawer lateral compartido por los Code Labs. El shell visual pertenece a
/// esta capa y cada sesión solamente aporta el contenido de sus instrucciones.
pub fn mostrar_drawer_codelab<F>(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    config: CodeLabConfig,
    content: F,
) -> (bool, usize, i8)
where
    F: FnOnce(&mut egui::Ui, &mut AppContext, egui::Color32, egui::Color32),
{
    let orange = egui::Color32::from_rgb(255, 180, 80);
    let cyan = egui::Color32::from_rgb(100, 200, 255);
    let mut drawer_open = config.drawer_open;
    let mut active_tab = config.drawer_tab.min(1);
    let mut navigation_delta = 0;
    let anim_id = egui::Id::new(format!("{}_drawer_anim", config.key));
    let drawer_width_id = egui::Id::new(format!("{}_drawer_custom_width", config.key));
    let overlay_id = egui::Id::new(format!("{}_right_drawer_overlay", config.key));
    let resize_id = egui::Id::new(format!("{}_drawer_resizer", config.key));
    let scroll_id = egui::Id::new(format!("{}_drawer_scroll", config.key));

    let anim_factor = ui.ctx().animate_bool(anim_id, drawer_open);
    if anim_factor > 0.001 {
        // AppState crea el Panel::bottom("status_bar") antes del CentralPanel.
        // Por eso este rectángulo ya excluye el footer global con los toggles
        // y "FerrisPE v0.1"; el drawer nunca debe calcularse contra toda la ventana.
        let mut bounds = ui.max_rect();
        let status_bar_top = ui.ctx().data_mut(|data| {
            data.get_temp::<Option<f32>>(egui::Id::new(
                crate::app::layout::statusbar::STATUS_BAR_TOP_ID,
            ))
            .flatten()
        });
        if let Some(status_bar_top) = status_bar_top {
            bounds.max.y = bounds.max.y.min(status_bar_top);
        }
        let min_w = 320.0_f32;
        let max_w = (bounds.width() * 0.85).max(min_w);
        let default_w = 650.0_f32.clamp(min_w, max_w);
        let mut target_drawer_width =
            ui.data_mut(|data| data.get_temp::<f32>(drawer_width_id).unwrap_or(default_w));
        target_drawer_width = target_drawer_width.clamp(min_w, max_w);

        let slide_offset = target_drawer_width * (1.0 - anim_factor);
        let top_y = bounds.min.y;
        let drawer_height = bounds.height();
        let left_edge_x = bounds.max.x - target_drawer_width + slide_offset;

        if drawer_open && anim_factor > 0.95 {
            let resize_rect = egui::Rect::from_min_max(
                egui::pos2(left_edge_x - 4.0, top_y),
                egui::pos2(left_edge_x + 4.0, top_y + drawer_height),
            );
            let resize_response = ui.interact(resize_rect, resize_id, egui::Sense::drag());
            if resize_response.hovered() || resize_response.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
            if resize_response.dragged() {
                target_drawer_width =
                    (target_drawer_width - resize_response.drag_delta().x).clamp(min_w, max_w);
                ui.data_mut(|data| data.insert_temp(drawer_width_id, target_drawer_width));
            }
        }

        egui::Area::new(overlay_id)
            .order(egui::Order::Middle)
            .fixed_pos(egui::pos2(left_edge_x, top_y))
            .show(ui.ctx(), |ui| {
                let visible_min_x = left_edge_x.max(bounds.min.x);
                let drawer_rect = egui::Rect::from_min_max(
                    egui::pos2(visible_min_x, top_y),
                    egui::pos2(bounds.max.x, top_y + drawer_height),
                );
                ui.set_clip_rect(drawer_rect);
                ui.allocate_rect(drawer_rect, egui::Sense::hover());

                let separator_id = egui::Id::new((config.key, "editor_toolbar_sep_y"));
                let separator_y = ui
                    .data_mut(|data| data.get_temp::<f32>(separator_id))
                    .unwrap_or(top_y + 37.0);
                let header_rect = egui::Rect::from_min_max(
                    egui::pos2(left_edge_x, top_y),
                    egui::pos2(left_edge_x + target_drawer_width, separator_y),
                );
                ui.painter().rect_filled(
                    header_rect,
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgb(11, 14, 20),
                );

                let mut header_ui =
                    ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_max(
                        egui::pos2(left_edge_x + 14.0, top_y + 6.0),
                        egui::pos2(left_edge_x + target_drawer_width - 14.0, separator_y),
                    )));
                header_ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;

                    let img_flag =
                        egui::Image::new(crate::assets::icons::FLAG_PIN_NAVIGATION_DIRECTION)
                            .fit_to_exact_size(egui::vec2(15.0, 15.0));
                    let flag_response = boton_icono_toolbar(
                        ui,
                        img_flag,
                        active_tab == 0,
                        cyan,
                        "Instrucciones del reto",
                    );
                    if flag_response.clicked() {
                        active_tab = 0;
                    }

                    if tab_chip_toolbar(ui, "Explorador", active_tab == 1, cyan).clicked() {
                        active_tab = 1;
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (close_rect, close_response) =
                            ui.allocate_exact_size(egui::vec2(28.0, 26.0), egui::Sense::click());
                        let hovered = close_response.hovered();
                        let pressed = close_response.is_pointer_button_down_on();
                        let fill = if pressed {
                            egui::Color32::from_rgb(34, 46, 68)
                        } else if hovered {
                            egui::Color32::from_rgb(26, 36, 54)
                        } else {
                            egui::Color32::from_rgb(16, 22, 32)
                        };
                        let stroke = if hovered {
                            egui::Stroke::new(1.0, egui::Color32::from_rgb(255, 120, 120))
                        } else {
                            egui::Stroke::new(1.0, egui::Color32::from_rgb(38, 54, 80))
                        };
                        ui.painter().rect(
                            close_rect,
                            egui::CornerRadius::same(4),
                            fill,
                            stroke,
                            egui::StrokeKind::Inside,
                        );
                        let img_close = egui::Image::new(crate::assets::icons::CLOSE_CIRCLE)
                            .fit_to_exact_size(egui::vec2(16.0, 16.0))
                            .tint(if hovered {
                                egui::Color32::from_rgb(255, 140, 140)
                            } else {
                                egui::Color32::from_rgb(160, 175, 195)
                            });
                        img_close.paint_at(
                            ui,
                            egui::Rect::from_center_size(
                                close_rect.center(),
                                egui::vec2(16.0, 16.0),
                            ),
                        );
                        if close_response.clicked() {
                            drawer_open = false;
                        }
                        close_response.on_hover_text("Cerrar Panel Lateral");
                    });
                });

                ui.painter().line_segment(
                    [
                        egui::pos2(left_edge_x, separator_y),
                        egui::pos2(left_edge_x + target_drawer_width, separator_y),
                    ],
                    egui::Stroke::new(1.0, egui::Color32::from_rgb(45, 65, 95)),
                );

                let footer_height = if active_tab == 0 {
                    48.0_f32.min(drawer_height)
                } else {
                    0.0
                };
                let footer_top = top_y + drawer_height - footer_height;
                let content_rect = egui::Rect::from_min_max(
                    egui::pos2(left_edge_x, separator_y + 1.0),
                    egui::pos2(left_edge_x + target_drawer_width, footer_top),
                );
                ui.painter().rect_filled(
                    content_rect,
                    egui::CornerRadius::ZERO,
                    egui::Color32::from_rgb(11, 14, 20),
                );

                let mut content_ui = ui.new_child(egui::UiBuilder::new().max_rect(content_rect));
                content_ui.set_clip_rect(content_rect);
                content_ui.style_mut().spacing.scroll.floating = false;
                content_ui.style_mut().spacing.scroll.bar_width = 8.0;
                content_ui.style_mut().spacing.scroll.bar_inner_margin = 0.0;
                content_ui.style_mut().spacing.scroll.bar_outer_margin = 0.0;
                content_ui.style_mut().visuals.widgets.inactive.bg_fill =
                    egui::Color32::from_rgb(45, 60, 85);
                content_ui.style_mut().visuals.widgets.inactive.bg_stroke = egui::Stroke::NONE;
                content_ui
                    .style_mut()
                    .visuals
                    .widgets
                    .inactive
                    .corner_radius = egui::CornerRadius::ZERO;
                content_ui.style_mut().visuals.widgets.hovered.bg_fill =
                    egui::Color32::from_rgb(70, 95, 135);
                content_ui.style_mut().visuals.widgets.hovered.bg_stroke = egui::Stroke::NONE;
                content_ui.style_mut().visuals.widgets.hovered.corner_radius =
                    egui::CornerRadius::ZERO;
                content_ui.style_mut().visuals.widgets.active.bg_fill =
                    egui::Color32::from_rgb(255, 150, 45);
                content_ui.style_mut().visuals.widgets.active.bg_stroke = egui::Stroke::NONE;
                content_ui.style_mut().visuals.widgets.active.corner_radius =
                    egui::CornerRadius::ZERO;

                egui::ScrollArea::vertical()
                    .id_salt(scroll_id)
                    .max_height(content_rect.height())
                    .auto_shrink([false, false])
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                    .show(&mut content_ui, |ui| {
                        let drawer_max_w = (content_rect.width() - 34.0).max(10.0);
                        ui.set_width(drawer_max_w);
                        ui.set_max_width(drawer_max_w);
                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);

                        egui::Frame::new()
                            .inner_margin(egui::Margin {
                                left: 16,
                                right: 18,
                                top: 10,
                                bottom: 24,
                            })
                            .fill(egui::Color32::TRANSPARENT)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.set_max_width(ui.available_width());
                                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);

                                if active_tab == 0 {
                                    content(ui, app, orange, cyan);
                                } else {
                                    mostrar_project_explorer_drawer(ui, app, orange, cyan);
                                }
                            });
                    });

                if active_tab == 0 {
                    let footer_rect = egui::Rect::from_min_max(
                        egui::pos2(left_edge_x, footer_top),
                        egui::pos2(left_edge_x + target_drawer_width, top_y + drawer_height),
                    );
                    ui.painter().rect_filled(
                        footer_rect,
                        egui::CornerRadius::ZERO,
                        egui::Color32::from_rgb(11, 14, 20),
                    );
                    ui.painter().line_segment(
                        [
                            egui::pos2(left_edge_x, footer_top),
                            egui::pos2(left_edge_x + target_drawer_width, footer_top),
                        ],
                        egui::Stroke::new(1.0, egui::Color32::from_rgb(45, 65, 95)),
                    );

                    let footer_ui_rect = egui::Rect::from_min_max(
                        egui::pos2(left_edge_x + 16.0, footer_top + 10.0),
                        egui::pos2(
                            left_edge_x + target_drawer_width - 16.0,
                            top_y + drawer_height - 10.0,
                        ),
                    );
                    let mut footer_ui =
                        ui.new_child(egui::UiBuilder::new().max_rect(footer_ui_rect));
                    footer_ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 0.0;
                        let anterior_habilitado = config.navigation_step > 0;
                        let siguiente_habilitado = config.navigation_total > 0
                            && config.navigation_step < config.navigation_total.saturating_sub(1);

                        if boton_navegacion_codelab(
                            ui,
                            "Anterior",
                            anterior_habilitado,
                            false,
                            orange,
                        )
                        .clicked()
                        {
                            navigation_delta = -1;
                        }

                        let gap = (ui.available_width() - 78.0).max(8.0);
                        ui.add_space(gap);

                        if boton_navegacion_codelab(
                            ui,
                            "Siguiente",
                            siguiente_habilitado,
                            true,
                            orange,
                        )
                        .clicked()
                        {
                            navigation_delta = 1;
                        }
                    });
                }

                let resize_active = ui
                    .ctx()
                    .data_mut(|data| data.get_temp::<f32>(drawer_width_id).is_some());
                let resize_bounds = egui::Rect::from_min_max(
                    egui::pos2(left_edge_x - 4.0, top_y),
                    egui::pos2(left_edge_x + 4.0, top_y + drawer_height),
                );
                let line_color = if resize_active && ui.rect_contains_pointer(resize_bounds) {
                    cyan
                } else {
                    egui::Color32::from_rgb(45, 65, 95)
                };
                ui.painter().line_segment(
                    [
                        egui::pos2(left_edge_x, top_y),
                        egui::pos2(left_edge_x, top_y + drawer_height),
                    ],
                    egui::Stroke::new(1.5, line_color),
                );
            });
    }

    (drawer_open, active_tab, navigation_delta)
}

pub fn boton_navegacion_codelab(
    ui: &mut egui::Ui,
    texto: &str,
    habilitado: bool,
    es_siguiente: bool,
    orange: egui::Color32,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(78.0, 26.0),
        if habilitado {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    let hovered = response.hovered();
    let pressed = response.is_pointer_button_down_on();

    let fill = if !habilitado {
        egui::Color32::from_rgb(18, 22, 30)
    } else if es_siguiente {
        if pressed {
            egui::Color32::from_rgb(205, 125, 35)
        } else if hovered {
            egui::Color32::from_rgb(255, 180, 80)
        } else {
            egui::Color32::from_rgb(126, 68, 24)
        }
    } else if pressed {
        egui::Color32::from_rgb(38, 52, 72)
    } else if hovered {
        egui::Color32::from_rgb(30, 43, 62)
    } else {
        egui::Color32::from_rgb(22, 28, 40)
    };

    let stroke_color = if !habilitado {
        egui::Color32::from_rgb(31, 39, 53)
    } else if es_siguiente {
        if hovered || pressed {
            orange
        } else {
            egui::Color32::from_rgb(255, 180, 80)
        }
    } else if hovered || pressed {
        egui::Color32::from_rgb(100, 200, 255)
    } else {
        egui::Color32::from_rgb(45, 60, 85)
    };

    let text_color = if !habilitado {
        egui::Color32::from_rgb(75, 88, 108)
    } else if es_siguiente {
        if hovered || pressed {
            egui::Color32::from_rgb(45, 28, 12)
        } else {
            egui::Color32::from_rgb(255, 225, 175)
        }
    } else if hovered || pressed {
        egui::Color32::from_rgb(235, 245, 255)
    } else {
        egui::Color32::from_rgb(180, 195, 215)
    };

    ui.painter().rect(
        rect,
        egui::CornerRadius::same(5),
        fill,
        egui::Stroke::new(1.0, stroke_color),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        texto,
        egui::FontId::proportional(TextSize::CAPTION),
        text_color,
    );

    response
}

fn tab_chip_toolbar(
    ui: &mut egui::Ui,
    label: &str,
    activo: bool,
    color_activo: egui::Color32,
) -> egui::Response {
    let font_id = egui::FontId::proportional(TextSize::SMALL);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font_id, egui::Color32::WHITE);
    let text_w = galley.size().x;

    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(text_w + 18.0, 26.0), egui::Sense::click());
    let is_hovered = response.hovered();
    let is_down = response.is_pointer_button_down_on();

    let bg_color = if is_down {
        egui::Color32::from_rgb(34, 46, 68)
    } else if activo {
        egui::Color32::from_rgb(26, 36, 54)
    } else if is_hovered {
        egui::Color32::from_rgb(22, 28, 42)
    } else {
        egui::Color32::from_rgb(15, 20, 30)
    };

    let border_stroke = if activo {
        egui::Stroke::new(1.0, color_activo)
    } else if is_hovered {
        egui::Stroke::new(1.0, egui::Color32::from_rgb(60, 85, 120))
    } else {
        egui::Stroke::new(1.0, egui::Color32::from_rgb(35, 48, 70))
    };

    let text_color = if activo {
        color_activo
    } else if is_hovered {
        egui::Color32::WHITE
    } else {
        egui::Color32::from_rgb(175, 190, 215)
    };

    ui.painter().rect(
        rect,
        egui::CornerRadius::same(4),
        bg_color,
        border_stroke,
        egui::StrokeKind::Inside,
    );
    let text_pos = egui::pos2(
        rect.center().x - text_w / 2.0,
        rect.center().y - galley.size().y / 2.0,
    );
    ui.painter().text(
        text_pos,
        egui::Align2::LEFT_TOP,
        label,
        egui::FontId::proportional(TextSize::SMALL),
        text_color,
    );

    response
}
