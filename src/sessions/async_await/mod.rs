mod challenges;
use crate::app::AppContext;
use crate::ui::*;
use eframe::egui;

use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
use challenges::CHALLENGES;

pub const ID: SessionId = SessionId("async_await");

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Async / Await",
    title: "Async / Await",
    tabs: &[
        ("Overview", 0),
        ("Futures & .await", 1),
        ("Tokio Runtime", 2),
        ("join! & select!", 3),
        ("Blocking", 4),
    ],
    code_lab_tab: 5,
    starter_code: "",
};

#[derive(Debug, Default)]
pub struct AsyncAwait {
    tab: usize,
    code_lab: CodeLab,
    quiz: [Option<usize>; 5],
}

impl Session for AsyncAwait {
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
                    &preguntas_asincronia(),
                    &["Future", ".await", "Tokio", "join!", "select!"],
                    "Comprueba si puedes distinguir un Future, un Runtime y la forma adecuada de coordinar tareas.",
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
                    1 => mostrar_futures_await(ui, app),
                    2 => mostrar_tokio_runtime(ui, app),
                    3 => mostrar_join_select(ui, app),
                    4 => mostrar_blocking(ui, app),
                    _ => mostrar_overview(ui),
                }
                ui.add_space(20.0);
            });
    }
}

fn mostrar_overview(ui: &mut egui::Ui) {
    session_title(ui, "Async / Await");
    session_intro(
        ui,
        "Esta sesión explica cómo Rust representa trabajo pendiente y cómo un Runtime coordina operaciones de I/O sin bloquear un hilo por cada espera.",
    );
    codelab_notice(ui);

    section_heading(ui, "Recorrido de la sesión");
    texto_con_chips_inline(
        ui,
        "Primero conoceremos `async fn`, `Future` y `.await`. Después conectaremos esos conceptos con el Runtime de Tokio, coordinaremos tareas con `join!` y `select!` y distinguiremos I/O asíncrono de trabajo bloqueante.",
        Colors::text(),
        Colors::accent_alt(),
    );

    ui.add_space(18.0);
    section_heading(ui, "Pilares conceptuales");
    crate::ui::columns(ui, 2, |columns| {
        card_overview(
            &mut columns[0],
            "Future",
            "Un valor que representa una operación pendiente y puede avanzar por etapas.",
        );
        columns[0].add_space(8.0);
        card_overview(
            &mut columns[0],
            ".await",
            "El punto en que una tarea espera su resultado y cede el control al Runtime.",
        );

        card_overview(
            &mut columns[1],
            "Tokio Runtime",
            "El ejecutor que conduce Futures y despierta tareas cuando el I/O está listo.",
        );
        columns[1].add_space(8.0);
        card_overview(
            &mut columns[1],
            "join! y select!",
            "Formas de esperar todos los eventos o responder al primero que termine.",
        );
    });

    ui.add_space(18.0);
    section_heading(ui, "Idea central");
    texto_con_chips_inline(
        ui,
        "Async no significa crear un hilo por cada operación. Significa representar una espera para que el Runtime pueda aprovechar el hilo mientras el recurso externo responde.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_futures_await(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "async fn y .await");
    session_intro(
        ui,
        "Una función `async` describe una operación que puede detenerse y continuar después.",
    );
    section_heading(ui, "Crear y esperar");
    texto_con_chips_inline(
        ui,
        "La llamada crea un `Future`; `.await` espera su resultado dentro de otra función asíncrona. Sin un Runtime, el Future no tiene quién lo conduzca.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "async fn obtener_saludo() -> String {
    String::from(\"Hola, Rust\")
}

let saludo = obtener_saludo().await;",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
    ui.add_space(16.0);
    section_heading(ui, "El punto de espera");
    texto_con_chips_inline(
        ui,
        "`.await` no es una llamada normal que bloquee todo el programa: permite que el Runtime avance otra tarea mientras esta operación espera I/O.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn mostrar_tokio_runtime(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Tokio Runtime");
    session_intro(
        ui,
        "Tokio conduce los Futures y proporciona tareas, temporizadores, canales y herramientas de I/O asíncrono.",
    );
    section_heading(ui, "Iniciar y lanzar");
    texto_con_chips_inline(
        ui,
        "`#[tokio::main]` prepara el Runtime para `main`. `tokio::spawn` registra una tarea que puede avanzar junto con otras tareas asíncronas.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "#[tokio::main]
async fn main() {
    let tarea = tokio::spawn(async {
        42
    });

    let resultado = tarea.await.unwrap();
}",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
}

fn mostrar_join_select(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "join! y select!");
    session_intro(
        ui,
        "Estas macros coordinan varias operaciones asíncronas sin convertir cada operación en un hilo independiente.",
    );
    section_heading(ui, "Todos o el primero");
    texto_con_chips_inline(
        ui,
        "Usa `join!` cuando necesitas todos los resultados. Usa `select!` cuando necesitas reaccionar al primer evento, como un mensaje o un timeout.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "let (uno, dos) = tokio::join!(tarea_a(), tarea_b());

tokio::select! {
    resultado = tarea_a() => { let _ = resultado; }
    _ = tokio::time::sleep(duracion) => { }
}",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
}

fn mostrar_blocking(ui: &mut egui::Ui, app: &AppContext) {
    session_title(ui, "Async y Blocking");
    session_intro(
        ui,
        "El modelo asíncrono funciona mejor cuando las esperas ceden el control en lugar de bloquear el hilo del Runtime.",
    );
    section_heading(ui, "Elegir la herramienta");
    texto_con_chips_inline(
        ui,
        "Una petición de red asíncrona puede usar `.await`. Un cálculo pesado o una API bloqueante necesita otra estrategia para no detener las demás tareas.",
        Colors::text(),
        Colors::accent_alt(),
    );
    ui.add_space(12.0);
    highlighted_code_block(
        ui,
        "let respuesta = cliente.get(url).send().await?;

let resultado = tokio::task::spawn_blocking(|| calcular());",
        &app.editor.syntax_set,
        &app.editor.theme_set.themes[crate::ui::palette::syntax_theme()],
        "rs",
    );
    ui.add_space(16.0);
    section_heading(ui, "Regla práctica");
    texto_con_chips_inline(
        ui,
        "No conviertas todo en `async` por costumbre: identifica primero si esperas I/O, si haces cálculo o si llamas a una API bloqueante.",
        Colors::text(),
        Colors::accent_alt(),
    );
}

fn preguntas_asincronia() -> [SessionQuestion; 5] {
    [
        SessionQuestion {
            prompt: "1. ¿Qué devuelve una async fn?",
            options: ["Un Future", "Un hilo obligatorio", "Un Cargo.lock"],
            correct: 0,
        },
        SessionQuestion {
            prompt: "2. ¿Cuándo se obtiene normalmente el resultado?",
            options: [
                "Al usar .await",
                "Al escribir el nombre de la función",
                "Al cerrar Cargo",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "3. ¿Qué aporta Tokio?",
            options: [
                "Un Runtime que conduce Futures",
                "Un nuevo lenguaje",
                "Un reemplazo de Ownership",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "4. ¿Cuándo usarías select!?",
            options: [
                "Para responder al primer evento disponible",
                "Para esperar siempre todos los resultados",
                "Para declarar una Struct",
            ],
            correct: 0,
        },
        SessionQuestion {
            prompt: "5. ¿Qué riesgo tiene una operación bloqueante dentro del Runtime?",
            options: [
                "Puede detener otras tareas",
                "Convierte todo en paralelo",
                "Elimina los Futures",
            ],
            correct: 0,
        },
    ]
}
