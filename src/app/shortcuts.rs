//! Atajos de teclado globales.

use std::sync::atomic::Ordering;

use eframe::egui;

use crate::app::AppContext;
use crate::tools::project_runner::ejecutar_cargo_run_proyecto;

/// Alterna la pantalla completa con F11 y la abandona con Escape.
pub fn handle_fullscreen(ui: &egui::Ui) {
    let is_fullscreen = ui.ctx().input(|i| i.viewport().fullscreen.unwrap_or(false));
    if ui.ctx().input(|i| i.key_pressed(egui::Key::F11)) {
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::Fullscreen(!is_fullscreen));
    } else if is_fullscreen && ui.ctx().input(|i| i.key_pressed(egui::Key::Escape)) {
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
    }
}

/// Procesa los atajos que actúan sobre paneles, modales y el proyecto abierto.
pub fn handle_global(ui: &egui::Ui, app: &mut AppContext) {
    let mut ejecutar_cargo_run_flag = false;
    ui.ctx().input_mut(|i| {
        // Filtrar eventos brutos de Escape para evitar que eframe o el viewport soliciten cambios
        // de pantalla completa
        i.events.retain(|event| {
            !matches!(
                event,
                egui::Event::Key {
                    key: egui::Key::Escape,
                    pressed: true,
                    ..
                }
            )
        });

        // Ctrl + B -> Toggle Sidebar Izquierdo
        if i.consume_shortcut(&egui::KeyboardShortcut::new(
            egui::Modifiers::CTRL,
            egui::Key::B,
        )) {
            app.ui.mostrar_sidebar = !app.ui.mostrar_sidebar;
        }

        // Ctrl + H -> Toggle Top Nav
        if i.consume_shortcut(&egui::KeyboardShortcut::new(
            egui::Modifiers::CTRL,
            egui::Key::H,
        )) {
            app.ui.mostrar_nav_superior = !app.ui.mostrar_nav_superior;
        }

        // Ctrl + J -> Toggle Status Bar (Footer)
        if i.consume_shortcut(&egui::KeyboardShortcut::new(
            egui::Modifiers::CTRL,
            egui::Key::J,
        )) {
            app.ui.mostrar_status_bar = !app.ui.mostrar_status_bar;
        }

        // Ctrl + T -> Toggle Terminal
        if i.consume_shortcut(&egui::KeyboardShortcut::new(
            egui::Modifiers::CTRL,
            egui::Key::T,
        )) {
            let abrir_terminal = !app.ui.show_terminal_modal;
            app.ui.show_terminal_modal = abrir_terminal;
        }
        // Ctrl + I -> Toggle Info Output Modal
        if i.consume_shortcut(&egui::KeyboardShortcut::new(
            egui::Modifiers::CTRL,
            egui::Key::I,
        )) {
            let is_open = app.ui.show_cargo_output_modal.load(Ordering::Relaxed);
            app.ui
                .show_cargo_output_modal
                .store(!is_open, Ordering::Relaxed);
        }
        // Esc o Ctrl + W -> Cerrar ventanas modales flotantes sin alterar el modo pantalla completa
        let esc_pressed = i.consume_shortcut(&egui::KeyboardShortcut::new(
            egui::Modifiers::NONE,
            egui::Key::Escape,
        ));
        let ctrl_w_pressed = i.consume_shortcut(&egui::KeyboardShortcut::new(
            egui::Modifiers::CTRL,
            egui::Key::W,
        ));
        if esc_pressed || ctrl_w_pressed {
            app.ui.show_terminal_modal = false;
            app.ui
                .show_cargo_output_modal
                .store(false, Ordering::Relaxed);
            app.ui.show_settings_modal = false;
            app.ui.show_railroad_modal = None;
            app.project.created_project_name = None;
        }
        // Ctrl + S -> Guardar proyecto activo
        if i.consume_shortcut(&egui::KeyboardShortcut::new(
            egui::Modifiers::CTRL,
            egui::Key::S,
        )) {
            app.guardar_proyecto_activo();
        }
        // Ctrl + Enter o F5 -> Ejecutar cargo run en segundo plano y abrir modal centrado
        let ctrl_enter = i.consume_shortcut(&egui::KeyboardShortcut::new(
            egui::Modifiers::CTRL,
            egui::Key::Enter,
        ));
        let f5_pressed = i.consume_shortcut(&egui::KeyboardShortcut::new(
            egui::Modifiers::NONE,
            egui::Key::F5,
        ));
        if ctrl_enter || f5_pressed {
            ejecutar_cargo_run_flag = true;
        }
    });

    if ejecutar_cargo_run_flag {
        app.guardar_proyecto_activo();
        ejecutar_cargo_run_proyecto(app, ui.ctx());
    }
}
