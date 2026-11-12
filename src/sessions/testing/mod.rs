mod challenges;
use crate::app::AppContext;
use crate::ui::*;
use eframe::egui;

use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use challenges::CHALLENGES;

pub const ID: SessionId = SessionId("testing");

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Testing",
    title: "Testing",
    tabs: &[
        ("Overview", 0),
        ("Unit Tests", 1),
        ("Integration", 2),
        ("Doc-Tests", 3),
        ("Commands", 4),
    ],
    code_lab_tab: 5,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct Testing {
    tab: usize,
    code_lab: CodeLab,
    quiz: [Option<usize>; 5],
}

impl Session for Testing {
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
                    &preguntas_testing(),
                    &["Unit Tests", "Assertions", "Integration", "Doc-Tests"],
                    "Comprueba si puedes elegir el tipo de test y el comando adecuado para cada situación.",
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
                    1 => mostrar_unit_tests(ui, app),
                    2 => mostrar_integration_tests(ui, app),
                    3 => mostrar_doc_tests(ui, app),
                    4 => mostrar_test_commands(ui, app),
                    _ => mostrar_overview(ui),
                }
                ui.add_space(20.0);
            });
    }
}

fn mostrar_overview(ui: &mut egui::Ui) {
    session_title(ui, "Testing");
    session_intro(
        ui,
        "Esta sesión enseña a comprobar el comportamiento de tu código con las herramientas de pruebas que Cargo integra en Rust.",
    );
    codelab_notice(ui);

    section_heading(ui, "Recorrido de la sesión");
    texto_con_chips_inline(
        ui,
        "Primero escribiremos `Unit Tests` para una función pequeña. Después conoceremos las `Assertions`, separaremos los `Integration Tests` y convertiremos ejemplos de documentación en `Doc-Tests`. Al final practicaremos los comandos de Cargo.",
        Colors::text(),
        Colors::accent_alt(),
    );

    ui.add_space(18.0);
    section_heading(ui, "Pilares conceptuales");
    crate::ui::columns(ui, 2, |columns| {
        card_overview(
            &mut columns[0],
            "Unit Tests",
            "Comprueban una unidad pequeña junto al código que la implementa.",
        );
        columns[0].add_space(8.0);
        card_overview(
            &mut columns[0],
            "Assertions",
            "Expresan el resultado que el test espera encontrar.",
        );

        card_overview(
            &mut columns[1],
            "Integration Tests",
            "Prueban la API pública desde la perspectiva de un usuario externo.",
        );
        columns[1].add_space(8.0);
        card_overview(
            &mut columns[1],
            "Doc-Tests",
            "Mantienen los ejemplos de documentación compilables y verificables.",
        );
    });

    ui.add_space(18.0);
    section_heading(ui, "Idea central");
    texto_con_chips_inline(
        ui,
        "Un test no reemplaza el diseño: hace visible el comportamiento esperado y avisa cuando una modificación rompe ese contrato.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_unit_tests(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Unit Tests");
    session_intro(
        ui,
        "Un Unit Test comprueba una parte pequeña del código en el mismo módulo donde vive.",
    );
    section_heading(ui, "Estructura mínima");
    texto_con_chips_inline(
        ui,
        "`#[cfg(test)]` incluye el módulo solo durante las pruebas y `#[test]` marca la función que Cargo debe ejecutar.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "pub fn sumar(a: i32, b: i32) -> i32 {
    a + b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suma_dos_valores() {
        assert_eq!(sumar(2, 3), 5);
    }
}",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
    ui.add_space(16.0);
    section_heading(ui, "Regla práctica");
    texto_con_chips_inline(
        ui,
        "Un test debe tener un propósito claro: preparar datos, ejecutar una operación y comprobar un resultado.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_integration_tests(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Integration Tests");
    session_intro(
        ui,
        "Los Integration Tests prueban cómo se utiliza tu crate desde fuera de su implementación interna.",
    );
    section_heading(ui, "La carpeta `tests/`");
    texto_con_chips_inline(
        ui,
        "Cada archivo `.rs` dentro de `tests/` funciona como un consumidor separado. Esa separación ayuda a comprobar que tu API pública sea realmente utilizable.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "// tests/suma.rs
use mi_crate::sumar;


#[test]
fn prueba_la_api_publica() {
    assert_eq!(sumar(10, 20), 30);
}",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
    ui.add_space(16.0);
    section_heading(ui, "Qué no prueba");
    texto_con_chips_inline(
        ui,
        "El test no debe depender de campos o funciones privadas: desde `tests/` solo existe el contrato que tu crate expone con `pub`.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_doc_tests(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Doc-Tests");
    session_intro(
        ui,
        "Un ejemplo de documentación puede ser también una prueba automática.",
    );
    section_heading(ui, "Documentación ejecutable");
    texto_con_chips_inline(
        ui,
        "El bloque de código dentro de `///` se compila durante `cargo test`. Así un ejemplo que deja de funcionar no permanece oculto en la documentación.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "/// Suma dos valores.
///
/// ```
/// assert_eq!(mi_crate::sumar(2, 2), 4);
/// ```
pub fn sumar(a: i32, b: i32) -> i32 {
    a + b
}",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
}

fn mostrar_test_commands(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Test Commands");
    session_intro(
        ui,
        "Cargo permite elegir qué pruebas ejecutar y qué información mostrar durante el proceso.",
    );
    section_heading(ui, "Comandos frecuentes");
    texto_con_chips_inline(
        ui,
        "Empieza con `cargo test`. Después añade un filtro o pasa argumentos al arnés con `--` cuando necesites inspeccionar un caso concreto.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "cargo test
cargo test nombre_del_test
cargo test -- --nocapture
cargo test -- --ignored",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "sh",
    );
}

fn preguntas_testing() -> [SessionQuestion; 5] {
    [
        SessionQuestion {
            prompt: "1. ¿Qué atributo marca una función de prueba?",
            options: ["#[test]", "#[run]", "#[check]"],
            correct: 0,
        },
        SessionQuestion {
            prompt: "2. ¿Qué comprueba assert_eq!?",
            options: [
                "Que dos valores sean iguales",
                "Que un hilo termine",
                "Que un archivo exista siempre",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "3. ¿Dónde viven los Integration Tests?",
            options: ["En la carpeta tests/", "En target/", "En Cargo.lock"],
            correct: 0,
        },
        SessionQuestion {
            prompt: "4. ¿Qué hace cargo test con un Doc-Test?",
            options: [
                "Compila y comprueba el ejemplo",
                "Lo convierte en una dependencia",
                "Lo elimina del comentario",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "5. ¿Qué permite --nocapture?",
            options: [
                "Ver la salida de println! del test",
                "Desactivar todas las pruebas",
                "Crear una crate nueva",
            ],
            correct: 0,
        },
    ]
}
