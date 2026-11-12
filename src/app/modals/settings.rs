//! Ventana de configuración: apariencia, atajos de teclado y comandos de Cargo.

use eframe::egui;

use super::comandos::COMANDOS_TALLER;
use crate::app::AppContext;
use crate::app::layout::navigation::nav_item_sidebar;
use crate::core::preferences::ThemeMode;
use crate::ui::palette::{self, Palette};
use crate::ui::{Colors, RichTextExt, TextSize, btn_action_small, inline_code_chip};

pub const TAB_APARIENCIA: usize = 0;
pub const TAB_ATAJOS: usize = 1;
pub const TAB_COMANDOS: usize = 2;
pub const TAB_EDITOR: usize = 3;
pub const TAB_PROGRESO: usize = 4;
pub const TAB_PROFESOR: usize = 5;

const SECCIONES: [(usize, &str, &str); 6] = [
    (
        TAB_APARIENCIA,
        "Apariencia",
        "Elige cómo se ve FerrisPE. Las zonas de código, como el Code Lab, se mantienen oscuras en ambos modos.",
    ),
    (
        TAB_EDITOR,
        "Editor",
        "Ayudas visuales del editor del Code Lab. Se recuerdan entre sesiones.",
    ),
    (
        TAB_PROFESOR,
        "Profesor IA",
        "Un chat que responde tus dudas. Elige cómo se conecta.",
    ),
    (
        TAB_PROGRESO,
        "Progreso",
        "Los retos que has superado en el Code Lab.",
    ),
    (
        TAB_ATAJOS,
        "Atajos de teclado",
        "Combinaciones disponibles en toda la aplicación.",
    ),
    (
        TAB_COMANDOS,
        "Comandos de Cargo",
        "Referencia rápida. «Usar» escribe el comando en la terminal integrada.",
    ),
];

/// Un atajo global. Cada elemento de `combinaciones` es una alternativa, y
/// cada alternativa, las teclas que se pulsan a la vez.
struct Atajo {
    combinaciones: &'static [&'static [&'static str]],
    accion: &'static str,
    descripcion: &'static str,
}

/// Debe coincidir con `app/shortcuts.rs`.
const ATAJOS: &[Atajo] = &[
    Atajo {
        combinaciones: &[&["Ctrl", "Enter"], &["F5"]],
        accion: "Ejecutar proyecto",
        descripcion: "Guarda el archivo abierto y ejecuta cargo run.",
    },
    Atajo {
        combinaciones: &[&["Ctrl", "S"]],
        accion: "Guardar",
        descripcion: "Guarda el archivo del proyecto activo.",
    },
    Atajo {
        combinaciones: &[&["Ctrl", "T"]],
        accion: "Terminal",
        descripcion: "Abre o cierra la terminal flotante.",
    },
    Atajo {
        combinaciones: &[&["Ctrl", "I"]],
        accion: "Salida de Cargo",
        descripcion: "Abre o cierra la ventana con la salida de compilación.",
    },
    Atajo {
        combinaciones: &[&["Ctrl", "B"]],
        accion: "Barra lateral",
        descripcion: "Muestra u oculta la lista de sesiones.",
    },
    Atajo {
        combinaciones: &[&["Ctrl", "H"]],
        accion: "Barra superior",
        descripcion: "Muestra u oculta las pestañas de la sesión.",
    },
    Atajo {
        combinaciones: &[&["Ctrl", "J"]],
        accion: "Barra de estado",
        descripcion: "Muestra u oculta la barra inferior.",
    },
    Atajo {
        combinaciones: &[&["F11"]],
        accion: "Pantalla completa",
        descripcion: "Entra o sale de la pantalla completa.",
    },
    Atajo {
        combinaciones: &[&["Esc"], &["Ctrl", "W"]],
        accion: "Cerrar ventanas",
        descripcion: "Cierra las ventanas flotantes abiertas.",
    },
];

const ANCHO_NAV: f32 = 200.0;
const TAMANO_MAXIMO: egui::Vec2 = egui::vec2(780.0, 540.0);
/// Margen mínimo entre la ventana y el borde de la aplicación.
const MARGEN_EXTERIOR: f32 = 24.0;

pub fn mostrar_modal_settings(ctx: &egui::Context, app: &mut AppContext) {
    if !app.ui.show_settings_modal {
        return;
    }

    let pantalla = ctx.content_rect().size();
    let tamano = (pantalla - egui::Vec2::splat(MARGEN_EXTERIOR * 2.0))
        .min(TAMANO_MAXIMO)
        .max(egui::vec2(320.0, 260.0));

    let frame = egui::Frame::new()
        .fill(Colors::bg_canvas())
        .stroke(egui::Stroke::new(1.0, Colors::border_strong()))
        .corner_radius(egui::CornerRadius::same(14))
        .shadow(egui::Shadow {
            offset: [0, 12],
            blur: 32,
            spread: 0,
            color: egui::Color32::from_black_alpha(110),
        });

    let mut cerrar = false;
    let respuesta = egui::Modal::new(egui::Id::new("modal_configuracion"))
        .frame(frame)
        .show(ctx, |ui| {
            ui.set_min_size(tamano);
            ui.set_max_size(tamano);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                navegacion(ui, &mut app.ui.settings_tab, tamano.y);
                ui.vertical(|ui| {
                    ui.set_width(tamano.x - ANCHO_NAV);
                    cerrar = contenido(ui, app, tamano.y);
                });
            });
        });

    if cerrar || respuesta.should_close() {
        app.ui.show_settings_modal = false;
    }
}

