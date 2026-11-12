use crate::app::AppContext;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use crate::ui::text::{codigo_inline_chip, codigo_terminal_bloque, punto_lista, titulo_seccion};
use eframe::egui;

fn mostrar_acceso_terminal(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    orange: egui::Color32,
    cyan: egui::Color32,
) {
    egui::Frame::new()
        .fill(egui::Color32::from_rgb(16, 22, 32))
        .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(38, 54, 80)))
        .corner_radius(egui::CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(8, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (button_rect, response) =
                    ui.allocate_exact_size(egui::vec2(128.0, 28.0), egui::Sense::click());
                let hovered = response.hovered();
                let pressed = response.is_pointer_button_down_on();

                let button_fill = if pressed {
                    egui::Color32::from_rgb(24, 67, 88)
                } else if hovered {
                    egui::Color32::from_rgb(27, 82, 108)
                } else {
                    egui::Color32::from_rgb(20, 58, 78)
                };
                let button_stroke = if hovered || pressed {
                    cyan
                } else {
                    egui::Color32::from_rgb(55, 125, 155)
                };
                let icon_color = if hovered || pressed {
                    egui::Color32::WHITE
                } else {
                    cyan
                };

                ui.painter().rect(
                    button_rect,
                    egui::CornerRadius::same(5),
                    button_fill,
                    egui::Stroke::new(1.0, button_stroke),
                    egui::StrokeKind::Inside,
                );

                let icon_rect = egui::Rect::from_center_size(
                    egui::pos2(button_rect.left() + 18.0, button_rect.center().y),
                    egui::vec2(15.0, 15.0),
                );
                let img_terminal = egui::Image::new(crate::assets::icons::TERMINAL)
                    .fit_to_exact_size(egui::vec2(15.0, 15.0))
                    .tint(icon_color);
                img_terminal.paint_at(ui, icon_rect);

                ui.painter().text(
                    egui::pos2(button_rect.left() + 34.0, button_rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    "Abrir Terminal",
                    egui::FontId::proportional(TextSize::SMALL),
                    if hovered || pressed {
                        egui::Color32::WHITE
                    } else {
                        egui::Color32::from_rgb(220, 235, 245)
                    },
                );

                if response.clicked() {
                    app.ui.show_terminal_modal = true;
                }

                ui.add_space(6.0);
                ui.label(
                    egui::RichText::new("Atajo")
                        .size(TextSize::CAPTION)
                        .color(egui::Color32::from_rgb(140, 155, 175)),
                );

                egui::Frame::new()
                    .fill(egui::Color32::from_rgb(27, 34, 48))
                    .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(52, 68, 94)))
                    .corner_radius(egui::CornerRadius::same(4))
                    .inner_margin(egui::Margin::symmetric(6, 3))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new("Ctrl + T")
                                .monospace()
                                .emphasis()
                                .size(TextSize::CAPTION)
                                .color(orange),
                        );
                    });
            });
        });
}

fn etiqueta_instalacion_windows(ui: &mut egui::Ui, texto: &str) {
    egui::Frame::new()
        .fill(egui::Color32::from_rgb(17, 29, 44))
        .stroke(egui::Stroke::new(
            1.0,
            egui::Color32::from_rgb(62, 125, 175),
        ))
        .corner_radius(egui::CornerRadius::same(4))
        .inner_margin(egui::Margin::symmetric(6, 3))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(texto)
                    .monospace()
                    .size(TextSize::CAPTION)
                    .color(egui::Color32::from_rgb(175, 220, 255)),
            );
        });
}

