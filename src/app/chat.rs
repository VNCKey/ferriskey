//! Chat con el profesor: el mismo componente en el Code Lab (pestaña) y en la
//! teoría (ventana flotante).

use eframe::egui;

use crate::app::AppContext;
use crate::app::modals::settings::TAB_PROFESOR;
use crate::core::ai::{ChatMessage, Connection, Role};
use crate::ui::{Colors, RichTextExt, TextSize, btn_primary};

/// Dónde está el estudiante y si el profesor puede ver el código del editor.
pub struct Lugar {
    pub descripcion: String,
    pub con_codigo: bool,
}

/// Nombre corto de la conexión activa.
fn nombre_conexion(conexion: Option<Connection>) -> String {
    match conexion {
        Some(Connection::Cli(tool)) => format!("{} · tu sesión", tool.label()),
        Some(Connection::Api(provider)) => format!("Clave API · {}", provider.label()),
        Some(Connection::Ollama) => "Ollama · local".to_owned(),
        None => "Sin conectar".to_owned(),
    }
}

pub fn mostrar(ui: &mut egui::Ui, app: &mut AppContext, lugar: &Lugar) {
    if !app.ai.enabled {
        aviso(ui, "El profesor está desactivado.", "Activarlo", app);
        return;
    }
    if app.ai.connection.is_none() {
        aviso(
            ui,
            "Conecta un profesor para preguntar tus dudas. Puedes usar tu suscripción, una clave API o un modelo local.",
            "Configurar el profesor",
            app,
        );
        return;
    }

    cabecera(ui, app, lugar);
    pie(ui, app, lugar);
    mensajes(ui, app);
}

fn aviso(ui: &mut egui::Ui, texto: &str, boton: &str, app: &mut AppContext) {
    ui.add_space(24.0);
    ui.label(
        egui::RichText::new("Profesor")
            .size(TextSize::HEADING)
            .bold()
            .color(Colors::text_strong()),
    );
    ui.add_space(6.0);
    ui.label(
        egui::RichText::new(texto)
            .size(TextSize::BODY)
            .color(Colors::text_muted()),
    );
    ui.add_space(14.0);
    if btn_primary(ui, boton).clicked() {
        abrir_ajustes(app);
    }
}

fn abrir_ajustes(app: &mut AppContext) {
    app.ui.settings_tab = TAB_PROFESOR;
    app.ui.show_settings_modal = true;
}

fn cabecera(ui: &mut egui::Ui, app: &mut AppContext, lugar: &Lugar) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(nombre_conexion(app.ai.connection))
                .size(TextSize::SMALL)
                .color(Colors::text_muted()),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add_enabled(
                    !app.chat.messages.is_empty() && !app.chat.is_waiting(),
                    egui::Button::new(
                        egui::RichText::new("Nuevo chat")
                            .size(TextSize::SMALL)
                            .color(Colors::text_muted()),
                    )
                    .frame(false),
                )
                .clicked()
            {
                app.chat.clear();
            }
        });
    });
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 4.0);
        etiqueta(ui, &lugar.descripcion);
        if lugar.con_codigo && app.ai.share_code {
            etiqueta(ui, "Tu código");
        }
        if lugar.con_codigo && app.ai.share_errors {
            let n = app
                .check
                .fresh_diagnostics(app.obtener_codigo_activo())
                .len();
            if n > 0 {
                etiqueta(ui, &format!("{n} avisos del compilador"));
            }
        }
    });
    ui.add_space(6.0);
}

fn etiqueta(ui: &mut egui::Ui, texto: &str) {
    egui::Frame::new()
        .fill(Colors::with_alpha(Colors::accent(), 30))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(texto)
                    .size(TextSize::CAPTION)
                    .color(Colors::text_strong()),
            );
        });
}

/// Atajos, aviso de IA y campo de texto, fijos al pie.
fn pie(ui: &mut egui::Ui, app: &mut AppContext, lugar: &Lugar) {
    let mut enviar: Option<String> = None;
    egui::Panel::bottom(egui::Id::new("chat_pie"))
        .resizable(false)
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            ui.add_space(6.0);
            if let Some(error) = &app.chat.error {
                ui.label(
                    egui::RichText::new(error)
                        .size(TextSize::SMALL)
                        .color(Colors::danger()),
                );
                ui.add_space(4.0);
            }
            ui.horizontal_wrapped(|ui| {
                for atajo in [
                    "Dame otra pista",
                    "Explícamelo directo",
                    "Hazme una pregunta",
                ] {
                    if ui
                        .add_enabled(
                            !app.chat.is_waiting(),
                            egui::Button::new(
                                egui::RichText::new(atajo)
                                    .size(TextSize::SMALL)
                                    .color(Colors::text()),
                            )
                            .fill(egui::Color32::TRANSPARENT)
                            .stroke(egui::Stroke::new(1.0, Colors::border_strong()))
                            .corner_radius(egui::CornerRadius::same(14)),
                        )
                        .clicked()
                    {
                        enviar = Some(atajo.to_owned());
                    }
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let ancho = (ui.available_width() - 88.0).max(80.0);
                let campo = ui.add_sized(
                    [ancho, 34.0],
                    egui::TextEdit::singleline(&mut app.chat.input)
                        .hint_text("Pregunta sobre esto…")
                        .font(egui::FontId::proportional(TextSize::BODY)),
                );
                let intro = campo.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let clic = ui
                    .add_enabled_ui(!app.chat.is_waiting(), |ui| btn_primary(ui, "Enviar"))
                    .inner
                    .clicked();
                if (intro || clic) && !app.chat.input.trim().is_empty() {
                    enviar = Some(std::mem::take(&mut app.chat.input));
                    campo.request_focus();
                }
            });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "Respuestas generadas por una IA: pueden fallar. Comprueba con cargo check.",
                )
                .size(TextSize::CAPTION)
                .color(Colors::text_dim()),
            );
            ui.add_space(8.0);
        });
    if let Some(texto) = enviar {
        let contexto = app.contexto_profesor(lugar.descripcion.clone(), lugar.con_codigo);
        app.preguntar(ui.ctx(), texto, contexto);
    }
}