/// Columna izquierda con el título y las secciones.
fn navegacion(ui: &mut egui::Ui, seccion: &mut usize, alto: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ANCHO_NAV, alto), egui::Sense::hover());
    ui.painter().rect_filled(
        rect,
        egui::CornerRadius {
            nw: 14,
            sw: 14,
            ne: 0,
            se: 0,
        },
        Colors::bg_app(),
    );
    ui.painter().vline(
        rect.right(),
        rect.y_range(),
        egui::Stroke::new(1.0, Colors::border()),
    );

    // Sin layout explícito heredaría el horizontal del contenedor.
    let mut nav = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(egui::vec2(12.0, 20.0)))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    nav.add_space(2.0);
    nav.horizontal(|ui| {
        ui.add_space(10.0);
        ui.label(
            egui::RichText::new("Configuración")
                .size(TextSize::LEAD)
                .bold()
                .color(Colors::text_strong()),
        );
    });
    nav.add_space(16.0);
    for (indice, nombre, _) in SECCIONES {
        if nav_item_sidebar(&mut nav, None, nombre, *seccion == indice).clicked() {
            *seccion = indice;
        }
        nav.add_space(2.0);
    }
}

/// Columna derecha: cabecera de la sección y su contenido. Devuelve `true`
/// si el usuario pulsó el botón de cerrar.
fn contenido(ui: &mut egui::Ui, app: &mut AppContext, alto: f32) -> bool {
    let (_, titulo, descripcion) = SECCIONES
        .iter()
        .copied()
        .find(|(indice, _, _)| *indice == app.ui.settings_tab)
        .unwrap_or(SECCIONES[0]);

    let mut cerrar = false;
    egui::Frame::new()
        .inner_margin(egui::Margin {
            left: 28,
            right: 20,
            top: 20,
            bottom: 20,
        })
        .show(ui, |ui| {
            ui.set_min_height(alto - 40.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(titulo)
                        .size(TextSize::SUBHEADING)
                        .bold()
                        .color(Colors::text_strong()),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    cerrar = boton_cerrar(ui).clicked();
                });
            });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(descripcion)
                    .size(TextSize::SMALL)
                    .color(Colors::text_muted()),
            );
            ui.add_space(18.0);

            egui::ScrollArea::vertical()
                .id_salt("configuracion_scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| match app.ui.settings_tab {
                    TAB_ATAJOS => seccion_atajos(ui),
                    TAB_EDITOR => seccion_editor(ui, app),
                    TAB_PROFESOR => super::settings_ai::seccion_profesor(ui, app),
                    TAB_PROGRESO => seccion_progreso(ui, app),
                    TAB_COMANDOS => {
                        if let Some(comando) = seccion_comandos(ui) {
                            app.terminal.term_input = comando.to_owned();
                            app.ui.show_terminal_modal = true;
                            app.ui.show_settings_modal = false;
                        }
                    }
                    _ => seccion_apariencia(ui, app),
                });
        });
    cerrar
}

fn boton_cerrar(ui: &mut egui::Ui) -> egui::Response {
    let (rect, respuesta) = ui.allocate_exact_size(egui::Vec2::splat(28.0), egui::Sense::click());
    if respuesta.hovered() {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(8), Colors::nav_hover());
    }
    let color = if respuesta.hovered() {
        Colors::text_strong()
    } else {
        Colors::text_muted()
    };
    egui::Image::new(crate::assets::icons::CLOSE_BOLD)
        .tint(color)
        .paint_at(ui, rect.shrink(8.0));
    respuesta
        .on_hover_text("Cerrar (Esc)")
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

