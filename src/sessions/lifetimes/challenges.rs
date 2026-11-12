//! Retos del Code Lab de esta sesión.

use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Guide, GuideStep, Support};

pub const CHALLENGES: &[Challenge] = &[
    Challenge {
        title: "Dangling References",
        category: "Lifetimes",
        subtitle: "Evitar referencias inválidas",
        explanation: "Una referencia solo puede utilizarse mientras el valor al que apunta sigue vivo. El compilador rechaza una referencia que intenta salir del Scope de su dato.",
        task: "Observa qué valor deja de estar disponible al terminar el bloque interno y explica por qué la referencia no puede utilizarse después.",
        example: "let referencia;
{
    let dato = 5;
    referencia = &dato;
}

// referencia ya no puede utilizarse aquí",
        tags: &["Reference", "Scope", "Valid"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás por qué una Reference no puede sobrevivir al valor que presta.",
            steps: &[
                GuideStep {
                    heading: "1. Dato original",
                    example: Some("let referencia;"),
                },
                GuideStep {
                    heading: "2. Fin del Scope",
                    example: Some("{\n    let dato = 5;\n    referencia = &dato;\n}"),
                },
                GuideStep {
                    heading: "3. Reference inválida",
                    example: Some("// referencia ya no es válida aquí"),
                },
            ],
        }),
    },
    Challenge {
        title: "Lifetime en Functions",
        category: "Lifetimes",
        subtitle: "Relacionar entradas y retorno",
        explanation: "Cuando una función recibe varias referencias y devuelve una de ellas, la anotación `'a` expresa que el resultado depende de esas referencias. No alarga la vida de ningún dato.",
        task: "Completa la firma para indicar que el texto devuelto está relacionado con las dos referencias recibidas.",
        example: "fn mas_largo<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}",
        tags: &["'a", "Input", "Output"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a relacionar las References de entrada con la Reference que devuelve una Function.",
            steps: &[
                GuideStep {
                    heading: "1. References de entrada",
                    example: Some(
                        "fn mas_largo<'a>(x: &'a str, y: &'a str) -> &'a str {\n    x\n}",
                    ),
                },
                GuideStep {
                    heading: "2. Relación con 'a",
                    example: Some("fn mas_largo<'a>(x: &'a str, y: &'a str)"),
                },
                GuideStep {
                    heading: "3. Reference de salida",
                    example: Some("-> &'a str"),
                },
            ],
        }),
    },
    Challenge {
        title: "Lifetime Elision",
        category: "Lifetimes",
        subtitle: "Reconocer las reglas automáticas",
        explanation: "Rust puede omitir `'a` en casos comunes. Si existe una sola referencia de entrada, el compilador puede relacionarla automáticamente con la referencia de salida.",
        task: "Compara ambas firmas: expresan la misma relación, pero la segunda deja que Rust aplique la Elision Rule.",
        example: "fn primera_palabra<'a>(texto: &'a str) -> &'a str {
    texto.split(' ').next().unwrap_or(texto)
}

fn primera_palabra(texto: &str) -> &str {
    texto.split(' ').next().unwrap_or(texto)
}",
        tags: &["Elision", "Reference", "Rules"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás cuándo Rust puede escribir los Lifetimes automáticamente.",
            steps: &[
                GuideStep {
                    heading: "1. Escribir la relación",
                    example: Some(
                        "fn primera_palabra<'a>(texto: &'a str) -> &'a str {\n    texto\n}",
                    ),
                },
                GuideStep {
                    heading: "2. Una Reference de entrada",
                    example: Some("fn primera_palabra(texto: &str) -> &str"),
                },
                GuideStep {
                    heading: "3. Regla automática",
                    example: Some("// Rust aplica Lifetime Elision"),
                },
            ],
        }),
    },
    Challenge {
        title: "Lifetimes en Structs",
        category: "Lifetimes",
        subtitle: "Guardar una referencia en una Struct",
        explanation: "Una `Struct` que guarda una referencia necesita declarar su Lifetime. Así Rust puede comprobar que la Struct no sobreviva al texto que presta.",
        task: "Declara `Extracto<'a>` y conserva una vista prestada del texto original sin convertirla en una copia propia.",
        example: "struct Extracto<'a> {
    texto: &'a str,
}

impl<'a> Extracto<'a> {
    fn obtener(&self) -> &str {
        self.texto
    }
}",
        tags: &["Struct<'a>", "Borrowing", "Scope"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a guardar una Reference dentro de una Struct sin superar la vida del dato original.",
            steps: &[
                GuideStep {
                    heading: "1. Struct con Reference",
                    example: Some("struct Extracto<'a> {\n    texto: &'a str,\n}"),
                },
                GuideStep {
                    heading: "2. Declarar 'a",
                    example: Some(
                        "impl<'a> Extracto<'a> {\n    fn obtener(&self) -> &str {\n        self.texto\n    }\n}",
                    ),
                },
                GuideStep {
                    heading: "3. Método prestado",
                    example: Some(
                        "let texto = String::from(\"Rust\");\nlet extracto = Extracto { texto: &texto };",
                    ),
                },
            ],
        }),
    },
    Challenge {
        title: "Lifetime 'static",
        category: "Lifetimes",
        subtitle: "Datos válidos durante todo el programa",
        explanation: "`'static` describe una referencia válida durante toda la ejecución. Los literales de texto son el ejemplo más sencillo porque forman parte del binario.",
        task: "Identifica qué referencia puede vivir durante todo el programa y cuál depende de un valor local.",
        example: "let permanente: &'static str = \"Rust\";
let local = String::from(\"texto\");
let prestado: &str = &local;",
        tags: &["'static", "Literal", "Program"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás qué significa que una Reference sea válida durante todo el programa.",
            steps: &[
                GuideStep {
                    heading: "1. Literal",
                    example: Some("let mensaje: &'static str = \"Rust\";"),
                },
                GuideStep {
                    heading: "2. Duración completa",
                    example: Some("// válido durante toda la ejecución"),
                },
                GuideStep {
                    heading: "3. Reference local",
                    example: Some(
                        "let local = String::from(\"texto\");\nlet vista: &str = &local;",
                    ),
                },
            ],
        }),
    },
    Challenge {
        title: "Evaluación",
        category: "Evaluación",
        subtitle: "5 preguntas",
        explanation: "Esta evaluación repasa referencias válidas, `'a`, Elision Rules, Structs con referencias y `'static`.",
        task: "Responde correctamente las cinco preguntas para completar la sesión.",
        example: "",
        tags: &[],
        support: Support::NONE,
        kind: ChallengeKind::Quiz,
    },
];
