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

/// Ayudas visuales del editor del Code Lab. Todas vienen activadas.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorOptions {
    /// Resalta la línea donde está el cursor.
    #[serde(default = "activada")]
    pub current_line: bool,
    /// Líneas verticales en cada nivel de sangría.
    #[serde(default = "activada")]
    pub indent_guides: bool,
    /// Un color por nivel de paréntesis, corchetes y llaves.
    #[serde(default = "activada")]
    pub rainbow_brackets: bool,
}

fn activada() -> bool {
    true
}

impl Default for EditorOptions {
    fn default() -> Self {
        Self {
            current_line: true,
            indent_guides: true,
            rainbow_brackets: true,
        }
    }
}
