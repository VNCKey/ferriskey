use crate::app::AppContext;
mod code_lab;
mod macros;
pub mod mutabilidad;
pub mod primitivos;
mod primitivos_tab;

use crate::app::layout::navigation;
use crate::sessions::common::code_lab::CodeLab;
use crate::sessions::{Session, SessionId, SessionMeta};
pub use crate::tools::terminal::mostrar_componente_terminal_3_modos;

pub const ID: SessionId = SessionId("concepts");

/// Retos del Code Lab de esta sesión: título y si es una evaluación.
const TITULOS_RETOS: [(&str, bool); 8] = [
    ("Variables paso a paso", false),
    ("Macros", false),
    ("Blocks y Scope", false),
    ("Statements y Expressions", false),
    ("Data Types", false),
    ("Comments y Docs", false),
    ("Functions", false),
    ("Evaluación", true),
];

const TAB_CODE_LAB: usize = 0;
pub(crate) const TAB_DATA_TYPES: usize = 4;
const TAB_MACROS: usize = 5;
const TAB_CORE: usize = 7;

static META: SessionMeta = SessionMeta {
    id: ID,
    label: "Conceptos",
    title: "Conceptos de Rust",
    tabs: &[
        ("Core", TAB_CORE),
        ("Data Types", TAB_DATA_TYPES),
        ("Macros", TAB_MACROS),
    ],
    code_lab_tab: TAB_CODE_LAB,
    starter_code: "",
};

#[derive(Debug)]
pub struct Concepts {
    tab: usize,
    code_lab: CodeLab,
    quiz: [Option<usize>; 15],
    /// Categoría seleccionada en la pestaña Data Types.
    primitive_category: usize,
}

impl Default for Concepts {
    fn default() -> Self {
        Self {
            tab: TAB_CORE,
            code_lab: CodeLab::default(),
            quiz: [None; 15],
            primitive_category: 0,
        }
    }
}

impl Session for Concepts {
    fn meta(&self) -> &'static SessionMeta {
        &META
    }

    fn active_tab(&self) -> usize {
        self.tab
    }

    fn select_tab(&mut self, tab: usize) {
        self.tab = tab;
    }

    fn show_top_nav(&mut self, ui: &mut egui::Ui, app: &mut AppContext) {
        if let Some(tab) = navigation::session_top_nav(ui, app, &META, self.tab) {
            self.tab = tab;
            if tab == TAB_CODE_LAB {
                // El Code Lab arranca con el editor despejado y las instrucciones listas.
            }
        }
    }

    fn show(&mut self, ui: &mut egui::Ui, app: &mut AppContext) {
        match self.tab {
            TAB_CODE_LAB => {
                let Self { tab, quiz, .. } = self;
                self.code_lab.show_custom(
                    ui,
                    app,
                    ID.0,
                    &TITULOS_RETOS,
                    |ui, app, step, orange, cyan| {
                        mostrar_retos_conceptos_drawer(ui, app, step, tab, quiz, orange, cyan);
                    },
                );
            }
            TAB_DATA_TYPES => {
                mostrar_contenido_tipos_primitivos(ui, app, &mut self.primitive_category);
            }
            TAB_MACROS => {
                egui::ScrollArea::vertical()
                    .id_salt("conceptos_macros_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| mostrar_contenido_macros(ui, app));
            }
            _ => {
                egui::ScrollArea::vertical()
                    .id_salt("conceptos_core_mechanics_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| mutabilidad::mostrar(ui, app));
            }
        }
    }
}

use crate::sessions::concepts::code_lab::mostrar_retos_conceptos_drawer;
use crate::sessions::concepts::macros::mostrar_contenido_macros;
use crate::sessions::concepts::primitivos_tab::mostrar_contenido_tipos_primitivos;
