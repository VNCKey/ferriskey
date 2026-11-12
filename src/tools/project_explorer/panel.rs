use crate::app::AppContext;
use crate::tools::project_explorer::selector::buscar_ruta_proyecto;
use crate::ui::RichTextExt;
use crate::ui::TextSize;
use crate::ui::text::{codigo_inline_chip, punto_lista};
use eframe::egui;
use std::path::{Path, PathBuf};

struct ItemExplicacionCargo {
    categoria: &'static str,
    resumen: &'static str,
    proposito: &'static str,
    cargo_interaccion: &'static str,
    buenas_practicas: &'static str,
    comando_relacionado: &'static str,
}

fn obtener_explicacion_item(relative: &str) -> ItemExplicacionCargo {
    let clean = relative.trim_end_matches('/');
    match clean {
        "" | "." => ItemExplicacionCargo {
            categoria: "Raíz del Paquete Cargo (Workspace)",
            resumen: "Directorio raíz que encapsula todo el proyecto y la configuración del workspace de Cargo.",
            proposito: "Alberga el manifiesto 'Cargo.toml', el código fuente en 'src/', los artefactos compilados en 'target/' y las configuraciones de entorno y control de versiones.",
            cargo_interaccion: "Es el directorio de trabajo (working directory) desde el cual se ejecutan todos los comandos de Cargo ('cargo run', 'cargo test', 'cargo check').",
            buenas_practicas: "Mantén la raíz organizada y limpia: solo deben situarse aquí el manifiesto, lockfile, README, LICENSE y directorios estándar de Cargo.",
            comando_relacionado: "cargo build / cargo run",
        },
        "Cargo.toml" => ItemExplicacionCargo {
            categoria: "Manifiesto del Paquete (Configuración)",
            resumen: "El archivo de configuración y metadatos central de todo proyecto Rust.",
            proposito: "Escrito en formato TOML, especifica metadatos del paquete (nombre, versión, edición), dependencias de producción, dependencias de desarrollo y perfiles de optimización.",
            cargo_interaccion: "Cargo lee este archivo antes de cualquier tarea. Resuelve y descarga automáticamente las dependencias declaradas desde crates.io.",
            buenas_practicas: "Aplica versionado semántico (SemVer). Para agregar dependencias de forma segura sin errores de sintaxis, usa 'cargo add <crate>'.",
            comando_relacionado: "cargo add <crate>",
        },
        "Cargo.lock" => ItemExplicacionCargo {
            categoria: "Árbol de Dependencias Bloqueado",
            resumen: "Registro exacto de todas las dependencias y subdependencias resueltas.",
            proposito: "Registra versiones exactas y sumas de verificación criptográficas (hashes) de cada dependencia descargada para garantizar compilaciones 100% idénticas y reproducibles.",
            cargo_interaccion: "Es gestionado automáticamente por Cargo. Al compilar en un nuevo entorno o servidor CI, Cargo garantiza que nadie reciba versiones con cambios incompatibles.",
            buenas_practicas: "¡Nunca lo edites a mano! En aplicaciones ejecutables se debe versionar en Git; en librerías puras se suele omitir en '.gitignore'.",
            comando_relacionado: "cargo update",
        },
        "rust-toolchain.toml" => ItemExplicacionCargo {
            categoria: "Configuración de Rustup (Toolchain)",
            resumen: "Declara el canal y las herramientas de Rust que necesita este proyecto.",
            proposito: "Permite que rustup seleccione de forma reproducible stable, beta, nightly o una versión concreta al trabajar dentro de este directorio.",
            cargo_interaccion: "Cargo ejecuta el proyecto con el toolchain que rustup resuelve a partir de este archivo, antes de invocar rustc.",
            buenas_practicas: "Guarda el archivo en la raíz del proyecto y comparte solo la configuración que el equipo realmente necesita.",
            comando_relacionado: "rustup show",
        },
        "src" => ItemExplicacionCargo {
            categoria: "Directorio de Código Fuente",
            resumen: "Carpeta estándar donde reside todo el código Rust del proyecto.",
            proposito: "Por convención universal de Cargo, todo el código fuente se ubica aquí. El compilador 'rustc' comienza el análisis y resolución de módulos desde esta carpeta.",
            cargo_interaccion: "Cargo monitorea los archivos dentro de 'src/' para invalidar cachés y recompilar selectivamente los módulos modificados de manera incremental.",
            buenas_practicas: "Mantén una jerarquía modular limpia. Evita colocar aquí binarios, scripts externos o datos pesados.",
            comando_relacionado: "cargo check",
        },
        "src/main.rs" => ItemExplicacionCargo {
            categoria: "Crate Binaria (Punto de Entrada)",
            resumen: "Punto de inicio y raíz del binario ejecutable de la aplicación.",
            proposito: "Contiene la función obligatoria 'fn main()', que es invocada por el sistema operativo al arrancar el programa. Es la raíz del árbol de módulos para aplicaciones ejecutables.",
            cargo_interaccion: "Al ejecutar 'cargo run' o 'cargo build', Cargo localiza este archivo por convención, lo compila con 'rustc' y genera el binario ejecutable final.",
            buenas_practicas: "Mantén 'main.rs' lo más limpio posible; delega la lógica de negocio, structs y algoritmos a submódulos o a una librería ('src/lib.rs').",
            comando_relacionado: "cargo run",
        },
        "src/lib.rs" => ItemExplicacionCargo {
            categoria: "Crate de Librería (Root Library)",
            resumen: "Raíz de una librería reutilizable y definición de su API pública.",
            proposito: "Define los tipos, traits, funciones y módulos que pueden ser importados y reutilizados por otros binarios, submódulos o dependencias externas.",
            cargo_interaccion: "Cargo compila este archivo como una librería '.rlib'. Las pruebas unitarias y ejemplos de documentación (doctests) se ejecutan con 'cargo test'.",
            buenas_practicas: "Declara con 'pub' únicamente los elementos que formen parte de tu contrato público estable. Documenta cada función pública con '///'.",
            comando_relacionado: "cargo test / cargo doc --open",
        },
        "target" => ItemExplicacionCargo {
            categoria: "Directorio de Artefactos de Compilación",
            resumen: "Carpeta de salida temporal donde Cargo almacena los binarios y cachés.",
            proposito: "Alberga los binarios compilados en 'target/debug/' o 'target/release/', metadatos de dependencias intermedias y datos de compilación incremental.",
            cargo_interaccion: "Generado y administrado íntegramente por Cargo. Permite que las compilaciones subsecuentes sean ultra rápidas al reutilizar archivos sin cambios.",
            buenas_practicas: "Debe estar SIEMPRE en '.gitignore'. Puede llegar a ocupar varios gigabytes; para liberar espacio en disco usa 'cargo clean'.",
            comando_relacionado: "cargo clean",
        },
        "tests" => ItemExplicacionCargo {
            categoria: "Pruebas de Integración (Black-Box)",
            resumen: "Directorio para tests de integración que prueban la API pública externa.",
            proposito: "Cada archivo '.rs' dentro de esta carpeta se compila como un crate independiente que consume tu biblioteca como un usuario externo real.",
            cargo_interaccion: "Se compilan y ejecutan automáticamente al invocar 'cargo test'. No se empaquetan en los binarios de producción.",
            buenas_practicas: "Prueba casos de uso completos de punta a punta (end-to-end) y valida la ergonomía de la API pública.",
            comando_relacionado: "cargo test",
        },
        "examples" => ItemExplicacionCargo {
            categoria: "Ejemplos Ejecutables de Demostración",
            resumen: "Programas de ejemplo que muestran cómo utilizar las funciones de tu paquete.",
            proposito: "Cada archivo '.rs' en esta carpeta es un binario ejecutable con su propio 'fn main()', diseñado para guiar y enseñar a otros desarrolladores.",
            cargo_interaccion: "Puedes ejecutar cualquier ejemplo usando 'cargo run --example <nombre>'. Además, 'cargo test' verifica que sigan compilando.",
            buenas_practicas: "Escribe ejemplos autocontenidos, claros y con comentarios explicativos; son la mejor documentación viva de tu código.",
            comando_relacionado: "cargo run --example <nombre>",
        },
        "benches" => ItemExplicacionCargo {
            categoria: "Benchmarks de Rendimiento",
            resumen: "Pruebas de rendimiento para medir tiempos de ejecución y latencias.",
            proposito: "Mide nanosegundos y ciclos de CPU por operación para detectar regresiones de rendimiento y cuellos de botella en el código.",
            cargo_interaccion: "Se ejecutan con 'cargo bench'. Por defecto compilan con optimizaciones completas ('opt-level = 3') en modo release.",
            buenas_practicas: "Utiliza bibliotecas como 'criterion' para generar análisis estadísticos confiables sin interferencia de ruido del SO.",
            comando_relacionado: "cargo bench",
        },
        "build.rs" => ItemExplicacionCargo {
            categoria: "Script de Pre-Construcción (Build Script)",
            resumen: "Script en Rust que se compila y ejecuta antes del resto del paquete.",
            proposito: "Permite enlazar librerías de C/C++, generar código Rust en tiempo de compilación o configurar banderas condicionales ('cfg').",
            cargo_interaccion: "Cargo compila este script para la arquitectura host y lo ejecuta antes de invocar 'rustc' sobre el código principal.",
            buenas_practicas: "Solo úsalo si es estrictamente necesario, ya que incrementa los tiempos de compilación limpia de todo el proyecto.",
            comando_relacionado: "cargo build",
        },
        ".gitignore" => ItemExplicacionCargo {
            categoria: "Control de Versiones (Git)",
            resumen: "Reglas de exclusión para evitar que archivos indeseados se suban al repositorio.",
            proposito: "Evita versionar la carpeta '/target' con sus binarios pesados, claves secretas '.env' o archivos de configuración local del editor.",
            cargo_interaccion: "Cargo crea automáticamente este archivo al iniciar un proyecto con 'cargo new', asegurando buenas prácticas desde el primer commit.",
            buenas_practicas: "Verifica periódicamente que ningún archivo temporal o binario se haya escapado al control de versiones.",
            comando_relacionado: "git status",
        },
        p if p.starts_with("target") => ItemExplicacionCargo {
            categoria: "Artefacto de Compilación Interno",
            resumen: "Archivo binario o metadato generado automáticamente por el compilador.",
            proposito: "Almacenado temporalmente para permitir compilaciones incrementales veloces o ejecución directa.",
            cargo_interaccion: "Administrado por Cargo; se regenera automáticamente en cada 'cargo build'.",
            buenas_practicas: "No edites archivos dentro de target. Si experimentas comportamientos anómalos, ejecuta 'cargo clean'.",
            comando_relacionado: "cargo clean",
        },
        p if p.ends_with(".rs") => ItemExplicacionCargo {
            categoria: "Módulo de Código Rust",
            resumen: "Submódulo de código fuente que compone la arquitectura interna del crate.",
            proposito: "En Rust, cada archivo '.rs' representa un módulo con su propio espacio de nombres ('namespace'), promoviendo la encapsulación.",
            cargo_interaccion: "Para ser compilado por Cargo y rustc, debe ser declarado en 'main.rs' o 'lib.rs' (o en su módulo padre) con 'mod <nombre>;'.",
            buenas_practicas: "Exporta únicamente los tipos y funciones indispensables usando 'pub' o 'pub(crate)'. Mantén el resto privado.",
            comando_relacionado: "cargo check",
        },
        _ if relative.ends_with('/') => ItemExplicacionCargo {
            categoria: "Directorio de Proyecto",
            resumen: "Directorio organizativo para estructurar módulos, recursos o pruebas.",
            proposito: "Agrupa lógica relacionada dentro del sistema de archivos del paquete.",
            cargo_interaccion: "Cargo inspecciona directorios según las convenciones estándar de Rust ('src/', 'tests/', 'examples/', etc.).",
            buenas_practicas: "Mantén nombres en minúsculas con snake_case para compatibilidad universal en Linux, macOS y Windows.",
            comando_relacionado: "cargo check",
        },
        _ => ItemExplicacionCargo {
            categoria: "Archivo del Proyecto",
            resumen: "Archivo perteneciente al repositorio o paquete de Cargo.",
            proposito: "Proporciona datos, documentación o configuración complementaria al proyecto.",
            cargo_interaccion: "Puede ser empaquetado o ignorado según las directivas 'include' y 'exclude' en 'Cargo.toml'.",
            buenas_practicas: "Evita almacenar archivos binarios grandes en el árbol de código fuente.",
            comando_relacionado: "cargo build",
        },
    }
}

