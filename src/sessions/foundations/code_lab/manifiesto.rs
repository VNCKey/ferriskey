use crate::app::AppContext;
use crate::sessions::foundations::code_lab::boton_archivo_codelab;
use crate::tools::project_explorer::selector::buscar_ruta_proyecto;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use crate::ui::text::{codigo_inline_chip, punto_lista, titulo_seccion};
use eframe::egui;

pub(crate) fn mostrar_reto_2_cargotoml(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    orange: egui::Color32,
    cyan: egui::Color32,
    text_col: egui::Color32,
    bullet_col: egui::Color32,
) {
    ui.heading(
        egui::RichText::new("2. Manifiesto Cargo.toml y Dependencias")
            .size(TextSize::HEADING)
            .emphasis()
            .color(egui::Color32::WHITE),
    );
    ui.add_space(8.0);

    // Dificultad / Tags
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
                egui::RichText::new("Cargo.toml & Crates")
                    .size(TextSize::CAPTION)
                    .color(egui::Color32::from_rgb(160, 185, 220)),
            );
        });
    });

    ui.add_space(12.0);
    ui.label(
        egui::RichText::new("Domina la configuración de tu paquete en Rust y aprende a incorporar crates externos del ecosistema con el comando 'cargo add'.")
            .size(TextSize::BODY)
            .color(text_col)
            .line_height(Some(19.0)),
    );
    ui.add_space(14.0);

    // Sección 1: Anatomía de Cargo.toml
    titulo_seccion(ui, "Anatomía de Cargo.toml", cyan);
    ui.indent("reto_2_anatomia", |ui| {
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("El manifiesto se escribe en formato TOML y se divide en tablas de configuración esenciales:")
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

        ui.horizontal_wrapped(|ui| {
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
            ui.label(
                egui::RichText::new(if cargo_toml_disponible {
                    "Edita el manifiesto real del proyecto seleccionado."
                } else {
                    "Selecciona primero un proyecto Cargo en la barra superior."
                })
                .size(TextSize::CAPTION)
                .color(egui::Color32::from_rgb(160, 180, 205)),
            );
        });
        ui.add_space(10.0);

        ui.horizontal_wrapped(|ui| {
            punto_lista(ui, bullet_col);
            codigo_inline_chip(ui, "[package]");
            ui.label(egui::RichText::new("Contiene los metadatos de identidad de tu paquete:").size(TextSize::BODY).color(text_col));
        });
        ui.add_space(4.0);

        let metadatos = [
            ("name", "Nombre del paquete; normalmente en minúsculas. Los guiones se convierten en '_' al importarlo."),
            ("version", "Versión según SemVer: MAJOR.MINOR.PATCH (ej: 0.1.0)."),
            ("edition", "Edición del compilador de Rust (ej: 2021 o 2024)."),
            ("authors", "Lista opcional de autores; está deprecated, pero se conserva por compatibilidad."),
            ("description", "Resumen breve para búsqueda en crates.io."),
            ("license", "Identificador SPDX de licencia (ej: MIT OR Apache-2.0)."),
            ("rust-version", "Versión mínima de Rust compatible con el paquete."),
            ("readme / repository", "Enlaces o rutas para documentar y localizar el proyecto."),
            ("keywords / categories", "Ayudan a clasificar y encontrar el paquete en crates.io."),
        ];

        for (campo, desc) in metadatos {
            ui.horizontal_wrapped(|ui| {
                ui.add_space(16.0);
                ui.label(egui::RichText::new(format!("- {}:", campo)).monospace().emphasis().color(orange));
                ui.label(egui::RichText::new(desc).size(TextSize::SMALL).color(text_col));
            });
            ui.add_space(2.0);
        }
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Pero Cargo.toml no es solo metadata. También puede declarar dependencias, features, perfiles de compilación, targets (binarios, librerías y tests), workspaces, lints y configuración para herramientas externas.")
                .size(TextSize::SMALL)
                .color(egui::Color32::from_rgb(160, 180, 205))
                .line_height(Some(18.0)),
        );
        ui.add_space(14.0);
    });

    // Sección 2: Añadir librerías con cargo add
    titulo_seccion(ui, "Añadir Dependencias con cargo add", orange);
    ui.indent("reto_2_dependencias", |ui| {
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("La forma moderna y segura de incorporar crates a tu proyecto es con el comando integrado:")
                .size(TextSize::BODY)
                .color(text_col),
        );
        ui.add_space(6.0);

        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new("Ejecuta en la terminal:").size(TextSize::BODY).color(text_col));
            ui.add_space(4.0);
            codigo_inline_chip(ui, "cargo add rand");
        });
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Cargo buscará rand en crates.io, añadirá su versión compatible bajo la tabla [dependencies] de Cargo.toml y actualizará Cargo.lock.")
                .size(TextSize::SMALL)
                .color(egui::Color32::from_rgb(160, 180, 205)),
        );
        mostrar_dependencias_en_vivo(ui, app, orange);
        ui.add_space(14.0);
    });

    // Sección 3: Tu Tarea
    titulo_seccion(ui, "Tu Tarea", egui::Color32::from_rgb(78, 205, 132));
    ui.indent("reto_2_tarea", |ui| {
        ui.add_space(6.0);

        let tareas = [
            "1. Usa la terminal integrada para añadir la dependencia rand con cargo add rand.",
            "2. Pulsa 'Mostrar archivo Cargo.toml' para abrir el manifiesto real y ver la tabla [dependencies].",
            "3. Comprueba que rand aparece en [dependencies] y que Cargo.lock fue creado o actualizado.",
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

fn mostrar_dependencias_en_vivo(ui: &mut egui::Ui, app: &AppContext, accent: egui::Color32) {
    let dependencias = leer_dependencias_cargo(app);

    ui.add_space(8.0);
    ui.horizontal_wrapped(|ui| {
        punto_lista(ui, accent);
        codigo_inline_chip(ui, "[dependencies]");
    });

    if dependencias.is_empty() {
        let mensaje = if app.project.selected_project.is_some() {
            "Todavía no hay dependencias declaradas. Ejecuta cargo add <crate> para añadir una."
        } else {
            "Selecciona un proyecto Cargo para consultar sus dependencias."
        };
        ui.label(
            egui::RichText::new(mensaje)
                .size(TextSize::SMALL)
                .color(egui::Color32::from_rgb(150, 170, 195)),
        );
        return;
    }

    for (nombre, especificacion) in dependencias {
        ui.horizontal_wrapped(|ui| {
            ui.add_space(16.0);
            let dependencia = format!("{nombre} = {especificacion}");
            codigo_inline_chip(ui, &dependencia);
        });
    }
}

fn leer_dependencias_cargo(app: &AppContext) -> Vec<(String, String)> {
    let Some(project) = app.project.selected_project.as_deref() else {
        return Vec::new();
    };

    let cargo_path = buscar_ruta_proyecto(&app.terminal.term_cwd, project).join("Cargo.toml");
    let Ok(content) = std::fs::read_to_string(cargo_path) else {
        return Vec::new();
    };

    let mut in_dependencies = false;
    let mut dependencies = Vec::new();

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        if trimmed.starts_with('[') {
            in_dependencies = trimmed == "[dependencies]";
            continue;
        }

        if !in_dependencies {
            continue;
        }

        let Some((name, value)) = trimmed.split_once('=') else {
            continue;
        };
        let name = name.trim();
        if name.is_empty() {
            continue;
        }

        let value = value.trim();
        if !value.is_empty() {
            dependencies.push((name.to_string(), value.to_string()));
        }
    }

    dependencies
}
