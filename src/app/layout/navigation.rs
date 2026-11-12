use crate::app::AppContext;
use crate::sessions::SessionMeta;
use crate::ui::Colors;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use eframe::egui;

/// Elemento de la barra lateral: número de sesión (opcional) y nombre.
///
/// El seleccionado se marca con un fondo redondeado y su número en el color
/// de acento; el resto solo reacciona al pasar el ratón.
pub fn nav_item_sidebar(
    ui: &mut egui::Ui,
    number: Option<usize>,
    text: &str,
    is_selected: bool,
) -> egui::Response {
    const ALTO: f32 = 30.0;
    const SANGRIA: f32 = 10.0;
    const ANCHO_NUMERO: f32 = 26.0;

    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), ALTO), egui::Sense::click());
    let is_hovered = response.hovered();

    let fondo = if is_selected {
        Some(Colors::nav_selected())
    } else if response.is_pointer_button_down_on() {
        Some(Colors::nav_pressed())
    } else if is_hovered {
        Some(Colors::nav_hover())
    } else {
        None
    };
    if let Some(fondo) = fondo {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(8), fondo);
    }

    let mut x = rect.left() + SANGRIA;
    if let Some(number) = number {
        let color = if is_selected {
            Colors::accent()
        } else {
            Colors::text_dim()
        };
        ui.painter().text(
            egui::pos2(x, rect.center().y),
            egui::Align2::LEFT_CENTER,
            format!("{number:02}"),
            egui::FontId::monospace(TextSize::CAPTION),
            color,
        );
        x += ANCHO_NUMERO;
    }

    let (familia, color) = if is_selected {
        (crate::ui::fonts::medium(), Colors::text_strong())
    } else if is_hovered {
        (egui::FontFamily::Proportional, Colors::text_strong())
    } else {
        (egui::FontFamily::Proportional, Colors::text_muted())
    };
    ui.painter().text(
        egui::pos2(x, rect.center().y),
        egui::Align2::LEFT_CENTER,
        text,
        egui::FontId::new(TextSize::BODY, familia),
        color,
    );

    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Cabecera de grupo de la barra lateral ("Fundamentos", "Intermedio"…).
pub fn nav_group_header(ui: &mut egui::Ui, text: &str) {
    ui.add_space(14.0);
    ui.horizontal(|ui| {
        ui.add_space(10.0);
        ui.label(
            egui::RichText::new(text.to_uppercase())
                .size(TextSize::CAPTION)
                .family(crate::ui::fonts::medium())
                .color(Colors::text_dim()),
        );
    });
    ui.add_space(4.0);
}

/// Pestaña superior con línea indicadora inferior (Underline Tab - Nivel 2).
/// Sin cajas celestes ni border-radius; destaca con tipografía nítida y línea inferior recta del
/// color acento.
pub fn underline_tab(
    ui: &mut egui::Ui,
    text: &str,
    is_selected: bool,
    accent_color: egui::Color32,
) -> egui::Response {
    underline_tab_destacado(ui, text, is_selected, accent_color, false)
}

