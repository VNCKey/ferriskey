use std::collections::HashMap;

use crate::app::router::Route;
use crate::sessions::common::CodeBuffer;
use crate::sessions::{SessionId, SessionMeta};

/// Búfer de práctica de cada sesión: lo que el editor muestra cuando no hay
/// ningún proyecto de Cargo abierto.
#[derive(Debug, Default)]
pub struct ScratchBuffers {
    by_session: HashMap<SessionId, CodeBuffer>,
    /// Búfer para las rutas que no pertenecen a ninguna sesión.
    fallback: CodeBuffer,
}

impl ScratchBuffers {
    /// Crea un búfer por sesión, precargado con su código inicial.
    pub fn new(metas: impl IntoIterator<Item = &'static SessionMeta>) -> Self {
        Self {
            by_session: metas
                .into_iter()
                .map(|meta| (meta.id, CodeBuffer::with_code(meta.starter_code)))
                .collect(),
            fallback: CodeBuffer::default(),
        }
    }

    pub fn get(&self, route: Route) -> &CodeBuffer {
        route
            .session()
            .and_then(|id| self.by_session.get(&id))
            .unwrap_or(&self.fallback)
    }

    pub fn get_mut(&mut self, route: Route) -> &mut CodeBuffer {
        route
            .session()
            .and_then(|id| self.by_session.get_mut(&id))
            .unwrap_or(&mut self.fallback)
    }
}
