//! El currículo: cada submódulo es una sesión del curso.
//!
//! Una sesión implementa [`Session`] y se da de alta en [`SessionRegistry::new`].
//! El orden de esa lista es el orden del curso: la barra lateral, la barra
//! superior y el enrutado se generan a partir de ella.

pub mod common;

pub mod async_await;
pub mod closures;
pub mod compound_types;
pub mod concepts;
pub mod concurrency;
pub mod control_flow;
pub mod custom_types;
pub mod error_handling;
pub mod foundations;
pub mod generics;
pub mod iterators;
pub mod lifetimes;
pub mod memory;
pub mod modules;
pub mod smart_pointers;
pub mod testing;
pub mod traits;
pub mod workspaces;

use eframe::egui;

use crate::app::AppContext;
use crate::app::layout::navigation;

/// Identificador estable de una sesión. Cada módulo expone el suyo como `ID`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SessionId(pub &'static str);

/// Pestaña teórica de la barra superior: texto visible e índice que activa.
pub type Tab = (&'static str, usize);

/// Datos estáticos que describen una sesión ante el resto de la aplicación.
#[derive(Debug)]
pub struct SessionMeta {
    pub id: SessionId,
    /// Texto de la barra lateral.
    pub label: &'static str,
    /// Título de la barra superior.
    pub title: &'static str,
    /// Pestañas teóricas, en el orden en que se muestran.
    pub tabs: &'static [Tab],
    /// Índice de pestaña que abre el Code Lab.
    pub code_lab_tab: usize,
    /// Código con el que arranca el editor cuando no hay proyecto abierto.
    pub starter_code: &'static str,
}

/// Contrato que cumple cada sesión del curso.
///
/// La sesión es dueña de su propio estado (pestaña activa, respuestas,
/// simuladores) y solo recibe del exterior el [`AppContext`] compartido.
pub trait Session {
    fn meta(&self) -> &'static SessionMeta;

    fn active_tab(&self) -> usize;

    fn select_tab(&mut self, tab: usize);

    /// Dibuja el contenido de la pestaña activa en el panel central.
    fn show(&mut self, ui: &mut egui::Ui, app: &mut AppContext);

    /// Dibuja la barra superior. Por defecto: título, pestañas y Code Lab.
    fn show_top_nav(&mut self, ui: &mut egui::Ui, app: &mut AppContext) {
        if let Some(tab) = navigation::session_top_nav(ui, app, self.meta(), self.active_tab()) {
            self.select_tab(tab);
        }
    }

    /// Indica si la pestaña activa es el Code Lab (ocupa toda la ventana).
    fn in_code_lab(&self) -> bool {
        self.active_tab() == self.meta().code_lab_tab
    }

    /// Indica si la pestaña activa se dibuja siempre con la paleta oscura,
    /// aunque el usuario haya elegido el modo claro. Por defecto, el Code Lab.
    fn always_dark(&self) -> bool {
        self.in_code_lab()
    }
}

/// Etapa del curso a la que pertenece una sesión.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Fundamentos,
    Intermedio,
    Avanzado,
}

impl Level {
    pub fn label(self) -> &'static str {
        match self {
            Self::Fundamentos => "Fundamentos",
            Self::Intermedio => "Intermedio",
            Self::Avanzado => "Avanzado",
        }
    }
}

/// Una sesión tal como la ve la navegación: su número en el curso, su etapa
/// y sus metadatos.
#[derive(Clone, Copy, Debug)]
pub struct CourseEntry {
    /// Posición en el curso, empezando por 1.
    pub number: usize,
    pub level: Level,
    pub meta: &'static SessionMeta,
}

/// Las sesiones del curso, en orden.
pub struct SessionRegistry {
    sessions: Vec<(Level, Box<dyn Session>)>,
}

impl SessionRegistry {
    pub fn new() -> Self {
        Self {
            sessions: vec![
                (
                    Level::Fundamentos,
                    Box::<foundations::Foundations>::default(),
                ),
                (Level::Fundamentos, Box::<concepts::Concepts>::default()),
                (Level::Fundamentos, Box::<memory::Memory>::default()),
                (Level::Fundamentos, Box::<modules::Modules>::default()),
                (
                    Level::Fundamentos,
                    Box::<compound_types::CompoundTypes>::default(),
                ),
                (
                    Level::Fundamentos,
                    Box::<control_flow::ControlFlow>::default(),
                ),
                (Level::Intermedio, Box::<closures::Closures>::default()),
                (Level::Intermedio, Box::<iterators::Iterators>::default()),
                (
                    Level::Intermedio,
                    Box::<custom_types::CustomTypes>::default(),
                ),
                (
                    Level::Intermedio,
                    Box::<error_handling::ErrorHandling>::default(),
                ),
                (Level::Intermedio, Box::<generics::Generics>::default()),
                (Level::Intermedio, Box::<traits::Traits>::default()),
                (Level::Avanzado, Box::<lifetimes::Lifetimes>::default()),
                (Level::Avanzado, Box::<testing::Testing>::default()),
                (Level::Avanzado, Box::<workspaces::Workspaces>::default()),
                (
                    Level::Avanzado,
                    Box::<smart_pointers::SmartPointers>::default(),
                ),
                (Level::Avanzado, Box::<concurrency::Concurrency>::default()),
                (Level::Avanzado, Box::<async_await::AsyncAwait>::default()),
            ],
        }
    }

    /// Metadatos de todas las sesiones, en el orden del curso.
    pub fn metas(&self) -> impl Iterator<Item = &'static SessionMeta> + '_ {
        self.sessions.iter().map(|(_, session)| session.meta())
    }

    /// Las sesiones con su número y su etapa, en el orden del curso.
    pub fn entries(&self) -> impl Iterator<Item = CourseEntry> + '_ {
        self.sessions
            .iter()
            .enumerate()
            .map(|(index, (level, session))| CourseEntry {
                number: index + 1,
                level: *level,
                meta: session.meta(),
            })
    }

    /// La sesión que sigue a `id` en el curso, si la hay.
    pub fn next_after(&self, id: SessionId) -> Option<&'static SessionMeta> {
        let position = self.metas().position(|meta| meta.id == id)?;
        self.metas().nth(position + 1)
    }

    pub fn get_mut(&mut self, id: SessionId) -> Option<&mut (dyn Session + 'static)> {
        self.sessions
            .iter_mut()
            .find(|(_, session)| session.meta().id == id)
            .map(|(_, session)| session.as_mut())
    }
}

impl Default for SessionRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn course_has_three_levels_of_six_sessions_numbered_in_order() {
        let registry = SessionRegistry::new();
        let entries: Vec<_> = registry.entries().collect();
        assert_eq!(entries.len(), 18);
        for (index, entry) in entries.iter().enumerate() {
            assert_eq!(entry.number, index + 1);
            let esperado = match index {
                0..=5 => Level::Fundamentos,
                6..=11 => Level::Intermedio,
                _ => Level::Avanzado,
            };
            assert_eq!(entry.level, esperado, "sesión {}", entry.meta.label);
        }
    }

    #[test]
    fn next_session_follows_course_order_and_ends_at_the_last() {
        let registry = SessionRegistry::new();
        assert_eq!(
            registry.next_after(foundations::ID).map(|meta| meta.id),
            Some(concepts::ID)
        );
        assert!(registry.next_after(async_await::ID).is_none());
    }
}