pub(crate) fn mostrar_reto_1_verificacion(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    orange: egui::Color32,
    cyan: egui::Color32,
    text_col: egui::Color32,
    bullet_col: egui::Color32,
) {
    // Encabezado estilo LeetCode (Ej: "1. Verificación e Inicialización")
    ui.heading(
        egui::RichText::new("1. Verificación e Inicialización")
            .size(TextSize::HEADING)
            .emphasis()
            .color(egui::Color32::WHITE),
    );
    ui.add_space(8.0);

    // Dificultad / Tag estilo LeetCode
    ui.horizontal(|ui| {
        let mut tag_frame = egui::Frame::new();
        tag_frame.fill = egui::Color32::from_rgb(20, 38, 28);
        tag_frame.inner_margin = egui::Margin::symmetric(8, 2);
        tag_frame.corner_radius = egui::CornerRadius::same(10);
        tag_frame.show(ui, |ui| {
            ui.label(
                egui::RichText::new("Fácil")
                    .size(TextSize::CAPTION)
                    .emphasis()
                    .color(egui::Color32::from_rgb(0, 200, 120)),
            );
        });

        ui.add_space(4.0);

        let mut tag_topic = egui::Frame::new();
        tag_topic.fill = egui::Color32::from_rgb(22, 28, 38);
        tag_topic.inner_margin = egui::Margin::symmetric(8, 2);
        tag_topic.corner_radius = egui::CornerRadius::same(10);
        tag_topic.show(ui, |ui| {
            ui.label(
                egui::RichText::new("Toolchain & Cargo")
                    .size(TextSize::CAPTION)
                    .color(egui::Color32::from_rgb(160, 185, 220)),
            );
        });
    });

    ui.add_space(12.0);
    ui.label(
        egui::RichText::new("Comprueba la instalación del toolchain de Rust, diferencia entre crates binarios y librerías y descubre qué ocurre durante Compile time y Run time antes de crear tu primer proyecto.")
            .size(TextSize::BODY)
            .color(text_col)
            .line_height(Some(19.0)),
    );
    ui.add_space(14.0);

    // Sección 1: Instalación del toolchain
    titulo_seccion(ui, "Instalación de Rust con rustup", cyan);
    ui.indent("reto_1_instalacion", |ui| {
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(
                "Rustup es la forma recomendada de instalar y mantener Rust. También instala rustc y Cargo. El procedimiento cambia según el sistema operativo:",
            )
            .size(TextSize::BODY)
            .color(text_col),
        );
        ui.add_space(6.0);

        ui.label(
            egui::RichText::new("Windows")
                .emphasis()
                .size(TextSize::BODY)
                .color(egui::Color32::from_rgb(175, 205, 240)),
        );
        ui.label(
            egui::RichText::new(
                "1. Abre https://rust-lang.org/tools/install/\n2. Descarga rustup-init.exe\n3. Ejecuta el instalador",
            )
            .size(TextSize::SMALL)
            .color(text_col),
        );
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new("•")
                    .size(TextSize::LEAD)
                    .emphasis()
                    .color(egui::Color32::from_rgb(255, 190, 90)),
            );
            ui.label(
                egui::RichText::new("En el instalador de Visual Studio selecciona")
                    .size(TextSize::SMALL)
                    .color(egui::Color32::from_rgb(160, 180, 205)),
            );
            ui.add_space(4.0);
            etiqueta_instalacion_windows(ui, "Desktop development with C++");
            ui.label(egui::RichText::new(".").size(TextSize::SMALL).color(text_col));
        });
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.add_space(16.0);
            ui.label(
                egui::RichText::new("Incluye los dos componentes que Rust necesita:")
                    .size(TextSize::SMALL)
                    .color(egui::Color32::from_rgb(160, 180, 205)),
            );
            ui.add_space(4.0);
            etiqueta_instalacion_windows(ui, "MSVC C++ Build Tools");
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("y")
                    .size(TextSize::SMALL)
                    .color(egui::Color32::from_rgb(160, 180, 205)),
            );
            ui.add_space(4.0);
            etiqueta_instalacion_windows(ui, "Windows 10/11 SDK");
            ui.label(
                egui::RichText::new(".")
                    .size(TextSize::SMALL)
                    .color(egui::Color32::from_rgb(160, 180, 205)),
            );
        });
        ui.add_space(6.0);

        ui.label(
            egui::RichText::new("Linux y macOS")
                .emphasis()
                .size(TextSize::BODY)
                .color(egui::Color32::from_rgb(175, 205, 240)),
        );
        codigo_terminal_bloque(ui, "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh");
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(
                "Sigue las instrucciones del instalador y reinicia la terminal para actualizar el PATH.",
            )
            .size(TextSize::SMALL)
            .color(egui::Color32::from_rgb(160, 180, 205)),
        );

        ui.add_space(14.0);
    });

    // Sección 1: Verificación del Toolchain
    titulo_seccion(ui, "Verificación del Entorno", cyan);
    ui.indent("reto_1_entorno", |ui| {
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Abre la terminal integrada de FerrisPE para verificar que el compilador y el gestor de paquetes estén disponibles:")
                .size(TextSize::BODY)
                .color(text_col),
        );
        ui.add_space(6.0);

        mostrar_acceso_terminal(ui, app, orange, cyan);
        ui.add_space(8.0);

        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("Ejecuta en la terminal").size(TextSize::BODY).color(text_col));
            codigo_inline_chip(ui, "rustc --version");
            ui.label(egui::RichText::new("y").size(TextSize::BODY).color(text_col));
            codigo_inline_chip(ui, "cargo --version");
            ui.label(egui::RichText::new("para comprobar las herramientas.").size(TextSize::BODY).color(text_col));
        });
        ui.add_space(14.0);
    });

    // Sección 2: Binary Crate vs Library Crate
    titulo_seccion(ui, "Binary Crate vs Library Crate", cyan);
    ui.indent("reto_1_crates", |ui| {
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(
                "En Rust, un Crate es la unidad mínima de código que compila rustc:",
            )
            .size(TextSize::BODY)
            .color(text_col),
        );
        ui.add_space(6.0);

        ui.horizontal_wrapped(|ui| {
            punto_lista(ui, bullet_col);
            ui.label(
                egui::RichText::new("Binary Crate:")
                    .emphasis()
                    .color(orange),
            );
            ui.label(
                egui::RichText::new("Su raíz es")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
            codigo_inline_chip(ui, "src/main.rs");
            ui.label(
                egui::RichText::new("y contiene")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
            codigo_inline_chip(ui, "fn main() {}");
            ui.label(
                egui::RichText::new(". Produce un binario ejecutable.")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
        });
        ui.add_space(6.0);

        ui.horizontal_wrapped(|ui| {
            punto_lista(ui, bullet_col);
            ui.label(
                egui::RichText::new("Library Crate:")
                    .emphasis()
                    .color(orange),
            );
            ui.label(
                egui::RichText::new("Su raíz es")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
            codigo_inline_chip(ui, "src/lib.rs");
            ui.label(
                egui::RichText::new(". Expone funciones y structs públicos con")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
            codigo_inline_chip(ui, "pub");
            ui.label(
                egui::RichText::new("para ser reutilizados por otros paquetes.")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
        });
        ui.add_space(14.0);
    });

    // Sección 3: Compile time vs Run time
    mostrar_fases_compile_run(ui, app, orange, cyan, text_col);

    // Sección 4: Comandos de Creación
    titulo_seccion(ui, "Comandos de Creación en Cargo", cyan);
    ui.indent("reto_1_comandos", |ui| {
        ui.add_space(6.0);

        ui.horizontal_wrapped(|ui| {
            punto_lista(ui, bullet_col);
            ui.label(
                egui::RichText::new("Para crear un ejecutable:")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
            ui.add_space(4.0);
            codigo_inline_chip(ui, "cargo new mi_aplicacion");
        });
        ui.add_space(6.0);

        ui.horizontal_wrapped(|ui| {
            punto_lista(ui, bullet_col);
            ui.label(
                egui::RichText::new("Para crear una librería:")
                    .size(TextSize::BODY)
                    .color(text_col),
            );
            ui.add_space(4.0);
            codigo_inline_chip(ui, "cargo new mi_libreria --lib");
        });
        ui.add_space(14.0);
    });

    // Sección 5: Instrucciones del Editor
    titulo_seccion(ui, "Tu Tarea", orange);
    ui.indent("reto_1_tarea", |ui| {
        ui.add_space(6.0);

        let tareas = [
            "1. Abre la terminal con el botón superior o presionando Ctrl + T.",
            "2. Crea un proyecto con cargo new mi_proyecto.",
            "3. Selecciónalo en el combo de la barra superior del editor para cargar sus archivos.",
            "4. O escribe código directamente en el editor y presiona Ejecutar (F5 / Ctrl + Enter).",
        ];

        for tarea in tareas {
            ui.label(
                egui::RichText::new(tarea)
                    .size(TextSize::BODY)
                    .color(text_col),
            );
            ui.add_space(4.0);
        }
        ui.add_space(10.0);
    });
}

fn mostrar_fases_compile_run(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    orange: egui::Color32,
    cyan: egui::Color32,
    text_col: egui::Color32,
) {
    titulo_seccion(ui, "Compile time vs Run time", cyan);
    ui.indent("reto_1_fases_compile_run", |ui| {
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(
                "Un programa Rust pasa por dos momentos: primero se revisa y se construye; después el binario se ejecuta.",
            )
            .size(TextSize::BODY)
            .color(text_col)
            .line_height(Some(19.0)),
        );
        ui.add_space(8.0);

        crate::ui::columns(ui, 2, |cols| {
            let phase_colors = PhaseColors {
                cyan,
                orange,
                text: text_col,
            };
            tarjeta_fase_compile_run(
                &mut cols[0],
                app,
                PhaseContent {
                    title: "Compile time",
                    moment: "Antes de ejecutar",
                    description: "Cargo + rustc construyen el binario.",
                    modal: 4,
                },
                phase_colors,
            );
            tarjeta_fase_compile_run(
                &mut cols[1],
                app,
                PhaseContent {
                    title: "Run time",
                    moment: "Programa en marcha",
                    description: "La CPU ejecuta el binario.",
                    modal: 5,
                },
                phase_colors,
            );
        });

        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new("cargo run conecta ambas fases:")
                    .size(TextSize::SMALL)
                    .color(text_col),
            );
            codigo_inline_chip(ui, "cargo run");
            ui.label(
                egui::RichText::new("compila si hace falta y luego ejecuta.")
                    .size(TextSize::SMALL)
                    .color(text_col),
            );
        });
        ui.add_space(10.0);
    });
}

#[derive(Clone, Copy)]
struct PhaseContent<'a> {
    title: &'a str,
    moment: &'a str,
    description: &'a str,
    modal: usize,
}