// ── Apariencia ───────────────────────────────────────────────────────────

fn seccion_apariencia(ui: &mut egui::Ui, app: &mut AppContext) {
    let mut elegido = None;
    crate::ui::columns(ui, 2, |columnas| {
        for (columna, (modo, descripcion)) in columnas.iter_mut().zip([
            (
                ThemeMode::NocheRust,
                "Oscuro. Azul noche con acento naranja.",
            ),
            (ThemeMode::Papel, "Claro. Blanco cálido para leer teoría."),
        ]) {
            if tarjeta_tema(columna, modo, descripcion, app.ui.theme == modo).clicked() {
                elegido = Some(modo);
            }
        }
    });
    if let Some(modo) = elegido {
        app.establecer_tema(modo);
    }
}

/// Tarjeta seleccionable con una miniatura pintada con los colores del modo.
fn tarjeta_tema(
    ui: &mut egui::Ui,
    modo: ThemeMode,
    descripcion: &str,
    activo: bool,
) -> egui::Response {
    let p = palette::palette_for(modo);
    let ancho = ui.available_width() - 8.0;
    let (rect, respuesta) = ui.allocate_exact_size(egui::vec2(ancho, 190.0), egui::Sense::click());

    let borde = if activo {
        egui::Stroke::new(2.0, Colors::accent())
    } else if respuesta.hovered() {
        egui::Stroke::new(1.0, Colors::border_strong())
    } else {
        egui::Stroke::new(1.0, Colors::border())
    };
    ui.painter().rect(
        rect,
        egui::CornerRadius::same(12),
        Colors::surface(),
        borde,
        egui::StrokeKind::Inside,
    );

    let miniatura = egui::Rect::from_min_size(
        rect.min + egui::vec2(12.0, 12.0),
        egui::vec2(rect.width() - 24.0, 110.0),
    );
    pintar_miniatura(ui.painter(), miniatura, p);

    let texto_y = miniatura.bottom() + 14.0;
    ui.painter().text(
        egui::pos2(rect.left() + 14.0, texto_y),
        egui::Align2::LEFT_TOP,
        modo.label(),
        egui::FontId::new(TextSize::BODY, crate::ui::fonts::medium()),
        Colors::text_strong(),
    );
    if activo {
        ui.painter().text(
            egui::pos2(rect.right() - 14.0, texto_y),
            egui::Align2::RIGHT_TOP,
            "Activo",
            egui::FontId::new(TextSize::CAPTION, crate::ui::fonts::medium()),
            Colors::accent(),
        );
    }
    ui.painter().text(
        egui::pos2(rect.left() + 14.0, texto_y + 22.0),
        egui::Align2::LEFT_TOP,
        descripcion,
        egui::FontId::proportional(TextSize::SMALL),
        Colors::text_muted(),
    );

    respuesta
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(format!("Usar el modo {}", modo.label()))
}

/// Ventana en miniatura: barra lateral, título, dos líneas de texto y un botón.
fn pintar_miniatura(painter: &egui::Painter, rect: egui::Rect, p: &Palette) {
    let radio = egui::CornerRadius::same(8);
    painter.rect_filled(rect, radio, p.bg_canvas);
    painter.rect_stroke(
        rect,
        radio,
        egui::Stroke::new(1.0, p.border),
        egui::StrokeKind::Inside,
    );

    let lateral =
        egui::Rect::from_min_size(rect.min, egui::vec2(rect.width() * 0.28, rect.height()));
    painter.rect_filled(
        lateral,
        egui::CornerRadius {
            nw: 8,
            sw: 8,
            ne: 0,
            se: 0,
        },
        p.bg_app,
    );
    for i in 0..4 {
        let y = lateral.top() + 14.0 + i as f32 * 14.0;
        let color = if i == 1 { p.nav_selected } else { p.bg_app };
        let fila = egui::Rect::from_min_size(
            egui::pos2(lateral.left() + 6.0, y - 4.0),
            egui::vec2(lateral.width() - 12.0, 11.0),
        );
        painter.rect_filled(fila, egui::CornerRadius::same(3), color);
        let barra = egui::Rect::from_min_size(
            egui::pos2(lateral.left() + 10.0, y - 1.0),
            egui::vec2(lateral.width() * 0.5, 4.0),
        );
        let tono = if i == 1 { p.accent } else { p.text_dim };
        painter.rect_filled(barra, egui::CornerRadius::same(2), tono);
    }

    let x = lateral.right() + 12.0;
    let ancho = rect.right() - x - 12.0;
    let barra = |y: f32, fraccion: f32, alto: f32, color: egui::Color32| {
        painter.rect_filled(
            egui::Rect::from_min_size(egui::pos2(x, y), egui::vec2(ancho * fraccion, alto)),
            egui::CornerRadius::same(2),
            color,
        );
    };
    barra(rect.top() + 14.0, 0.45, 8.0, p.accent);
    barra(rect.top() + 32.0, 0.9, 4.0, p.text_muted);
    barra(rect.top() + 42.0, 0.75, 4.0, p.text_muted);
    let tarjeta =
        egui::Rect::from_min_size(egui::pos2(x, rect.top() + 56.0), egui::vec2(ancho, 26.0));
    painter.rect_filled(tarjeta, egui::CornerRadius::same(4), p.surface);
    painter.rect_stroke(
        tarjeta,
        egui::CornerRadius::same(4),
        egui::Stroke::new(1.0, p.border),
        egui::StrokeKind::Inside,
    );
    barra(rect.top() + 92.0, 0.3, 8.0, p.accent);
}