fn formato_tamano_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

fn dibujar_fila_zed(
    ui: &mut egui::Ui,
    nombre: &str,
    badge_tamano: Option<&str>,
    depth: usize,
    is_dir: bool,
    is_open: bool,
    is_selected: bool,
) -> egui::Response {
    let row_height = 24.0;
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), row_height),
        egui::Sense::click(),
    );

    let is_hovered = response.hovered();

    // Fondo interactivo estilo Zed
    let bg_color = if is_selected {
        egui::Color32::from_rgb(28, 42, 64)
    } else if is_hovered {
        egui::Color32::from_rgb(20, 27, 40)
    } else {
        egui::Color32::TRANSPARENT
    };

    if bg_color != egui::Color32::TRANSPARENT {
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(4), bg_color);
    }

    // Acento izquierdo de selección (estilo Zed/VS Code)
    if is_selected {
        let accent_rect = egui::Rect::from_min_size(
            rect.min + egui::vec2(1.0, 2.0),
            egui::vec2(2.5, rect.height() - 4.0),
        );
        ui.painter().rect_filled(
            accent_rect,
            egui::CornerRadius::same(1),
            egui::Color32::from_rgb(100, 200, 255),
        );
    }

    // Guías de indentación (líneas verticales tenues)
    for d in 0..depth {
        let guide_x = rect.left() + 10.0 + (d as f32) * 16.0;
        ui.painter().line_segment(
            [
                egui::pos2(guide_x, rect.top()),
                egui::pos2(guide_x, rect.bottom()),
            ],
            egui::Stroke::new(1.0, egui::Color32::from_rgb(26, 36, 52)),
        );
    }

    let indent_x = rect.left() + 10.0 + (depth as f32) * 16.0;

    // Chevron dibujado con líneas para evitar glifos que algunas fuentes muestran como cuadrados
    let text_start_x = if is_dir {
        let chevron_center = egui::pos2(indent_x + 4.0, rect.center().y);
        let chevron_color = if is_hovered || is_selected {
            egui::Color32::from_rgb(200, 220, 245)
        } else {
            egui::Color32::from_rgb(115, 130, 150)
        };
        let chevron_stroke = egui::Stroke::new(1.4, chevron_color);

        if is_open {
            ui.painter().line_segment(
                [
                    chevron_center + egui::vec2(-3.0, -1.0),
                    chevron_center + egui::vec2(0.0, 2.0),
                ],
                chevron_stroke,
            );
            ui.painter().line_segment(
                [
                    chevron_center + egui::vec2(0.0, 2.0),
                    chevron_center + egui::vec2(3.0, -1.0),
                ],
                chevron_stroke,
            );
        } else {
            ui.painter().line_segment(
                [
                    chevron_center + egui::vec2(-1.5, -3.0),
                    chevron_center + egui::vec2(2.0, 0.0),
                ],
                chevron_stroke,
            );
            ui.painter().line_segment(
                [
                    chevron_center + egui::vec2(2.0, 0.0),
                    chevron_center + egui::vec2(-1.5, 3.0),
                ],
                chevron_stroke,
            );
        }
        indent_x + 14.0
    } else {
        indent_x + 14.0
    };

    // Color tipográfico limpio y unificado para todo el árbol (sin arcoíris)
    let text_color = if is_selected {
        egui::Color32::WHITE
    } else if is_hovered {
        egui::Color32::from_rgb(235, 245, 255)
    } else if is_dir {
        egui::Color32::from_rgb(215, 228, 245)
    } else {
        egui::Color32::from_rgb(190, 205, 225)
    };

    let display_name = if is_dir {
        format!("{nombre}/")
    } else {
        nombre.to_string()
    };

    let text_pos = egui::pos2(text_start_x, rect.center().y);
    ui.painter().text(
        text_pos,
        egui::Align2::LEFT_CENTER,
        display_name,
        egui::FontId::monospace(TextSize::CAPTION),
        text_color,
    );

    // Badge o tamaño a la derecha
    if let Some(badge) = badge_tamano {
        let badge_pos = egui::pos2(rect.right() - 8.0, rect.center().y);
        ui.painter().text(
            badge_pos,
            egui::Align2::RIGHT_CENTER,
            badge,
            egui::FontId::monospace(TextSize::CAPTION),
            egui::Color32::from_rgb(110, 125, 145),
        );
    }

    response
}