/// Pestaña superior con línea indicadora inferior y un acento animado opcional.
/// Cuando `destacar` es `true` y la pestaña no está seleccionada, una luz cálida
/// recorre discretamente la línea inferior para invitar al usuario a hacer clic.
pub fn underline_tab_destacado(
    ui: &mut egui::Ui,
    text: &str,
    is_selected: bool,
    accent_color: egui::Color32,
    destacar: bool,
) -> egui::Response {
    let animar = destacar && !is_selected;
    if animar {
        ui.ctx().request_repaint();
    }

    let time = if animar { ui.input(|i| i.time) } else { 0.0 };
    let pulse = if animar {
        ((time * 1.8).sin() * 0.5 + 0.5) as f32
    } else {
        0.0
    };

    ui.push_id(text, |ui| {
        let font_id = egui::FontId::proportional(TextSize::BODY);
        let galley =
            ui.painter()
                .layout_no_wrap(text.to_string(), font_id.clone(), Colors::text_strong());
        let text_width = galley.size().x;

        // El efecto no cambia el ancho de la pestaña para evitar pequeños saltos
        // de layout mientras la animación está activa.
        let h_padding = 10.0;
        let total_w = text_width + h_padding * 2.0;
        let total_h = 28.0;

        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(total_w, total_h), egui::Sense::click());
        let is_hovered = response.hovered();

        // Hover cálido con una pequeña elevación visual, respetando el color del tab.
        if is_hovered && !is_selected {
            ui.painter().rect_filled(
                rect,
                egui::CornerRadius::same(4),
                egui::Color32::from_rgba_unmultiplied(
                    accent_color.r(),
                    accent_color.g(),
                    accent_color.b(),
                    18,
                ),
            );
        }

        // Acento refinado: solo la línea inferior tiene movimiento. Así se
        // conserva la lectura limpia del tab y no aparece una caja ni una
        // línea inesperada en la parte superior.
        if animar {
            let line_y = rect.bottom() - 1.0;
            let line_start = rect.left() + 4.0;
            let line_end = rect.right() - 4.0;
            let line_width = line_end - line_start;
            let base_line = egui::Color32::from_rgba_unmultiplied(
                accent_color.r(),
                accent_color.g(),
                accent_color.b(),
                (24.0 + 18.0 * pulse) as u8,
            );
            ui.painter().line_segment(
                [egui::pos2(line_start, line_y), egui::pos2(line_end, line_y)],
                egui::Stroke::new(1.0, base_line),
            );

            // Un pequeño brillo recorre la línea y desaparece suavemente en
            // los extremos, en lugar de perseguir todo el contorno.
            let highlight_width = (line_width * 0.30).max(18.0);
            let travel = line_width + highlight_width;
            let head = (time as f32 * 22.0).rem_euclid(travel);
            let highlight_start = line_start + head - highlight_width;
            let visible_start = highlight_start.max(line_start);
            let visible_end = (highlight_start + highlight_width).min(line_end);

            if visible_end > visible_start {
                let highlight = egui::Color32::from_rgba_unmultiplied(
                    accent_color.r(),
                    accent_color.g(),
                    accent_color.b(),
                    (90.0 + 55.0 * pulse) as u8,
                );
                let glow = egui::Color32::from_rgba_unmultiplied(
                    accent_color.r(),
                    accent_color.g(),
                    accent_color.b(),
                    (18.0 + 14.0 * pulse) as u8,
                );
                ui.painter().line_segment(
                    [
                        egui::pos2(visible_start, line_y),
                        egui::pos2(visible_end, line_y),
                    ],
                    egui::Stroke::new(4.0, glow),
                );
                ui.painter().line_segment(
                    [
                        egui::pos2(visible_start, line_y),
                        egui::pos2(visible_end, line_y),
                    ],
                    egui::Stroke::new(1.2, highlight),
                );
            }
        }

        // Color del texto
        let text_color = if is_selected {
            Colors::text_strong()
        } else if is_hovered {
            accent_color
        } else if animar {
            // Tono ámbar estable; la animación queda reservada para la línea.
            Colors::accent_soft()
        } else {
            Colors::text_muted()
        };

        // Dibujar texto centrado
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            text,
            font_id,
            text_color,
        );

        // Línea indicadora inferior (Underline plano, recto y nítido)
        if is_selected {
            let line_y = rect.bottom() - 1.0;
            let line_p1 = egui::pos2(rect.left() + 2.0, line_y);
            let line_p2 = egui::pos2(rect.right() - 2.0, line_y);
            ui.painter()
                .line_segment([line_p1, line_p2], egui::Stroke::new(2.0, accent_color));
        } else if is_hovered {
            let line_y = rect.bottom() - 1.0;
            let line_p1 = egui::pos2(rect.left() + 4.0, line_y);
            let line_p2 = egui::pos2(rect.right() - 4.0, line_y);
            ui.painter()
                .line_segment([line_p1, line_p2], egui::Stroke::new(1.5, accent_color));
        } else if animar {
            // Línea inferior sutil que respira
            let line_y = rect.bottom() - 1.0;
            let line_p1 = egui::pos2(rect.left() + 4.0, line_y);
            let line_p2 = egui::pos2(rect.right() - 4.0, line_y);
            let alpha = (30.0 + 60.0 * pulse) as u8;
            ui.painter().line_segment(
                [line_p1, line_p2],
                egui::Stroke::new(
                    1.0,
                    egui::Color32::from_rgba_unmultiplied(
                        accent_color.r(),
                        accent_color.g(),
                        accent_color.b(),
                        alpha,
                    ),
                ),
            );
        }

        response
    })
    .inner
}

