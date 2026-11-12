//! Cuerpo del editor del Code Lab: números de línea y texto resaltado.

use std::path::Path;

use eframe::egui;

use crate::app::AppContext;
use crate::ui::code_editor::syntax_layouter;
use crate::ui::{Colors, TextSize};

pub fn show(ui: &mut egui::Ui, app: &mut AppContext, key: &'static str) {
    let syntax_set = app.editor.syntax_set.clone();
    let theme = app.editor.theme_set.themes[crate::ui::palette::syntax_theme()].clone();
    let extension = app
        .project
        .selected_file
        .as_deref()
        .and_then(|file| Path::new(file).extension().and_then(|ext| ext.to_str()))
        .unwrap_or("rs")
        .to_owned();
    let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap_width: f32| {
        syntax_layouter(
            ui,
            text.as_str(),
            wrap_width,
            &syntax_set,
            &theme,
            &extension,
        )
    };

    let (code, _) = app.obtener_editor_activo_mut();
    let max_height = ui.available_height();

    let saved_style = (**ui.style()).clone();
    scrollbar_style(ui);

    egui::ScrollArea::vertical()
        .id_salt((key, "codelab_editor"))
        .max_height(max_height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
                ui.add_space(12.0);
                let lines = code.split('\n').count().max(1);
                let numbers = (1..=lines)
                    .map(|n| format!("{n:>2}"))
                    .collect::<Vec<_>>()
                    .join("\n");
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(numbers)
                            .font(egui::FontId::monospace(TextSize::BODY))
                            .color(Colors::text_dim()),
                    )
                    .selectable(false),
                );
                ui.add_space(14.0);
                ui.add(
                    egui::TextEdit::multiline(code)
                        .frame(egui::Frame::NONE)
                        .layouter(&mut layouter)
                        .code_editor()
                        .desired_width(ui.available_width())
                        .lock_focus(true),
                );
            });
        });

    ui.set_style(saved_style);

    // El atajo se procesa aquí para que funcione aunque el TextEdit tenga el
    // foco y el evento de teclado ya esté siendo usado.
    let save = ui.ctx().input_mut(|input| {
        input.consume_shortcut(&egui::KeyboardShortcut::new(
            egui::Modifiers::CTRL,
            egui::Key::S,
        ))
    });
    if save && app.project.selected_project.is_some() {
        app.guardar_proyecto_activo();
    }
}

/// Barra de desplazamiento fina y pegada al borde derecho.
fn scrollbar_style(ui: &mut egui::Ui) {
    let style = ui.style_mut();
    style.spacing.scroll.floating = false;
    style.spacing.scroll.bar_width = 8.0;
    style.spacing.scroll.bar_inner_margin = 0.0;
    style.spacing.scroll.bar_outer_margin = 0.0;
    let widgets = &mut style.visuals.widgets;
    widgets.inactive.bg_fill = Colors::border_strong();
    widgets.hovered.bg_fill = Colors::text_dim();
    widgets.active.bg_fill = Colors::accent();
    for state in [
        &mut widgets.inactive,
        &mut widgets.hovered,
        &mut widgets.active,
    ] {
        state.bg_stroke = egui::Stroke::NONE;
        state.corner_radius = egui::CornerRadius::ZERO;
    }
}
