mod challenges;
use crate::app::AppContext;
use crate::ui::*;
use eframe::egui;

use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use challenges::CHALLENGES;

pub const ID: SessionId = SessionId("smart_pointers");

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Smart pointers",
    title: "Smart Pointers",
    tabs: &[
        ("Overview", 0),
        ("Box<T>", 1),
        ("Rc / Arc", 2),
        ("RefCell<T>", 3),
        ("Deref & Drop", 4),
    ],
    code_lab_tab: 5,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct SmartPointers {
    tab: usize,
    code_lab: CodeLab,
    quiz: [Option<usize>; 5],
}

impl Session for SmartPointers {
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
                    &preguntas_smart_pointers(),
                    &["Box<T>", "Rc<T>", "Arc<T>", "RefCell<T>"],
                    "Comprueba si puedes distinguir almacenamiento, propiedad compartida y mutabilidad interior.",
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
                    1 => mostrar_box(ui, app),
                    2 => mostrar_rc_arc(ui, app),
                    3 => mostrar_refcell(ui, app),
                    4 => mostrar_deref_drop(ui, app),
                    _ => mostrar_overview(ui),
                }
                ui.add_space(20.0);
            });
    }
}

fn mostrar_overview(ui: &mut egui::Ui) {
    session_title(ui, "Smart Pointers");
    session_intro(
        ui,
        "Esta sesión presenta tipos que envuelven un valor y añaden una forma concreta de almacenarlo, compartirlo o modificarlo.",
    );
    codelab_notice(ui);

    section_heading(ui, "Recorrido de la sesión");
    texto_con_chips_inline(
        ui,
        "Primero ubicaremos datos en el Heap con `Box<T>`. Después veremos Ownership compartido con `Rc<T>` y `Arc<T>`, mutabilidad interior con `RefCell<T>` y el comportamiento de `Deref` y `Drop`.",
        Colors::text(),
        Colors::accent_alt(),
    );

    ui.add_space(18.0);
    section_heading(ui, "Pilares conceptuales");
    crate::ui::columns(ui, 2, |columns| {
        card_overview(
            &mut columns[0],
            "Box<T>",
            "Un propietario que guarda el valor en el Heap y conserva un puntero de tamaño conocido.",
        );
        columns[0].add_space(8.0);
        card_overview(
            &mut columns[0],
            "Rc<T> y Arc<T>",
            "Conteo de propietarios para compartir lectura en uno o varios hilos.",
        );

        card_overview(
            &mut columns[1],
            "RefCell<T>",
            "Traslada la comprobación del Borrowing al Runtime y permite Interior Mutability.",
        );
        columns[1].add_space(8.0);
        card_overview(
            &mut columns[1],
            "Deref y Drop",
            "Acceso transparente al valor interior y limpieza automática al terminar el Scope.",
        );
    });

    ui.add_space(18.0);
    section_heading(ui, "Idea central");
    texto_con_chips_inline(
        ui,
        "Un Smart Pointer no elimina Ownership: lo organiza de otra forma. Cada tipo expresa si existe un propietario, varios propietarios o un permiso especial de modificación.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_box(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Box<T>");
    session_intro(
        ui,
        "`Box<T>` coloca el valor en el Heap y conserva un puntero propio en el Stack.",
    );
    section_heading(ui, "Crear y acceder");
    texto_con_chips_inline(
        ui,
        "El `Box` sigue teniendo un único propietario. El operador `*` permite acceder al valor que guarda la caja.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "let numero = Box::new(42);
let valor = *numero;",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
    ui.add_space(16.0);
    section_heading(ui, "Tipos recursivos");
    texto_con_chips_inline(
        ui,
        "Un tipo recursivo necesita una indirección para tener un tamaño conocido. `Box<Lista>` crea ese límite entre un nodo y el siguiente.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_rc_arc(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Rc<T> y Arc<T>");
    session_intro(
        ui,
        "Estos tipos permiten compartir Ownership mediante un contador de referencias.",
    );
    section_heading(ui, "Elegir el contador");
    texto_con_chips_inline(
        ui,
        "Usa `Rc<T>` cuando todo ocurre en un solo hilo. Usa `Arc<T>` cuando el valor debe cruzar límites de hilos de forma segura.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "use std::rc::Rc;

let dato = Rc::new(String::from(\"Rust\"));
let copia_a = Rc::clone(&dato);
let copia_b = Rc::clone(&dato);
let total = Rc::strong_count(&dato);",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
}

fn mostrar_refcell(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "RefCell<T>");
    session_intro(
        ui,
        "`RefCell<T>` permite modificar el valor interior cuando el diseño necesita Interior Mutability.",
    );
    section_heading(ui, "Préstamos en Runtime");
    texto_con_chips_inline(
        ui,
        "`borrow_mut()` obtiene un préstamo mutable y `borrow()` obtiene uno inmutable. El préstamo debe terminar antes de solicitar otro incompatible.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "use std::cell::RefCell;

let contador = RefCell::new(10);
{
    let mut valor = contador.borrow_mut();
    *valor += 5;
}
let resultado = *contador.borrow();",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
    ui.add_space(16.0);
    section_heading(ui, "Advertencia");
    texto_con_chips_inline(
        ui,
        "Si dos préstamos incompatibles están activos al mismo tiempo, `RefCell<T>` provoca un `panic!` en Runtime. La flexibilidad tiene un coste de comprobación.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_deref_drop(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Deref y Drop");
    session_intro(
        ui,
        "Dos Traits de la biblioteca estándar explican cómo un Smart Pointer se comporta y cómo libera sus recursos.",
    );
    section_heading(ui, "Acceso y limpieza");
    texto_con_chips_inline(
        ui,
        "`Deref` permite acceder al contenido como una referencia. `Drop` se ejecuta cuando el propietario sale de su `Scope`; en la mayoría de los casos Rust realiza esa limpieza automáticamente.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "let dato = Box::new(String::from(\"Rust\"));
let referencia: &String = &dato;
let texto: &str = referencia;

// dato se libera al terminar su Scope",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
}

fn preguntas_smart_pointers() -> [SessionQuestion; 5] {
    [
        SessionQuestion {
            prompt: "1. ¿Dónde guarda Box<T> el valor real?",
            options: ["En el Heap", "Siempre en un registro", "En Cargo.lock"],
            correct: 0,
        },
        SessionQuestion {
            prompt: "2. ¿Cuándo conviene Rc<T>?",
            options: [
                "Para compartir en un solo hilo",
                "Para acceder desde cualquier hilo",
                "Para reemplazar todos los Strings",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "3. ¿Qué añade Arc<T>?",
            options: [
                "Conteo atómico entre hilos",
                "Mutabilidad sin reglas",
                "Un compilador nuevo",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "4. ¿Cuándo comprueba RefCell<T> sus préstamos?",
            options: ["En Runtime", "Solo al escribir Cargo.toml", "Nunca"],
            correct: 0,
        },
        SessionQuestion {
            prompt: "5. ¿Qué ocurre al terminar el Scope del propietario?",
            options: [
                "El recurso puede liberarse automáticamente",
                "El valor se vuelve global",
                "Se desactiva el Ownership",
            ],
            correct: 0,
        },
    ]
}