/// Separador vertical delgado y centrado verticalmente para barras de navegación o toolbars.
pub fn separador_vertical_centrado(ui: &mut egui::Ui, altura: f32) {
    let (_id, rect) = ui.allocate_space(egui::vec2(16.0, 24.0));
    let center_x = rect.center().x;
    let center_y = rect.center().y;
    ui.painter().line_segment(
        [
            egui::pos2(center_x, center_y - altura / 2.0),
            egui::pos2(center_x, center_y + altura / 2.0),
        ],
        egui::Stroke::new(1.0, Colors::border()),
    );
}

/// Tamaño del texto de las pestañas superiores.
const TAB_FONT_SIZE: f32 = 13.0;
/// Margen horizontal a cada lado del texto de una pestaña.
const TAB_PADDING: f32 = 10.0;
const NAV_ICON: f32 = 18.0;
/// Ancho que ocupa `separador_vertical_centrado`.
const NAV_SEPARATOR: f32 = 16.0;

/// Cuánto contenido cabe en la barra superior con el ancho actual.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NavDensity {
    /// Título, pestañas y Code Lab alineado a la derecha.
    Full,
    /// Sin el título de la sesión: ya se lee en la barra lateral.
    Compact,
    /// Las pestañas saltan de fila en lugar de salirse de la ventana.
    Wrapped,
}

impl NavDensity {
    /// Holgura para que una pestaña no quede pegada al borde por redondeos
    /// de la medición.
    const MARGEN: f32 = 32.0;

    fn for_width(available: f32, title: f32, tabs: f32, code_lab: f32) -> Self {
        let available = available - Self::MARGEN;
        if title + tabs + code_lab <= available {
            Self::Full
        } else if tabs + code_lab <= available {
            Self::Compact
        } else {
            Self::Wrapped
        }
    }
}

/// En una fila que se ajusta, salta de línea si no caben `ancho` píxeles más.
///
/// Las pestañas se dibujan dentro de `push_id`, cuyo sub-`Ui` no participa en
/// el ajuste de línea del padre; por eso hay que decidirlo antes.
fn reservar_en_fila(ui: &mut egui::Ui, ancho: f32) {
    let al_inicio = ui.cursor().left() <= ui.max_rect().left() + 0.5;
    if ui.layout().main_wrap && !al_inicio && ui.available_size_before_wrap().x < ancho {
        ui.end_row();
    }
}

fn tab_width(ui: &egui::Ui, text: &str) -> f32 {
    let galley = ui.painter().layout_no_wrap(
        text.to_owned(),
        egui::FontId::proportional(TAB_FONT_SIZE),
        Colors::text_strong(),
    );
    galley.size().x + TAB_PADDING * 2.0
}

/// Barra superior colapsable de una sesión: título, pestañas teóricas y
/// acceso al Code Lab. Devuelve la pestaña que el usuario acaba de elegir.
///
/// Se adapta al ancho disponible (ver [`NavDensity`]) para que ninguna
/// pestaña quede cortada al estrechar la ventana o al ampliar el zoom.
pub fn session_top_nav(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    meta: &SessionMeta,
    active_tab: usize,
) -> Option<usize> {
    let mut selected = None;
    let mut is_expanded = app.ui.mostrar_nav_superior;

    egui::Panel::top("app_nav_top_header")
        .frame(
            egui::Frame::default()
                .fill(Colors::bg_app())
                .inner_margin(4.0),
        )
        .resizable(false)
        .show_collapsible(ui, &mut is_expanded, |ui| {
            let gap = ui.spacing().item_spacing.x;
            let title_galley = ui.painter().layout_no_wrap(
                meta.title.to_owned(),
                egui::FontId::proportional(TextSize::LEAD),
                Colors::accent(),
            );
            let title_w = 5.0 + title_galley.size().x + NAV_SEPARATOR + gap * 2.0;
            let tabs_w = NAV_ICON
                + 4.0
                + meta
                    .tabs
                    .iter()
                    .map(|&(text, _)| tab_width(ui, text) + gap)
                    .sum::<f32>();
            let code_lab_w = tab_width(ui, "Code Lab") + NAV_ICON + NAV_SEPARATOR + 5.0 + gap * 3.0;
            let density = NavDensity::for_width(ui.available_width(), title_w, tabs_w, code_lab_w);

            ui.add_space(2.0);
            let mut barra = |ui: &mut egui::Ui| {
                if density == NavDensity::Full {
                    ui.add_space(5.0);
                    ui.label(
                        egui::RichText::new(meta.title)
                            .size(TextSize::LEAD)
                            .emphasis()
                            .color(Colors::accent()),
                    );
                    separador_vertical_centrado(ui, 14.0);
                }
                theory_tabs(ui, meta, active_tab, &mut selected);
                if density == NavDensity::Wrapped {
                    code_lab_tab(ui, meta, active_tab, &mut selected);
                } else {
                    ui.scope_builder(
                        egui::UiBuilder::new()
                            .id(egui::Id::new("nav_right_section"))
                            .layout(egui::Layout::right_to_left(egui::Align::Center)),
                        |ui| {
                            ui.add_space(5.0);
                            code_lab_tab(ui, meta, active_tab, &mut selected);
                            separador_vertical_centrado(ui, 14.0);
                        },
                    );
                }
            };

            if density == NavDensity::Wrapped {
                ui.horizontal_wrapped(|ui| barra(ui));
            } else {
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), 30.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    barra,
                );
            }
            ui.add_space(2.0);
        });

    app.ui.mostrar_nav_superior = is_expanded;
    selected
}

