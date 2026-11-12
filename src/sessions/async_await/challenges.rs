//! Retos del Code Lab de esta sesión.

use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Guide, GuideStep, Support};

pub const CHALLENGES: &[Challenge] = &[
    Challenge {
        title: "async fn y .await",
        category: "Async / Await",
        subtitle: "Describir una operación asíncrona",
        explanation: "Una función `async` devuelve un `Future`. El cuerpo no comienza a ejecutarse hasta que un Runtime lo espera mediante `.await`.",
        task: "Declara una función `async` y señala el punto donde el programa espera su resultado.",
        example: "async fn obtener_saludo() -> String {
    String::from(\"Hola, Rust\")
}

let saludo = obtener_saludo().await;",
        tags: &["async fn", "Future", ".await"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a describir una operación asíncrona y esperar su Future.",
            steps: &[
                GuideStep {
                    heading: "1. async fn",
                    example: Some("async fn obtener() -> String {\n    String::from(\"Rust\")\n}"),
                },
                GuideStep {
                    heading: "2. Future",
                    example: Some("let futuro = obtener();"),
                },
                GuideStep {
                    heading: "3. await",
                    example: Some("let resultado = futuro.await;"),
                },
            ],
        }),
    },
    Challenge {
        title: "Future perezoso",
        category: "Async / Await",
        subtitle: "Esperar no es bloquear",
        explanation: "Un `Future` representa trabajo pendiente. Mientras espera I/O, el Runtime puede ejecutar otra tarea en el mismo hilo.",
        task: "Distingue la creación del Future del momento en que `.await` permite obtener su resultado.",
        example: "let futuro = obtener_datos();
// Todavía no se ha obtenido el resultado.
let datos = futuro.await;",
        tags: &["Future", "Pending", "I/O"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás por qué un Future representa trabajo pendiente hasta que alguien lo conduce.",
            steps: &[
                GuideStep {
                    heading: "1. Crear Future",
                    example: Some("let futuro = obtener_datos();"),
                },
                GuideStep {
                    heading: "2. Pending",
                    example: Some("// todavía está pendiente"),
                },
                GuideStep {
                    heading: "3. Esperar",
                    example: Some("let datos = futuro.await;"),
                },
            ],
        }),
    },
    Challenge {
        title: "Tokio Runtime",
        category: "Async / Await",
        subtitle: "Ejecutar tareas asíncronas",
        explanation: "Rust aporta la sintaxis `async` y `await`, pero necesita un Runtime como Tokio para conducir los Futures y reaccionar cuando el I/O está listo.",
        task: "Configura el Runtime con `#[tokio::main]` y lanza una tarea con `tokio::spawn`.",
        example: "#[tokio::main]
async fn main() {
    let tarea = tokio::spawn(async {
        42
    });

    let resultado = tarea.await.unwrap();
}",
        tags: &["Tokio", "Runtime", "spawn"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás qué aporta Tokio para ejecutar tareas asíncronas.",
            steps: &[
                GuideStep {
                    heading: "1. Runtime",
                    example: Some("#[tokio::main]\nasync fn main() {}"),
                },
                GuideStep {
                    heading: "2. main",
                    example: Some("let tarea = tokio::spawn(async { 42 });"),
                },
                GuideStep {
                    heading: "3. spawn",
                    example: Some("let resultado = tarea.await.unwrap();"),
                },
            ],
        }),
    },
    Challenge {
        title: "join! y select!",
        category: "Async / Await",
        subtitle: "Coordinar varios eventos",
        explanation: "`join!` espera varios Futures. `select!` reacciona al primero que termina, una herramienta útil para timeouts, cancelación y eventos alternativos.",
        task: "Elige `join!` cuando necesitas todos los resultados y `select!` cuando solo necesitas responder al primer evento disponible.",
        example: "let (uno, dos) = tokio::join!(tarea_a(), tarea_b());

tokio::select! {
    resultado = tarea_a() => { let _ = resultado; }
    _ = tokio::time::sleep(duracion) => { }
}",
        tags: &["join!", "select!", "Timeout"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a esperar varios Futures o responder al primer evento disponible.",
            steps: &[
                GuideStep {
                    heading: "1. join!",
                    example: Some("let ambos = tokio::join!(tarea_a(), tarea_b());"),
                },
                GuideStep {
                    heading: "2. select!",
                    example: Some(
                        "tokio::select! {\n    valor = tarea_a() => { let _ = valor; }\n}",
                    ),
                },
                GuideStep {
                    heading: "3. Timeout",
                    example: Some("_ = tokio::time::sleep(duracion) => { }"),
                },
            ],
        }),
    },
    Challenge {
        title: "Async y Blocking",
        category: "Async / Await",
        subtitle: "No bloquear el Runtime",
        explanation: "Una operación bloqueante detiene el hilo mientras espera. En código asíncrono conviene utilizar APIs compatibles con el Runtime o mover trabajo pesado a una tarea apropiada.",
        task: "Clasifica una operación como I/O asíncrono, cálculo intensivo o llamada bloqueante antes de elegir cómo ejecutarla.",
        example: "// I/O asíncrono: cede el control al Runtime
let respuesta = cliente.get(url).send().await?;

// Trabajo bloqueante: no lo mezcles sin planificarlo
let resultado = tokio::task::spawn_blocking(|| calcular());",
        tags: &["Async", "Blocking", "spawn_blocking"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a distinguir una espera asíncrona de una operación que bloquea el Runtime.",
            steps: &[
                GuideStep {
                    heading: "1. I/O",
                    example: Some("let respuesta = cliente.get(url).send().await?;"),
                },
                GuideStep {
                    heading: "2. Blocking",
                    example: Some("// calcular() bloquea el hilo"),
                },
                GuideStep {
                    heading: "3. spawn_blocking",
                    example: Some("tokio::task::spawn_blocking(|| calcular());"),
                },
            ],
        }),
    },
    Challenge {
        title: "Evaluación",
        category: "Evaluación",
        subtitle: "5 preguntas",
        explanation: "Esta evaluación repasa `async fn`, `Future`, `.await`, Tokio, `join!`, `select!` y operaciones bloqueantes.",
        task: "Responde correctamente las cinco preguntas para completar la sesión.",
        example: "",
        tags: &[],
        support: Support::NONE,
        kind: ChallengeKind::Quiz,
    },
];
