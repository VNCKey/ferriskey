//! Preferencias del usuario que se recuerdan entre sesiones.

use serde::{Deserialize, Serialize};

/// Modo de apariencia elegido por el usuario.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    /// Oscuro: azul noche desaturado con acento naranja.
    #[default]
    NocheRust,
    /// Claro: blanco cálido con tinta oscura y acento óxido.
    Papel,
}

impl ThemeMode {
    /// Nombre que ve el usuario.
    pub fn label(self) -> &'static str {
        match self {
            Self::NocheRust => "Noche Rust",
            Self::Papel => "Papel",
        }
    }

    /// El otro modo.
    pub fn toggled(self) -> Self {
        match self {
            Self::NocheRust => Self::Papel,
            Self::Papel => Self::NocheRust,
        }
    }
}
