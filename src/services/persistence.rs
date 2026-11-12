use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::core::ai::AiSettings;
use crate::core::error::{AppError, AppResult};
use crate::core::preferences::{EditorOptions, ThemeMode};
use crate::core::progress::Progress;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SessionSnapshot {
    pub selected_project: Option<String>,
    pub selected_file: Option<String>,
    /// Ausente en sesiones guardadas antes de existir el modo claro.
    #[serde(default)]
    pub theme: ThemeMode,
    /// Ausente en sesiones guardadas antes de existir el progreso.
    #[serde(default)]
    pub progress: Progress,
    /// Ayudas visuales del editor del Code Lab.
    #[serde(default)]
    pub editor: EditorOptions,
    /// Ajustes del profesor IA (la clave API va aparte).
    #[serde(default)]
    pub ai: AiSettings,
}

const SESSION_FILE: &str = "session.json";

fn session_path_for(app_name: &str) -> Option<PathBuf> {
    directories::ProjectDirs::from("com", app_name, app_name)
        .map(|dirs| dirs.config_dir().join(SESSION_FILE))
}

fn session_path() -> Option<PathBuf> {
    session_path_for("FerrisPE")
}

/// Sesión guardada cuando la aplicación se llamaba FerrisKey.
fn legacy_session_path() -> Option<PathBuf> {
    session_path_for("FerrisKey")
}

/// Lee la última sesión. Si aún no hay ninguna con el nombre actual, recupera
/// la que dejó la versión anterior de la aplicación.
pub fn load_session() -> AppResult<SessionSnapshot> {
    let path = [session_path(), legacy_session_path()]
        .into_iter()
        .flatten()
        .find(|path| path.is_file());
    let Some(path) = path else {
        return Ok(SessionSnapshot::default());
    };

    let content = std::fs::read_to_string(path)
        .map_err(|source| AppError::io("leer la sesión guardada", source))?;
    serde_json::from_str(&content).map_err(|error| AppError::Serialization(error.to_string()))
}

pub fn save_session(snapshot: &SessionSnapshot) -> AppResult<()> {
    let Some(path) = session_path() else {
        return Ok(());
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|source| AppError::io("crear la carpeta de configuración", source))?;
    }
    let content = serde_json::to_string_pretty(snapshot)
        .map_err(|error| AppError::Serialization(error.to_string()))?;
    std::fs::write(path, content).map_err(|source| AppError::io("guardar la sesión", source))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::SessionSnapshot;

    #[test]
    fn a_session_saved_before_progress_existed_still_loads() {
        let old = r#"{"selected_project":"hola","selected_file":"src/main.rs","theme":"Papel"}"#;
        let snapshot: SessionSnapshot = serde_json::from_str(old).expect("sesión antigua");
        assert_eq!(snapshot.selected_project.as_deref(), Some("hola"));
        assert!(!snapshot.progress.is_done("lifetimes", 0));
        assert_eq!(
            snapshot.editor,
            crate::core::preferences::EditorOptions::default()
        );
    }
}
