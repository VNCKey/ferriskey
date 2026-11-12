use crate::app::AppContext;
use crate::sessions::foundations::code_lab::boton_archivo_codelab;
use crate::tools::project_explorer::selector::buscar_ruta_proyecto;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use crate::ui::text::{
    codigo_inline_chip, codigo_terminal_bloque, codigo_toml_bloque, punto_lista, titulo_seccion,
};
use eframe::egui;

pub(crate) fn mostrar_reto_5_toolchain(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    orange: egui::Color32,
    cyan: egui::Color32,
    text_col: egui::Color32,
    bullet_col: egui::Color32,
) {
    ui.heading(
        egui::RichText::new("5. Configuración del Toolchain: rust-toolchain.toml")
            .size(TextSize::HEADING)
            .emphasis()
            .color(egui::Color32::WHITE),
    );
    ui.add_space(8.0);

    ui.horizontal(|ui| {
        let tag_frame = egui::Frame::new()
            .fill(egui::Color32::from_rgb(38, 22, 16))
            .inner_margin(egui::Margin::symmetric(8, 2))
            .corner_radius(egui::CornerRadius::same(10));
        tag_frame.show(ui, |ui| {
            ui.label(
                egui::RichText::new("Avanzado")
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
                egui::RichText::new("Rustup & Reproducibilidad")
                    .size(TextSize::CAPTION)
                    .color(egui::Color32::from_rgb(160, 185, 220)),
            );
        });
    });

    ui.add_space(12.0);
    ui.label(
        egui::RichText::new("Un proyecto puede declarar qué toolchain necesita para que todo el equipo compile con una configuración coherente.")
            .size(TextSize::BODY)
            .color(text_col)
            .line_height(Some(19.0)),
    );
    ui.add_space(14.0);

    titulo_seccion(ui, "Archivo rust-toolchain.toml", cyan);
    ui.indent("reto_5_archivo_toolchain", |ui| {
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new("Crea este archivo en la raíz del proyecto, junto a Cargo.toml:")
                .size(TextSize::BODY)
                .color(text_col),
        );
        ui.add_space(6.0);
        let toolchain_disponible = app
            .project.selected_project
            .as_deref()
            .map(|project| {
                buscar_ruta_proyecto(&app.terminal.term_cwd, project)
                    .join("rust-toolchain.toml")
                    .is_file()
            })
            .unwrap_or(false);
        let toolchain_activo = app.project.selected_file.as_deref() == Some("rust-toolchain.toml");
        let abrir_toolchain = boton_archivo_codelab(
            ui,
            toolchain_disponible,
            toolchain_activo,
            cyan,
            "rust-toolchain.toml",
        );
        if abrir_toolchain.clicked() {
            app.project.selected_file = Some("rust-toolchain.toml".to_string());
            app.cargar_archivo_proyecto_activo();
        }
        ui.add_space(6.0);
        ui.label(
            egui::RichText::new(if toolchain_disponible {
                "Archivo detectado: puedes editarlo directamente en el editor."
            } else {
                "Crea el archivo con touch rust-toolchain.toml y luego selecciónalo en el explorador."
            })
            .size(TextSize::SMALL)
            .color(egui::Color32::from_rgb(155, 175, 200)),
        );
        ui.add_space(6.0);
        let theme = app.editor.theme_set.themes[crate::ui::palette::syntax_theme()].clone();
        codigo_toml_bloque(
            ui,
            "[toolchain]\nchannel = \"stable\"\ncomponents = [\"rustfmt\", \"clippy\"]\nprofile = \"minimal\"",
            &app.editor.syntax_set,
            &theme,
        );
        ui.add_space(6.0);

        for (campo, descripcion) in [
            ("channel", "Canal o versión de Rust que usará el proyecto."),
            ("components", "Herramientas adicionales como rustfmt y clippy."),
            ("targets", "Plataformas adicionales para compilación cruzada."),
            ("profile", "Cantidad de componentes instalados: minimal, default o complete."),
        ] {
            ui.horizontal_wrapped(|ui| {
                ui.add_space(16.0);
                codigo_inline_chip(ui, campo);
                ui.label(egui::RichText::new(descripcion).size(TextSize::SMALL).color(text_col));
            });
            ui.add_space(2.0);
        }
        ui.add_space(14.0);
    });

    titulo_seccion(ui, "Comandos esenciales de rustup", orange);
    ui.indent("reto_5_comandos_rustup", |ui| {
        ui.add_space(4.0);
        codigo_terminal_bloque(
            ui,
            "rustup show\nrustup toolchain list\nrustup default stable\nrustup update\nrustup override set nightly\nrustup target list",
        );
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            punto_lista(ui, bullet_col);
            codigo_inline_chip(ui, "rustup show");
            ui.label(egui::RichText::new("muestra el toolchain activo y sus componentes.").size(TextSize::SMALL).color(text_col));
        });
        ui.horizontal_wrapped(|ui| {
            punto_lista(ui, bullet_col);
            codigo_inline_chip(ui, "rustup toolchain list");
            ui.label(egui::RichText::new("lista las versiones instaladas.").size(TextSize::SMALL).color(text_col));
        });
        ui.horizontal_wrapped(|ui| {
            punto_lista(ui, bullet_col);
            codigo_inline_chip(ui, "rustup override set nightly");
            ui.label(egui::RichText::new("cambia el canal solo para el proyecto actual.").size(TextSize::SMALL).color(text_col));
        });
        ui.add_space(14.0);
    });

    titulo_seccion(ui, "Versiones que no debes confundir", cyan);
    ui.indent("reto_5_conceptos", |ui| {
        ui.add_space(4.0);
        for (concepto, descripcion) in [
            ("rustc --version", "Versión del compilador instalado."),
            (
                "edition = \"2024\"",
                "Reglas del lenguaje que utiliza el proyecto.",
            ),
            ("rand = \"0.9\"", "Versión de una dependencia externa."),
            ("stable / beta / nightly", "Canal del toolchain de Rust."),
        ] {
            ui.horizontal_wrapped(|ui| {
                ui.add_space(16.0);
                codigo_inline_chip(ui, concepto);
                ui.label(
                    egui::RichText::new(descripcion)
                        .size(TextSize::SMALL)
                        .color(text_col),
                );
            });
            ui.add_space(2.0);
        }
        ui.add_space(14.0);
    });

    titulo_seccion(ui, "Tu Tarea", egui::Color32::from_rgb(78, 205, 132));
    ui.indent("reto_5_tarea", |ui| {
        ui.add_space(6.0);
        let tareas = [
            "1. Ejecuta rustup show y rustup toolchain list para conocer tu entorno.",
            "2. Crea rust-toolchain.toml en la raíz del proyecto con el bloque mostrado.",
            "3. Ejecuta cargo check y observa que el proyecto utiliza la configuración declarada.",
            "4. Recuerda: el toolchain, la edition y la versión de una crate son conceptos diferentes.",
        ];

        for tarea in tareas {
            ui.label(egui::RichText::new(tarea).size(TextSize::BODY).color(text_col));
            ui.add_space(4.0);
        }
        ui.add_space(10.0);
    });
}