fn mostrar_arbol_zed(
    ui: &mut egui::Ui,
    root: &Path,
    directory: &Path,
    depth: usize,
    app: &mut AppContext,
) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(directory)
        .ok()
        .into_iter()
        .flat_map(|entries| entries.flatten().map(|entry| entry.path()))
        .filter(|path| path.file_name().is_none_or(|name| name != ".git"))
        .collect();

    entries.sort_by_key(|path| {
        (
            !path.is_dir(),
            path.file_name().map(|name| name.to_os_string()),
        )
    });

    for path in &entries {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("?");
        let relative_raw = path
            .strip_prefix(root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");

        if path.is_dir() {
            let rel_dir = format!("{relative_raw}/");
            let dir_state_id = ui.make_persistent_id(format!("zed_dir_open_{}", rel_dir));

            // Colapsar por defecto 'target', 'debug' y cualquier subdirectorio dentro de target/
            let es_target_o_subdirectorio = name == "target"
                || name == "debug"
                || relative_raw == "target"
                || relative_raw.starts_with("target/")
                || relative_raw.starts_with("target\\");

            let default_open = if es_target_o_subdirectorio {
                false
            } else {
                name == "src"
            };

            let mut is_open =
                ui.data_mut(|d| d.get_temp::<bool>(dir_state_id).unwrap_or(default_open));

            let is_selected = app.project.selected_file.as_deref() == Some(&rel_dir)
                || app.project.selected_file.as_deref() == Some(&relative_raw);

            let item_count = std::fs::read_dir(path).map(|r| r.count()).unwrap_or(0);
            let badge = if name == "target" {
                Some("build")
            } else if item_count == 0 {
                Some("vacío")
            } else {
                None
            };

            let response = dibujar_fila_zed(ui, name, badge, depth, true, is_open, is_selected);

            if response.clicked() {
                is_open = !is_open;
                ui.data_mut(|d| d.insert_temp(dir_state_id, is_open));
                app.project.selected_file = Some(rel_dir.clone());
            }

            if is_open {
                mostrar_arbol_zed(ui, root, path, depth + 1, app);
            }
        } else {
            let is_selected = app.project.selected_file.as_deref() == Some(&relative_raw);

            let size_badge = std::fs::metadata(path)
                .ok()
                .map(|m| formato_tamano_bytes(m.len()));

            let response = dibujar_fila_zed(
                ui,
                name,
                size_badge.as_deref(),
                depth,
                false,
                false,
                is_selected,
            );

            if response.clicked() {
                app.project.selected_file = Some(relative_raw.clone());
                app.cargar_archivo_proyecto_activo();
            }
        }
    }
}

