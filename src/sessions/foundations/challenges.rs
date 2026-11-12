//! Retos del Code Lab de la sesión 1.

use super::extras;
use crate::sessions::common::code_lab::{Challenge, ChallengeKind, Guide, GuideStep, Support};

pub const CHALLENGES: &[Challenge] = &[
    Challenge {
        title: "Instalar y verificar",
        category: "Fácil",
        subtitle: "Toolchain y Cargo",
        explanation: "En Linux y macOS pega este comando en una terminal y sigue las instrucciones. En Windows descarga `rustup-init.exe` desde rust-lang.org/tools/install y, si el instalador lo pide, añade las herramientas de C++ de Visual Studio (Build Tools).\n\nAbre la terminal integrada de FerrisPE y ejecuta estos dos comandos. Cada uno debe imprimir un número de versión; si no, reinicia la terminal para que se actualice el `PATH`.\n\n`cargo new` crea una carpeta con un `Cargo.toml` y un `src/main.rs`. Un proyecto con `main.rs` es un crate binario: compila a un programa ejecutable. Con `--lib` crearías una librería.",
        task: "Instala Rust, comprueba las dos versiones y crea el proyecto `hola` con `cargo new hola`. Después selecciónalo en el selector de proyectos de arriba.",
        example: "",
        tags: &["rustup", "cargo new", "versión"],
        support: Support {
            hints: &[
                "Los comandos se escriben en la terminal, no en el editor.",
                "Si `cargo` no se reconoce, cierra la terminal y ábrela de nuevo.",
                "El proyecto se crea en la carpeta donde estés: `cargo new hola`.",
            ],
            extra: Some(extras::terminal),
            ..Support::NONE
        },
        kind: ChallengeKind::Guided(Guide {
            intro: "Rust se instala y se actualiza con una herramienta llamada `rustup`. Al terminar tendrás `rustc` (el compilador) y `cargo` (el gestor de proyectos).",
            steps: &[
                GuideStep {
                    heading: "1. Instala rustup",
                    example: Some("curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"),
                },
                GuideStep {
                    heading: "2. Verifica la instalación",
                    example: Some("rustc --version\ncargo --version"),
                },
                GuideStep {
                    heading: "3. Crea tu primer proyecto",
                    example: Some("cargo new hola\ncd hola"),
                },
            ],
        }),
    },
    Challenge {
        title: "Tu primer programa",
        category: "Fácil",
        subtitle: "fn main y println!",
        explanation: "Cuando el programa arranca, Rust ejecuta lo que hay entre las llaves de `main`. Aquí está vacía, así que no haría nada.\n\n`println!` escribe una línea en la pantalla. El `!` indica que es una macro y no una función normal; los detalles llegan en la sesión 2.\n\n`cargo run` compila el programa (compile time) y después lo ejecuta (run time). También puedes pulsar Ejecutar, arriba.",
        task: "Haz que el programa imprima exactamente `¡Hola, FerrisPE!` y pulsa Comprobar.",
        example: "fn main() {\n    println!(\"Hola, mundo\");\n}",
        tags: &["fn main", "println!", "cargo run"],
        support: Support {
            hints: &[
                "Cambia el texto que hay entre las comillas.",
                "El texto va dentro de `println!(\"…\");`, con los signos de exclamación incluidos.",
                "La línea completa es `println!(\"¡Hola, FerrisPE!\");`.",
            ],
            solution: Some("fn main() {\n    println!(\"¡Hola, FerrisPE!\");\n}\n"),
            criteria: &["Compila sin errores", "Imprime ¡Hola, FerrisPE!"],
            starter_code: "fn main() {\n    println!(\"Hola, mundo\");\n}\n",
            expects: Some("¡Hola, FerrisPE!"),
            extra: None,
        },
        kind: ChallengeKind::Guided(Guide {
            intro: "Todo programa de Rust empieza en una función llamada `main`. Vas a ejecutar uno y a cambiar lo que imprime.",
            steps: &[
                GuideStep {
                    heading: "1. La función main",
                    example: Some("fn main() {\n}"),
                },
                GuideStep {
                    heading: "2. Imprimir con println!",
                    example: Some("println!(\"Hola, mundo\");"),
                },
                GuideStep {
                    heading: "3. Compilar y ejecutar",
                    example: Some("cargo run"),
                },
            ],
        }),
    },
    Challenge {
        title: "Cargo.toml y dependencias",
        category: "Fácil",
        subtitle: "El manifiesto del proyecto",
        explanation: "`name` es el nombre del paquete; `version` sigue SemVer (MAJOR.MINOR.PATCH); `edition` elige la edición del lenguaje. Hay más campos opcionales, como `description` o `license`, que solo importan al publicar.\n\nUn crate es una librería publicada en crates.io. `cargo add` escribe la dependencia por ti en `[dependencies]`.\n\nCargo descarga la librería la primera vez que compilas y guarda las versiones exactas en `Cargo.lock`. No edites ese archivo a mano.",
        task: "Añade `rand` a tu proyecto con `cargo add rand` y comprueba que aparece en `[dependencies]`.",
        example: "",
        tags: &["Cargo.toml", "cargo add", "crates.io"],
        support: Support {
            hints: &[
                "`cargo add` se ejecuta en la terminal, dentro de la carpeta del proyecto.",
                "Después pulsa «Mostrar Cargo.toml» para ver el cambio.",
            ],
            extra: Some(extras::manifiesto),
            ..Support::NONE
        },
        kind: ChallengeKind::Guided(Guide {
            intro: "Cada proyecto tiene un archivo `Cargo.toml`, su manifiesto: dice cómo se llama el paquete y de qué librerías depende.",
            steps: &[
                GuideStep {
                    heading: "1. La sección [package]",
                    example: Some(
                        "[package]\nname = \"hola\"\nversion = \"0.1.0\"\nedition = \"2024\"",
                    ),
                },
                GuideStep {
                    heading: "2. Añadir una dependencia",
                    example: Some("cargo add rand"),
                },
                GuideStep {
                    heading: "3. El resultado",
                    example: Some("[dependencies]\nrand = \"0.9\""),
                },
            ],
        }),
    },
    Challenge {
        title: "Debug vs Release",
        category: "Fácil",
        subtitle: "Dos formas de compilar",
        explanation: "Deja el ejecutable en `target/debug/`. Es el modo por defecto y el que usas mientras desarrollas.\n\nDeja el ejecutable en `target/release/`. El compilador optimiza más, así que tarda más en compilar y el programa suele ejecutarse bastante más rápido; mídelo con tu propio programa.\n\nRevisa el código sin generar el ejecutable. Es mucho más rápido, y es lo que FerrisPE usa para marcar los errores en el editor.",
        task: "Ejecuta `cargo build` y `cargo build --release` en tu proyecto y compara el tamaño de los dos ejecutables con el analizador.",
        example: "",
        tags: &["cargo build", "--release", "target/"],
        support: Support {
            hints: &[
                "Los dos comandos se ejecutan en la terminal, dentro del proyecto.",
                "Cuando termine cada uno, el analizador marcará ese perfil como «Disponible».",
            ],
            extra: Some(extras::analizador),
            ..Support::NONE
        },
        kind: ChallengeKind::Guided(Guide {
            intro: "Cargo compila de dos maneras: en modo debug, rápido de compilar y con información para depurar; o en modo release, más lento de compilar pero optimizado.",
            steps: &[
                GuideStep {
                    heading: "1. Compilar en debug",
                    example: Some("cargo build"),
                },
                GuideStep {
                    heading: "2. Compilar en release",
                    example: Some("cargo build --release"),
                },
                GuideStep {
                    heading: "3. Solo comprobar",
                    example: Some("cargo check"),
                },
            ],
        }),
    },
    Challenge {
        title: "Toolchain y versiones",
        category: "Fácil",
        subtitle: "rustup y rust-toolchain.toml",
        explanation: "`stable` es el canal del día a día y se actualiza cada seis semanas; `beta` y `nightly` adelantan novedades. `rustup show` dice cuál tienes activo.\n\nDescarga la última versión estable. Conviene hacerlo de vez en cuando.\n\nUn archivo `rust-toolchain.toml` en la raíz del proyecto hace que todo el equipo compile con el mismo canal. `components` añade herramientas como rustfmt y clippy.",
        task: "Ejecuta `rustup show` para ver qué toolchain tienes activo y crea un `rust-toolchain.toml` en tu proyecto.",
        example: "",
        tags: &["rustup", "stable", "rust-toolchain.toml"],
        support: Support {
            hints: &[
                "`rustup show` se ejecuta en la terminal.",
                "El archivo `rust-toolchain.toml` va en la raíz, junto a `Cargo.toml`.",
            ],
            extra: Some(extras::toolchain),
            ..Support::NONE
        },
        kind: ChallengeKind::Guided(Guide {
            intro: "Rust se publica en tres canales y tú decides cuál usa cada proyecto.",
            steps: &[
                GuideStep {
                    heading: "1. Los canales",
                    example: Some("rustup show\nrustup toolchain list"),
                },
                GuideStep {
                    heading: "2. Actualizar",
                    example: Some("rustup update"),
                },
                GuideStep {
                    heading: "3. Fijar el toolchain del proyecto",
                    example: Some(
                        "[toolchain]\nchannel = \"stable\"\ncomponents = [\"rustfmt\", \"clippy\"]",
                    ),
                },
            ],
        }),
    },
    Challenge {
        title: "Evaluación",
        category: "Evaluación",
        subtitle: "5 preguntas",
        explanation: "Repasa rustup, `cargo new`, el manifiesto, `cargo check` y el toolchain del proyecto.",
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
