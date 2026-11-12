//! Retos del Code Lab de esta sesión.

use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Guide, GuideStep, Support};

pub const CHALLENGES: &[Challenge] = &[
    Challenge {
        title: "Declaration & Module Tree",
        category: "Fundamental",
        subtitle: "mod",
        explanation: "Un módulo agrupa código relacionado dentro de un espacio de nombres propio.\n\nLa palabra clave mod declara un módulo y permite organizar funciones, tipos y otros módulos bajo un nombre.\n\nLa raíz del crate puede declarar módulos inline o conectarlos con archivos separados.",
        task: "Añade el módulo al archivo del proyecto y utiliza su función mediante la ruta correspondiente.",
        example: "mod utilidades {\n    pub fn saludar() {\n        println!(\"Hola desde utilidades\");\n    }\n}\n\nutilidades::saludar();",
        tags: &["mod", "crate", "Module Tree"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a declarar módulos y a construir el árbol que organiza el código de tu crate.",
            steps: &[
                GuideStep {
                    heading: "1. Module",
                    example: Some("mod utilidades {\n    pub fn saludar() {}\n}"),
                },
                GuideStep {
                    heading: "2. Module Tree",
                    example: Some("mod utilidades;"),
                },
                GuideStep {
                    heading: "3. Module Path",
                    example: Some("utilidades::saludar();"),
                },
            ],
        }),
    },
    Challenge {
        title: "Visibility",
        category: "Fundamental",
        subtitle: "pub · pub(crate)",
        explanation: "Los ítems son privados por defecto dentro de su módulo. Esta regla protege la implementación y evita exponer detalles por accidente.\n\nLa palabra clave pub hace visible una función, tipo o módulo desde las rutas permitidas.\n\npub(crate) amplía la visibilidad a todo el crate, pero mantiene el ítem oculto para usuarios externos de una librería.",
        task: "Compara qué función puede llamarse desde fuera del módulo y qué función permanece privada.",
        example: "mod red {\n    pub fn conectar() {}\n    pub(crate) fn diagnostico() {}\n    fn secreto() {}\n}",
        tags: &["private", "pub", "pub(crate)"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás cómo Rust protege los ítems por defecto y cómo exponer únicamente lo que otros módulos necesitan.",
            steps: &[
                GuideStep {
                    heading: "1. Private by default",
                    example: Some("fn secreto() {}"),
                },
                GuideStep {
                    heading: "2. pub",
                    example: Some("pub fn conectar() {}"),
                },
                GuideStep {
                    heading: "3. pub(crate)",
                    example: Some("pub(crate) fn diagnostico() {}"),
                },
            ],
        }),
    },
    Challenge {
        title: "Paths & Imports",
        category: "Navigation",
        subtitle: "crate · self · super · use",
        explanation: "Una ruta indica el camino para llegar a un ítem dentro del árbol de módulos.\n\ncrate:: comienza en la raíz del crate y permite escribir una ruta absoluta dentro del proyecto.\n\nself:: representa el módulo actual y super:: sube al módulo padre.\n\nuse crea un acceso directo para no repetir una ruta larga cada vez que utilizas un ítem.",
        task: "Escribe una ruta completa y después crea un import con use para utilizar el mismo ítem de forma más clara.",
        example: "mod red {\n    pub fn conectar() {}\n}\n\nuse crate::red::conectar;\nconectar();",
        tags: &["crate::", "use", "as"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a recorrer el árbol de módulos mediante rutas y a simplificar su uso con imports.",
            steps: &[
                GuideStep {
                    heading: "1. Module Path",
                    example: Some("crate::red::conectar();"),
                },
                GuideStep {
                    heading: "2. crate::",
                    example: Some("use crate::red::conectar;"),
                },
                GuideStep {
                    heading: "3. self:: y super::",
                    example: Some("self::configurar();\nsuper::validar();"),
                },
                GuideStep {
                    heading: "4. use",
                    example: Some("use crate::red::conectar;\nconectar();"),
                },
            ],
        }),
    },
    Challenge {
        title: "Re-export & Public API",
        category: "API Design",
        subtitle: "pub use",
        explanation: "Una implementación puede vivir en módulos internos sin convertirse automáticamente en parte de la API pública.\n\nLa expresión pub use re-exporta un ítem desde otra ruta y crea una entrada pública más cómoda.\n\nEste patrón permite ofrecer una API limpia: el usuario importa lo importante sin conocer toda la estructura interna.",
        task: "Crea una entrada pública en la raíz y deja que la implementación permanezca dentro de un módulo interno.",
        example: "mod interno {\n    pub fn procesar() {}\n}\n\npub use interno::procesar;\n\nprocesar();",
        tags: &["pub use", "API", "Facade"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a ofrecer una API pública sencilla sin revelar la estructura interna de tu crate.",
            steps: &[
                GuideStep {
                    heading: "1. Internal Module",
                    example: Some("mod interno {\n    pub fn procesar() {}\n}"),
                },
                GuideStep {
                    heading: "2. pub use",
                    example: Some("pub use interno::procesar;"),
                },
                GuideStep {
                    heading: "3. Public API",
                    example: Some("use crate::procesar;\nprocesar();"),
                },
            ],
        }),
    },
    Challenge {
        title: "Module File Structure",
        category: "Architecture",
        subtitle: "src/",
        explanation: "La declaración mod nombre; le indica a Rust qué módulo debe buscar y conecta el código con un archivo o una carpeta dentro de src/.\n\nUn módulo puede vivir en un archivo como red.rs o tener submódulos dentro de una carpeta como red/.\n\nEn Rust moderno, colocar red.rs junto a la carpeta red/ suele ser más claro que utilizar mod.rs como archivo principal.",
        task: "Abre el explorador del proyecto y relaciona cada declaración mod nombre; con el archivo que Rust busca dentro de src/.",
        example: "src/\n├── main.rs\n├── red.rs\n└── red/\n    └── http.rs",
        tags: &["src/", "main.rs", "mod.rs"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte relacionarás las declaraciones mod con los archivos y carpetas que Rust busca dentro de src/.",
            steps: &[
                GuideStep {
                    heading: "1. mod y archivos",
                    example: Some("mod red;"),
                },
                GuideStep {
                    heading: "2. File Structure",
                    example: Some("src/red.rs\nsrc/red/http.rs"),
                },
                GuideStep {
                    heading: "3. Estructura moderna",
                    example: Some("src/\n├── main.rs\n├── red.rs\n└── red/\n    └── http.rs"),
                },
            ],
        }),
    },
    Challenge {
        title: "Evaluación",
        category: "Evaluación",
        subtitle: "5 preguntas",
        explanation: "La evaluación repasa los conceptos principales de Modules & Visibility.",
        task: "Responde correctamente las cinco preguntas para completar la sesión.",
        example: "",
        tags: &[],
        support: Support::NONE,
        kind: ChallengeKind::Quiz,
    },
];
