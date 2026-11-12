mod challenges;
use crate::app::AppContext;
use crate::ui::*;
use eframe::egui;

use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use challenges::CHALLENGES;

pub const ID: SessionId = SessionId("lifetimes");

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Lifetimes",
    title: "Lifetimes",
    tabs: &[
        ("Overview", 0),
        ("Dangling Refs", 1),
        ("Functions 'a", 2),
        ("Structs & 'static", 3),
        ("Lifetimes", 4),
    ],
    code_lab_tab: 5,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct Lifetimes {
    tab: usize,
    code_lab: CodeLab,
    quiz: [Option<usize>; 5],
}

impl Session for Lifetimes {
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
                    &preguntas_lifetimes(),
                    &["Lifetime", "'a", "Reference", "'static"],
                    "Comprueba si puedes reconocer la relación entre una Reference y el dato que presta.",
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
                    1 => mostrar_dangling_references(ui, app),
                    2 => mostrar_funciones_lifetimes(ui, app),
                    3 => mostrar_structs_lifetimes(ui, app),
                    4 => mostrar_static(ui, app),
                    _ => mostrar_overview(ui),
                }
                ui.add_space(20.0);
            });
    }
}

fn mostrar_overview(ui: &mut egui::Ui) {
    session_title(ui, "Lifetimes");
    session_intro(
        ui,
        "Esta sesión explica cómo Rust comprueba que una Reference siga siendo válida mientras se utiliza, sin cambiar la duración real del dato.",
    );
    codelab_notice(ui);

    section_heading(ui, "Recorrido de la sesión");
    texto_con_chips_inline(
        ui,
        "Primero veremos qué es una referencia inválida. Después relacionaremos referencias con `'a` en Functions, reconoceremos las reglas de Lifetime Elision y guardaremos referencias dentro de Structs. Finalmente conoceremos `'static`.",
        Colors::text(),
        Colors::accent_alt(),
    );

    ui.add_space(18.0);
    section_heading(ui, "Pilares conceptuales");
    crate::ui::columns(ui, 2, |columns| {
        card_overview(
            &mut columns[0],
            "Reference válida",
            "Una referencia solo puede utilizarse mientras el dato original sigue vivo.",
        );
        columns[0].add_space(8.0);
        card_overview(
            &mut columns[0],
            "'a",
            "Una anotación que describe la relación entre el préstamo y los datos que referencia.",
        );

        card_overview(
            &mut columns[1],
            "Lifetime Elision",
            "Reglas automáticas que permiten omitir anotaciones en funciones sencillas.",
        );
        columns[1].add_space(8.0);
        card_overview(
            &mut columns[1],
            "'static",
            "Una referencia válida durante toda la ejecución del programa.",
        );
    });

    ui.add_space(18.0);
    section_heading(ui, "Idea central");
    texto_con_chips_inline(
        ui,
        "Un Lifetime no hace que un valor viva más tiempo: le permite al compilador describir y comprobar cuánto tiempo puede utilizarse una Reference.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_dangling_references(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Dangling References");
    session_intro(
        ui,
        "Rust rechaza una referencia cuando el dato original termina antes que el préstamo.",
    );
    section_heading(ui, "El dato debe seguir vivo");
    texto_con_chips_inline(
        ui,
        "El `Scope` interno termina al cerrar el bloque. En ese momento `dato` deja de existir y una referencia externa ya no sería segura.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "let referencia;
{
    let dato = 5;
    referencia = &dato;
}

// referencia ya no es válida aquí",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
    ui.add_space(16.0);
    section_heading(ui, "Regla práctica");
    texto_con_chips_inline(
        ui,
        "La referencia no puede sobrevivir al valor que presta. El Borrow Checker detecta el problema antes de ejecutar el programa.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_funciones_lifetimes(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Lifetimes en Functions");
    session_intro(
        ui,
        "Una anotación de Lifetime conecta las referencias de entrada con la referencia que retorna una función.",
    );
    section_heading(ui, "Relacionar entradas y salida");
    texto_con_chips_inline(
        ui,
        "En `mas_largo`, `'a` indica que el resultado será una vista de uno de los textos recibidos y no puede utilizarse después de que esos datos dejen de ser válidos.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "fn mas_largo<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
    ui.add_space(16.0);
    section_heading(ui, "Lifetime Elision");
    texto_con_chips_inline(
        ui,
        "Cuando solo existe una Reference de entrada, Rust puede escribir la relación automáticamente: `fn primera_palabra(texto: &str) -> &str`.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_structs_lifetimes(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Lifetimes en Structs");
    session_intro(
        ui,
        "Una `Struct` con referencias debe declarar cómo se relaciona su contenido prestado con el dato original.",
    );
    section_heading(ui, "Guardar un préstamo");
    texto_con_chips_inline(
        ui,
        "`Extracto<'a>` no es dueño del texto: conserva una Reference. Por eso la instancia no puede vivir más que el texto original.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "struct Extracto<'a> {
    texto: &'a str,
}

impl<'a> Extracto<'a> {
    fn obtener(&self) -> &str {
        self.texto
    }
}",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
}

fn mostrar_static(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Lifetime 'static");
    session_intro(
        ui,
        "`'static` describe una referencia cuyos datos son válidos durante toda la ejecución del programa.",
    );
    section_heading(ui, "Literales y datos globales");
    texto_con_chips_inline(
        ui,
        "Un literal como `\"Rust\"` está disponible durante toda la ejecución porque forma parte del binario. `'static` no debe confundirse con una solución para cualquier referencia local.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "let mensaje: &'static str = \"Rust\";
let otro: &str = mensaje;",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
}

fn preguntas_lifetimes() -> [SessionQuestion; 5] {
    [
        SessionQuestion {
            prompt: "1. ¿Qué evita un Lifetime?",
            options: [
                "Una referencia inválida",
                "Un número decimal",
                "Un archivo grande",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "2. ¿Qué describe `'a`?",
            options: [
                "Una relación entre referencias y datos",
                "Una variable mutable",
                "Un hilo",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "3. ¿Qué hace Lifetime Elision?",
            options: [
                "Permite omitir anotaciones en casos comunes",
                "Copia todos los datos",
                "Elimina el Borrow Checker",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "4. ¿Qué necesita una Struct que guarda una referencia?",
            options: [
                "Un parámetro de Lifetime",
                "Un Garbage Collector",
                "Una macro de impresión",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "5. ¿Qué significa `'static`?",
            options: [
                "Válido durante toda la ejecución",
                "Siempre mutable",
                "Guardado necesariamente en el Heap",
            ],
            correct: 0,
        },
    ]
}