fn mostrar_tarjeta_explicacion(
    ui: &mut egui::Ui,
    _state: &AppContext,
    project_dir: &Path,
    relative: &str,
    _orange: egui::Color32,
    cyan: egui::Color32,
) {
    let exp = obtener_explicacion_item(relative);
    let full_path = if relative.is_empty() || relative == "." {
        project_dir.to_path_buf()
    } else {
        project_dir.join(relative.trim_end_matches('/'))
    };

    let display_title = if relative.is_empty() || relative == "." {
        project_dir
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("proyecto")
            .to_string()
            + "/"
    } else {
        relative.to_string()
    };

    let mut card_frame = egui::Frame::new();
    card_frame.fill = egui::Color32::from_rgb(14, 18, 28);
    card_frame.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(36, 50, 75));
    card_frame.corner_radius = egui::CornerRadius::same(6);
    card_frame.inner_margin = egui::Margin::same(14);

    card_frame.show(ui, |ui| {
        ui.set_width(ui.available_width());

        // --- ENCABEZADO DE LA TARJETA (LIMPIO SIN ICONOS) ---
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                // Categoría badge sobrio y profesional
                let mut cat_chip = egui::Frame::new();
                cat_chip.fill =
                    egui::Color32::from_rgba_unmultiplied(cyan.r(), cyan.g(), cyan.b(), 22);
                cat_chip.stroke = egui::Stroke::new(
                    1.0,
                    egui::Color32::from_rgba_unmultiplied(cyan.r(), cyan.g(), cyan.b(), 75),
                );
                cat_chip.corner_radius = egui::CornerRadius::same(3);
                cat_chip.inner_margin = egui::Margin::symmetric(6, 2);
                cat_chip.show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(exp.categoria.to_uppercase())
                            .size(TextSize::CAPTION)
                            .emphasis()
                            .color(cyan),
                    );
                });

                ui.add_space(3.0);

                // Nombre en negrita
                ui.label(
                    egui::RichText::new(&display_title)
                        .size(TextSize::BODY)
                        .emphasis()
                        .monospace()
                        .color(egui::Color32::WHITE),
                );
            });

            // Metadatos a la derecha (tamaño, líneas o elementos)
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if full_path.exists() {
                    if full_path.is_file() {
                        if let Ok(meta) = std::fs::metadata(&full_path) {
                            let size_str = formato_tamano_bytes(meta.len());
                            let mut chip_frame = egui::Frame::new();
                            chip_frame.fill = egui::Color32::from_rgb(22, 28, 42);
                            chip_frame.corner_radius = egui::CornerRadius::same(3);
                            chip_frame.inner_margin = egui::Margin::symmetric(6, 2);
                            chip_frame.stroke =
                                egui::Stroke::new(1.0, egui::Color32::from_rgb(45, 60, 85));
                            chip_frame.show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(size_str)
                                        .monospace()
                                        .size(TextSize::CAPTION)
                                        .color(egui::Color32::from_rgb(180, 195, 215)),
                                );
                            });
                        }
                        if let Ok(content) = std::fs::read_to_string(&full_path) {
                            let lines = content.lines().count();
                            let mut chip_frame = egui::Frame::new();
                            chip_frame.fill = egui::Color32::from_rgb(22, 28, 42);
                            chip_frame.corner_radius = egui::CornerRadius::same(3);
                            chip_frame.inner_margin = egui::Margin::symmetric(6, 2);
                            chip_frame.stroke =
                                egui::Stroke::new(1.0, egui::Color32::from_rgb(45, 60, 85));
                            chip_frame.show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(format!("{lines} líneas"))
                                        .monospace()
                                        .size(TextSize::CAPTION)
                                        .color(egui::Color32::from_rgb(180, 195, 215)),
                                );
                            });
                        }
                    } else if full_path.is_dir() {
                        let count = std::fs::read_dir(&full_path)
                            .map(|r| r.count())
                            .unwrap_or(0);
                        let mut chip_frame = egui::Frame::new();
                        chip_frame.fill = egui::Color32::from_rgb(22, 28, 42);
                        chip_frame.corner_radius = egui::CornerRadius::same(3);
                        chip_frame.inner_margin = egui::Margin::symmetric(6, 2);
                        chip_frame.stroke =
                            egui::Stroke::new(1.0, egui::Color32::from_rgb(45, 60, 85));
                        chip_frame.show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(format!("{count} elementos"))
                                    .monospace()
                                    .size(TextSize::CAPTION)
                                    .color(egui::Color32::from_rgb(180, 195, 215)),
                            );
                        });
                    }
                }
            });
        });

        ui.add_space(10.0);

        // --- BANNER DE RESUMEN DESTACADO ---
        let mut quote_frame = egui::Frame::new();
        quote_frame.fill = egui::Color32::from_rgb(19, 25, 38);
        quote_frame.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(40, 56, 82));
        quote_frame.corner_radius = egui::CornerRadius::same(4);
        quote_frame.inner_margin = egui::Margin::symmetric(10, 8);
        quote_frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                let (line_rect, _) =
                    ui.allocate_exact_size(egui::vec2(3.0, 16.0), egui::Sense::hover());
                ui.painter()
                    .rect_filled(line_rect, egui::CornerRadius::same(1), cyan);
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new(exp.resumen)
                        .size(TextSize::SMALL)
                        .color(egui::Color32::from_rgb(215, 230, 250)),
                );
            });
        });

        ui.add_space(12.0);

        // --- SECCIÓN 1: PROPÓSITO ---
        ui.label(
            egui::RichText::new("Propósito en Rust")
                .size(TextSize::SMALL)
                .emphasis()
                .color(egui::Color32::WHITE),
        );
        ui.add_space(3.0);
        ui.label(
            egui::RichText::new(exp.proposito)
                .size(TextSize::SMALL)
                .color(egui::Color32::from_rgb(185, 200, 225)),
        );

        ui.add_space(10.0);

        // --- SECCIÓN 2: ROL EN CARGO ---
        ui.label(
            egui::RichText::new("Rol en Cargo & rustc")
                .size(TextSize::SMALL)
                .emphasis()
                .color(egui::Color32::WHITE),
        );
        ui.add_space(3.0);
        ui.label(
            egui::RichText::new(exp.cargo_interaccion)
                .size(TextSize::SMALL)
                .color(egui::Color32::from_rgb(185, 200, 225)),
        );

        ui.add_space(10.0);

        // --- SECCIÓN 3: BUENAS PRÁCTICAS ---
        ui.label(
            egui::RichText::new("Buenas Prácticas & Convenciones")
                .size(TextSize::SMALL)
                .emphasis()
                .color(egui::Color32::WHITE),
        );
        ui.add_space(3.0);
        ui.label(
            egui::RichText::new(exp.buenas_practicas)
                .size(TextSize::SMALL)
                .color(egui::Color32::from_rgb(185, 200, 225)),
        );

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);

        // --- FOOTER: COMANDO CLAVE ---
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new("Comando relacionado:")
                    .size(TextSize::CAPTION)
                    .color(egui::Color32::from_rgb(130, 150, 175)),
            );
            ui.add_space(4.0);
            codigo_inline_chip(ui, exp.comando_relacionado);
        });
    });
}

