//! Editor del Code Lab: barra con la ruta y la posición, números de línea,
//! línea actual, guías de sangría y paréntesis de colores.

use std::path::Path;

use eframe::egui;

use crate::app::AppContext;
use crate::core::diagnostic::{Diagnostic, Severity};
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

    let diagnostics: Vec<Diagnostic> = app
        .check
        .fresh_diagnostics(app.obtener_codigo_activo())
        .to_vec();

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
            ui.add_space(6.0);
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
                    &Overlay {
                        options,
                        bounds,
                        line_highlight,
                        diagnostics: &diagnostics,
                        key,
                    },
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

/// Lo que `decorate` necesita además del texto.
struct Overlay<'a> {
    options: EditorOptions,
    /// Zona del editor, para no pintar fuera de ella.
    bounds: egui::Rect,
    line_highlight: egui::layers::ShapeIdx,
    diagnostics: &'a [Diagnostic],
    key: &'static str,
}

impl Overlay<'_> {
    /// El problema más grave de la línea `line` (desde 0).
    fn worst_on(&self, line: usize) -> Option<&Diagnostic> {
        self.diagnostics
            .iter()
            .filter(|d| d.line == line + 1)
            .min_by_key(|d| match d.severity {
                Severity::Error => 0,
                Severity::Warning => 1,
            })
    }
}

fn severity_color(severity: Severity) -> egui::Color32 {
    match severity {
        Severity::Error => Colors::danger(),
        Severity::Warning => Colors::warning(),
    }
}

