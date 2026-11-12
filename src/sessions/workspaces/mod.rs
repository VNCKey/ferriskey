mod challenges;
use crate::app::AppContext;
use crate::ui::*;
use eframe::egui;

use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use challenges::CHALLENGES;

pub const ID: SessionId = SessionId("workspaces");

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Cargo y workspaces",
    title: "Cargo & Workspaces",
    tabs: &[
        ("Overview", 0),
        ("Package", 1),
        ("Features", 2),
        ("Workspaces", 3),
        ("Dependencies", 4),
    ],
    code_lab_tab: 5,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct Workspaces {
    tab: usize,
    code_lab: CodeLab,
    quiz: [Option<usize>; 5],
}

impl Session for Workspaces {
    fn meta(&self) -> &'static SessionMeta {
        &META
    }

    fn active_tab(&self) -> usize {
        self.tab
    }

    fn select_tab(&mut self, tab: usize) {
        self.tab = tab;
    }

    fn show(&mut self, ui: &mut egui::Ui, app: &mut AppContext) {
        if self.in_code_lab() {
            self.code_lab.show_with_quiz(ui, app, ID.0, CHALLENGES, |ui, _app, orange| {
mostrar_evaluacion(
                    ui,
                    &mut self.quiz,
                    &preguntas_cargo_workspaces(),
                    &["Package", "Features", "Workspace", "path"],
                    "Comprueba si puedes elegir la estructura de Cargo adecuada para un proyecto pequeño o multipaquete.",
                    orange,
                );
});
            return;
        }

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(10.0);
                match self.tab {
                    0 => mostrar_overview(ui),
                    1 => mostrar_package_structure(ui, app),
                    2 => mostrar_features(ui, app),
                    3 => mostrar_workspaces(ui, app),
                    4 => mostrar_local_dependencies(ui, app),
                    _ => mostrar_overview(ui),
                }
                ui.add_space(20.0);
            });
    }
}

