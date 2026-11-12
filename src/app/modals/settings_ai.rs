//! Sección «Profesor IA» de la configuración: conexión y forma de enseñar.

use eframe::egui;

use super::settings::{interruptor, separador, texto_tenue};
use crate::app::AppContext;
use crate::core::ai::{ApiProvider, CliTool, Connection, ModelTier, TeachingStyle};
use crate::services::{ai, secrets};
use crate::ui::{Colors, RichTextExt, TextSize, btn_primary, btn_secondary};

/// Acciones que necesitan `AppContext` y se ejecutan al terminar de dibujar.
enum Accion {
    Probar,
    GuardarClave(ApiProvider),
    BorrarClave(ApiProvider),
}

pub fn seccion_profesor(ui: &mut egui::Ui, app: &mut AppContext) {
    let mut ajustes = app.ai.clone();
    let mut accion = None;

    interruptor(
        ui,
        &mut ajustes.enabled,
        "Profesor activado",
        "Un chat que te ayuda con el reto y la teoría que tienes delante. Solo se usa cuando tú preguntas.",
    );
    ui.add_space(16.0);
    subtitulo(ui, "CONEXIÓN");

    // 1 · CLI propia
    let es_cli = matches!(ajustes.connection, Some(Connection::Cli(_)));
    let seleccionada = tarjeta(
        ui,
        es_cli,
        "Mi suscripción · Claude Code o Codex",
        "Usa la herramienta que ya tienes instalada con tu sesión iniciada. FerrisPE no ve ni guarda tus credenciales.",
        |ui| {
            ui.horizontal(|ui| {
                for tool in [CliTool::Claude, CliTool::Codex] {
                    let instalada = ai::cli_installed(tool);
                    let actual = ajustes.connection == Some(Connection::Cli(tool));
                    let texto = format!(
                        "{} · {}",
                        tool.label(),
                        if instalada {
                            "detectado"
                        } else {
                            "no encontrado"
                        }
                    );
                    if opcion(ui, actual, texto).clicked() {
                        ajustes.connection = Some(Connection::Cli(tool));
                    }
                }
            });
            probar(ui, app, &mut accion);
        },
        es_cli,
    );
    if seleccionada && !es_cli {
        ajustes.connection = Some(Connection::Cli(CliTool::Claude));
    }

    // 2 · Clave API
    let es_api = matches!(ajustes.connection, Some(Connection::Api(_)));
    let seleccionada = tarjeta(
        ui,
        es_api,
        "Clave API",
        "Pagas por uso con tu propia cuenta de Anthropic u OpenAI.",
        |ui| {
            let mut proveedor = match ajustes.connection {
                Some(Connection::Api(p)) => p,
                _ => ApiProvider::Anthropic,
            };
            ui.horizontal(|ui| {
                for p in [ApiProvider::Anthropic, ApiProvider::OpenAi] {
                    if elegir(ui, &mut proveedor, p, p.label()).clicked() {
                        ajustes.connection = Some(Connection::Api(p));
                    }
                }
            });
            ui.add_space(6.0);
            if secrets::load_key(proveedor).is_some() {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("Clave guardada")
                            .size(TextSize::BODY)
                            .color(Colors::success()),
                    );
                    if btn_secondary(ui, "Quitar clave").clicked() {
                        accion = Some(Accion::BorrarClave(proveedor));
                    }
                });
            } else {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut app.chat.key_draft)
                            .password(true)
                            .hint_text("Pega aquí tu clave")
                            .desired_width(260.0),
                    );
                    if btn_primary(ui, "Guardar clave").clicked() {
                        accion = Some(Accion::GuardarClave(proveedor));
                    }
                });
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Modelo")
                        .size(TextSize::SMALL)
                        .color(Colors::text_muted()),
                );
                elegir(
                    ui,
                    &mut ajustes.tier,
                    ModelTier::Fast,
                    format!("Rápido · {}", proveedor.model(ModelTier::Fast)),
                );
                elegir(
                    ui,
                    &mut ajustes.tier,
                    ModelTier::Capable,
                    format!("Más capaz · {}", proveedor.model(ModelTier::Capable)),
                );
            });
            probar(ui, app, &mut accion);
            texto_tenue(
                ui,
                "La clave se guarda en un archivo aparte, solo legible por tu usuario. Nunca en session.json.",
            );
        },
        es_api,
    );
    if seleccionada && !es_api {
        ajustes.connection = Some(Connection::Api(ApiProvider::Anthropic));
    }

    // 3 · Ollama
    let es_ollama = ajustes.connection == Some(Connection::Ollama);
    let seleccionada = tarjeta(
        ui,
        es_ollama,
        "Modelo local · Ollama",
        "Sin cuenta, sin coste y sin internet. Necesita Ollama en marcha en tu equipo.",
        |ui| {
            ui.horizontal(|ui| {
                ui.label("Dirección");
                ui.add(egui::TextEdit::singleline(&mut ajustes.ollama_url).desired_width(220.0));
                ui.label("Modelo");
                ui.add(egui::TextEdit::singleline(&mut ajustes.ollama_model).desired_width(120.0));
            });
            probar(ui, app, &mut accion);
        },
        es_ollama,
    );
    if seleccionada && !es_ollama {
        ajustes.connection = Some(Connection::Ollama);
    }

    ui.add_space(16.0);
    subtitulo(ui, "CÓMO ENSEÑA");
    ui.horizontal(|ui| {
        elegir(
            ui,
            &mut ajustes.style,
            TeachingStyle::Hints,
            "Pistas graduales",
        );
        elegir(
            ui,
            &mut ajustes.style,
            TeachingStyle::Direct,
            "Explicación directa",
        );
    });
    texto_tenue(
        ui,
        match ajustes.style {
            TeachingStyle::Hints => "Te guía con preguntas y solo da la solución si la pides.",
            TeachingStyle::Direct => "Responde con la explicación completa desde el principio.",
        },
    );
    ui.add_space(8.0);
    interruptor(
        ui,
        &mut ajustes.share_code,
        "Compartir el código de mi reto",
        "El profesor ve lo que hay en el editor para poder ayudarte.",
    );
    separador(ui);
    interruptor(
        ui,
        &mut ajustes.share_errors,
        "Incluir los errores de cargo check",
        "Así puede explicarte el aviso exacto que te sale.",
    );
    ui.add_space(14.0);
    texto_tenue(
        ui,
        "Lo que preguntas y tu código se envían al proveedor que elijas. Con Ollama no sale de tu equipo.",
    );

    app.establecer_ai(ajustes);
    match accion {
        Some(Accion::Probar) => app.probar_conexion(ui.ctx()),
        Some(Accion::GuardarClave(p)) => app.guardar_clave(p),
        Some(Accion::BorrarClave(p)) => app.borrar_clave(p),
        None => {}
    }
}

