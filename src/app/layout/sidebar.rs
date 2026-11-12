use crate::app::AppContext;
use crate::app::layout::navigation::{nav_group_header, nav_item_sidebar};
use crate::app::layout::statusbar::STATUS_BAR_TOP_ID;
use crate::app::router::Route;
use crate::sessions::CourseEntry;
use crate::ui::Colors;
use crate::ui::TextSize;
use eframe::egui;
use std::sync::atomic::Ordering;

/// Dibuja la barra lateral con una entrada por sesión registrada.
pub fn show(ui: &mut egui::Ui, app: &mut AppContext, entries: impl Iterator<Item = CourseEntry>) {
    let mut is_expanded = app.ui.mostrar_sidebar;

    let color_sidebar = Colors::bg_app(); // Aún más oscuro para dar profundidad

    let sidebar_response = egui::Panel::left("sidebar")
        .frame(
            egui::Frame::default()
                .fill(color_sidebar)
                .inner_margin(4.0)
                .stroke(egui::Stroke::NONE),
        )
        .resizable(false)
        .show_collapsible(ui, &mut is_expanded, |ui| {
            ui.set_min_width(220.0);
            ui.vertical(|ui| {
                ui.add_space(10.0);

                ui.vertical_centered(|ui| {
                    let mut job = egui::text::LayoutJob::default();
                    job.append(
                        "Ferris",
                        0.0,
                        egui::TextFormat {
                            font_id: egui::FontId::new(
                                TextSize::TITLE,
                                egui::FontFamily::Proportional,
                            ),
                            color: Colors::accent(),
                            ..Default::default()
                        },
                    );
                    job.append(
                        "PE",
                        0.0,
                        egui::TextFormat {
                            font_id: egui::FontId::new(
                                TextSize::TITLE,
                                egui::FontFamily::Proportional,
                            ),
                            color: Colors::text_strong(),
                            ..Default::default()
                        },
                    );

                    let logo_response = ui
                        .add(egui::Label::new(job).sense(egui::Sense::click()))
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text("Volver a la pantalla de inicio (FerrisPE)");

                    if logo_response.clicked() {
                        app.ui.ruta_actual = Route::Landing;
                    }

                    ui.label(
                        egui::RichText::new("Aprende Rust Jugando")
                            .size(TextSize::SMALL)
                            .italics()
                            .color(Colors::text_muted()),
                    );
                });

                ui.add_space(20.0);
                ui.separator();
                ui.add_space(15.0);

                let utility_area_height = 68.0;
                let sessions_area_height = (ui.available_height() - utility_area_height).max(0.0);
                ui.allocate_ui(
                    egui::vec2(ui.available_width(), sessions_area_height),
                    |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("sidebar_course_sessions_scroll")
                            .scroll_bar_visibility(
                                egui::scroll_area::ScrollBarVisibility::AlwaysVisible,
                            )
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                let mut etapa = None;
                                for entry in entries {
                                    if etapa != Some(entry.level) {
                                        etapa = Some(entry.level);
                                        nav_group_header(ui, entry.level.label());
                                    }
                                    let route = Route::Session(entry.meta.id);
                                    let seleccionado = app.ui.ruta_actual == route;
                                    if nav_item_sidebar(
                                        ui,
                                        Some(entry.number),
                                        entry.meta.label,
                                        seleccionado,
                                    )
                                    .clicked()
                                    {
                                        app.ui.ruta_actual = route;
                                        app.ui.anim_trigger = ui.input(|i| i.time);
                                    }
                                    ui.add_space(2.0);
                                }
                                ui.add_space(12.0);

                                // Ruta futura: mantiene separados los contenidos que todavía
                                // no forman parte del curso principal.
                                if nav_item_sidebar(
                                    ui,
                                    None,
                                    "Próximamente",
                                    app.ui.ruta_actual == Route::ComingSoon,
                                )
                                .clicked()
                                {
                                    app.ui.ruta_actual = Route::ComingSoon;
                                }
                                ui.add_space(2.0);
                            });
                    },
                );

                // Zona fija de utilidades, separada del scroll de sesiones.
                let (_, utility_rect) =
                    ui.allocate_space(egui::vec2(ui.available_width(), utility_area_height));
                let line_y = utility_rect.top() + 10.0;
                ui.painter().line_segment(
                    [
                        egui::pos2(utility_rect.left(), line_y),
                        egui::pos2(utility_rect.right(), line_y),
                    ],
                    egui::Stroke::new(1.0, Colors::border()),
                );

                // Tamaño compacto: egui lo adapta a la escala de pantalla.
                let button_size = egui::vec2(34.0, 30.0);
                let button_gap = 8.0;
                let buttons_width = button_size.x * 3.0 + button_gap * 2.0;
                let buttons_rect = egui::Rect::from_center_size(
                    egui::pos2(utility_rect.center().x, utility_rect.top() + 45.0),
                    egui::vec2(buttons_width, button_size.y),
                );
                let mut buttons_ui = ui.new_child(egui::UiBuilder::new().max_rect(buttons_rect));

                // Botones de Utilidades: Salida/Logs, Terminal y Configuración.
                buttons_ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let is_cargo_open = app.ui.show_cargo_output_modal.load(Ordering::Relaxed);
                    let cargo_text_color = if is_cargo_open {
                        Colors::accent()
                    } else {
                        Colors::text_muted()
                    };

                    if ui
                        .add_sized(
                            button_size,
                            egui::Button::new(
                                egui::RichText::new("ℹ️")
                                    .size(TextSize::HEADING)
                                    .color(cargo_text_color),
                            ),
                        )
                        .on_hover_text("Información / Salida de compilación y macros")
                        .clicked()
                    {
                        app.ui
                            .show_cargo_output_modal
                            .store(!is_cargo_open, Ordering::Relaxed);
                    }

                    ui.add_space(button_gap);

                    let term_text_color = if app.ui.show_terminal_modal {
                        Colors::accent()
                    } else {
                        Colors::text_muted()
                    };

                    if ui
                        .add_sized(
                            button_size,
                            egui::Button::new(
                                egui::RichText::new("💻")
                                    .size(TextSize::HEADING)
                                    .color(term_text_color),
                            ),
                        )
                        .on_hover_text("Terminal del sistema interactiva")
                        .clicked()
                    {
                        let abrir_terminal = !app.ui.show_terminal_modal;
                        app.ui.show_terminal_modal = abrir_terminal;
                    }

                    ui.add_space(button_gap);

                    let config_icon_color = if app.ui.show_settings_modal {
                        Colors::accent()
                    } else {
                        Colors::text_muted()
                    };

                    let config_img = egui::Image::from_bytes(
                        "bytes://config.svg",
                        crate::assets::diagrams::CONFIG,
                    )
                    .fit_to_exact_size(egui::vec2(20.0, 20.0))
                    .tint(config_icon_color);

                    if ui
                        .add_sized(button_size, egui::Button::image(config_img))
                        .on_hover_text("Configuración y Atajos de Teclado")
                        .clicked()
                    {
                        app.ui.show_settings_modal = !app.ui.show_settings_modal;
                    }
                });
            });
        });

    // La línea divisoria termina antes del footer global. El borde automático
    // del Panel ocuparía toda la ventana y quedaría por encima del footer.
    if let Some(response) = sidebar_response {
        let sidebar_rect = response.response.rect;
        let footer_top = ui
            .ctx()
            .data(|data| {
                data.get_temp::<Option<f32>>(egui::Id::new(STATUS_BAR_TOP_ID))
                    .flatten()
            })
            .unwrap_or(sidebar_rect.bottom());
        let divider_bottom = footer_top.min(sidebar_rect.bottom());

        ui.painter().line_segment(
            [
                egui::pos2(sidebar_rect.right(), sidebar_rect.top()),
                egui::pos2(sidebar_rect.right(), divider_bottom),
            ],
            egui::Stroke::new(1.0, Colors::border()),
        );
    }

    app.ui.mostrar_sidebar = is_expanded;
}