// ── Atajos ───────────────────────────────────────────────────────────────

fn seccion_atajos(ui: &mut egui::Ui) {
    for (indice, atajo) in ATAJOS.iter().enumerate() {
        if indice > 0 {
            separador(ui);
        }
        ui.horizontal_wrapped(|ui| {
            ui.set_min_height(36.0);
            ui.vertical(|ui| {
                ui.set_width((ui.available_width() * 0.4).min(190.0));
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    for (alternativa, teclas) in atajo.combinaciones.iter().enumerate() {
                        if alternativa > 0 {
                            texto_tenue(ui, "o");
                        }
                        for (n, tecla) in teclas.iter().enumerate() {
                            if n > 0 {
                                texto_tenue(ui, "+");
                            }
                            tecla_dibujada(ui, tecla);
                        }
                    }
                });
            });
            ui.vertical(|ui| {
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(atajo.accion)
                        .size(TextSize::BODY)
                        .family(crate::ui::fonts::medium())
                        .color(Colors::text_strong()),
                );
                ui.label(
                    egui::RichText::new(atajo.descripcion)
                        .size(TextSize::SMALL)
                        .color(Colors::text_muted()),
                );
            });
        });
    }
}

/// Una tecla con aspecto de tecla física.
fn tecla_dibujada(ui: &mut egui::Ui, tecla: &str) {
    let galley = ui.painter().layout_no_wrap(
        tecla.to_owned(),
        egui::FontId::new(TextSize::CAPTION, crate::ui::fonts::medium()),
        Colors::text(),
    );
    let tamano = egui::vec2((galley.size().x + 14.0).max(24.0), 24.0);
    let (rect, _) = ui.allocate_exact_size(tamano, egui::Sense::hover());
    let radio = egui::CornerRadius::same(6);
    // Un borde inferior algo más grueso imita la profundidad de la tecla.
    ui.painter()
        .rect_filled(rect, radio, Colors::border_strong());
    ui.painter().rect_filled(
        rect.with_max_y(rect.bottom() - 2.0),
        radio,
        Colors::surface_alt(),
    );
    ui.painter().galley(
        rect.center() - egui::vec2(galley.size().x / 2.0, galley.size().y / 2.0 + 1.0),
        galley,
        Colors::text(),
    );
}

pub(super) fn texto_tenue(ui: &mut egui::Ui, texto: &str) {
    ui.label(
        egui::RichText::new(texto)
            .size(TextSize::CAPTION)
            .color(Colors::text_dim()),
    );
}

