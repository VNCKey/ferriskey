use syntect::highlighting::ThemeSet;
use syntect::parsing::SyntaxSet;

use crate::core::preferences::EditorOptions;
use crate::ui::code_editor::{cargar_syntax_set, cargar_temas};

pub struct EditorState {
    pub options: EditorOptions,
    pub syntax_set: SyntaxSet,
    pub theme_set: ThemeSet,
    pub project_editor_path: Option<String>,
    pub project_editor_code: String,
    pub project_editor_status: String,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            options: EditorOptions::default(),
            syntax_set: cargar_syntax_set(),
            theme_set: cargar_temas(),
            project_editor_path: None,
            project_editor_code: String::new(),
            project_editor_status: String::new(),
        }
    }
}