fn theory_tabs(
    ui: &mut egui::Ui,
    meta: &SessionMeta,
    active_tab: usize,
    selected: &mut Option<usize>,
) {
    let img_book = egui::Image::new(crate::assets::icons::BOOK_LINE)
        .fit_to_exact_size(egui::Vec2::splat(NAV_ICON));
    let (_id, book_rect) = ui.allocate_space(egui::Vec2::splat(NAV_ICON));
    img_book.paint_at(ui, book_rect);
    ui.add_space(4.0);

    for &(texto, indice) in meta.tabs {
        reservar_en_fila(ui, tab_width(ui, texto));
        if underline_tab(ui, texto, active_tab == indice, Colors::accent_alt()).clicked() {
            *selected = Some(indice);
        }
    }
}

/// Pestaña del Code Lab con su icono, que late suavemente mientras no está activa.
fn code_lab_tab(
    ui: &mut egui::Ui,
    meta: &SessionMeta,
    active_tab: usize,
    selected: &mut Option<usize>,
) {
    let activo = active_tab == meta.code_lab_tab;
    let right_to_left = ui.layout().prefer_right_to_left();
    let icono = |ui: &mut egui::Ui| {
        let (_id, code_rect) = ui.allocate_space(egui::Vec2::splat(NAV_ICON));
        let pulse = ((ui.input(|i| i.time) * 1.8).sin() * 0.5 + 0.5) as f32;
        let tint = if activo {
            Colors::accent()
        } else {
            egui::Color32::from_rgb(
                (205.0 + 35.0 * pulse) as u8,
                (140.0 + 25.0 * pulse) as u8,
                (65.0 + 20.0 * pulse) as u8,
            )
        };
        egui::Image::new(crate::assets::icons::MONITOR_CODE_LINE)
            .fit_to_exact_size(egui::Vec2::splat(NAV_ICON))
            .tint(tint)
            .paint_at(ui, code_rect);
    };

    // El icono va siempre a la izquierda del texto. En una fila de derecha a
    // izquierda eso significa colocarlo después.
    if !right_to_left {
        reservar_en_fila(ui, NAV_ICON + tab_width(ui, "Code Lab"));
        icono(ui);
    }
    if underline_tab_destacado(ui, "Code Lab", activo, Colors::accent(), !activo).clicked() {
        *selected = Some(meta.code_lab_tab);
    }
    if right_to_left {
        icono(ui);
    }
}

#[cfg(test)]
mod tests {
    use super::NavDensity;

    #[test]
    fn density_drops_title_before_wrapping_tabs() {
        assert_eq!(
            NavDensity::for_width(1100.0, 200.0, 500.0, 150.0),
            NavDensity::Full
        );
        assert_eq!(
            NavDensity::for_width(800.0, 200.0, 500.0, 150.0),
            NavDensity::Compact
        );
        assert_eq!(
            NavDensity::for_width(600.0, 200.0, 500.0, 150.0),
            NavDensity::Wrapped
        );
    }
}
