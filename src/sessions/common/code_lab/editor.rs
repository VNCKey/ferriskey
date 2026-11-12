//! Editor del Code Lab: barra con la ruta y la posición, números de línea,
//! línea actual, guías de sangría y paréntesis de colores.

use std::path::Path;

use eframe::egui;

use crate::app::AppContext;
use crate::core::preferences::EditorOptions;
use crate::ui::code_editor::{EDITOR_FONT_SIZE, editor_layouter};
use crate::ui::{Colors, TextSize};

const BAR_HEIGHT: f32 = 30.0;
const INDENT_WIDTH: usize = 4;

/// Posición del cursor, con líneas y columnas desde 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cursor {
    line: usize,
    column: usize,
}

impl Cursor {
    const START: Self = Self { line: 1, column: 1 };
}

pub fn show(ui: &mut egui::Ui, app: &mut AppContext, key: &'static str) {
    let options = app.editor.options;
    let syntax_set = app.editor.syntax_set.clone();
    let theme = app.editor.theme_set.themes[crate::ui::palette::syntax_theme()].clone();
    let file = app
        .project
        .selected_file
        .clone()
        .unwrap_or_else(|| "main.rs".to_owned());
    let extension = Path::new(&file)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("rs")
        .to_owned();

    let cursor_id = egui::Id::new((key, "lab_cursor"));
    let cursor: Cursor = ui
        .data(|data| data.get_temp(cursor_id))
        .unwrap_or(Cursor::START);

    let (code, _) = app.obtener_editor_activo_mut();
    status_bar(ui, &file, code, cursor);

    let mut layouter = |ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap_width: f32| {
        editor_layouter(
            ui,
            text.as_str(),
            wrap_width,
            &syntax_set,
            &theme,
            &extension,
            options.rainbow_brackets,
        )
    };

    let view_height = ui.available_height();
    let bounds = ui.available_rect_before_wrap();
    let saved_style = (**ui.style()).clone();
    scrollbar_style(ui);

    let new_cursor = egui::ScrollArea::vertical()
        .id_salt((key, "codelab_editor"))
        .max_height(view_height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
                let lines = code.split('\n').count().max(1);
                let gutter = gutter_width(ui, lines);
                ui.add_space(gutter);

                let line_highlight = ui.painter().add(egui::Shape::Noop);
                let output = egui::TextEdit::multiline(code)
                    .frame(egui::Frame::NONE)
                    .layouter(&mut layouter)
                    .code_editor()
                    .desired_width(ui.available_width())
                    .min_size(egui::vec2(0.0, view_height))
                    .lock_focus(true)
                    .show(ui);

                let cursor = output
                    .cursor_range
                    .map(|range| cursor_position(code, range.primary.index.0));
                decorate(
                    ui,
                    &output,
                    code,
                    cursor.unwrap_or(Cursor::START),
                    options,
                    (bounds, line_highlight),
                );
                cursor
            })
            .inner
        })
        .inner;

    ui.set_style(saved_style);
    if let Some(cursor) = new_cursor {
        ui.data_mut(|data| data.insert_temp(cursor_id, cursor));
    }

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

/// Ruta del archivo y símbolo actual a la izquierda; posición a la derecha.
fn status_bar(ui: &mut egui::Ui, file: &str, code: &str, cursor: Cursor) {
    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(16, 0))
        .show(ui, |ui| {
            ui.set_height(BAR_HEIGHT);
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let text = |label: String, color: egui::Color32| {
                    egui::RichText::new(label)
                        .font(egui::FontId::monospace(TextSize::CAPTION))
                        .color(color)
                };
                ui.label(text(file.to_owned(), Colors::text_dim()));
                if let Some(symbol) = enclosing_symbol(code, cursor.line) {
                    ui.label(text("›".to_owned(), Colors::text_dim()));
                    ui.label(text(symbol, Colors::text_muted()));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(text(
                        format!("Ln {}, Col {}", cursor.line, cursor.column),
                        Colors::text_dim(),
                    ));
                });
            });
        });
    let y = ui.cursor().top();
    ui.painter().hline(
        ui.max_rect().x_range(),
        y,
        egui::Stroke::new(1.0, Colors::border()),
    );
}

/// Ancho que reserva la columna de números a la izquierda del texto.
fn gutter_width(ui: &egui::Ui, lines: usize) -> f32 {
    let digits = lines.to_string().len().max(2);
    let one = ui
        .painter()
        .layout_no_wrap(
            "0".to_owned(),
            egui::FontId::monospace(TextSize::SMALL),
            Colors::text_dim(),
        )
        .size()
        .x;
    16.0 + digits as f32 * one + 18.0
}

