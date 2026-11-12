mod challenges;
pub mod estandar;
pub mod info;
pub mod polimorfismo;

use crate::app::AppContext;
use crate::ui::Colors;
use eframe::egui;

use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use crate::ui::{SessionQuestion, mostrar_evaluacion};
use challenges::CHALLENGES;

pub const ID: SessionId = SessionId("traits");

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Traits",
    title: "Traits y Polimorfismo",
    tabs: &[
        ("Traits Estándar & derive", 0),
        ("Polimorfismo (dyn Trait)", 1),
        ("Info & Guía de Traits", 2),
    ],
    code_lab_tab: 3,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct Traits {
    tab: usize,
    code_lab: CodeLab,
    quiz: [Option<usize>; 5],
}

impl Session for Traits {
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
                    &["trait", "Display", "derive", "dyn"],
                    "Comprueba si distingues un contrato de comportamiento de su implementación.",
                    accent,
                );
            });
            return;
        }

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let orange = Colors::accent();
                let cyan = Colors::accent_alt();
                let texto = Colors::text();
                ui.add_space(10.0);
                match self.tab {
                    0 => estandar::mostrar_tab_estandar(ui, app, orange, cyan, texto),
                    1 => polimorfismo::mostrar_tab_polimorfismo(ui, app, orange, cyan, texto),
                    _ => info::mostrar_traits_info(ui, app, orange, cyan, texto),
                }
                ui.add_space(20.0);
            });
    }
}

fn preguntas() -> [SessionQuestion; 5] {
    [
        SessionQuestion {
            prompt: "1. ¿Qué define un trait?",
            options: [
                "Un tipo nuevo con campos",
                "Un contrato de métodos que los tipos pueden implementar",
                "Un módulo privado",
            ],
            correct: 1,
        },
        SessionQuestion {
            prompt: "2. ¿Qué trait permite usar `{}` en `println!` con tu tipo?",
            options: ["Debug", "Clone", "Display"],
            correct: 2,
        },
        SessionQuestion {
            prompt: "3. ¿Qué hace `#[derive(Debug)]`?",
            options: [
                "Genera la implementación de Debug automáticamente",
                "Desactiva el Borrow Checker",
                "Convierte el struct en un trait",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "4. ¿Qué es un `Box<dyn Trait>`?",
            options: [
                "Un tipo genérico resuelto al compilar",
                "Un puntero sin dueño",
                "Un trait object con dispatch dinámico",
            ],
            correct: 2,
        },
        SessionQuestion {
            prompt: "5. ¿Qué ventaja tiene el dispatch estático (`fn f<T: Trait>`)?",
            options: [
                "Permite mezclar tipos distintos en un Vec",
                "No tiene sobrecosto en ejecución",
                "Usa una vtable",
            ],
            correct: 1,
        },
    ]
}