fn mostrar_empty_state_creando(ui: &mut egui::Ui, _cyan: egui::Color32) {
    let mut frame = egui::Frame::new();
    frame.fill = egui::Color32::from_rgb(14, 18, 28);
    frame.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(36, 50, 75));
    frame.corner_radius = egui::CornerRadius::same(6);
    frame.inner_margin = egui::Margin::same(20);

    frame.show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("Esperando a que Cargo cree el proyecto...")
                    .emphasis()
                    .size(TextSize::BODY)
                    .color(egui::Color32::WHITE),
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Si acabas de ejecutar cargo new, se detectará automáticamente en cuanto finalice.")
                    .size(TextSize::SMALL)
                    .color(egui::Color32::from_rgb(160, 175, 195)),
            );
        });
    });
}

fn mostrar_empty_state_sin_proyecto(ui: &mut egui::Ui, _cyan: egui::Color32) {
    let mut frame = egui::Frame::new();
    frame.fill = egui::Color32::from_rgb(14, 18, 28);
    frame.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(36, 50, 75));
    frame.corner_radius = egui::CornerRadius::same(6);
    frame.inner_margin = egui::Margin::same(20);

    frame.show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.label(
                egui::RichText::new("Sin proyecto Cargo seleccionado")
                    .emphasis()
                    .size(TextSize::LEAD)
                    .color(egui::Color32::WHITE),
            );
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new("Crea un proyecto en la terminal integrada o selecciónalo en la barra de herramientas.")
                    .size(TextSize::SMALL)
                    .color(egui::Color32::from_rgb(160, 175, 195)),
            );
            ui.add_space(14.0);

            ui.horizontal_wrapped(|ui| {
                punto_lista(ui, egui::Color32::from_rgb(100, 200, 255));
                ui.label(egui::RichText::new("Para crear ejecutable:").size(TextSize::SMALL).color(egui::Color32::from_rgb(180, 195, 215)));
                codigo_inline_chip(ui, "cargo new mi_proyecto");
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                punto_lista(ui, egui::Color32::from_rgb(100, 200, 255));
                ui.label(egui::RichText::new("Para crear librería:").size(TextSize::SMALL).color(egui::Color32::from_rgb(180, 195, 215)));
                codigo_inline_chip(ui, "cargo new mi_libreria --lib");
            });
        });
    });
}