fn mensajes(ui: &mut egui::Ui, app: &AppContext) {
    egui::ScrollArea::vertical()
        .id_salt("chat_mensajes")
        .auto_shrink([false, false])
        .stick_to_bottom(true)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 10.0;
            if app.chat.messages.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "Hola, soy tu profesor. Pregúntame lo que no entiendas de esta pantalla.",
                    )
                    .size(TextSize::BODY)
                    .color(Colors::text_muted()),
                );
            }
            for mensaje in &app.chat.messages {
                burbuja(ui, mensaje);
            }
            if app.chat.is_waiting() {
                ui.label(
                    egui::RichText::new("El profesor está pensando…")
                        .size(TextSize::SMALL)
                        .italics()
                        .color(Colors::text_muted()),
                );
            }
        });
}

fn burbuja(ui: &mut egui::Ui, mensaje: &ChatMessage) {
    let alumno = mensaje.role == Role::Student;
    let ancho = ui.available_width() * 0.92;
    let layout = if alumno {
        egui::Layout::top_down(egui::Align::Max)
    } else {
        egui::Layout::top_down(egui::Align::Min)
    };
    ui.with_layout(layout, |ui| {
        ui.set_max_width(ancho);
        egui::Frame::new()
            .fill(if alumno {
                Colors::nav_selected()
            } else {
                Colors::surface()
            })
            .stroke(egui::Stroke::new(
                1.0,
                if alumno {
                    Colors::nav_selected()
                } else {
                    Colors::border()
                },
            ))
            .corner_radius(egui::CornerRadius::same(12))
            .inner_margin(egui::Margin::symmetric(12, 9))
            .show(ui, |ui| {
                for (index, trozo) in mensaje.text.split("```").enumerate() {
                    if index % 2 == 1 {
                        codigo(ui, trozo);
                    } else if !trozo.trim().is_empty() {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(trozo.trim())
                                    .size(TextSize::BODY)
                                    .color(Colors::text()),
                            )
                            .wrap(),
                        );
                    }
                }
            });
    });
}

/// Bloque de código de la respuesta; la primera línea puede ser el lenguaje.
fn codigo(ui: &mut egui::Ui, bloque: &str) {
    let texto = match bloque.split_once('\n') {
        Some((primera, resto)) if !primera.contains(' ') && primera.len() < 12 => resto,
        _ => bloque,
    };
    egui::Frame::new()
        .fill(Colors::code_bg())
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::same(10))
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(texto.trim_end())
                        .monospace()
                        .size(TextSize::SMALL)
                        .color(Colors::text()),
                )
                .wrap(),
            );
        });
}

/// Ventana flotante del chat en la teoría, con su botón. El estado de apertura
/// vive en `app.chat.floating_open`.
pub fn flotante(ctx: &egui::Context, app: &mut AppContext, lugar: &Lugar) {
    let pantalla = ctx.content_rect();
    if app.chat.floating_open {
        let alto = (pantalla.height() - 150.0).clamp(280.0, 560.0);
        let ancho = (pantalla.width() - 40.0).clamp(280.0, 380.0);
        egui::Area::new(egui::Id::new("chat_flotante"))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-20.0, -86.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(Colors::bg_canvas())
                    .stroke(egui::Stroke::new(1.0, Colors::border_strong()))
                    .corner_radius(egui::CornerRadius::same(16))
                    .inner_margin(egui::Margin::same(14))
                    .shadow(egui::Shadow {
                        offset: [0, 12],
                        blur: 32,
                        spread: 0,
                        color: egui::Color32::from_black_alpha(90),
                    })
                    .show(ui, |ui| {
                        ui.set_width(ancho - 28.0);
                        ui.set_height(alto - 28.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("Profesor")
                                    .size(TextSize::LEAD)
                                    .bold()
                                    .color(Colors::text_strong()),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ui
                                        .add(
                                            egui::Button::new(
                                                egui::RichText::new("Cerrar")
                                                    .size(TextSize::SMALL)
                                                    .color(Colors::text_muted()),
                                            )
                                            .frame(false),
                                        )
                                        .clicked()
                                    {
                                        app.chat.floating_open = false;
                                    }
                                },
                            );
                        });
                        ui.add_space(6.0);
                        mostrar(ui, app, lugar);
                    });
            });
    }
    egui::Area::new(egui::Id::new("chat_boton"))
        .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-20.0, -34.0))
        .order(egui::Order::Foreground)
        .show(ctx, |ui| {
            let etiqueta = if app.chat.floating_open {
                "Ocultar profesor"
            } else {
                "Profesor"
            };
            if btn_primary(ui, etiqueta).clicked() {
                app.chat.floating_open = !app.chat.floating_open;
            }
        });
}
