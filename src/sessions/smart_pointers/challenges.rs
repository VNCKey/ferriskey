//! Retos del Code Lab de esta sesión.

use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Guide, GuideStep, Support};

pub const CHALLENGES: &[Challenge] = &[
    Challenge {
        title: "Box<T>",
        category: "Smart Pointers",
        subtitle: "Guardar datos en el Heap",
        explanation: "`Box<T>` guarda un puntero de tamaño conocido en el Stack y coloca el valor real en el Heap. Es útil cuando el dato es grande o recursivo.",
        task: "Crea un `Box` y accede al valor que contiene. Después observa cómo permite declarar una lista recursiva.",
        example: "let numero = Box::new(42);
let valor = *numero;

enum Lista {
    Cons(i32, Box<Lista>),
    Nil,
}",
        tags: &["Box<T>", "Stack", "Heap"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a colocar un valor en el Heap conservando un propietario claro.",
            steps: &[
                GuideStep {
                    heading: "1. Box<T>",
                    example: Some("let numero = Box::new(42);"),
                },
                GuideStep {
                    heading: "2. Heap",
                    example: Some("let valor = *numero;"),
                },
                GuideStep {
                    heading: "3. Deref",
                    example: Some("enum Lista {\n    Cons(i32, Box<Lista>),\n    Nil,\n}"),
                },
            ],
        }),
    },
    Challenge {
        title: "Rc<T> y Arc<T>",
        category: "Smart Pointers",
        subtitle: "Compartir Ownership",
        explanation: "`Rc<T>` permite varios propietarios en un solo hilo. `Arc<T>` utiliza un contador atómico cuando el valor se comparte entre hilos.",
        task: "Crea dos propietarios de lectura y observa el contador con `strong_count`.",
        example: "use std::rc::Rc;

let dato = Rc::new(String::from(\"Rust\"));
let copia_a = Rc::clone(&dato);
let copia_b = Rc::clone(&dato);
let total = Rc::strong_count(&dato);",
        tags: &["Rc<T>", "Arc<T>", "Ownership"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a compartir Ownership con un contador adecuado al entorno.",
            steps: &[
                GuideStep {
                    heading: "1. Rc<T>",
                    example: Some("let dato = Rc::new(String::from(\"Rust\"));"),
                },
                GuideStep {
                    heading: "2. strong_count",
                    example: Some("let copia = Rc::clone(&dato);"),
                },
                GuideStep {
                    heading: "3. Arc<T>",
                    example: Some("let total = Rc::strong_count(&dato);"),
                },
            ],
        }),
    },
    Challenge {
        title: "RefCell<T>",
        category: "Smart Pointers",
        subtitle: "Mutabilidad interior",
        explanation: "`RefCell<T>` permite modificar el valor interior mediante reglas comprobadas en Runtime. Si se rompe una regla de Borrowing, el programa entra en `panic!`.",
        task: "Obtén un préstamo mutable, modifica el valor y deja terminar su Scope antes de pedir otro préstamo.",
        example: "use std::cell::RefCell;

let contador = RefCell::new(10);
{
    let mut valor = contador.borrow_mut();
    *valor += 5;
}
let resultado = *contador.borrow();",
        tags: &["RefCell<T>", "borrow", "Runtime"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás qué significa Interior Mutability y cuándo sus préstamos se comprueban en Runtime.",
            steps: &[
                GuideStep {
                    heading: "1. borrow",
                    example: Some("let contador = RefCell::new(10);"),
                },
                GuideStep {
                    heading: "2. borrow_mut",
                    example: Some("let mut valor = contador.borrow_mut();"),
                },
                GuideStep {
                    heading: "3. Runtime",
                    example: Some("let lectura = contador.borrow();"),
                },
            ],
        }),
    },
    Challenge {
        title: "Rc<RefCell<T>>",
        category: "Smart Pointers",
        subtitle: "Propiedad compartida y cambio",
        explanation: "La combinación `Rc<RefCell<T>>` permite varios propietarios en un solo hilo y mutabilidad interior. Es útil en estructuras compartidas, pero debe usarse con una intención clara.",
        task: "Comparte una celda entre dos propietarios y modifica el mismo valor desde uno de ellos.",
        example: "use std::cell::RefCell;
use std::rc::Rc;

let estado = Rc::new(RefCell::new(0));
let referencia = Rc::clone(&estado);
*referencia.borrow_mut() += 1;",
        tags: &["Rc", "RefCell", "Interior Mutability"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a combinar Ownership compartido y mutabilidad interior en un solo hilo.",
            steps: &[
                GuideStep {
                    heading: "1. Rc",
                    example: Some("let estado = Rc::new(RefCell::new(0));"),
                },
                GuideStep {
                    heading: "2. RefCell",
                    example: Some("let copia = Rc::clone(&estado);"),
                },
                GuideStep {
                    heading: "3. Combinación",
                    example: Some("*copia.borrow_mut() += 1;"),
                },
            ],
        }),
    },
    Challenge {
        title: "Deref y Drop",
        category: "Smart Pointers",
        subtitle: "Acceso y limpieza de recursos",
        explanation: "`Deref` permite que un tipo se comporte como una referencia al valor interior. `Drop` describe la limpieza automática cuando el propietario sale de su Scope.",
        task: "Relaciona el acceso mediante `*` con el valor interior y recuerda que Rust libera el recurso cuando termina su propietario.",
        example: "let dato = Box::new(String::from(\"Rust\"));
let referencia: &String = &dato;
let texto: &str = referencia;

// dato se libera al terminar su Scope",
        tags: &["Deref", "Drop", "Scope"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás cómo un Smart Pointer accede a su valor y libera recursos al terminar su Scope.",
            steps: &[
                GuideStep {
                    heading: "1. Deref",
                    example: Some("let dato = Box::new(String::from(\"Rust\"));"),
                },
                GuideStep {
                    heading: "2. Valor interior",
                    example: Some("let referencia: &String = &dato;"),
                },
                GuideStep {
                    heading: "3. Drop",
                    example: Some("// dato se libera al terminar su Scope"),
                },
            ],
        }),
    },
    Challenge {
        title: "Evaluación",
        category: "Evaluación",
        subtitle: "5 preguntas",
        explanation: "Esta evaluación repasa `Box<T>`, `Rc<T>`, `Arc<T>`, `RefCell<T>` y la combinación de propiedad compartida con mutabilidad interior.",
        task: "Responde correctamente las cinco preguntas para completar la sesión.",
        example: "",
        tags: &[],
        support: Support::NONE,
        kind: ChallengeKind::Quiz,
    },
];
