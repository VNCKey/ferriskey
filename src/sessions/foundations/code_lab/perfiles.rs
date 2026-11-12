use crate::app::AppContext;
use crate::sessions::foundations::code_lab::boton_archivo_codelab;
use crate::tools::binary_analyzer::{BinaryCardStyle, BinaryProfile, mostrar_ficha_binario};
use crate::tools::project_explorer::selector::buscar_ruta_proyecto;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use crate::ui::text::{codigo_inline_chip, codigo_toml_bloque, punto_lista, titulo_seccion};
use eframe::egui;

pub(crate) fn mostrar_reto_3_debug_release(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    orange: egui::Color32,
    cyan: egui::Color32,
    text_col: egui::Color32,
    bullet_col: egui::Color32,
) {
    ui.heading(
        egui::RichText::new("3. Ciclo de Compilación: Debug vs Release")
            .size(TextSize::HEADING)
            .emphasis()
            .color(egui::Color32::WHITE),
    );
    ui.add_space(8.0);

    // Dificultad / Tags
    ui.horizontal(|ui| {
        let tag_frame = egui::Frame::new()
            .fill(egui::Color32::from_rgb(38, 22, 16))
            .inner_margin(egui::Margin::symmetric(8, 2))
            .corner_radius(egui::CornerRadius::same(10));
        tag_frame.show(ui, |ui| {
            ui.label(
                egui::RichText::new("Esencial")
                    .size(TextSize::CAPTION)
                    .emphasis()
                    .color(egui::Color32::from_rgb(255, 140, 70)),
            );
        });

        ui.add_space(4.0);

        let tag_topic = egui::Frame::new()
            .fill(egui::Color32::from_rgb(22, 28, 38))
            .inner_margin(egui::Margin::symmetric(8, 2))
            .corner_radius(egui::CornerRadius::same(10));
        tag_topic.show(ui, |ui| {
            ui.label(
                egui::RichText::new("Build Profiles & Target")
                    .size(TextSize::CAPTION)
                    .color(egui::Color32::from_rgb(160, 185, 220)),
            );
        });
    });

    ui.add_space(12.0);
    ui.label(
        egui::RichText::new("Comprende a fondo el ciclo de compilación en Rust: comprobación ultrarrápida sin enlazado, modo depuración para desarrollo y optimización extrema para producción.")
            .size(TextSize::BODY)
            .color(text_col)
            .line_height(Some(19.0)),
    );
    ui.add_space(14.0);

    // Sección 1: Comprobación con cargo check
    titulo_seccion(ui, "Comprobación Rápida: cargo check", cyan);
    ui.indent("reto_3_check", |ui| {
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Antes de generar un ejecutable completo, Cargo ofrece una comprobación rápida para validar el proyecto:")
                .size(TextSize::BODY)
                .color(text_col),
        );
        ui.add_space(6.0);

        ui.horizontal_wrapped(|ui| {
            punto_lista(ui, bullet_col);
            codigo_inline_chip(ui, "cargo check");
            ui.label(egui::RichText::new("Valida sintaxis, tipos y las reglas del compilador sin generar el binario final.").size(TextSize::BODY).color(text_col));
        });
        ui.add_space(14.0);
    });

    // Sección 2: Debug vs Release
    titulo_seccion(ui, "Perfiles: Debug vs Release", cyan);
    ui.indent("reto_3_perfiles", |ui| {
        ui.add_space(6.0);

        ui.horizontal_wrapped(|ui| {
            punto_lista(ui, bullet_col);
            ui.label(egui::RichText::new("Perfil Debug (predeterminado):").emphasis().color(orange));
        });
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            ui.add_space(16.0);
            ui.label(egui::RichText::new("Comando:").size(TextSize::SMALL).color(text_col));
            codigo_inline_chip(ui, "cargo build");
            ui.label(egui::RichText::new("Genera artefactos en").size(TextSize::SMALL).color(text_col));
            codigo_inline_chip(ui, "target/debug/");
        });
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            ui.add_space(16.0);
            ui.label(egui::RichText::new("Incluye símbolos completos de depuración (gdb/lldb) y no optimiza (-O0) para acelerar el tiempo de compilación.").size(TextSize::SMALL).color(text_col));
        });
        ui.add_space(8.0);

        ui.horizontal_wrapped(|ui| {
            punto_lista(ui, bullet_col);
            ui.label(egui::RichText::new("Perfil Release (Producción):").emphasis().color(orange));
        });
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            ui.add_space(16.0);
            ui.label(egui::RichText::new("Comando:").size(TextSize::SMALL).color(text_col));
            codigo_inline_chip(ui, "cargo build --release");
            ui.label(egui::RichText::new("Genera artefactos en").size(TextSize::SMALL).color(text_col));
            codigo_inline_chip(ui, "target/release/");
        });
        ui.add_space(2.0);
        ui.horizontal_wrapped(|ui| {
            ui.add_space(16.0);
            ui.label(egui::RichText::new("Aplica optimizaciones agresivas (-O3), vectorización y LTO. El binario corre entre 10x y 50x más rápido.").size(TextSize::SMALL).color(text_col));
        });
        ui.add_space(14.0);
    });

    // Sección 3: Inspección de los artefactos
    titulo_seccion(
        ui,
        "Analizador del binario: tamaño, sistema y enlazado",
        orange,
    );
    ui.indent("reto_3_inspeccion", |ui| {
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Un binario es el ejecutable que Cargo deja después de compilar. Aquí puedes comprobar cuánto ocupa, para qué sistema y arquitectura fue generado y qué bibliotecas necesita para ejecutarse.")
                .size(TextSize::BODY)
                .color(text_col),
        );
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new("Cada acción responde una pregunta distinta:")
                .size(TextSize::SMALL)
                .emphasis()
                .color(cyan),
        );
        for (accion, explicacion) in [
            ("Formato", "¿Qué formato, sistema y arquitectura reconoce?"),
            ("Secciones", "¿Cómo se distribuyen el código y los datos?"),
            ("Cabecera", "¿Cuál es el punto de entrada y contiene símbolos de depuración?"),
            ("Dependencias", "¿Qué bibliotecas dinámicas importa?"),
        ] {
            ui.horizontal_wrapped(|ui| {
                ui.add_space(12.0);
                codigo_inline_chip(ui, accion);
                ui.label(egui::RichText::new(explicacion).size(TextSize::CAPTION).color(text_col));
            });
        }
        ui.add_space(8.0);

        let Some(project) = app.project.selected_project.clone() else {
            ui.label(
                egui::RichText::new("Selecciona primero un proyecto Cargo en la barra superior para activar el analizador.")
                    .size(TextSize::SMALL)
                    .color(egui::Color32::from_rgb(160, 180, 205)),
            );
            ui.add_space(10.0);
            return;
        };

        let project_dir = buscar_ruta_proyecto(&app.terminal.term_cwd, &project);
        let debug_binario = crate::services::platform::cargo_binary_path(&project_dir, "debug", &project);
        let release_binario =
            crate::services::platform::cargo_binary_path(&project_dir, "release", &project);
        let debug_disponible = std::fs::metadata(&debug_binario)
            .map(|metadata| metadata.is_file())
            .unwrap_or(false);
        let release_disponible = std::fs::metadata(&release_binario)
            .map(|metadata| metadata.is_file())
            .unwrap_or(false);
        let hay_binarios = debug_disponible || release_disponible;
        if !hay_binarios {
            ui.label(
                egui::RichText::new("Todavía no hay un ejecutable para analizar. Ejecuta cargo build o cargo build --release en la terminal.")
                    .size(TextSize::CAPTION)
                    .color(egui::Color32::from_rgb(160, 180, 205)),
            );
        }

        ui.add_space(8.0);
        mostrar_ficha_binario(
            ui,
            app,
            &project_dir,
            &project,
            BinaryProfile {
                name: "Debug",
                folder: "debug",
                available: debug_disponible,
            },
            BinaryCardStyle {
                accent: orange,
                text: text_col,
            },
        );
        ui.add_space(6.0);
        mostrar_ficha_binario(
            ui,
            app,
            &project_dir,
            &project,
            BinaryProfile {
                name: "Release",
                folder: "release",
                available: release_disponible,
            },
            BinaryCardStyle {
                accent: orange,
                text: text_col,
            },
        );

        ui.add_space(14.0);
    });

    // Sección 4: Tu Tarea
    titulo_seccion(ui, "Tu Tarea", egui::Color32::from_rgb(255, 160, 50));
    ui.indent("reto_3_tarea", |ui| {
        ui.add_space(6.0);

        let tareas = [
            "1. Ejecuta cargo check en la terminal para ver la rapidez del análisis estático.",
            "2. Ejecuta cargo build y cargo build --release para generar ambos perfiles.",
            "3. Observa qué perfil aparece como Disponible y compara su tamaño.",
            "4. Pulsa Formato, Secciones, Cabecera o Dependencias para investigar el binario real.",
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

pub(crate) fn mostrar_reto_4_optimizacion(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    orange: egui::Color32,
    cyan: egui::Color32,
    text_col: egui::Color32,
    bullet_col: egui::Color32,
) {
    ui.heading(
        egui::RichText::new("4. Optimización breve con Cargo")
            .size(TextSize::HEADING)
            .emphasis()
            .color(egui::Color32::WHITE),
    );
    ui.add_space(8.0);

    ui.horizontal(|ui| {
        let tag_frame = egui::Frame::new()
            .fill(egui::Color32::from_rgb(38, 30, 16))
            .inner_margin(egui::Margin::symmetric(8, 2))
            .corner_radius(egui::CornerRadius::same(10));
        tag_frame.show(ui, |ui| {
            ui.label(
                egui::RichText::new("Intermedio")
                    .size(TextSize::CAPTION)
                    .emphasis()
                    .color(egui::Color32::from_rgb(255, 180, 70)),
            );
        });

        ui.add_space(4.0);

        let tag_topic = egui::Frame::new()
            .fill(egui::Color32::from_rgb(22, 28, 38))
            .inner_margin(egui::Margin::symmetric(8, 2))
            .corner_radius(egui::CornerRadius::same(10));
        tag_topic.show(ui, |ui| {
            ui.label(
                egui::RichText::new("Cargo Profiles")
                    .size(TextSize::CAPTION)
                    .color(egui::Color32::from_rgb(160, 185, 220)),
            );
        });
    });

    ui.add_space(12.0);
    ui.label(
        egui::RichText::new("Ya mediste la diferencia entre Debug y Release. Ahora aprenderás a ajustar el perfil de compilación desde Cargo.toml y a comprobar si el cambio realmente ayuda.")
            .size(TextSize::BODY)
            .color(text_col)
            .line_height(Some(19.0)),
    );
    ui.add_space(14.0);

    titulo_seccion(ui, "Configuración de perfiles en Cargo.toml", cyan);
    ui.indent("reto_4_perfiles", |ui| {
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Estas opciones no son metadata de publicación: configuran cómo Cargo construye el programa.")
                .size(TextSize::BODY)
                .color(text_col),
        );
        ui.add_space(6.0);

        let cargo_toml_disponible = app
            .project.selected_project
            .as_deref()
            .map(|project| buscar_ruta_proyecto(&app.terminal.term_cwd, project).join("Cargo.toml").is_file())
            .unwrap_or(false);
        let cargo_toml_activo = app.project.selected_file.as_deref() == Some("Cargo.toml");
        let abrir_cargo = boton_archivo_codelab(
            ui,
            cargo_toml_disponible,
            cargo_toml_activo,
            cyan,
            "Cargo.toml",
        );
        if abrir_cargo.clicked() {
            app.project.selected_file = Some("Cargo.toml".to_string());
            app.cargar_archivo_proyecto_activo();
        }
        ui.add_space(8.0);

        let theme = app.editor.theme_set.themes[crate::ui::palette::syntax_theme()].clone();
        codigo_toml_bloque(
            ui,
            "[profile.dev]\nopt-level = 0\ndebug = true\n\n[profile.release]\nopt-level = 3\nlto = true\ncodegen-units = 1\nstrip = \"symbols\"",
            &app.editor.syntax_set,
            &theme,
        );
        ui.add_space(6.0);

        for (opcion, descripcion) in [
            ("opt-level = 3", "prioriza el rendimiento del binario release."),
            ("lto = true", "permite optimizaciones entre módulos durante el enlazado."),
            ("codegen-units = 1", "puede mejorar la optimización final, aunque compila más lento."),
            ("strip = \"symbols\"", "reduce símbolos innecesarios y el tamaño distribuido."),
        ] {
            ui.horizontal_wrapped(|ui| {
                ui.add_space(16.0);
                codigo_inline_chip(ui, opcion);
                ui.label(egui::RichText::new(descripcion).size(TextSize::SMALL).color(text_col));
            });
            ui.add_space(2.0);
        }
        ui.add_space(14.0);
    });

    titulo_seccion(ui, "Optimizar no significa activar todo", orange);
    ui.indent("reto_4_medicion", |ui| {
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            punto_lista(ui, bullet_col);
            codigo_inline_chip(ui, "cargo build --release");
            ui.label(egui::RichText::new("puede tardar más porque busca un binario mejor optimizado.").size(TextSize::SMALL).color(text_col));
        });
        ui.horizontal_wrapped(|ui| {
            punto_lista(ui, bullet_col);
            codigo_inline_chip(ui, "ls -lh");
            ui.label(egui::RichText::new("permite comparar el tamaño antes y después.").size(TextSize::SMALL).color(text_col));
        });
        ui.horizontal_wrapped(|ui| {
            punto_lista(ui, bullet_col);
            ui.label(egui::RichText::new("Una configuración más agresiva puede mejorar tamaño o velocidad, pero siempre debe medirse.").size(TextSize::SMALL).color(text_col));
        });
        ui.add_space(14.0);
    });

    titulo_seccion(ui, "Tu Tarea", egui::Color32::from_rgb(78, 205, 132));
    ui.indent("reto_4_tarea", |ui| {
        ui.add_space(6.0);
        let tareas = [
            "1. Abre el Cargo.toml real con 'Mostrar archivo Cargo.toml'.",
            "2. Añade lto = true dentro de [profile.release].",
            "3. Ejecuta cargo build --release para generar el binario optimizado.",
            "4. Regresa a la sesión 3 y pulsa 'Inspeccionar binarios' para comparar el resultado.",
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
