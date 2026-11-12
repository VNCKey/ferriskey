//! Claves API del estudiante. Van en un archivo propio, con permisos solo de
//! lectura y escritura para su usuario, y nunca en `session.json`.

use std::path::PathBuf;

use crate::core::ai::ApiProvider;
use crate::core::error::{AppError, AppResult};

fn key_path(provider: ApiProvider) -> Option<PathBuf> {
    directories::ProjectDirs::from("com", "FerrisPE", "FerrisPE").map(|dirs| {
        dirs.config_dir()
            .join(format!("clave_{}.txt", provider.key_name()))
    })
}

/// La clave guardada para `provider`, si hay.
pub fn load_key(provider: ApiProvider) -> Option<String> {
    let text = std::fs::read_to_string(key_path(provider)?).ok()?;
    let key = text.trim();
    (!key.is_empty()).then(|| key.to_owned())
}

pub fn save_key(provider: ApiProvider, key: &str) -> AppResult<()> {
    let Some(path) = key_path(provider) else {
        return Err(AppError::Serialization(
            "No hay carpeta de configuración".into(),
        ));
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|source| AppError::io("crear la carpeta de configuración", source))?;
    }
    write_private(&path, key.trim()).map_err(|source| AppError::io("guardar la clave API", source))
}

pub fn delete_key(provider: ApiProvider) {
    if let Some(path) = key_path(provider) {
        let _ = std::fs::remove_file(path);
    }
}

#[cfg(unix)]
fn write_private(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(text.as_bytes())
}

#[cfg(not(unix))]
fn write_private(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    std::fs::write(path, text)
}