/// Pinta lo que va alrededor del texto: números de línea, línea actual y
/// guías de sangría. Todo se alinea con las filas que calculó el `TextEdit`.
fn decorate(
    ui: &egui::Ui,
    output: &egui::text_edit::TextEditOutput,
    code: &str,
    cursor: Cursor,
    options: EditorOptions,
    (bounds, line_highlight): (egui::Rect, egui::layers::ShapeIdx),
) {
    let painter = ui.painter();
    let origin = output.galley_pos;
    let space_width = painter
        .layout_no_wrap(
            " ".to_owned(),
            egui::FontId::monospace(EDITOR_FONT_SIZE),
            egui::Color32::PLACEHOLDER,
        )
        .size()
        .x;
    let indents = line_indents(code);
    let number_font = egui::FontId::monospace(TextSize::SMALL);

    let mut line = 0usize; // índice de la línea lógica (desde 0)
    let mut starts_line = true;
    let mut current_rows: Option<(f32, f32)> = None;

    for placed in &output.galley.rows {
        let top = origin.y + placed.pos.y;
        let bottom = top + placed.row.size.y;

        if line + 1 == cursor.line {
            current_rows = Some(match current_rows {
                Some((min, max)) => (min.min(top), max.max(bottom)),
                None => (top, bottom),
            });
        }

        if starts_line {
            let color = if line + 1 == cursor.line {
                Colors::text()
            } else {
                Colors::text_dim()
            };
            painter.text(
                egui::pos2(origin.x - 14.0, (top + bottom) / 2.0),
                egui::Align2::RIGHT_CENTER,
                line + 1,
                number_font.clone(),
                color,
            );
        }

        if options.indent_guides {
            let levels = indents.get(line).copied().unwrap_or(0);
            for level in 0..levels {
                let x = origin.x + (level * INDENT_WIDTH) as f32 * space_width + 1.0;
                painter.vline(
                    x,
                    top..=bottom,
                    egui::Stroke::new(1.0, Colors::border_strong()),
                );
            }
        }

        starts_line = placed.ends_with_newline;
        if placed.ends_with_newline {
            line += 1;
        }
    }

    if options.current_line
        && let Some((top, bottom)) = current_rows
    {
        let rect = egui::Rect::from_x_y_ranges(bounds.x_range(), top..=bottom).intersect(bounds);
        painter.set(
            line_highlight,
            egui::Shape::rect_filled(rect, egui::CornerRadius::ZERO, Colors::nav_hover()),
        );
    }
}

/// Niveles de sangría de cada línea. Una línea en blanco hereda el de la
/// anterior para que las guías no se corten dentro de un bloque.
fn line_indents(code: &str) -> Vec<usize> {
    let mut previous = 0;
    code.split('\n')
        .map(|line| {
            if line.trim().is_empty() {
                return previous;
            }
            let spaces = line.chars().take_while(|c| *c == ' ').count();
            previous = spaces / INDENT_WIDTH;
            previous
        })
        .collect()
}

/// Línea y columna (desde 1) del carácter número `index`.
fn cursor_position(code: &str, index: usize) -> Cursor {
    let mut line = 1;
    let mut column = 1;
    for ch in code.chars().take(index) {
        if ch == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    Cursor { line, column }
}

/// Nombre de la función, struct, impl… de primer nivel que contiene la línea
/// `line` (desde 1), por ejemplo `fn main`.
fn enclosing_symbol(code: &str, line: usize) -> Option<String> {
    const HEADERS: [&str; 6] = ["fn ", "struct ", "enum ", "trait ", "mod ", "impl"];
    let lines: Vec<&str> = code.split('\n').collect();
    let start = line.saturating_sub(1).min(lines.len().checked_sub(1)?);

    for text in lines[..=start].iter().rev() {
        if text.starts_with(char::is_whitespace) {
            continue;
        }
        let header = text
            .trim_start_matches("pub ")
            .trim_start_matches("pub(crate) ");
        let Some(prefix) = HEADERS.iter().find(|prefix| header.starts_with(**prefix)) else {
            continue;
        };
        let end = if *prefix == "impl" {
            header.find('{')
        } else {
            header.find(['(', '{', '<', ';'])
        }
        .unwrap_or(header.len());
        return Some(header[..end].trim().to_owned());
    }
    None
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

#[cfg(test)]
mod tests {
    use super::{Cursor, cursor_position, enclosing_symbol, line_indents};

    #[test]
    fn the_cursor_position_counts_lines_and_columns_from_one() {
        let code = "fn main() {\n    let x = 1;\n}";
        assert_eq!(cursor_position(code, 0), Cursor { line: 1, column: 1 });
        assert_eq!(cursor_position(code, 16), Cursor { line: 2, column: 5 });
        assert_eq!(
            cursor_position(code, code.chars().count()),
            Cursor { line: 3, column: 2 }
        );
    }

    #[test]
    fn the_enclosing_symbol_is_the_nearest_top_level_item() {
        let code = "use std::fmt;\n\nstruct Jugador {\n    vidas: u8,\n}\n\nfn curar(j: &mut Jugador) {\n    j.vidas += 1;\n}\n\nimpl<'a> Extracto<'a> {\n    fn obtener(&self) {}\n}\n";
        assert_eq!(enclosing_symbol(code, 1), None);
        assert_eq!(enclosing_symbol(code, 4).as_deref(), Some("struct Jugador"));
        assert_eq!(enclosing_symbol(code, 8).as_deref(), Some("fn curar"));
        assert_eq!(
            enclosing_symbol(code, 12).as_deref(),
            Some("impl<'a> Extracto<'a>")
        );
    }

    #[test]
    fn blank_lines_inherit_the_indent_of_the_previous_line() {
        let code = "fn f() {\n    a;\n\n    b;\n}";
        assert_eq!(line_indents(code), [0, 1, 1, 1, 0]);
    }
}
