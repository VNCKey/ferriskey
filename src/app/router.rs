//! Navegación de alto nivel de la aplicación.

use crate::sessions::SessionId;

/// Pantalla que ocupa el panel central.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Route {
    /// Pantalla de bienvenida.
    #[default]
    Landing,
    /// Resumen del progreso y acceso rápido para seguir.
    Panel,
    /// Una sesión del curso, identificada por su [`SessionId`].
    Session(SessionId),
    /// Contenido que todavía no forma parte del curso.
    ComingSoon,
}

impl Route {
    /// Devuelve la sesión activa, si la ruta apunta a una.
    pub fn session(self) -> Option<SessionId> {
        match self {
            Self::Session(id) => Some(id),
            Self::Landing | Self::Panel | Self::ComingSoon => None,
        }
    }
}