pub(crate) fn mostrar_project_explorer_drawer(
    ui: &mut egui::Ui,
    app: &mut AppContext,
    orange: egui::Color32,
    cyan: egui::Color32,
) {
    let project_dir = app
        .project
        .selected_project
        .as_deref()
        .map(|project| buscar_ruta_proyecto(&app.terminal.term_cwd, project));

    match project_dir.as_ref() {
        Some(dir) if dir.exists() => {
            // Si selected_file es None o no existe o está vacío, preseleccionar src/main.rs o
            // src/lib.rs o Cargo.toml
            if app
                .project
                .selected_file
                .as_deref()
                .is_none_or(|f| f.is_empty())
            {
                if dir.join("src/main.rs").exists() {
                    app.project.selected_file = Some("src/main.rs".to_string());
                } else if dir.join("src/lib.rs").exists() {
                    app.project.selected_file = Some("src/lib.rs".to_string());
                } else if dir.join("Cargo.toml").exists() {
                    app.project.selected_file = Some("Cargo.toml".to_string());
                }
            }

            // 2. CONTENEDOR DEL ÁRBOL DE ARCHIVOS
            let mut tree_frame = egui::Frame::new();
            tree_frame.fill = egui::Color32::from_rgb(12, 15, 22);
            tree_frame.stroke = egui::Stroke::new(1.0, egui::Color32::from_rgb(30, 42, 60));
            tree_frame.corner_radius = egui::CornerRadius::same(6);
            tree_frame.inner_margin = egui::Margin::symmetric(6, 6);

            tree_frame.show(ui, |ui| {
                ui.set_width(ui.available_width());

                // Árbol interactivo recursivo: muestra directamente el contenido sin fila de raíz
                // redundante
                mostrar_arbol_zed(ui, dir, dir, 0, app);
            });

            ui.add_space(14.0);

            // 3. TARJETA DE EXPLICACIÓN DETALLADA (PERSISTENTE PARA ARCHIVOS Y CARPETAS)
            if let Some(ref selected_ref) = app.project.selected_file
                && !selected_ref.is_empty()
            {
                mostrar_tarjeta_explicacion(ui, app, dir, selected_ref, orange, cyan);
            }
        }
        Some(_) => {
            mostrar_empty_state_creando(ui, cyan);
        }
        None => {
            mostrar_empty_state_sin_proyecto(ui, cyan);
        }
    }
}
