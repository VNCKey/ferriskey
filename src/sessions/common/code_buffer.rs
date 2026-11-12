use std::sync::{Arc, Mutex};

/// Salida de un proceso que un hilo en segundo plano va rellenando.
pub type SharedOutput = Arc<Mutex<String>>;

/// Código editable junto con la salida de su última ejecución.
#[derive(Clone, Debug, Default)]
pub struct CodeBuffer {
    pub code: String,
    pub output: SharedOutput,
}

impl CodeBuffer {
    pub fn with_code(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            output: SharedOutput::default(),
        }
    }
}