/// Pinta lo que va alrededor del texto: números de línea, marcas de problemas,
/// línea actual, guías de sangría y, sobre el texto, los problemas del
/// compilador. Todo se alinea con las filas que calculó el `TextEdit`.
fn decorate(
    ui: &egui::Ui,
    output: &egui::text_edit::TextEditOutput,
    code: &str,
    cursor: Cursor,
    overlay: &Overlay,
) {
    let painter = ui.painter();
    let origin = output.galley_pos;
    let options = overlay.options;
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
    // Extremo derecho, arriba y abajo de la última fila de cada línea.
    let mut line_ends: Vec<(f32, f32, f32)> = Vec::new();

    for placed in &output.galley.rows {
        let top = origin.y + placed.pos.y;
        let bottom = top + placed.row.size.y;
        let right = origin.x + placed.pos.x + placed.row.size.x;

        if line + 1 == cursor.line {
            current_rows = Some(match current_rows {
                Some((min, max)) => (min.min(top), max.max(bottom)),
                None => (top, bottom),
            });
        }
        if line_ends.len() <= line {
            line_ends.resize(line + 1, (0.0, 0.0, 0.0));
        }
        line_ends[line] = (right, top, bottom);

        if starts_line {
            let y = (top + bottom) / 2.0;
            match overlay.worst_on(line) {
                Some(problem) => {
                    paint_mark(painter, egui::pos2(origin.x - 22.0, y), problem.severity)
                }
                None => {
                    let color = if line + 1 == cursor.line {
                        Colors::text()
                    } else {
                        Colors::text_dim()
                    };
                    painter.text(
                        egui::pos2(origin.x - 14.0, y),
                        egui::Align2::RIGHT_CENTER,
                        line + 1,
                        number_font.clone(),
                        color,
                    );
                }
            }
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
        let rect = egui::Rect::from_x_y_ranges(overlay.bounds.x_range(), top..=bottom)
            .intersect(overlay.bounds);
        painter.set(
            overlay.line_highlight,
            egui::Shape::rect_filled(rect, egui::CornerRadius::ZERO, Colors::nav_hover()),
        );
    }

    paint_problems(ui, output, code, overlay, &line_ends);
}

/// Marca del margen: círculo para un error, triángulo para un aviso.
fn paint_mark(painter: &egui::Painter, center: egui::Pos2, severity: Severity) {
    let color = severity_color(severity);
    match severity {
        Severity::Error => {
            painter.circle_filled(center, 4.5, color);
        }
        Severity::Warning => {
            let points = vec![
                center + egui::vec2(0.0, -5.0),
                center + egui::vec2(-5.0, 4.0),
                center + egui::vec2(5.0, 4.0),
            ];
            painter.add(egui::Shape::convex_polygon(
                points,
                color,
                egui::Stroke::NONE,
            ));
        }
    }
}

/// Subrayado ondulado, código sin usar atenuado, mensaje al final de la línea
/// y tarjeta con la explicación al pasar el ratón.
fn paint_problems(
    ui: &egui::Ui,
    output: &egui::text_edit::TextEditOutput,
    code: &str,
    overlay: &Overlay,
    line_ends: &[(f32, f32, f32)],
) {
    if overlay.diagnostics.is_empty() {
        return;
    }
    let painter = ui.painter();
    let origin = output.galley_pos;
    let starts = line_starts(code);

    for (index, diagnostic) in overlay.diagnostics.iter().enumerate() {
        let Some(&line_start) = starts.get(diagnostic.line.saturating_sub(1)) else {
            continue;
        };
        let from = line_start + diagnostic.column.saturating_sub(1);
        let to = line_start + diagnostic.end_column.saturating_sub(1);
        let start = output
            .galley
            .pos_from_cursor(egui::text::CCursor::new(from));
        let end = output.galley.pos_from_cursor(egui::text::CCursor::new(to));
        let rect = egui::Rect::from_min_max(
            origin + egui::vec2(start.min.x, start.min.y),
            origin + egui::vec2(end.min.x.max(start.min.x + 6.0), start.max.y),
        );
        let color = severity_color(diagnostic.severity);

        if diagnostic.unused {
            painter.rect_filled(
                rect,
                egui::CornerRadius::ZERO,
                Colors::with_alpha(Colors::code_bg(), 150),
            );
        }
        paint_wavy(
            painter,
            rect.left(),
            rect.right(),
            rect.bottom() - 1.0,
            color,
        );

        ui.interact(
            rect.expand2(egui::vec2(0.0, 2.0)),
            egui::Id::new((overlay.key, "lab_problem", index)),
            egui::Sense::hover(),
        )
        .on_hover_ui(|ui| {
            ui.set_max_width(340.0);
            if let Some(code) = &diagnostic.code {
                ui.label(
                    egui::RichText::new(code)
                        .font(egui::FontId::monospace(TextSize::CAPTION))
                        .color(color),
                );
            }
            ui.label(
                egui::RichText::new(&diagnostic.message)
                    .size(TextSize::SMALL)
                    .color(Colors::text()),
            );
        });
    }

    // Un mensaje corto al final de cada línea con problemas.
    for (line, &(right, top, bottom)) in line_ends.iter().enumerate() {
        let Some(problem) = overlay.worst_on(line) else {
            continue;
        };
        let color = severity_color(problem.severity);
        let text = shorten(&problem.message, 64);
        let galley =
            painter.layout_no_wrap(text, egui::FontId::proportional(TextSize::SMALL), color);
        let pos = egui::pos2(right + 22.0, (top + bottom) / 2.0 - galley.size().y / 2.0);
        let pill = egui::Rect::from_min_size(pos, galley.size()).expand2(egui::vec2(8.0, 2.0));
        painter.rect_filled(
            pill,
            egui::CornerRadius::same(4),
            Colors::with_alpha(color, 28),
        );
        painter.galley(pos, galley, color);
    }
}

fn paint_wavy(painter: &egui::Painter, from: f32, to: f32, y: f32, color: egui::Color32) {
    let mut points = Vec::new();
    let mut x = from;
    let mut up = false;
    while x < to {
        points.push(egui::pos2(x, if up { y - 1.5 } else { y }));
        x += 2.5;
        up = !up;
    }
    points.push(egui::pos2(to, y));
    painter.add(egui::Shape::line(points, egui::Stroke::new(1.2, color)));
}

/// Índice (en caracteres) donde empieza cada línea.
fn line_starts(code: &str) -> Vec<usize> {
    let mut starts = vec![0];
    for (index, ch) in code.chars().enumerate() {
        if ch == '\n' {
            starts.push(index + 1);
        }
    }
    starts
}

/// Acorta un mensaje largo con puntos suspensivos.
fn shorten(message: &str, max_chars: usize) -> String {
    if message.chars().count() <= max_chars {
        return message.to_owned();
    }
    let cut: String = message.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{}…", cut.trim_end())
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
    use super::{Cursor, cursor_position, enclosing_symbol, line_indents, line_starts, shorten};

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

    #[test]
    fn line_starts_are_char_indices() {
        assert_eq!(line_starts("ab\ncd\n"), [0, 3, 6]);
    }

    #[test]
    fn long_messages_are_shortened() {
        assert_eq!(shorten("corto", 10), "corto");
        assert_eq!(shorten("un mensaje demasiado largo", 10), "un mensaj…");
    }
}
