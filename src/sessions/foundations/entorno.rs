//! Teoría de la sesión 1: qué es Rust, cómo se convierte el código en un
//! programa y qué herramientas se usan cada día.

use eframe::egui;

use crate::ui::reading::{
    Pillar, Step, Tool, column, fact_list, key_idea, page_header, paragraph, paragraph_muted,
    pillars, rule, section_title, step_line, tool_group, with_aside,
};

const PILARES: [Pillar; 3] = [
    Pillar {
        title: "Memoria segura",
        text: "Sin punteros colgantes ni dobles liberaciones, y sin recolector de basura.",
    },
    Pillar {
        title: "Rendimiento nativo",
        text: "Compila a código máquina: no hay intérprete ni máquina virtual.",
    },
    Pillar {
        title: "Concurrencia sin miedo",
        text: "El compilador impide las carreras de datos entre hilos.",
    },
];

const PASOS: [Step; 4] = [
    Step {
        name: "src/main.rs",
        role: "tú",
        text: "Escribes el código fuente: texto que una persona puede leer.",
        badges: &[],
    },
    Step {
        name: "rustc",
        role: "compilador",
        text: "Revisa tipos, préstamos y lifetimes. Si algo falla, se detiene aquí y te muestra el error.",
        badges: &[],
    },
    Step {
        name: "LLVM",
        role: "generador de código",
        text: "Optimiza y traduce a instrucciones para tu procesador.",
        badges: &[],
    },
    Step {
        name: "target/debug/hola",
        role: "ejecutable",
        text: "Un archivo que tu sistema ejecuta directamente, sin necesitar Rust instalado.",
        badges: &["Linux · ELF", "Windows · PE (.exe)", "macOS · Mach-O"],
    },
];

const INSTALAR: [Tool; 1] = [Tool {
    name: "rustup",
    purpose: "Instala y actualiza Rust, y elige qué versión usar.",
    command: "rustup update",
}];

const CONSTRUIR: [Tool; 3] = [
    Tool {
        name: "cargo",
        purpose: "Crea proyectos, compila, ejecuta y descarga dependencias.",
        command: "cargo run",
    },
    Tool {
        name: "rustc",
        purpose: "El compilador; Cargo lo llama por ti.",
        command: "rustc --version",
    },
    Tool {
        name: "crates.io",
        purpose: "El registro público de librerías (crates).",
        command: "cargo add rand",
    },
];

const MEJORAR: [Tool; 4] = [
    Tool {
        name: "rustfmt",
        purpose: "Formatea el código con el estilo oficial.",
        command: "cargo fmt",
    },
    Tool {
        name: "clippy",
        purpose: "Cientos de reglas que sugieren código más idiomático.",
        command: "cargo clippy",
    },
    Tool {
        name: "rust-analyzer",
        purpose: "Autocompletado y errores en tu editor (VS Code, Zed, Neovim…).",
        command: "extensión",
    },
    Tool {
        name: "rustdoc",
        purpose: "Genera documentación a partir de los comentarios `///`.",
        command: "cargo doc --open",
    },
];

pub fn mostrar(ui: &mut egui::Ui) {
    egui::ScrollArea::vertical()
        .id_salt("foundations_theory_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            column(ui, |ui| {
                page_header(
                    ui,
                    "Sesión 01 · Fundamentos",
                    "El ecosistema de Rust",
                    "Antes de escribir código, conoce qué es Rust, cómo convierte tu código en un programa y qué herramientas vas a usar cada día.",
                    &["≈ 10 min de lectura", "6 retos en el Code Lab", "Nivel inicial"],
                );

                que_es_rust(ui);
                rule(ui, 48.0);
                del_codigo_al_ejecutable(ui);
                rule(ui, 48.0);
                herramientas(ui);

                ui.add_space(48.0);
                key_idea(
                    ui,
                    "En Rust, el compilador es tu primer revisor: si compila, ya descartaste muchos errores de memoria.",
                    "Cargo es la puerta para todo lo demás.",
                );
                ui.add_space(40.0);
            });
        });
}

fn que_es_rust(ui: &mut egui::Ui) {
    with_aside(
        ui,
        |ui| {
            section_title(ui, "¿Qué es Rust?");
            paragraph(
                ui,
                "Rust es un lenguaje de sistemas: produce programas tan rápidos como los de C o C++, pero el compilador revisa cómo usas la memoria antes de ejecutar. Muchos errores que en otros lenguajes aparecen en producción, en Rust ni siquiera compilan.",
            );
            paragraph_muted(
                ui,
                "Graydon Hoare lo empezó en 2006 como proyecto personal. Según cuenta, el nombre viene de los hongos de la roya (en inglés, rust), organismos muy resistentes.",
            );
        },
        |ui| {
            fact_list(
                ui,
                &[
                    ("Creado", "2006 · Graydon Hoare"),
                    ("Versión 1.0", "Mayo de 2015"),
                    ("Lo mantiene", "Rust Foundation y la comunidad"),
                    ("Recolector de basura", "No tiene"),
                ],
            );
        },
    );
    ui.add_space(20.0);
    pillars(ui, &PILARES);
}

fn del_codigo_al_ejecutable(ui: &mut egui::Ui) {
    section_title(ui, "De tu código al ejecutable");
    paragraph(
        ui,
        "Cuando escribes `cargo build`, Cargo llama al compilador `rustc`, que revisa tu código y se lo pasa a LLVM para generar código máquina. El resultado es un archivo que tu sistema ejecuta directamente.",
    );
    ui.add_space(8.0);
    step_line(ui, &PASOS);
    ui.add_space(14.0);
    paragraph_muted(
        ui,
        "Hasta tener el ejecutable todo es compile time; cuando lo abres empieza el run time.",
    );
}

fn herramientas(ui: &mut egui::Ui) {
    section_title(ui, "Tu caja de herramientas");
    paragraph(
        ui,
        "Casi todas se instalan con rustup. No necesitas memorizarlas: las irás usando en los retos.",
    );
    tool_group(ui, "Instalar", &INSTALAR);
    tool_group(ui, "Construir", &CONSTRUIR);
    tool_group(ui, "Escribir mejor código", &MEJORAR);
}
