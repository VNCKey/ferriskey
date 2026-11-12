mod challenges;
pub mod overview;
pub mod strings;

use crate::app::AppContext;
use eframe::egui;

use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use crate::ui::{SessionQuestion, mostrar_evaluacion};
use challenges::CHALLENGES;

pub const ID: SessionId = SessionId("memory");

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Memoria y ownership",
    title: "Memory & Ownership",
    tabs: &[("Overview", 0), ("String vs &str", 1)],
    code_lab_tab: 2,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct Memory {
    tab: usize,
    code_lab: CodeLab,
    quiz: [Option<usize>; 5],
}

impl Session for Memory {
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
            let Self { code_lab, quiz, .. } = self;
            code_lab.show_with_quiz(ui, app, ID.0, CHALLENGES, |ui, _app, accent| {
                mostrar_evaluacion(
                    ui,
                    quiz,
                    &preguntas(),
                    &["Stack", "Heap", "Move", "Borrowing"],
                    "Comprueba si distingues dónde viven los valores y quién es dueño de cada uno.",
                    accent,
                );
            });
            return;
        }

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(10.0);
                match self.tab {
                    0 => overview::mostrar(ui),
                    1 => strings::mostrar_teoria_string_y_str(ui, app),
                    _ => overview::mostrar(ui),
                }
                ui.add_space(20.0);
            });
    }
}

fn preguntas() -> [SessionQuestion; 5] {
    [
        SessionQuestion {
            prompt: "1. ¿Dónde guarda Rust los valores simples de tamaño conocido?",
            options: ["En el Heap", "En el Stack", "En un archivo temporal"],
            correct: 1,
        },
        SessionQuestion {
            prompt: "2. Con `let y = x;` y `x: i32`, ¿qué ocurre con `x`?",
            options: [
                "Deja de estar disponible",
                "Se copia y sigue disponible",
                "El programa no compila",
            ],
            correct: 1,
        },
        SessionQuestion {
            prompt: "3. Tras `let movido = texto;` con un `String`, ¿qué pasa?",
            options: [
                "`texto` sigue disponible",
                "`texto` ya no se puede usar",
                "Se copia el contenido al Stack",
            ],
            correct: 1,
        },
        SessionQuestion {
            prompt: "4. ¿Cuántas referencias mutables a la vez permite Rust sobre un valor?",
            options: ["Todas las que quieras", "Ninguna", "Una"],
            correct: 2,
        },
        SessionQuestion {
            prompt: "5. ¿Qué es un `&str`?",
            options: [
                "Un buffer dinámico en el Heap",
                "Una vista prestada de texto",
                "Un número entero",
            ],
            correct: 1,
        },
    ]
}
