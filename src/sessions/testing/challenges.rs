//! Retos del Code Lab de esta sesión.

use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Guide, GuideStep, Support};

pub const CHALLENGES: &[Challenge] = &[
    Challenge {
        title: "Unit Tests",
        category: "Testing",
        subtitle: "Probar una unidad pequeña",
        explanation: "Los Unit Tests viven junto al código y pueden revisar funciones públicas o privadas dentro de un módulo marcado con `#[cfg(test)]`.",
        task: "Escribe una función pequeña y agrega un módulo de pruebas con `#[test]`.",
        example: "pub fn sumar(a: i32, b: i32) -> i32 {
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
        tags: &["#[test]", "#[cfg(test)]", "Unit"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a comprobar una unidad pequeña del código junto a su implementación.",
            steps: &[
                GuideStep {
                    heading: "1. Función",
                    example: Some("pub fn sumar(a: i32, b: i32) -> i32 {\n    a + b\n}"),
                },
                GuideStep {
                    heading: "2. cfg(test)",
                    example: Some("#[cfg(test)]\nmod tests {\n    use super::*;\n}"),
                },
                GuideStep {
                    heading: "3. test",
                    example: Some(
                        "#[test]\nfn suma_dos_valores() {\n    assert_eq!(sumar(2, 3), 5);\n}",
                    ),
                },
            ],
        }),
    },
    Challenge {
        title: "Assertions",
        category: "Testing",
        subtitle: "Describir lo que debe cumplirse",
        explanation: "Las macros `assert!`, `assert_eq!` y `assert_ne!` convierten una expectativa en una comprobación automática. Si falla, el test informa qué ocurrió.",
        task: "Elige la aserción adecuada para comprobar una condición, una igualdad o una diferencia.",
        example: "#[test]
fn comprobar_resultados() {
    assert!(10 > 2);
    assert_eq!(2 + 2, 4);
    assert_ne!(2 + 2, 5);
}",
        tags: &["assert!", "assert_eq!", "assert_ne!"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a expresar expectativas con las macros de aserción de Rust.",
            steps: &[
                GuideStep {
                    heading: "1. assert!",
                    example: Some("assert!(10 > 2);"),
                },
                GuideStep {
                    heading: "2. assert_eq!",
                    example: Some("assert_eq!(2 + 2, 4);"),
                },
                GuideStep {
                    heading: "3. assert_ne!",
                    example: Some("assert_ne!(2 + 2, 5);"),
                },
            ],
        }),
    },
    Challenge {
        title: "Integration Tests",
        category: "Testing",
        subtitle: "Probar la API pública",
        explanation: "Los Integration Tests viven en la carpeta `tests/` y utilizan la crate como lo haría un consumidor externo. Por eso solo pueden acceder a elementos públicos.",
        task: "Crea un archivo dentro de `tests/` y prueba una función expuesta por `src/lib.rs`.",
        example: "// tests/suma.rs
use mi_crate::sumar;

#[test]
fn prueba_la_api_publica() {
    assert_eq!(sumar(10, 20), 30);
}",
        tags: &["tests/", "pub", "API"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a probar la API pública de tu crate desde la carpeta tests/.",
            steps: &[
                GuideStep {
                    heading: "1. Carpeta tests/",
                    example: Some("tests/suma.rs"),
                },
                GuideStep {
                    heading: "2. API pública",
                    example: Some("use mi_crate::sumar;"),
                },
                GuideStep {
                    heading: "3. Consumidor externo",
                    example: Some("#[test]\nfn prueba_api() {\n    assert_eq!(sumar(1, 2), 3);\n}"),
                },
            ],
        }),
    },
    Challenge {
        title: "Doc-Tests",
        category: "Testing",
        subtitle: "Ejemplos que también se prueban",
        explanation: "Un ejemplo dentro de un comentario `///` puede convertirse en una prueba. `cargo test` lo compila y comprueba junto con el resto de tests.",
        task: "Documenta una función con un ejemplo ejecutable y mantenlo sincronizado con el comportamiento real.",
        example: "/// Suma dos valores.
///
/// ```
/// assert_eq!(mi_crate::sumar(2, 2), 4);
/// ```
pub fn sumar(a: i32, b: i32) -> i32 {
    a + b
}",
        tags: &["///", "Examples", "cargo test"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a convertir ejemplos de documentación en pruebas ejecutables.",
            steps: &[
                GuideStep {
                    heading: "1. Comentario ///",
                    example: Some("/// Suma dos valores."),
                },
                GuideStep {
                    heading: "2. Ejemplo",
                    example: Some("/// ```\n/// assert_eq!(mi_crate::sumar(2, 2), 4);\n/// ```"),
                },
                GuideStep {
                    heading: "3. cargo test",
                    example: Some("cargo test"),
                },
            ],
        }),
    },
    Challenge {
        title: "Test Commands",
        category: "Testing",
        subtitle: "Ejecutar la comprobación adecuada",
        explanation: "Cargo permite ejecutar todos los tests, buscar un test concreto, mostrar la salida de `println!` o incluir los tests marcados con `#[ignore]`.",
        task: "Prueba cada comando y observa qué parte de la suite se ejecuta en cada caso.",
        example: "cargo test
cargo test nombre_del_test
cargo test -- --nocapture
cargo test -- --ignored",
        tags: &["cargo test", "--nocapture", "--ignored"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a elegir el comando de Cargo adecuado para ejecutar e inspeccionar tus pruebas.",
            steps: &[
                GuideStep {
                    heading: "1. Suite completa",
                    example: Some("cargo test"),
                },
                GuideStep {
                    heading: "2. Filtro",
                    example: Some("cargo test nombre_del_test"),
                },
                GuideStep {
                    heading: "3. Salida y tests ignorados",
                    example: Some("cargo test -- --nocapture\ncargo test -- --ignored"),
                },
            ],
        }),
    },
    Challenge {
        title: "Evaluación",
        category: "Evaluación",
        subtitle: "5 preguntas",
        explanation: "Esta evaluación repasa Unit Tests, Assertions, Integration Tests, Doc-Tests y los comandos principales de Cargo.",
        task: "Responde correctamente las cinco preguntas para completar la sesión.",
        example: "",
        tags: &[],
        support: Support::NONE,
        kind: ChallengeKind::Quiz,
    },
];