/// Botón de opción: relleno de acento cuando está elegido.
fn opcion(ui: &mut egui::Ui, elegida: bool, texto: impl Into<String>) -> egui::Response {
    ui.add(
        egui::Button::new(
            egui::RichText::new(texto)
                .size(TextSize::SMALL)
                .color(if elegida {
                    Colors::text_strong()
                } else {
                    Colors::text_muted()
                }),
        )
        .fill(if elegida {
            Colors::with_alpha(Colors::accent(), 40)
        } else {
            egui::Color32::TRANSPARENT
        })
        .stroke(egui::Stroke::new(
            1.0,
            if elegida {
                Colors::accent()
            } else {
                Colors::border_strong()
            },
        ))
        .corner_radius(egui::CornerRadius::same(8)),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Como `opcion`, pero asigna `valor` a `actual` al pulsarla.
fn elegir<T: PartialEq>(
    ui: &mut egui::Ui,
    actual: &mut T,
    valor: T,
    texto: impl Into<String>,
) -> egui::Response {
    let respuesta = opcion(ui, *actual == valor, texto);
    if respuesta.clicked() {
        *actual = valor;
    }
    respuesta
}

fn subtitulo(ui: &mut egui::Ui, texto: &str) {
    ui.label(
        egui::RichText::new(texto)
            .size(TextSize::CAPTION)
            .color(Colors::text_muted()),
    );
    ui.add_space(6.0);
}

/// Botón «Probar conexión» y su resultado.
fn probar(ui: &mut egui::Ui, app: &AppContext, accion: &mut Option<Accion>) {
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let espera = app.chat.test_pending.is_some();
        if ui
            .add_enabled_ui(!espera, |ui| btn_secondary(ui, "Probar conexión"))
            .inner
            .clicked()
        {
            *accion = Some(Accion::Probar);
        }
        if espera {
            ui.label(
                egui::RichText::new("Probando…")
                    .size(TextSize::SMALL)
                    .color(Colors::text_muted()),
            );
        } else {
            match &app.chat.test_result {
                Some(Ok(())) => {
                    ui.label(
                        egui::RichText::new("Conexión correcta")
                            .size(TextSize::SMALL)
                            .color(Colors::success()),
                    );
                }
                Some(Err(error)) => {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(error)
                                .size(TextSize::SMALL)
                                .color(Colors::danger()),
                        )
                        .wrap(),
                    );
                }
                None => {}
            }
        }
    });
}

/// Tarjeta de una forma de conexión. Devuelve `true` si se pulsó su título.
/// El cuerpo solo se muestra en la tarjeta elegida.
fn tarjeta(
    ui: &mut egui::Ui,
    elegida: bool,
    titulo: &str,
    descripcion: &str,
    cuerpo: impl FnOnce(&mut egui::Ui),
    mostrar_cuerpo: bool,
) -> bool {
    let mut pulsada = false;
    egui::Frame::new()
        .fill(if elegida {
            Colors::with_alpha(Colors::accent(), 22)
        } else {
            Colors::surface()
        })
        .stroke(egui::Stroke::new(
            1.0,
            if elegida {
                Colors::accent()
            } else {
                Colors::border()
            },
        ))
        .corner_radius(egui::CornerRadius::same(12))
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let cabecera = ui
                .horizontal(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                    ui.painter().circle_stroke(
                        rect.center(),
                        8.0,
                        egui::Stroke::new(
                            2.0,
                            if elegida {
                                Colors::accent()
                            } else {
                                Colors::border_strong()
                            },
                        ),
                    );
                    if elegida {
                        ui.painter()
                            .circle_filled(rect.center(), 4.0, Colors::accent());
                    }
                    ui.add_space(4.0);
                    ui.vertical(|ui| {
                        ui.label(
                            egui::RichText::new(titulo)
                                .size(TextSize::LEAD)
                                .bold()
                                .color(Colors::text_strong()),
                        );
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(descripcion)
                                    .size(TextSize::SMALL)
                                    .color(Colors::text_muted()),
                            )
                            .wrap(),
                        );
                    });
                })
                .response;
            let zona = ui.interact(cabecera.rect, ui.id().with(titulo), egui::Sense::click());
            pulsada = zona
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked();
            if mostrar_cuerpo {
                ui.add_space(8.0);
                cuerpo(ui);
            }
        });
    ui.add_space(8.0);
    pulsada
}
