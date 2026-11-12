//! Barra de estado inferior: conmutadores de paneles y proyecto abierto.

use crate::ui::Colors;
use crate::ui::TextSize;
use eframe::egui;

use crate::app::AppContext;

/// Clave con la que se publica la coordenada superior de la barra, para que
/// otros paneles puedan terminar justo encima de ella.
pub const STATUS_BAR_TOP_ID: &str = "status_bar_top";

pub fn show(ui: &mut egui::Ui, app: &mut AppContext) {
    let mut is_expanded = app.ui.mostrar_status_bar;
    let status_bar_response = egui::Panel::bottom("status_bar")
        .frame(
            egui::Frame::default()
                .fill(Colors::bg_app())
                .inner_margin(4.0),
        )
        .show_collapsible(ui, &mut is_expanded, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(5.0);

                // Toggle Sidebar Izquierda
                let img_sidebar = egui::Image::new(crate::assets::icons::SIDEBAR_LEFT)
                    .fit_to_exact_size(egui::Vec2::new(16.0, 16.0));
                let mut btn_sidebar = egui::Button::image(img_sidebar);
                if app.ui.mostrar_sidebar {
                    btn_sidebar = btn_sidebar.fill(Colors::nav_selected());
                }
                if ui
                    .add(btn_sidebar)
                    .on_hover_text("Mostrar/Ocultar Menú Lateral (Ctrl+B)")
                    .clicked()
                {
                    app.ui.mostrar_sidebar = !app.ui.mostrar_sidebar;
                }

                // Toggle Header
                let has_top_nav = app.ui.ruta_actual.session().is_some();
                if has_top_nav {
                    let img_top = egui::Image::new(crate::assets::icons::LAYOUT_TOP)
                        .fit_to_exact_size(egui::Vec2::new(16.0, 16.0));
                    let mut btn_top = egui::Button::image(img_top);
                    if app.ui.mostrar_nav_superior {
                        btn_top = btn_top.fill(Colors::nav_selected());
                    }
                    if ui
                        .add(btn_top)
                        .on_hover_text("Mostrar/Ocultar Header (Ctrl+H)")
                        .clicked()
                    {
                        app.ui.mostrar_nav_superior = !app.ui.mostrar_nav_superior;
                    }
                }

                // Elementos a la derecha (estilo VS Code / Zed)
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new("FerrisPE v0.1")
                            .small()
                            .color(Colors::text_dim()),
                    );
                    ui.add_space(8.0);
                    let tema = app.ui.theme;
                    if ui
                        .small_button(format!("Tema: {}", tema.label()))
                        .on_hover_text(format!("Cambiar a {}", tema.toggled().label()))
                        .clicked()
                    {
                        app.alternar_tema();
                    }
                    ui.add_space(12.0);

                    if let Some(ref proj) = app.project.selected_project {
                        if let Some(ref file) = app.project.selected_file {
                            ui.label(
                                egui::RichText::new(file)
                                    .size(TextSize::CAPTION)
                                    .color(Colors::accent()),
                            );
                            ui.label(
                                egui::RichText::new("/")
                                    .size(TextSize::CAPTION)
                                    .color(Colors::text_dim()),
                            );
                        }
                        ui.label(
                            egui::RichText::new(proj)
                                .size(TextSize::CAPTION)
                                .color(Colors::accent_alt()),
                        );
                    } else {
                        ui.label(
                            egui::RichText::new("Libre")
                                .size(TextSize::CAPTION)
                                .color(Colors::text_muted()),
                        );
                    }
                });
            });
        });
    let status_bar_top = status_bar_response.map(|response| response.response.rect.min.y);
    ui.ctx().data_mut(|data| {
        data.insert_temp(egui::Id::new(STATUS_BAR_TOP_ID), status_bar_top);
    });
    app.ui.mostrar_status_bar = is_expanded;
}
