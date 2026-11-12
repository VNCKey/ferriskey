//! Sesión 1 — Rust Foundations: ecosistema, Cargo y crates.io.

mod challenges;
mod entorno;
mod extras;

use eframe::egui;

use crate::app::AppContext;
use crate::app::layout::navigation;
use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use crate::tools::crates_explorer::CratesExplorer;
use crate::ui::{SessionQuestion, mostrar_evaluacion};
use challenges::CHALLENGES;

pub const ID: SessionId = SessionId("foundations");

const TAB_ECOSYSTEM: usize = 0;
const TAB_CODE_LAB: usize = 1;
const TAB_CRATES: usize = 2;

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Rust Foundations",
    title: "Rust Foundations",
    tabs: &[("Teoría", TAB_ECOSYSTEM), ("Crates", TAB_CRATES)],
    code_lab_tab: TAB_CODE_LAB,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct Foundations {
    tab: usize,
    code_lab: CodeLab,
    quiz: [Option<usize>; 5],
    crates: CratesExplorer,
}

impl Session for Foundations {
    fn meta(&self) -> &'static SessionMeta {
        &META
    }

    fn active_tab(&self) -> usize {
        self.tab
    }

    fn select_tab(&mut self, tab: usize) {
        self.tab = tab;
    }

    fn always_dark(&self) -> bool {
        // El explorador de crates.io conserva su estilo oscuro de herramienta.
        self.in_code_lab() || self.tab == TAB_CRATES
    }

    fn show_top_nav(&mut self, ui: &mut egui::Ui, app: &mut AppContext) {
        if let Some(tab) = navigation::session_top_nav(ui, app, &META, self.tab) {
            self.tab = tab;
            // Las pestañas de esta sesión animan su entrada: se reinicia el reloj.
            app.ui.anim_trigger = ui.input(|i| i.time);
        }
    }

    fn show(&mut self, ui: &mut egui::Ui, app: &mut AppContext) {
        match self.tab {
            TAB_CODE_LAB => {
                let Self { code_lab, quiz, .. } = self;
                code_lab.show_with_quiz(ui, app, ID.0, CHALLENGES, |ui, _app, accent| {
                    mostrar_evaluacion(
                        ui,
                        quiz,
                        &preguntas(),
                        &[
                            "rustup",
                            "cargo new",
                            "Cargo.toml",
                            "cargo check",
                            "toolchain",
                        ],
                        "Comprueba si recuerdas las herramientas del ecosistema de Rust.",
                        accent,
                    );
                });
            }
            TAB_CRATES => self.crates.show(ui, app),
            _ => entorno::mostrar(ui),
        }
    }
}

fn preguntas() -> [SessionQuestion; 5] {
    [
        SessionQuestion {
            prompt: "1. ¿Qué herramienta administra los toolchains de Rust?",
            options: ["rustc", "rustup", "Cargo"],
            correct: 1,
        },
        SessionQuestion {
            prompt: "2. ¿Qué crea `cargo new mi_app` por defecto?",
            options: [
                "Solo una librería",
                "Un paquete con un crate binario",
                "Un archivo Cargo.lock vacío",
            ],
            correct: 1,
        },
        SessionQuestion {
            prompt: "3. ¿Dónde se declaran las dependencias del proyecto?",
            options: ["En src/main.rs", "En target/", "En Cargo.toml"],
            correct: 2,
        },
        SessionQuestion {
            prompt: "4. ¿Qué hace `cargo check`?",
            options: [
                "Publica el crate en crates.io",
                "Comprueba el código sin generar el ejecutable",
                "Cambia el toolchain activo",
            ],
            correct: 1,
        },
        SessionQuestion {
            prompt: "5. ¿Qué archivo puede fijar el toolchain del proyecto?",
            options: ["Cargo.lock", "build.rs", "rust-toolchain.toml"],
            correct: 2,
        },
    ]
}
