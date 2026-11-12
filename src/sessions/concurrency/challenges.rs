//! Retos del Code Lab de esta sesión.

use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Guide, GuideStep, Support};

pub const CHALLENGES: &[Challenge] = &[
    Challenge {
        title: "Threads",
        category: "Concurrency",
        subtitle: "Ejecutar trabajo en otro hilo",
        explanation: "`thread::spawn` crea un hilo del sistema operativo. Una `Closure` con `move` puede llevar al nuevo hilo el Ownership que necesita.",
        task: "Crea un hilo, devuelve un valor y espera su finalización mediante `join()`.",
        example: "use std::thread;

let handle = thread::spawn(|| {
    42
});

let resultado = handle.join().unwrap();",
        tags: &["thread::spawn", "move", "join"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a iniciar un hilo y esperar su resultado de forma explícita.",
            steps: &[
                GuideStep {
                    heading: "1. spawn",
                    example: Some("let handle = thread::spawn(|| 42);"),
                },
                GuideStep {
                    heading: "2. move",
                    example: Some("let handle = thread::spawn(move || dato);"),
                },
                GuideStep {
                    heading: "3. join",
                    example: Some("let resultado = handle.join().unwrap();"),
                },
            ],
        }),
    },
    Challenge {
        title: "Message Passing",
        category: "Concurrency",
        subtitle: "Comunicar hilos con canales",
        explanation: "Un canal separa al emisor del receptor. `mpsc` significa Multiple Producer, Single Consumer: varios hilos pueden enviar y uno puede recibir.",
        task: "Envía un mensaje desde un hilo y recíbelo en el hilo actual.",
        example: "use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::channel();
thread::spawn(move || {
    tx.send(\"mensaje\").unwrap();
});

let recibido = rx.recv().unwrap();",
        tags: &["mpsc", "send", "recv"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a comunicar Threads mediante un canal sin compartir directamente la memoria.",
            steps: &[
                GuideStep {
                    heading: "1. channel",
                    example: Some("let (tx, rx) = mpsc::channel();"),
                },
                GuideStep {
                    heading: "2. send",
                    example: Some("tx.send(\"mensaje\").unwrap();"),
                },
                GuideStep {
                    heading: "3. recv",
                    example: Some("let recibido = rx.recv().unwrap();"),
                },
            ],
        }),
    },
    Challenge {
        title: "Shared State",
        category: "Concurrency",
        subtitle: "Compartir y proteger un dato",
        explanation: "`Arc<Mutex<T>>` permite que varios hilos sean propietarios de un dato y que solo uno lo modifique a la vez.",
        task: "Comparte un contador, adquiere el `Mutex` durante el cambio y deja terminar el préstamo antes de continuar.",
        example: "use std::sync::{Arc, Mutex};

let contador = Arc::new(Mutex::new(0));
let copia = Arc::clone(&contador);

{
    let mut valor = copia.lock().unwrap();
    *valor += 1;
}",
        tags: &["Arc", "Mutex", "lock"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a compartir y proteger un dato con Arc y Mutex.",
            steps: &[
                GuideStep {
                    heading: "1. Arc",
                    example: Some("let contador = Arc::new(Mutex::new(0));"),
                },
                GuideStep {
                    heading: "2. Mutex",
                    example: Some("let copia = Arc::clone(&contador);"),
                },
                GuideStep {
                    heading: "3. Scope del guard",
                    example: Some("let mut valor = copia.lock().unwrap();"),
                },
            ],
        }),
    },
    Challenge {
        title: "Send y Sync",
        category: "Concurrency",
        subtitle: "Reglas para cruzar hilos",
        explanation: "`Send` indica que un valor puede transferirse a otro hilo. `Sync` indica que sus referencias pueden compartirse de forma segura entre hilos.",
        task: "Relaciona `move`, `Send` y `Sync` con la regla que el compilador necesita comprobar antes de permitir el acceso concurrente.",
        example: "// La propiedad se transfiere al hilo
let mensaje = String::from(\"Rust\");
std::thread::spawn(move || {
    let _ = mensaje;
});",
        tags: &["Send", "Sync", "Threads"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás qué reglas permiten transferir o compartir valores entre Threads.",
            steps: &[
                GuideStep {
                    heading: "1. Send",
                    example: Some("let mensaje = String::from(\"Rust\");"),
                },
                GuideStep {
                    heading: "2. Sync",
                    example: Some("thread::spawn(move || {\n    let _ = mensaje;\n});"),
                },
                GuideStep {
                    heading: "3. Límite del hilo",
                    example: Some("// Send permite transferir Ownership"),
                },
            ],
        }),
    },
    Challenge {
        title: "Data Race y bloqueo",
        category: "Concurrency",
        subtitle: "Conservar una sincronización clara",
        explanation: "Rust evita Data Races en código seguro, pero un diseño concurrente todavía puede esperar demasiado o crear un Deadlock si mantiene bloqueos en un orden incorrecto.",
        task: "Mantén el Scope del `MutexGuard` lo más pequeño posible y evita adquirir dos bloqueos en órdenes diferentes.",
        example: "let primero = recurso_a.lock().unwrap();
// Usa el dato y libera el guard pronto.
drop(primero);

let segundo = recurso_b.lock().unwrap();",
        tags: &["Data Race", "MutexGuard", "Deadlock"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a mantener pequeños los bloqueos y a reconocer riesgos de Deadlock.",
            steps: &[
                GuideStep {
                    heading: "1. Data Race",
                    example: Some("let guard = recurso.lock().unwrap();"),
                },
                GuideStep {
                    heading: "2. Bloqueo",
                    example: Some("// Mantén el guard durante poco tiempo"),
                },
                GuideStep {
                    heading: "3. Deadlock",
                    example: Some("drop(guard);"),
                },
            ],
        }),
    },
    Challenge {
        title: "Evaluación",
        category: "Evaluación",
        subtitle: "5 preguntas",
        explanation: "Esta evaluación repasa Threads, `move`, canales, `Arc<Mutex<T>>`, `Send` y `Sync`.",
        task: "Responde correctamente las cinco preguntas para completar la sesión.",
        example: "",
        tags: &[],
        support: Support::NONE,
        kind: ChallengeKind::Quiz,
    },
];
