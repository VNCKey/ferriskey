//! Retos del Code Lab de esta sesión.

use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Support};

pub const CHALLENGES: &[Challenge] = &[
    Challenge {
        title: "Definición e Implementación de Traits",
        category: "Traits",
        subtitle: "Interfaces de comportamiento",
        explanation: "Un Trait define un contrato de métodos que los tipos pueden implementar para compartir comportamiento.",
        task: "Define el trait 'Imprimible' con 'imprimir(&self)' e impleméntalo para Mensaje.",
        example: "trait Imprimible {\n    fn imprimir(&self);\n}\n\nstruct Mensaje(String);\n\nimpl Imprimible for Mensaje {\n    fn imprimir(&self) {\n        println!(\"{}\", self.0);\n    }\n}\n\nfn main() {\n    let m = Mensaje(String::from(\"Hola desde Trait\"));\n    m.imprimir();\n}",
        tags: &[],
        support: Support::NONE,
        kind: ChallengeKind::Practice,
    },
    Challenge {
        title: "Implementación de Traits Estándar (Display)",
        category: "Traits Estándar",
        subtitle: "Formateo personalizado con std::fmt",
        explanation: "Implementar std::fmt::Display permite formatear una estructura en macros como println!(\"{}\", obj).",
        task: "Implementa Display para el struct Punto { x: i32, y: i32 }.",
        example: "use std::fmt;\n\nstruct Punto { x: i32, y: i32 }\n\nimpl fmt::Display for Punto {\n    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {\n        write!(f, \"({}, {})\", self.x, self.y)\n    }\n}\n\nfn main() {\n    let p = Punto { x: 5, y: 10 };\n    println!(\"Punto: {}\", p);\n}",
        tags: &[],
        support: Support::NONE,
        kind: ChallengeKind::Practice,
    },
    Challenge {
        title: "Polimorfismo Dinámico (&dyn Trait)",
        category: "Polimorfismo",
        subtitle: "Dynamic Dispatch con Trait Objects",
        explanation: "Los Trait Objects (&dyn Trait o Box<dyn Trait>) permiten almacenar diferentes tipos que implementan el mismo trait en una colección.",
        task: "Crea una referencia trait object '&dyn Imprimible' e invoca su método resumen.",
        example: "trait Imprimible {\n    fn resumen(&self) -> String;\n}\n\nstruct Noticia(String);\nimpl Imprimible for Noticia {\n    fn resumen(&self) -> String { format!(\"Noticia: {}\", self.0) }\n}\n\nfn main() {\n    let n = Noticia(String::from(\"Rust 2026 liberado!\"));\n    let item: &dyn Imprimible = &n;\n    println!(\"{}\", item.resumen());\n}",
        tags: &[],
        support: Support::NONE,
        kind: ChallengeKind::Practice,
    },
];
