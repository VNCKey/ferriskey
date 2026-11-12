use crate::app::AppContext;
use crate::ui::RichTextExt;
use crate::ui::*;
use eframe::egui;

pub fn mostrar_pilares_entorno_contenido(ui: &mut egui::Ui, app: &mut AppContext) {
    ui.set_max_width(ui.available_width());
    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);

    // --- SCROLL REVEAL ENGINE ---
    let elapsed = ui.input(|i| i.time) - app.ui.anim_trigger;
    if elapsed < 2.0 {
        ui.ctx().request_repaint(); // Forzar a redibujar hasta que terminen las transiciones
    }

    let mut anim_delay = 0.0f64;

    let anim_card = |ui: &mut egui::Ui,
                     frame: &egui::Frame,
                     delay: &mut f64,
                     add_contents: &mut dyn FnMut(&mut egui::Ui)| {
        let local = (elapsed - *delay).max(0.0);
        *delay += 0.1; // 100ms de retraso entre tarjetas consecutivas
        let raw_t = (local / 0.6).clamp(0.0, 1.0) as f32;
        let t = 1.0 - (1.0 - raw_t) * (1.0 - raw_t) * (1.0 - raw_t) * (1.0 - raw_t);
        ui.scope(|ui| {
            ui.set_width(ui.available_width());
            ui.multiply_opacity(t);
            ui.add_space((1.0 - t) * 40.0);
            frame.show(ui, |ui| {
                ui.set_width(ui.available_width());
                add_contents(ui);
            });
        });
    };

    // Estilo unificado de tarjetas usando el Theme del UI module
    let mut card_frame = egui::Frame::new();
    card_frame.fill = Colors::surface();
    card_frame.inner_margin = Spacing::card_margin();
    card_frame.corner_radius = Spacing::card_rounding();
    card_frame.stroke = Spacing::card_stroke();

    // --- SECCIÓN: ¿QUÉ ES RUST? (INTRODUCCIÓN, HISTORIA Y ORIGEN) ---
    session_title(ui, "¿Qué es Rust?");

    ui.label(
        egui::RichText::new(
            "Rust es un lenguaje de programación de sistemas moderno creado en 2006 por Graydon Hoare con un objetivo claro: eliminar los frecuentes fallos de seguridad y gestión manual de memoria mediante un compilador estricto. Su diseño permite construir software con rendimiento extremo, seguridad de memoria y concurrencia segura sin carreras de datos.",
        )
        .font(Typography::body())
        .color(Colors::text())
        .line_height(Some(22.0)),
    );
    ui.horizontal_wrapped(|ui| {
        inline_code_chip(ui, "Data Races");
    });
    ui.add_space(8.0);

    ui.label(
        egui::RichText::new("El nombre 'Rust' proviene de los hongos de la roya (Rust Fungi), organismos biológicos altamente resistentes capaces de sobrevivir durante años en condiciones extremas. Graydon se inspiró en esa resistencia natural para bautizar un lenguaje enfocado en la robustez y supervivencia del software.")
            .font(Typography::body())
            .color(Colors::text())
            .line_height(Some(22.0)),
    );
    ui.add_space(12.0);

    // --- SUBSECCIÓN: COMPILACIÓN NATIVA ---
    section_heading(ui, "Compilación Nativa");

    ui.label(
        egui::RichText::new(
            "Rust transforma el código fuente en un binario nativo que el sistema operativo y la CPU pueden ejecutar. En el proceso participan varias herramientas del ecosistema y el enlazador; el resultado final puede ser un ejecutable adaptado al sistema operativo.",
        )
        .font(Typography::body())
        .color(Colors::text())
        .line_height(Some(22.0)),
    );
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        inline_code_chip(ui, "Cargo");
        inline_code_chip(ui, "rustc");
        inline_code_chip(ui, "LLVM");
        inline_code_chip(ui, "ELF");
        inline_code_chip(ui, "EXE");
        inline_code_chip(ui, "Mach-O");
    });
    ui.add_space(14.0);

    // Mini-tarjetas compactas para las 4 ventajas clave
    let mut mini_card = egui::Frame::new();
    mini_card.fill = Colors::surface();
    mini_card.inner_margin = egui::Margin::same(8);
    mini_card.corner_radius = egui::CornerRadius::same(Spacing::ROUND_SM);
    mini_card.stroke = Spacing::card_stroke();

    // Grid simétrico de 2 columnas con 4 mini-tarjetas proporcionales
    crate::ui::columns(ui, 2, |cols| {
        // Columna Izquierda: Speed & Concurrency
        cols[0].vertical(|ui| {
            mini_card.show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(65.0);
                ui.label(
                    egui::RichText::new("Speed")
                        .emphasis()
                        .color(Colors::accent()),
                );
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new(
                        "Ejecución a velocidad nativa sin pausas por Garbage Collector.",
                    )
                    .font(Typography::body_small())
                    .color(Colors::text()),
                );
            });
            ui.add_space(8.0);

            mini_card.show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(65.0);
                ui.label(
                    egui::RichText::new("Concurrency")
                        .emphasis()
                        .color(Colors::accent()),
                );
                ui.add_space(2.0);
                ui.label(
                    egui::RichText::new("Ejecución de hilos simultáneos y seguros sin Data Races.")
                        .font(Typography::body_small())
                        .color(Colors::text()),
                );
            });
        });

        // Columna Derecha: Safety & Portability
        cols[1].vertical(|ui| {
            mini_card.show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(65.0);
                ui.label(egui::RichText::new("Safety").emphasis().color(Colors::accent()));
                ui.add_space(2.0);
                ui.label(egui::RichText::new("Garantía estática contra punteros nulos y fallos de memoria en compilación.").font(Typography::body_small()).color(Colors::text()));
            });
            ui.add_space(8.0);

            mini_card.show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.set_min_height(65.0);
                ui.label(egui::RichText::new("Portability").emphasis().color(Colors::accent()));
                ui.add_space(2.0);
                ui.label(egui::RichText::new("Soporte para arquitecturas de Servidor, Escritorio, Móvil, Microcontroladores y WebAssembly.").font(Typography::body_small()).color(Colors::text()));
            });
        });
    });
    ui.add_space(20.0);

    // --- FILA 1: NÚCLEO DE CONSTRUCCIÓN Y ECOSISTEMA ---
    section_heading(ui, "Núcleo de Construcción y Ecosistema");

    crate::ui::columns(ui, 3, |columns| {
        // Pilar 1: rustc
        anim_card(&mut columns[0], &card_frame, &mut anim_delay, &mut |ui| {
            ui.set_min_height(140.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Image::from_bytes("bytes://rustc.svg", crate::assets::diagrams::RUSTC)
                        .fit_to_exact_size(egui::vec2(22.0, 22.0))
                        .tint(Colors::accent()),
                );
                ui.add_space(4.0);
                ui.heading(
                    egui::RichText::new("rustc")
                        .size(TextSize::SUBHEADING)
                        .emphasis()
                        .color(Colors::accent()),
                );
                ui.add_space(4.0);
                if btn_action_small(ui, "Ver")
                    .on_hover_text("Abrir diagrama del pipeline de compilación de rustc")
                    .clicked()
                {
                    app.ui.show_rustc_compilador_modal = true;
                }
            });
            ui.label(
                egui::RichText::new("El Compilador Real")
                    .emphasis()
                    .color(Colors::text_strong()),
            );
            ui.add_space(6.0);
            ui.label(egui::RichText::new("• Traduce tu código Rust (.rs) a código máquina optimizado (ELF/EXE/WASM) usando LLVM.").font(Typography::body_small()).color(Colors::text()));
            ui.label(
                egui::RichText::new(
                    "• Realiza las verificaciones de seguridad de memoria y el Borrow Checker.",
                )
                .font(Typography::body_small())
                .color(Colors::text()),
            );
        });

        // Pilar 2: Cargo
        anim_card(&mut columns[1], &card_frame, &mut anim_delay, &mut |ui| {
            ui.set_min_height(140.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Image::from_bytes("bytes://cargo2.svg", crate::assets::diagrams::CARGO2)
                        .fit_to_exact_size(egui::vec2(22.0, 22.0))
                        .tint(Colors::accent()),
                );
                ui.add_space(4.0);
                ui.heading(
                    egui::RichText::new("Cargo")
                        .size(TextSize::SUBHEADING)
                        .emphasis()
                        .color(Colors::accent()),
                );
            });
            ui.label(
                egui::RichText::new("El Orquestador / Manager")
                    .emphasis()
                    .color(Colors::text_strong()),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(
                    "• Gestor de proyectos y administrador de paquetes oficial de Rust.",
                )
                .font(Typography::body_small())
                .color(Colors::text()),
            );
            ui.label(
                egui::RichText::new(
                    "• Automatiza la descarga de dependencias, compilación y pruebas.",
                )
                .font(Typography::body_small())
                .color(Colors::text()),
            );
        });

        // Pilar 3: Crates / crates.io
        anim_card(&mut columns[2], &card_frame, &mut anim_delay, &mut |ui| {
            ui.set_min_height(140.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Image::from_bytes("bytes://crates.svg", crate::assets::diagrams::CRATES)
                        .fit_to_exact_size(egui::vec2(22.0, 22.0))
                        .tint(Colors::accent()),
                );
                ui.add_space(4.0);
                ui.heading(
                    egui::RichText::new("Crates")
                        .size(TextSize::SUBHEADING)
                        .emphasis()
                        .color(Colors::accent()),
                );
            });
            ui.label(
                egui::RichText::new("Las Librerías y crates.io")
                    .emphasis()
                    .color(Colors::text_strong()),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(
                    "• Una 'Crate' es la unidad de código ejecutable o biblioteca en Rust.",
                )
                .font(Typography::body_small())
                .color(Colors::text()),
            );
            ui.label(egui::RichText::new("• crates.io es el registro público mundial donde la comunidad comparte paquetes.").font(Typography::body_small()).color(Colors::text()));
        });
    });

    ui.add_space(18.0);

    // --- FILA 2: CALIDAD, ESTILO Y DIAGNÓSTICO ---
    section_heading(ui, "Calidad, Estilo y Diagnósticos");

    crate::ui::columns(ui, 3, |cols| {
        // 1. Clippy
        anim_card(&mut cols[0], &card_frame, &mut anim_delay, &mut |ui| {
            ui.set_min_height(140.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Image::from_bytes("bytes://clippy.svg", crate::assets::diagrams::CLIPPY)
                        .fit_to_exact_size(egui::vec2(22.0, 22.0))
                        .tint(Colors::accent()),
                );
                ui.add_space(4.0);
                ui.heading(
                    egui::RichText::new("Clippy")
                        .size(TextSize::SUBHEADING)
                        .emphasis()
                        .color(Colors::accent()),
                );
            });
            ui.label(
                egui::RichText::new("El Linter Oficial")
                    .emphasis()
                    .color(Colors::text_strong()),
            );
            ui.add_space(6.0);
            ui.label(egui::RichText::new("• Analiza tu código con más de 650 reglas avanzadas para detectar anti-patrones.").font(Typography::body_small()).color(Colors::text()));
            ui.label(
                egui::RichText::new(
                    "• Enseña las mejores prácticas del código idiomático en Rust.",
                )
                .font(Typography::body_small())
                .color(Colors::text()),
            );
        });

        // 2. Rustfmt
        anim_card(&mut cols[1], &card_frame, &mut anim_delay, &mut |ui| {
            ui.set_min_height(140.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Image::from_bytes(
                        "bytes://format2.svg",
                        crate::assets::diagrams::FORMAT2,
                    )
                    .fit_to_exact_size(egui::vec2(22.0, 22.0))
                    .tint(Colors::accent()),
                );
                ui.add_space(4.0);
                ui.heading(
                    egui::RichText::new("Rustfmt")
                        .size(TextSize::SUBHEADING)
                        .emphasis()
                        .color(Colors::accent()),
                );
            });
            ui.label(
                egui::RichText::new("El Formateador Estándar")
                    .emphasis()
                    .color(Colors::text_strong()),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(
                    "• Aplica automáticamente el libro de estilo unificado a todo el proyecto.",
                )
                .font(Typography::body_small())
                .color(Colors::text()),
            );
            ui.label(
                egui::RichText::new(
                    "• Elimina discusiones de sangría y espacios en equipos de trabajo.",
                )
                .font(Typography::body_small())
                .color(Colors::text()),
            );
        });

        // 3. Error Index
        anim_card(&mut cols[2], &card_frame, &mut anim_delay, &mut |ui| {
            ui.set_min_height(140.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Image::from_bytes("bytes://error.svg", crate::assets::diagrams::ERROR)
                        .fit_to_exact_size(egui::vec2(22.0, 22.0))
                        .tint(Colors::accent()),
                );
                ui.add_space(4.0);
                ui.heading(
                    egui::RichText::new("Error Index")
                        .size(TextSize::SUBHEADING)
                        .emphasis()
                        .color(Colors::accent()),
                );
            });
            ui.label(
                egui::RichText::new("Enciclopedia de Errores")
                    .emphasis()
                    .color(Colors::text_strong()),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(
                    "• Enciclopedia explicativa completa para cada código de error del compilador.",
                )
                .font(Typography::body_small())
                .color(Colors::text()),
            );
            ui.label(
                egui::RichText::new(
                    "• Muestra ejemplos de código correcto e incorrecto para aprender del error.",
                )
                .font(Typography::body_small())
                .color(Colors::text()),
            );
        });
    });

    ui.add_space(18.0);

    // --- FILA 3: PRODUCTIVIDAD, IDE Y DOCUMENTACIÓN ---
    section_heading(ui, "Productividad, IDE y Documentación");

    crate::ui::columns(ui, 3, |cols| {
        // 1. rustup
        anim_card(&mut cols[0], &card_frame, &mut anim_delay, &mut |ui| {
            ui.set_min_height(140.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Image::from_bytes("bytes://rustup.svg", crate::assets::diagrams::RUSTUP)
                        .fit_to_exact_size(egui::vec2(22.0, 22.0))
                        .tint(Colors::accent()),
                );
                ui.add_space(4.0);
                ui.heading(
                    egui::RichText::new("rustup")
                        .size(TextSize::SUBHEADING)
                        .emphasis()
                        .color(Colors::accent()),
                );
            });
            ui.label(
                egui::RichText::new("Administrador de Toolchains")
                    .emphasis()
                    .color(Colors::text_strong()),
            );
            ui.add_space(6.0);
            ui.label(egui::RichText::new("• Administra las versiones de Rust (Stable, Nightly) y la compilación cruzada.").font(Typography::body_small()).color(Colors::text()));
            ui.label(
                egui::RichText::new(
                    "• Permite añadir objetivos como WebAssembly (wasm32) fácilmente.",
                )
                .font(Typography::body_small())
                .color(Colors::text()),
            );
        });

        // 2. rust-analyzer
        anim_card(&mut cols[1], &card_frame, &mut anim_delay, &mut |ui| {
            ui.set_min_height(140.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Image::from_bytes(
                        "bytes://analyzer.svg",
                        crate::assets::diagrams::ANALYZER,
                    )
                    .fit_to_exact_size(egui::vec2(22.0, 22.0))
                    .tint(Colors::accent()),
                );
                ui.add_space(4.0);
                ui.heading(
                    egui::RichText::new("rust-analyzer")
                        .size(TextSize::SUBHEADING)
                        .emphasis()
                        .color(Colors::accent()),
                );
            });
            ui.label(
                egui::RichText::new("Servidor de Lenguaje (LSP)")
                    .emphasis()
                    .color(Colors::text_strong()),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(
                    "• Proporciona autocompletado en vivo e inlays de tipos inferidos en tu IDE.",
                )
                .font(Typography::body_small())
                .color(Colors::text()),
            );
            ui.label(
                egui::RichText::new("• Soporta VS Code, Antigravity y Neovim.")
                    .font(Typography::body_small())
                    .color(Colors::text()),
            );
        });

        // 3. rustdoc
        anim_card(&mut cols[2], &card_frame, &mut anim_delay, &mut |ui| {
            ui.set_min_height(140.0);
            ui.horizontal(|ui| {
                ui.add(
                    egui::Image::from_bytes("bytes://doc.svg", crate::assets::diagrams::DOC)
                        .fit_to_exact_size(egui::vec2(22.0, 22.0))
                        .tint(Colors::accent()),
                );
                ui.add_space(4.0);
                ui.heading(
                    egui::RichText::new("rustdoc")
                        .size(TextSize::SUBHEADING)
                        .emphasis()
                        .color(Colors::accent()),
                );
            });
            ui.label(
                egui::RichText::new("Generador de Documentación")
                    .emphasis()
                    .color(Colors::text_strong()),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new(
                    "• Lee los comentarios de documentación (///) y genera una web HTML completa.",
                )
                .font(Typography::body_small())
                .color(Colors::text()),
            );
            ui.label(egui::RichText::new("• Ejecuta doctests automáticamente para garantizar que la documentación funcione.").font(Typography::body_small()).color(Colors::text()));
        });
    });
}
