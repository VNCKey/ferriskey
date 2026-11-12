use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Carpeta de la aplicación dentro de Documentos.
const APP_DIR: &str = "FerrisPE";
/// Nombre anterior de la aplicación; solo se usa para migrar sus carpetas.
const LEGACY_APP_DIR: &str = "FerrisKey";
const PROJECTS_DIR: &str = "Projects";

/// Carpeta bajo la que se guardan los datos visibles del usuario.
///
/// `directories` elige Documentos y el separador correcto para Linux, macOS y
/// Windows. Las pruebas usan una carpeta temporal para no tocar la real.
fn documents_root() -> PathBuf {
    if cfg!(test) {
        return env::temp_dir().join("ferrispe-tests");
    }

    directories::UserDirs::new()
        .and_then(|dirs| dirs.document_dir().map(Path::to_path_buf))
        .or_else(|| directories::BaseDirs::new().map(|dirs| dirs.home_dir().to_path_buf()))
        .or_else(|| env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Devuelve la carpeta visible donde FerrisPE guarda los proyectos creados
/// desde su terminal.
pub fn projects_dir() -> PathBuf {
    documents_root().join(APP_DIR).join(PROJECTS_DIR)
}

/// Crea la carpeta de proyectos si es posible y devuelve su ruta.
pub fn ensure_projects_dir() -> PathBuf {
    let projects = projects_dir();
    if let Err(error) = std::fs::create_dir_all(&projects) {
        tracing::warn!(%error, "No se pudo crear la carpeta de proyectos");
    }
    projects
}

/// Trae a la carpeta actual los proyectos creados cuando la aplicación se
/// llamaba FerrisKey. Se ejecuta una vez al arrancar.
pub fn migrate_legacy_projects() {
    let legacy = documents_root().join(LEGACY_APP_DIR).join(PROJECTS_DIR);
    let moved = move_missing_entries(&legacy, &ensure_projects_dir());
    if moved > 0 {
        tracing::info!(moved, "Proyectos migrados desde la carpeta de FerrisKey");
    }
}

/// Mueve a `to` cada entrada de `from` que todavía no exista allí y devuelve
/// cuántas movió. Nunca sobrescribe: ante un conflicto deja el original.
fn move_missing_entries(from: &Path, to: &Path) -> usize {
    let Ok(entries) = std::fs::read_dir(from) else {
        return 0;
    };

    entries
        .flatten()
        .filter(|entry| {
            let target = to.join(entry.file_name());
            !target.exists() && std::fs::rename(entry.path(), target).is_ok()
        })
        .count()
}

/// Devuelve el directorio personal del usuario con el convenio del sistema.
pub fn home_dir() -> PathBuf {
    directories::BaseDirs::new()
        .map(|dirs| dirs.home_dir().to_path_buf())
        .or_else(|| env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Selecciona el directorio inicial de la terminal usando la misma ruta en
/// desarrollo y producción: `Documentos/FerrisPE/Projects`.
pub fn initial_terminal_dir() -> PathBuf {
    let projects = ensure_projects_dir();
    if projects.is_dir() {
        projects
    } else {
        env::current_dir().unwrap_or(projects)
    }
}

/// Construye el shell apropiado para el sistema operativo actual.
///
/// En sistemas Unix respeta el shell configurado por el usuario (`$SHELL`) y
/// usa `sh` como respaldo. En Windows usa el PowerShell incluido en el sistema.
pub fn shell_command(command: &str) -> Command {
    #[cfg(target_os = "windows")]
    {
        let mut process = Command::new("powershell.exe");
        process.args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            command,
        ]);
        process
    }

    #[cfg(not(target_os = "windows"))]
    {
        let shell = env::var_os("SHELL").unwrap_or_else(|| OsString::from("sh"));
        let mut process = Command::new(shell);
        process.args(["-c", command]);
        process
    }
}

/// Construye un prompt que representa al usuario, equipo y ruta reales.
pub fn terminal_prompt(cwd: &Path) -> String {
    let user = env::var("USERNAME")
        .or_else(|_| env::var("USER"))
        .unwrap_or_else(|_| "usuario".to_owned());
    let host = env::var("COMPUTERNAME")
        .or_else(|_| env::var("HOSTNAME"))
        .unwrap_or_else(|_| "equipo".to_owned());
    let path = display_path(cwd);
    let prompt_end = if cfg!(target_os = "windows") {
        ">"
    } else {
        "$"
    };

    format!("{user}@{host}:{path}{prompt_end}")
}

/// Devuelve la ruta del ejecutable que Cargo genera para un paquete binario.
/// Cargo añade `.exe` en Windows y no añade extensión en Unix/macOS.
pub fn cargo_binary_path(project_dir: &Path, profile: &str, package_name: &str) -> PathBuf {
    let executable_name = if cfg!(target_os = "windows") {
        format!("{package_name}.exe")
    } else {
        package_name.to_owned()
    };

    project_dir
        .join("target")
        .join(profile)
        .join(executable_name)
}

fn display_path(path: &Path) -> String {
    let home = home_dir();

    if path == home {
        return "~".to_owned();
    }

    if let Ok(relative) = path.strip_prefix(&home) {
        if relative.as_os_str().is_empty() {
            "~".to_owned()
        } else {
            format!("~{}{}", std::path::MAIN_SEPARATOR, relative.display())
        }
    } else {
        path.display().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::move_missing_entries;

    #[test]
    fn migration_moves_only_entries_that_do_not_exist_yet() {
        let root = std::env::temp_dir().join(format!("ferrispe-migration-{}", std::process::id()));
        let (from, to) = (root.join("old"), root.join("new"));
        std::fs::create_dir_all(from.join("solo_antiguo")).unwrap();
        std::fs::create_dir_all(from.join("repetido")).unwrap();
        std::fs::create_dir_all(to.join("repetido")).unwrap();

        assert_eq!(move_missing_entries(&from, &to), 1);
        assert!(to.join("solo_antiguo").is_dir());
        assert!(
            from.join("repetido").is_dir(),
            "no sobrescribe ni borra conflictos"
        );
        assert_eq!(move_missing_entries(&root.join("no_existe"), &to), 0);

        std::fs::remove_dir_all(root).unwrap();
    }
}