fn mostrar_overview(ui: &mut egui::Ui) {
    session_title(ui, "Cargo & Workspaces");
    session_intro(
        ui,
        "Esta sesión explica cómo Cargo organiza paquetes, binarios, librerías y proyectos formados por varios crates.",
    );
    codelab_notice(ui);

    section_heading(ui, "Recorrido de la sesión");
    texto_con_chips_inline(
        ui,
        "Primero ubicaremos `src/lib.rs`, `src/main.rs` y `src/bin/`. Después veremos cómo activar código opcional con `Features`, agrupar paquetes con `Workspace` y conectar crates propios mediante `path`.",
        Colors::text(),
        Colors::accent_alt(),
    );

    ui.add_space(18.0);
    section_heading(ui, "Pilares conceptuales");
    crate::ui::columns(ui, 2, |columns| {
        card_overview(
            &mut columns[0],
            "Package",
            "La unidad que Cargo compila y describe mediante un `Cargo.toml`.",
        );
        columns[0].add_space(8.0);
        card_overview(
            &mut columns[0],
            "Binary y Library",
            "Un binario inicia la aplicación; una librería concentra código reutilizable.",
        );

        card_overview(
            &mut columns[1],
            "Features",
            "Interruptores de compilación para incluir solo la funcionalidad necesaria.",
        );
        columns[1].add_space(8.0);
        card_overview(
            &mut columns[1],
            "Workspace",
            "Una raíz común para varios paquetes que evolucionan juntos.",
        );
    });

    ui.add_space(18.0);
    section_heading(ui, "Idea central");
    texto_con_chips_inline(
        ui,
        "Una buena estructura de Cargo separa responsabilidades y hace explícito qué código es reutilizable, qué programa se ejecuta y qué funcionalidad se compila.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_package_structure(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Package Structure");
    session_intro(
        ui,
        "Cargo utiliza convenciones de archivos para encontrar la librería, el binario principal y los binarios adicionales.",
    );
    section_heading(ui, "Una estructura mixta");
    texto_con_chips_inline(
        ui,
        "`src/lib.rs` contiene el núcleo reutilizable. `src/main.rs` es el binario principal y cada archivo de `src/bin/` puede convertirse en otro ejecutable.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "mi_proyecto/
├── Cargo.toml
└── src/
    ├── lib.rs
    ├── main.rs
    └── bin/
        └── cli.rs",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "text",
    );
    ui.add_space(16.0);
    section_heading(ui, "Comandos relacionados");
    texto_con_chips_inline(
        ui,
        "Usa `cargo run` para el binario principal y `cargo run --bin cli` para un binario adicional.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_features(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Cargo Features");
    session_intro(
        ui,
        "Una Feature permite activar una parte opcional del proyecto sin obligar a todos los usuarios a compilarla.",
    );
    section_heading(ui, "Configurar y consultar");
    texto_con_chips_inline(
        ui,
        "La tabla `[features]` vive en `Cargo.toml`. En el código, `#[cfg(feature = \"json\")]` incluye un elemento solo cuando esa Feature está activa.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "[features]
default = []
json = []

#[cfg(feature = \"json\")]
fn habilitar_json() {
    // Funcionalidad opcional
}",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "toml",
    );
    ui.add_space(16.0);
    section_heading(ui, "Activar una Feature");
    texto_con_chips_inline(
        ui,
        "Puedes compilar con `cargo build --features json`. La Feature no cambia el lenguaje: decide qué partes entran en esa compilación.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_workspaces(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Workspaces");
    session_intro(
        ui,
        "Un Workspace reúne varios paquetes relacionados bajo una única raíz de Cargo.",
    );
    section_heading(ui, "La raíz del proyecto");
    texto_con_chips_inline(
        ui,
        "El `Cargo.toml` raíz declara los `members`. Los paquetes mantienen su propio `Cargo.toml`, pero comparten la organización del Workspace.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "[workspace]
resolver = \"2\"
members = [
    \"crates/dominio\",
    \"crates/api\",
    \"crates/cli\",
]",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "toml",
    );
    ui.add_space(16.0);
    section_heading(ui, "Qué se comparte");
    texto_con_chips_inline(
        ui,
        "Los miembros comparten `target/` y normalmente `Cargo.lock`, lo que evita repetir compilaciones y versiones dentro del mismo proyecto.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_local_dependencies(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Local Dependencies");
    session_intro(
        ui,
        "Los paquetes de un Workspace pueden depender de otros paquetes propios mediante una ruta local.",
    );
    section_heading(ui, "Conectar el código");
    texto_con_chips_inline(
        ui,
        "Una dependencia con `path` apunta a la carpeta del crate vecino. La aplicación importa la API pública que el crate de dominio expone.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "[package]
name = \"api\"

[dependencies]
dominio = { path = \"../dominio\" }",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "toml",
    );
    ui.add_space(16.0);
    section_heading(ui, "Regla práctica");
    texto_con_chips_inline(
        ui,
        "El crate consumidor debe depender de la API, no de los archivos internos del otro paquete. Esa frontera mantiene el diseño claro.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn preguntas_cargo_workspaces() -> [SessionQuestion; 5] {
    [
        SessionQuestion {
            prompt: "1. ¿Qué archivo suele contener el núcleo reutilizable?",
            options: ["src/lib.rs", "Cargo.lock", "target/"],
            correct: 0,
        },
        SessionQuestion {
            prompt: "2. ¿Qué permite una Feature?",
            options: [
                "Activar código opcional",
                "Eliminar Cargo.toml",
                "Cambiar el sistema operativo",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "3. ¿Qué declara el Cargo.toml raíz de un Workspace?",
            options: [
                "Sus members",
                "Los píxeles de la interfaz",
                "La memoria del Stack",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "4. ¿Qué indica una dependencia path?",
            options: [
                "La ruta a otro crate local",
                "Una URL obligatoria",
                "Un nombre de función",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "5. ¿Qué comando activa una Feature llamada json?",
            options: [
                "cargo build --features json",
                "cargo json",
                "cargo run --feature",
            ],
            correct: 0,
        },
    ]
}