#[derive(Clone, Copy)]
struct PhaseColors {
    cyan: egui::Color32,
    orange: egui::Color32,
    text: egui::Color32,
}

fn tarjeta_fase_compile_run(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    content: PhaseContent<'_>,
    colors: PhaseColors,
) {
    let abierto = app.ui.show_railroad_modal == Some(content.modal);
    let es_compile_time = content.title == "Compile time";
    let fase_color = if es_compile_time {
        colors.cyan
    } else {
        colors.orange
    };
    // Ambas fases comparten una altura fija para que el bloque se perciba como
    // una sola unidad y no como dos tarjetas de tamaños distintos.
    const ALTURA_FASE: f32 = 100.0;
    let (card_rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), ALTURA_FASE),
        egui::Sense::hover(),
    );

    ui.painter().rect(
        card_rect,
        egui::CornerRadius::same(6),
        egui::Color32::from_rgb(17, 23, 34),
        egui::Stroke::new(
            1.0,
            if abierto {
                egui::Color32::from_rgba_unmultiplied(255, 180, 80, 150)
            } else {
                egui::Color32::from_rgb(38, 54, 78)
            },
        ),
        egui::StrokeKind::Inside,
    );

    let content_rect = card_rect.shrink(8.0);
    let mut content_ui = ui.new_child(egui::UiBuilder::new().max_rect(content_rect));
    // Conservar también el recorte del ScrollArea. Usar solamente card_rect
    // permitiría que la tarjeta se pintara por encima del footer global al
    // llegar al límite inferior del drawer.
    content_ui.set_clip_rect(card_rect.intersect(ui.clip_rect()));

    content_ui.horizontal(|ui| {
        let (dot_rect, _) = ui.allocate_exact_size(egui::vec2(8.0, 18.0), egui::Sense::hover());
        ui.painter().circle_filled(
            egui::pos2(dot_rect.center().x, dot_rect.center().y),
            3.0,
            fase_color,
        );
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(content.title)
                .emphasis()
                .color(egui::Color32::WHITE),
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // Control de vista minimalista: el marco solo aparece durante
            // hover y conserva las esquinas redondeadas de FerrisPE.
            let (icon_button_rect, respuesta) =
                ui.allocate_exact_size(egui::vec2(24.0, 22.0), egui::Sense::click());
            let hovered = respuesta.hovered();
            let pressed = respuesta.is_pointer_button_down_on();

            if hovered || abierto {
                let hover_fill = if pressed {
                    egui::Color32::from_rgba_unmultiplied(255, 160, 50, 48)
                } else if abierto {
                    egui::Color32::from_rgba_unmultiplied(255, 160, 50, 28)
                } else {
                    egui::Color32::from_rgba_unmultiplied(255, 160, 50, 22)
                };
                let hover_stroke = if pressed {
                    colors.orange
                } else if abierto {
                    egui::Color32::from_rgba_unmultiplied(255, 180, 80, 125)
                } else {
                    egui::Color32::from_rgba_unmultiplied(255, 180, 80, 150)
                };
                ui.painter().rect(
                    icon_button_rect,
                    egui::CornerRadius::same(5),
                    hover_fill,
                    egui::Stroke::new(1.0, hover_stroke),
                    egui::StrokeKind::Inside,
                );
            }

            let icon_color = if abierto || hovered {
                colors.orange
            } else {
                egui::Color32::from_rgb(180, 190, 205)
            };
            egui::Image::from_bytes("bytes://view.svg", crate::assets::diagrams::VIEW)
                .fit_to_exact_size(egui::vec2(16.0, 16.0))
                .tint(icon_color)
                .paint_at(
                    ui,
                    egui::Rect::from_center_size(icon_button_rect.center(), egui::vec2(16.0, 16.0)),
                );

            if respuesta.clicked() {
                app.ui.show_railroad_modal = if abierto { None } else { Some(content.modal) };
            }
            respuesta.on_hover_text(format!("Abrir diagrama de {}", content.title));
        });
    });
    content_ui.add_space(2.0);
    content_ui.label(
        egui::RichText::new(content.moment)
            .size(TextSize::CAPTION)
            .emphasis()
            .color(fase_color),
    );
    content_ui.add_space(5.0);
    content_ui.label(
        egui::RichText::new(content.description)
            .size(TextSize::SMALL)
            .color(colors.text)
            .line_height(Some(17.0)),
    );
    content_ui.add_space(5.0);
}
