//! Piezas interactivas de los retos de la sesión 1: acceso a la terminal,
//! manifiesto en vivo, analizador de binarios y archivo de toolchain.

use eframe::egui;

use crate::app::AppContext;
use crate::tools::binary_analyzer::{BinaryCardStyle, BinaryProfile, mostrar_ficha_binario};
use crate::tools::project_explorer::selector::buscar_ruta_proyecto;
use crate::ui::{Colors, TextSize, btn_secondary, inline_code_chip};

/// Botón para abrir la terminal integrada y su atajo.
pub fn terminal(ui: &mut egui::Ui, app: &mut AppContext) {
    ui.horizontal(|ui| {
        if btn_secondary(ui, "Abrir terminal").clicked() {
            app.ui.show_terminal_modal = true;
        }
        ui.label(
            egui::RichText::new("Atajo")
                .size(TextSize::CAPTION)
                .color(Colors::text_dim()),
        );
        inline_code_chip(ui, "Ctrl + T");
    });
}

/// Botón para abrir `Cargo.toml` en el editor y las dependencias declaradas.
pub fn manifiesto(ui: &mut egui::Ui, app: &mut AppContext) {
    file_button(ui, app, "Cargo.toml");

    ui.add_space(10.0);
    ui.label(
        egui::RichText::new("Dependencias declaradas")
            .size(TextSize::SMALL)
            .color(Colors::text_muted()),
    );
    ui.add_space(4.0);
    let dependencias = leer_dependencias_cargo(app);
    if dependencias.is_empty() {
        let mensaje = if app.project.selected_project.is_some() {
            "Todavía no hay ninguna. Ejecuta cargo add <crate> para añadir una."
        } else {
            "Selecciona un proyecto Cargo para consultar sus dependencias."
        };
        ui.label(
            egui::RichText::new(mensaje)
                .size(TextSize::SMALL)
                .color(Colors::text_dim()),
        );
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for (nombre, especificacion) in dependencias {
            inline_code_chip(ui, &format!("{nombre} = {especificacion}"));
        }
    });
}

/// Botón para abrir `rust-toolchain.toml` en el editor.
pub fn toolchain(ui: &mut egui::Ui, app: &mut AppContext) {
    file_button(ui, app, "rust-toolchain.toml");
}

/// Ficha de cada binario (debug y release) con el analizador.
pub fn analizador(ui: &mut egui::Ui, app: &mut AppContext) {
    ui.label(
        egui::RichText::new("Analizador de binarios")
            .size(TextSize::LEAD)
            .color(Colors::text_strong()),
    );
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new(
            "Comprueba cuánto ocupa cada ejecutable, para qué sistema fue generado y qué bibliotecas necesita.",
        )
        .size(TextSize::SMALL)
        .color(Colors::text_muted()),
    );
    ui.add_space(8.0);

    let Some(project) = app.project.selected_project.clone() else {
        ui.label(
            egui::RichText::new("Selecciona primero un proyecto Cargo en la barra superior.")
                .size(TextSize::SMALL)
                .color(Colors::text_dim()),
        );
        return;
    };

    let project_dir = buscar_ruta_proyecto(&app.terminal.term_cwd, &project);
    let disponible = |folder: &str| {
        let binario = crate::services::platform::cargo_binary_path(&project_dir, folder, &project);
        std::fs::metadata(binario).is_ok_and(|metadata| metadata.is_file())
    };
    let debug = disponible("debug");
    let release = disponible("release");
    if !debug && !release {
        ui.label(
            egui::RichText::new(
                "Todavía no hay un ejecutable. Ejecuta cargo build o cargo build --release en la terminal.",
            )
            .size(TextSize::CAPTION)
            .color(Colors::text_dim()),
        );
    }

    let style = BinaryCardStyle {
        accent: Colors::accent(),
        text: Colors::text(),
    };
    for (name, folder, available) in [("Debug", "debug", debug), ("Release", "release", release)] {
        ui.add_space(6.0);
        mostrar_ficha_binario(
            ui,
            app,
            &project_dir,
            &project,
            BinaryProfile {
                name,
                folder,
                available,
            },
            style,
        );
    }
}

/// Botón «Mostrar archivo» que carga un archivo del proyecto en el editor.
fn file_button(ui: &mut egui::Ui, app: &mut AppContext, file: &str) {
    let available = app
        .project
        .selected_project
        .as_deref()
        .is_some_and(|project| {
            buscar_ruta_proyecto(&app.terminal.term_cwd, project)
                .join(file)
                .is_file()
        });
    ui.horizontal_wrapped(|ui| {
        let button = ui
            .add_enabled_ui(available, |ui| {
                btn_secondary(ui, &format!("Mostrar {file}"))
            })
            .inner;
        if button.clicked() {
            app.project.selected_file = Some(file.to_owned());
            app.cargar_archivo_proyecto_activo();
        }
        ui.label(
            egui::RichText::new(if available {
                "Edita el archivo real del proyecto seleccionado."
            } else {
                "Selecciona primero un proyecto que tenga este archivo."
            })
            .size(TextSize::CAPTION)
            .color(Colors::text_dim()),
        );
    });
}

/// Dependencias de la tabla `[dependencies]` del `Cargo.toml` del proyecto.
fn leer_dependencias_cargo(app: &AppContext) -> Vec<(String, String)> {
    let Some(project) = app.project.selected_project.as_deref() else {
        return Vec::new();
    };
    let path = buscar_ruta_proyecto(&app.terminal.term_cwd, project).join("Cargo.toml");
    let Ok(content) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    dependencias_en(&content)
}

fn dependencias_en(manifest: &str) -> Vec<(String, String)> {
    let mut in_dependencies = false;
    let mut found = Vec::new();
    for line in manifest.lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') {
            in_dependencies = line == "[dependencies]";
            continue;
        }
        if !in_dependencies {
            continue;
        }
        if let Some((name, value)) = line.split_once('=')
            && !name.trim().is_empty()
            && !value.trim().is_empty()
        {
            found.push((name.trim().to_owned(), value.trim().to_owned()));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::dependencias_en;

    #[test]
    fn only_the_dependencies_table_is_read() {
        let manifest = "[package]\nname = \"hola\"\n\n[dependencies]\n# comentario\nrand = \"0.9\"\nserde = { version = \"1\" }\n\n[dev-dependencies]\ncriterion = \"0.5\"\n";
        assert_eq!(
            dependencias_en(manifest),
            [
                ("rand".to_owned(), "\"0.9\"".to_owned()),
                ("serde".to_owned(), "{ version = \"1\" }".to_owned()),
            ]
        );
    }
}
