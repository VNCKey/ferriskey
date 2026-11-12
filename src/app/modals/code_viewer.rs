use crate::app::AppContext;
use crate::ui::Colors;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use eframe::egui;

pub fn mostrar_modal_codigo(ctx: &egui::Context, app: &mut AppContext) {
    if let Some((title, code)) = app.ui.show_code_modal.clone() {
        let mut abierto = true;
        egui::Window::new(
            egui::RichText::new(&title)
                .emphasis()
                .size(TextSize::SUBHEADING)
                .color(Colors::accent()),
        )
        .open(&mut abierto)
        .collapsible(false)
        .resizable(true)
        .default_size([520.0, 300.0])
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .show(ctx, |ui| {
            crate::ui::palette::always_dark(ui, |ui| {
                ui.add_space(6.0);
                let theme = &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()];
                let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap_width: f32| {
                    crate::ui::code_editor::rust_layouter(
                        ui,
                        text.as_str(),
                        wrap_width,
                        &app.editor.syntax_set,
                        theme,
                    )
                };

                let mut code_mut = code.clone();
                let mut frame = egui::Frame::new();
                frame.fill = Colors::surface();
                frame.inner_margin = egui::Margin::same(12);
                frame.corner_radius = egui::CornerRadius::same(6);

                frame.show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    egui::ScrollArea::vertical()
                        .max_height(240.0)
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut code_mut)
                                    .frame(egui::Frame::NONE)
                                    .layouter(&mut layouter)
                                    .code_editor()
                                    .interactive(false)
                                    .desired_width(f32::INFINITY),
                            );
                        });
                });
            });
        });

        if !abierto {
            app.ui.show_code_modal = None;
        }
    }
}