pub(super) fn separador(ui: &mut egui::Ui) {
    ui.add_space(6.0);
    let (linea, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(linea, 0.0, Colors::border());
    ui.add_space(6.0);
}

// ── Editor ───────────────────────────────────────────────────────────────

fn seccion_editor(ui: &mut egui::Ui, app: &mut AppContext) {
    let mut opciones = app.editor.options;
    interruptor(
        ui,
        &mut opciones.current_line,
        "Resaltar la línea actual",
        "Un fondo suave en la línea donde está el cursor.",
    );
    separador(ui);
    interruptor(
        ui,
        &mut opciones.indent_guides,
        "Guías de sangría",
        "Líneas verticales que muestran cada nivel de sangría.",
    );
    separador(ui);
    interruptor(
        ui,
        &mut opciones.rainbow_brackets,
        "Paréntesis de colores",
        "Cada nivel de paréntesis, corchetes y llaves tiene su color.",
    );
    ui.add_space(14.0);
    texto_tenue(
        ui,
        "El tema de colores Brasa se aplica siempre en el modo oscuro.",
    );
    app.establecer_opciones_editor(opciones);
}

/// Fila con un interruptor a la derecha, el título y su explicación.
pub(super) fn interruptor(ui: &mut egui::Ui, valor: &mut bool, titulo: &str, descripcion: &str) {
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (rect, respuesta) =
                ui.allocate_exact_size(egui::vec2(38.0, 22.0), egui::Sense::click());
            if respuesta.clicked() {
                *valor = !*valor;
            }
            let fondo = if *valor {
                Colors::accent()
            } else {
                Colors::border_strong()
            };
            ui.painter()
                .rect_filled(rect, egui::CornerRadius::same(11), fondo);
            let x = if *valor {
                rect.right() - 11.0
            } else {
                rect.left() + 11.0
            };
            ui.painter().circle_filled(
                egui::pos2(x, rect.center().y),
                8.0,
                if *valor {
                    Colors::on_accent()
                } else {
                    Colors::text_strong()
                },
            );
            respuesta
                .on_hover_text(if *valor { "Desactivar" } else { "Activar" })
                .on_hover_cursor(egui::CursorIcon::PointingHand);

            ui.add_space(12.0);
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.label(
                    egui::RichText::new(titulo)
                        .size(TextSize::BODY)
                        .color(Colors::text_strong()),
                );
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new(descripcion)
                        .size(TextSize::SMALL)
                        .color(Colors::text_muted()),
                );
            });
        });
    });
}

// ── Progreso ─────────────────────────────────────────────────────────────

fn seccion_progreso(ui: &mut egui::Ui, app: &mut AppContext) {
    let retos = app.progress.total_done();
    let sesiones = app.progress.finished_count();
    ui.label(
        egui::RichText::new(format!("{retos} retos superados"))
            .size(TextSize::HEADING)
            .bold()
            .color(Colors::text_strong()),
    );
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(match sesiones {
            0 => "Todavía no has terminado ninguna sesión.".to_owned(),
            1 => "Has terminado 1 sesión.".to_owned(),
            n => format!("Has terminado {n} sesiones."),
        })
        .size(TextSize::BODY)
        .color(Colors::text_muted()),
    );
    ui.add_space(20.0);

    // Borrar pide confirmación: un clic accidental no debe perder el progreso.
    let id = egui::Id::new("confirmar_borrar_progreso");
    let confirmando = ui.data(|datos| datos.get_temp::<bool>(id)).unwrap_or(false);
    if !confirmando {
        ui.add_enabled_ui(retos > 0, |ui| {
            if crate::ui::btn_secondary(ui, "Borrar progreso").clicked() {
                ui.data_mut(|datos| datos.insert_temp(id, true));
            }
        });
        return;
    }
    ui.label(
        egui::RichText::new("¿Seguro? Se olvidarán todos los retos superados.")
            .size(TextSize::BODY)
            .color(Colors::danger()),
    );
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if crate::ui::btn_primary(ui, "Sí, borrar").clicked() {
            app.borrar_progreso();
            ui.data_mut(|datos| datos.insert_temp(id, false));
        }
        if crate::ui::btn_secondary(ui, "Cancelar").clicked() {
            ui.data_mut(|datos| datos.insert_temp(id, false));
        }
    });
}

// ── Comandos ─────────────────────────────────────────────────────────────

/// Lista los comandos de referencia y devuelve el que el usuario quiera usar.
fn seccion_comandos(ui: &mut egui::Ui) -> Option<&'static str> {
    let mut elegido = None;
    for (indice, &(comando, descripcion)) in COMANDOS_TALLER.iter().enumerate() {
        if indice > 0 {
            separador(ui);
        }
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if btn_action_small(ui, "Usar")
                    .on_hover_text("Escribir el comando en la terminal")
                    .clicked()
                {
                    elegido = Some(comando);
                }
                ui.add_space(12.0);
                ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
                    inline_code_chip(ui, comando);
                    ui.add_space(2.0);
                    ui.label(
                        egui::RichText::new(descripcion)
                            .size(TextSize::SMALL)
                            .color(Colors::text_muted()),
                    );
                });
            });
        });
    }
    elegido
}
