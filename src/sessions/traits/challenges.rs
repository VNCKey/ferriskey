//! Retos del Code Lab de esta sesión.

use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Guide, GuideStep, Support};

pub const CHALLENGES: &[Challenge] = &[
    Challenge {
        title: "Definir e implementar un trait",
        category: "Traits",
        subtitle: "Interfaces de comportamiento",
        explanation: "Un trait define un contrato: los métodos que un tipo debe tener. Aquí `Imprimible` exige un método `imprimir`.\n\nCada tipo cumple el contrato con `impl Trait for Tipo`, escribiendo el cuerpo de los métodos.\n\nUna vez implementado, el método se llama como cualquier otro: `m.imprimir()`.",
        task: "Implementa `Imprimible` para `Mensaje` de modo que el programa imprima `Hola desde Trait`.",
        example: "",
        tags: &["trait", "impl", "método"],
        support: Support {
            hints: &[
                "Falta un bloque `impl` entre el struct y `main`.",
                "La forma es `impl Imprimible for Mensaje { … }`.",
                "Dentro va `fn imprimir(&self)` y su cuerpo usa `self.0`.",
            ],
            solution: Some(
                "trait Imprimible {\n    fn imprimir(&self);\n}\n\nstruct Mensaje(String);\n\nimpl Imprimible for Mensaje {\n    fn imprimir(&self) {\n        println!(\"{}\", self.0);\n    }\n}\n\nfn main() {\n    let m = Mensaje(String::from(\"Hola desde Trait\"));\n    m.imprimir();\n}\n",
            ),
            criteria: &["Compila sin errores", "Imprime Hola desde Trait"],
            starter_code: "trait Imprimible {\n    fn imprimir(&self);\n}\n\nstruct Mensaje(String);\n\n// Implementa Imprimible para Mensaje aquí\n\nfn main() {\n    let m = Mensaje(String::from(\"Hola desde Trait\"));\n    m.imprimir();\n}\n",
            expects: Some("Hola desde Trait"),
            extra: None,
        },
        kind: ChallengeKind::Guided(Guide {
            intro: "Un trait describe un comportamiento que varios tipos pueden compartir.",
            steps: &[
                GuideStep {
                    heading: "1. Declarar el trait",
                    example: Some("trait Imprimible {\n    fn imprimir(&self);\n}"),
                },
                GuideStep {
                    heading: "2. Implementarlo para un tipo",
                    example: Some(
                        "impl Imprimible for Mensaje {\n    fn imprimir(&self) {\n        println!(\"{}\", self.0);\n    }\n}",
                    ),
                },
                GuideStep {
                    heading: "3. Usar el método",
                    example: Some("m.imprimir();"),
                },
            ],
        }),
    },
    Challenge {
        title: "Display: formato propio",
        category: "Traits estándar",
        subtitle: "std::fmt",
        explanation: "`Display` es el trait que decide cómo se ve un tipo con `{}` en `println!`.\n\nSu único método es `fmt`, que escribe el resultado en un `Formatter` con `write!`.\n\nCon `Display` implementado, `println!(\"{}\", p)` funciona con tu tipo.",
        task: "Implementa `Display` para `Punto` de modo que el programa imprima `Punto: (5, 10)`.",
        example: "",
        tags: &["Display", "fmt", "write!"],
        support: Support {
            hints: &[
                "Falta `impl fmt::Display for Punto` entre el struct y `main`.",
                "El método es `fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result`.",
                "Dentro: `write!(f, \"({}, {})\", self.x, self.y)`.",
            ],
            solution: Some(
                "use std::fmt;\n\nstruct Punto {\n    x: i32,\n    y: i32,\n}\n\nimpl fmt::Display for Punto {\n    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {\n        write!(f, \"({}, {})\", self.x, self.y)\n    }\n}\n\nfn main() {\n    let p = Punto { x: 5, y: 10 };\n    println!(\"Punto: {}\", p);\n}\n",
            ),
            criteria: &["Compila sin errores", "Imprime Punto: (5, 10)"],
            starter_code: "use std::fmt;\n\nstruct Punto {\n    x: i32,\n    y: i32,\n}\n\n// Implementa fmt::Display para Punto aquí\n\nfn main() {\n    let p = Punto { x: 5, y: 10 };\n    println!(\"Punto: {}\", p);\n}\n",
            expects: Some("Punto: (5, 10)"),
            extra: None,
        },
        kind: ChallengeKind::Guided(Guide {
            intro: "La biblioteca estándar define traits que tus tipos pueden implementar para integrarse con el lenguaje.",
            steps: &[
                GuideStep {
                    heading: "1. El trait Display",
                    example: Some("impl fmt::Display for Punto {"),
                },
                GuideStep {
                    heading: "2. El método fmt",
                    example: Some("fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {"),
                },
                GuideStep {
                    heading: "3. Escribir el resultado",
                    example: Some("write!(f, \"({}, {})\", self.x, self.y)"),
                },
            ],
        }),
    },
    Challenge {
        title: "Polimorfismo con dyn Trait",
        category: "Polimorfismo",
        subtitle: "Dispatch dinámico",
        explanation: "Un trait object, `&dyn Trait`, es una referencia a «cualquier tipo que implemente ese trait». Rust decide en ejecución qué método llamar.\n\nSe crea prestando un valor y anotando el tipo: `let item: &dyn Imprimible = &n;`.\n\nAsí puedes guardar tipos distintos bajo la misma interfaz, por ejemplo en un `Vec<Box<dyn Trait>>`.",
        task: "Crea `item` como una referencia `&dyn Imprimible` a `n` para que el programa imprima `Noticia: Rust 2026 liberado!`.",
        example: "",
        tags: &["dyn", "trait object", "dispatch"],
        support: Support {
            hints: &[
                "Falta declarar la variable `item` antes de usarla.",
                "`item` es una referencia a `n`: empieza con `&n`.",
                "La línea completa es `let item: &dyn Imprimible = &n;`.",
            ],
            solution: Some(
                "trait Imprimible {\n    fn resumen(&self) -> String;\n}\n\nstruct Noticia(String);\n\nimpl Imprimible for Noticia {\n    fn resumen(&self) -> String {\n        format!(\"Noticia: {}\", self.0)\n    }\n}\n\nfn main() {\n    let n = Noticia(String::from(\"Rust 2026 liberado!\"));\n    let item: &dyn Imprimible = &n;\n    println!(\"{}\", item.resumen());\n}\n",
            ),
            criteria: &[
                "Compila sin errores",
                "Imprime Noticia: Rust 2026 liberado!",
            ],
            starter_code: "trait Imprimible {\n    fn resumen(&self) -> String;\n}\n\nstruct Noticia(String);\n\nimpl Imprimible for Noticia {\n    fn resumen(&self) -> String {\n        format!(\"Noticia: {}\", self.0)\n    }\n}\n\nfn main() {\n    let n = Noticia(String::from(\"Rust 2026 liberado!\"));\n    // Crea item como &dyn Imprimible aquí\n    println!(\"{}\", item.resumen());\n}\n",
            expects: Some("Noticia: Rust 2026 liberado!"),
            extra: None,
        },
        kind: ChallengeKind::Guided(Guide {
            intro: "Un trait object permite tratar tipos distintos como uno solo mientras compartan un trait.",
            steps: &[
                GuideStep {
                    heading: "1. Un tipo que implementa el trait",
                    example: Some("impl Imprimible for Noticia { /* … */ }"),
                },
                GuideStep {
                    heading: "2. Prestarlo como trait object",
                    example: Some("let item: &dyn Imprimible = &n;"),
                },
                GuideStep {
                    heading: "3. Llamar al método",
                    example: Some("item.resumen()"),
                },
            ],
        }),
    },
    Challenge {
        title: "Evaluación",
        category: "Evaluación",
        subtitle: "5 preguntas",
        explanation: "Repasa qué es un trait, Display, derive, los trait objects y el dispatch estático.",
        task: "Responde correctamente las cinco preguntas para completar la sesión.",
        example: "",
        tags: &[],
        support: Support::NONE,
        kind: ChallengeKind::Quiz,
    },
];

#[cfg(test)]
mod tests {
    #[test]
    fn checkable_challenges_are_solvable_and_not_already_solved() {
        crate::sessions::common::code_lab::assert_checkable_challenges(super::CHALLENGES);
    }
}
