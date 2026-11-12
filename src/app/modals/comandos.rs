/// Comandos de referencia que se listan en la ventana de configuración.
pub const COMANDOS_TALLER: &[(&str, &str)] = &[
    (
        "rustup show",
        "Muestra el toolchain activo y los destinos instalados.",
    ),
    ("rustc --version", "Comprueba la versión del compilador."),
    ("cargo --version", "Comprueba la versión de Cargo."),
    ("cargo new mi_proyecto", "Crea un nuevo proyecto binario."),
    (
        "cargo check",
        "Comprueba el código rápidamente sin generar el ejecutable final.",
    ),
    ("cargo run", "Compila y ejecuta el programa."),
    (
        "cargo build",
        "Construye el proyecto y deja el resultado en target/.",
    ),
    ("cargo test", "Compila y ejecuta las pruebas."),
    ("cargo fmt", "Aplica el formato estándar de Rust."),
    (
        "cargo clippy",
        "Analiza el código y propone mejoras idiomáticas.",
    ),
    (
        "cargo doc --open",
        "Genera la documentación y la abre en el navegador.",
    ),
    (
        "cargo expand",
        "Expande macros; requiere instalar cargo-expand.",
    ),
];
