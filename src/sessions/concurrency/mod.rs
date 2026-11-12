mod challenges;
use crate::app::AppContext;
use crate::ui::*;
use eframe::egui;

use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use challenges::CHALLENGES;

pub const ID: SessionId = SessionId("concurrency");

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Concurrencia",
    title: "Concurrency",
    tabs: &[
        ("Overview", 0),
        ("Threads", 1),
        ("Message Passing", 2),
        ("Shared State", 3),
        ("Send & Sync", 4),
    ],
    code_lab_tab: 5,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct Concurrency {
    tab: usize,
    code_lab: CodeLab,
    quiz: [Option<usize>; 5],
}

impl Session for Concurrency {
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
                    &preguntas_concurrencia(),
                    &["Threads", "mpsc", "Arc", "Mutex", "Send", "Sync"],
                    "Comprueba si puedes distinguir ejecución paralela, comunicación y estado compartido.",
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
                    1 => mostrar_threads(ui, app),
                    2 => mostrar_channels(ui, app),
                    3 => mostrar_shared_state(ui, app),
                    4 => mostrar_send_sync(ui, app),
                    _ => mostrar_overview(ui),
                }
                ui.add_space(20.0);
            });
    }
}

fn mostrar_overview(ui: &mut egui::Ui) {
    session_title(ui, "Concurrency");
    session_intro(
        ui,
        "Esta sesión explica cómo ejecutar trabajo concurrente y cómo Rust protege los datos compartidos entre hilos.",
    );
    codelab_notice(ui);

    section_heading(ui, "Recorrido de la sesión");
    texto_con_chips_inline(
        ui,
        "Primero crearemos `Threads` y esperaremos su resultado. Después enviaremos mensajes mediante canales, compartiremos estado con `Arc<Mutex<T>>` y cerraremos con `Send`, `Sync` y las reglas para evitar Data Races.",
        Colors::text(),
        Colors::accent_alt(),
    );

    ui.add_space(18.0);
    section_heading(ui, "Pilares conceptuales");
    crate::ui::columns(ui, 2, |columns| {
        card_overview(
            &mut columns[0],
            "Threads",
            "Un hilo permite ejecutar una parte del trabajo de forma independiente.",
        );
        columns[0].add_space(8.0);
        card_overview(
            &mut columns[0],
            "Message Passing",
            "Los canales comunican hilos sin exponer directamente la memoria compartida.",
        );

        card_overview(
            &mut columns[1],
            "Shared State",
            "`Arc<Mutex<T>>` combina propiedad compartida con acceso exclusivo temporal.",
        );
        columns[1].add_space(8.0);
        card_overview(
            &mut columns[1],
            "Send y Sync",
            "Traits que describen qué valores pueden moverse o compartirse entre hilos.",
        );
    });

    ui.add_space(18.0);
    section_heading(ui, "Idea central");
    texto_con_chips_inline(
        ui,
        "Rust no elimina la concurrencia: hace que las reglas de Ownership y Borrowing también protejan los datos cuando participan varios hilos.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_threads(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Threads");
    session_intro(
        ui,
        "`thread::spawn` inicia una tarea en un hilo del sistema operativo y devuelve un `JoinHandle`.",
    );
    section_heading(ui, "Crear y esperar");
    texto_con_chips_inline(
        ui,
        "`join()` espera al hilo y recupera su resultado. Si la Closure necesita Ownership de una variable externa, se utiliza `move`.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "use std::thread;

let handle = thread::spawn(|| {
    42
});

let resultado = handle.join().unwrap();",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
}

fn mostrar_channels(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Message Passing");
    session_intro(
        ui,
        "Un canal ofrece un camino seguro para enviar valores desde un hilo hacia otro.",
    );
    section_heading(ui, "Emisor y receptor");
    texto_con_chips_inline(
        ui,
        "`tx.send()` envía el dato y `rx.recv()` espera hasta recibirlo. El valor enviado cambia de propietario al cruzar el canal.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "use std::sync::mpsc;
use std::thread;


let (tx, rx) = mpsc::channel();
thread::spawn(move || {
    tx.send(\"mensaje\").unwrap();
});

let recibido = rx.recv().unwrap();",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
}

fn mostrar_shared_state(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Shared State");
    session_intro(
        ui,
        "Cuando varios hilos necesitan modificar el mismo dato, hay que compartir el propietario y proteger el acceso.",
    );
    section_heading(ui, "Arc y Mutex");
    texto_con_chips_inline(
        ui,
        "`Arc<T>` comparte Ownership entre hilos. `Mutex<T>` garantiza que solo un hilo tenga el acceso mutable durante el préstamo obtenido con `lock()`.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "use std::sync::{Arc, Mutex};

let contador = Arc::new(Mutex::new(0));
let copia = Arc::clone(&contador);

{
    let mut valor = copia.lock().unwrap();
    *valor += 1;
}",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
    ui.add_space(16.0);
    section_heading(ui, "Scope del bloqueo");
    texto_con_chips_inline(
        ui,
        "Mantén el `MutexGuard` durante el menor tiempo posible. Un Scope pequeño reduce la espera y hace más fácil razonar sobre el orden de los bloqueos.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_send_sync(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Send y Sync");
    session_intro(
        ui,
        "`Send` y `Sync` son Traits que el compilador utiliza para validar el paso de valores y referencias entre hilos.",
    );
    section_heading(ui, "Dos preguntas diferentes");
    texto_con_chips_inline(
        ui,
        "`Send` pregunta si el Ownership puede transferirse. `Sync` pregunta si varias referencias pueden compartirse de forma segura. Tipos como `Rc<T>` no están diseñados para cruzar hilos.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "let mensaje = String::from(\"Rust\");
std::thread::spawn(move || {
    let _ = mensaje;
});",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
    ui.add_space(16.0);
    section_heading(ui, "Regla práctica");
    texto_con_chips_inline(
        ui,
        "La seguridad de tipos evita Data Races en código seguro, pero todavía debes diseñar con cuidado los bloqueos para evitar esperas innecesarias o Deadlocks.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn preguntas_concurrencia() -> [SessionQuestion; 5] {
    [
        SessionQuestion {
            prompt: "1. ¿Qué devuelve thread::spawn?",
            options: ["Un JoinHandle", "Un Cargo.toml", "Un String global"],
            correct: 0,
        },
        SessionQuestion {
            prompt: "2. ¿Qué hace join()?",
            options: [
                "Espera al hilo y obtiene su resultado",
                "Crea otro crate",
                "Libera todos los hilos",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "3. ¿Qué permite un canal mpsc?",
            options: [
                "Enviar mensajes entre hilos",
                "Modificar cualquier dato sin reglas",
                "Reemplazar un Mutex siempre",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "4. ¿Qué combina Arc<Mutex<T>>?",
            options: [
                "Ownership compartido y acceso protegido",
                "Dos funciones main",
                "Un Array y una Tuple",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "5. ¿Qué describe Send?",
            options: [
                "Que el Ownership puede transferirse entre hilos",
                "Que un valor es siempre mutable",
                "Que un hilo nunca espera",
            ],
            correct: 0,
        },
    ]
}
