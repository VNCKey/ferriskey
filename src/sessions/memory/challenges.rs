//! Retos del Code Lab de esta sesión.

use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Guide, GuideStep, Support};

pub const CHALLENGES: &[Challenge] = &[
    Challenge {
        title: "Stack & Copy Semantics",
        category: "Fundamental",
        subtitle: "Stack",
        explanation: "Es una zona de memoria rápida y organizada donde Rust guarda muchos valores locales de tamaño conocido.\n\nEs un comportamiento que permite copiar automáticamente un valor al asignarlo a otra variable, sin que la variable original deje de estar disponible.",
        task: "Añade este fragmento al archivo del proyecto y observa que las dos variables siguen disponibles después de copiarse.",
        example: "let x = 42;\nlet y = x; // Copy: x sigue siendo válido\n\nprintln!(\"x = {x}\");\nprintln!(\"y = {y}\");",
        tags: &["Stack", "Copy"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás cómo Rust organiza valores simples en el Stack y qué ocurre cuando un valor puede copiarse automáticamente.",
            steps: &[
                GuideStep {
                    heading: "1. Stack",
                    example: Some("let x = 42;"),
                },
                GuideStep {
                    heading: "2. Copy",
                    example: Some("let y = x;"),
                },
            ],
        }),
    },
    Challenge {
        title: "String, Heap & Move Semantics",
        category: "Fundamental",
        subtitle: "String",
        explanation: "String es un tipo de texto que puede cambiar de tamaño y conservar su contenido mientras el programa lo utiliza.\n\nEl Heap es una zona de memoria destinada a datos dinámicos. Puede reservar espacio adicional cuando un valor necesita crecer; por eso String utiliza el Heap para guardar sus caracteres y push_str puede añadir más texto.\n\nMove Semantics ocurre cuando un valor pasa a otra variable y la variable anterior deja de estar disponible.",
        task: "Añade el fragmento al archivo del proyecto. Observa cómo String puede crecer y cómo el valor pasa a 'movido' sin volver a utilizar 'texto'.",
        example: "let mut texto = String::from(\"Rust\");\ntexto.push_str(\" en el Heap\");\n\nlet movido = texto; // Move: el valor pasa a movido\nprintln!(\"{movido}\");",
        tags: &["String", "Heap", "Move"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte conocerás String, la memoria dinámica del Heap y el momento en que un valor pasa a otra variable mediante Move Semantics.",
            steps: &[
                GuideStep {
                    heading: "1. String",
                    example: Some("let mut texto = String::from(\"Rust\");"),
                },
                GuideStep {
                    heading: "2. Heap",
                    example: Some("texto.push_str(\" en el Heap\");"),
                },
                GuideStep {
                    heading: "3. Move Semantics",
                    example: Some("let movido = texto;"),
                },
            ],
        }),
    },
    Challenge {
        title: "Ownership",
        category: "Fundamental",
        subtitle: "Ownership",
        explanation: "Cada valor tiene una variable responsable: su propietario.\n\nUn valor solo puede tener un propietario activo a la vez; cuando pasa a otra variable, la responsabilidad también cambia.\n\nCuando el propietario sale de su Scope, Rust libera automáticamente el valor que ya no se necesita.",
        task: "Añade el fragmento y observa cómo una variable recibe la responsabilidad del valor. Después identifica qué ocurre cuando el propietario sale de su Scope.",
        example: "let original = String::from(\"Rust\");\nlet propietario = original;\n\nprintln!(\"{propietario}\");",
        tags: &["Ownership", "Scope"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás cómo Rust determina quién es responsable de cada valor y cuándo termina esa responsabilidad.",
            steps: &[
                GuideStep {
                    heading: "1. Un propietario",
                    example: Some("let mensaje = String::from(\"Rust\");"),
                },
                GuideStep {
                    heading: "2. Un solo propietario",
                    example: Some(
                        "let original = String::from(\"Rust\");\nlet propietario = original;",
                    ),
                },
                GuideStep {
                    heading: "3. Fin del Scope",
                    example: Some(
                        "{\n    let interno = String::from(\"Scope\");\n    println!(\"{interno}\");\n}",
                    ),
                },
            ],
        }),
    },
    Challenge {
        title: "Borrowing",
        category: "Fundamental",
        subtitle: "Borrowing",
        explanation: "Borrowing permite utilizar un valor sin tomar su Ownership.\n\nUna Immutable Reference permite leer el valor y el propietario continúa siendo responsable.\n\nPuedes tener varias Immutable References al mismo tiempo.\n\nUna Mutable Reference permite modificar el valor, pero solo puede existir una durante ese acceso.\n\nLas reglas de Borrowing impiden mezclar una Reference de lectura con una Mutable Reference activa, y una Reference no puede superar la vida del valor que utiliza.",
        task: "Añade el fragmento y observa cómo se pueden realizar lecturas compartidas y después una modificación exclusiva, respetando el orden de los accesos.",
        example: "let mut texto = String::from(\"Rust\");\n\n{\n    let lectura_a = &texto;\n    let lectura_b = &texto;\n    println!(\"{lectura_a} y {lectura_b}\");\n}\n\nlet escritura = &mut texto;\nescritura.push_str(\" seguro\");\nprintln!(\"{escritura}\");",
        tags: &["Borrowing", "&", "&mut"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a utilizar un valor mediante una Reference sin tomar su Ownership.",
            steps: &[
                GuideStep {
                    heading: "1. Borrowing",
                    example: Some("let texto = String::from(\"Rust\");\nlet vista = &texto;"),
                },
                GuideStep {
                    heading: "2. Immutable Reference",
                    example: Some("let lectura = &texto;\nprintln!(\"{lectura}\");"),
                },
                GuideStep {
                    heading: "3. Multiple References",
                    example: Some("let primera = &texto;\nlet segunda = &texto;"),
                },
                GuideStep {
                    heading: "4. Mutable Reference",
                    example: Some("let cambio = &mut texto;\ncambio.push_str(\" seguro\");"),
                },
                GuideStep {
                    heading: "5. Borrowing Rules",
                    example: Some(
                        "let lectura = &texto;\n// let cambio = &mut texto; // no se mezclan durante el mismo acceso",
                    ),
                },
            ],
        }),
    },
    Challenge {
        title: "String vs &str",
        category: "Slices",
        subtitle: "Propiedad vs Referencia prestada",
        explanation: "String es un buffer dinámico poseído en el Heap, mientras que &str es un slice (vista prestada de caracteres UTF-8).",
        task: "Llama a la función 'procesar_slice' pasando tanto un String como un literal &str.",
        example: "fn procesar_slice(slice: &str) {\n    println!(\"Contenido: '{}' | Longitud: {} bytes\", slice, slice.len());\n}\n\nfn main() {\n    let texto_heap: String = String::from(\"FerrisPE Desktop\");\n    let texto_literal: &str = \"Hola Rust\";\n    procesar_slice(&texto_heap);\n    procesar_slice(texto_literal);\n}",
        tags: &[],
        support: Support::NONE,
        kind: ChallengeKind::Practice,
    },
    Challenge {
        title: "Evaluación",
        category: "Evaluación",
        subtitle: "5 preguntas",
        explanation: "Repasa Stack y Heap, Copy y Move, las referencias y la diferencia entre String y &str.",
        task: "Responde correctamente las cinco preguntas para completar la sesión.",
        example: "",
        tags: &[],
        support: Support::NONE,
        kind: ChallengeKind::Quiz,
    },
];
