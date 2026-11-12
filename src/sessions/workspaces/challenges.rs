//! Retos del Code Lab de esta sesión.

use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Guide, GuideStep, Support};

pub const CHALLENGES: &[Challenge] = &[
    Challenge {
        title: "Package Structure",
        category: "Cargo & Workspaces",
        subtitle: "Separar librería y binarios",
        explanation: "Un paquete puede tener una librería reutilizable en `src/lib.rs` y uno o varios ejecutables en `src/main.rs` o `src/bin/`.",
        task: "Relaciona cada archivo con el tipo de código que debe contener y el comando de Cargo que lo ejecuta.",
        example: "src/
├── lib.rs
├── main.rs
└── bin/
    └── cli.rs",
        tags: &["src/", "lib.rs", "bin/"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a reconocer la estructura convencional de un Package de Cargo.",
            steps: &[
                GuideStep {
                    heading: "1. Cargo.toml",
                    example: Some("mi_proyecto/\n├── Cargo.toml\n└── src/"),
                },
                GuideStep {
                    heading: "2. lib.rs y main.rs",
                    example: Some("src/lib.rs\nsrc/main.rs"),
                },
                GuideStep {
                    heading: "3. src/bin/",
                    example: Some("src/bin/cli.rs\ncargo run --bin cli"),
                },
            ],
        }),
    },
    Challenge {
        title: "Features",
        category: "Cargo & Workspaces",
        subtitle: "Activar código opcional",
        explanation: "Las `Features` permiten elegir funcionalidades durante la compilación. Una dependencia opcional solo se incluye cuando una Feature la activa.",
        task: "Declara una Feature llamada `json` y relaciona la configuración con `#[cfg(feature = \"json\")]`.",
        example: "[features]
default = []
json = []

#[cfg(feature = \"json\")]
fn habilitar_json() {
    // Funcionalidad opcional
}",
        tags: &["[features]", "cfg", "optional"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a activar código opcional durante la compilación mediante Features.",
            steps: &[
                GuideStep {
                    heading: "1. [features]",
                    example: Some("[features]\njson = []"),
                },
                GuideStep {
                    heading: "2. cfg(feature)",
                    example: Some("#[cfg(feature = \"json\")]\nfn habilitar_json() {}"),
                },
                GuideStep {
                    heading: "3. Activar",
                    example: Some("cargo build --features json"),
                },
            ],
        }),
    },
    Challenge {
        title: "Workspace Members",
        category: "Cargo & Workspaces",
        subtitle: "Agrupar varios paquetes",
        explanation: "Un `Workspace` reúne varios paquetes relacionados bajo un `Cargo.toml` raíz. Los miembros comparten `target/` y normalmente un `Cargo.lock`.",
        task: "Crea un Workspace con un crate de dominio y otro de aplicación dentro de `crates/`.",
        example: "[workspace]
resolver = \"2\"
members = [
    \"crates/dominio\",
    \"crates/api\",
]",
        tags: &["[workspace]", "members", "resolver"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a agrupar varios paquetes bajo un Workspace común.",
            steps: &[
                GuideStep {
                    heading: "1. Workspace",
                    example: Some("[workspace]"),
                },
                GuideStep {
                    heading: "2. members",
                    example: Some("members = [\"crates/dominio\", \"crates/api\"]"),
                },
                GuideStep {
                    heading: "3. target compartido",
                    example: Some("# target/ y Cargo.lock compartidos"),
                },
            ],
        }),
    },
    Challenge {
        title: "Local Dependencies",
        category: "Cargo & Workspaces",
        subtitle: "Conectar paquetes propios",
        explanation: "Un paquete puede depender de otro miembro con una dependencia local `path`. Así la aplicación utiliza el código del crate de dominio sin publicarlo todavía.",
        task: "Añade una dependencia local desde `api` hacia `dominio` y deja claro qué paquete ofrece la API reutilizable.",
        example: "[dependencies]
dominio = { path = \"../dominio\" }",
        tags: &["path", "crate", "API"],
        support: Support::NONE,
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a conectar dos crates propios mediante una dependencia path.",
            steps: &[
                GuideStep {
                    heading: "1. crate vecino",
                    example: Some("[dependencies]"),
                },
                GuideStep {
                    heading: "2. path",
                    example: Some("dominio = { path = \"../dominio\" }"),
                },
                GuideStep {
                    heading: "3. API pública",
                    example: Some("use dominio::Entidad;"),
                },
            ],
        }),
    },
    Challenge {
        title: "Perfiles de compilación",
        category: "Cargo & Workspaces",
        subtitle: "Ajustar el modo release",
        explanation: "Cargo tiene un perfil por cada modo de compilación. Puedes ajustar el de `release` en `Cargo.toml` sin tocar tu código.\n\n`opt-level` va de 0 (sin optimizar) a 3 (máxima velocidad). `lto = true` deja que el compilador optimice entre crates, a costa de compilar más despacio; no viene activado por defecto.\n\nCon `codegen-units = 1` el compilador trabaja en una sola pieza: compila más despacio y a veces optimiza mejor. `strip = true` quita los símbolos de depuración y el ejecutable pesa menos.",
        task: "Añade un `[profile.release]` con `lto` y `strip` a tu `Cargo.toml`, compila con `cargo build --release` y compara el tamaño del ejecutable con el de antes. Mide siempre: el efecto depende de cada programa.",
        example: "[profile.release]
opt-level = 3
lto = true
codegen-units = 1
strip = true",
        tags: &["[profile.release]", "opt-level", "lto"],
        support: Support {
            hints: &[
                "Los perfiles se escriben en `Cargo.toml`, no en el código Rust.",
                "Compara con `cargo build --release` antes y después del cambio.",
            ],
            ..Support::NONE
        },
        kind: ChallengeKind::Guided(Guide {
            intro: "En esta parte aprenderás a ajustar cómo compila Cargo en modo release.",
            steps: &[
                GuideStep {
                    heading: "1. [profile.release]",
                    example: Some("[profile.release]"),
                },
                GuideStep {
                    heading: "2. opt-level y lto",
                    example: Some("opt-level = 3\nlto = true"),
                },
                GuideStep {
                    heading: "3. codegen-units y strip",
                    example: Some("codegen-units = 1\nstrip = true"),
                },
            ],
        }),
    },
    Challenge {
        title: "Evaluación",
        category: "Evaluación",
        subtitle: "5 preguntas",
        explanation: "Esta evaluación repasa la estructura de paquetes, Features, Workspaces y dependencias locales.",
        task: "Responde correctamente las cinco preguntas para completar la sesión.",
        example: "",
        tags: &[],
        support: Support::NONE,
        kind: ChallengeKind::Quiz,
    },
];
