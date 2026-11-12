use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_RUN_ID: AtomicU64 = AtomicU64::new(0);

struct TemporaryRun {
    directory: PathBuf,
}

impl TemporaryRun {
    fn create() -> std::io::Result<Self> {
        let sequence = NEXT_RUN_ID.fetch_add(1, Ordering::Relaxed);
        let directory =
            std::env::temp_dir().join(format!("ferrispe-{}-{sequence}", std::process::id()));
        std::fs::create_dir(&directory)?;
        Ok(Self { directory })
    }
}

impl Drop for TemporaryRun {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.directory);
    }
}

/// Prepara un proyecto Cargo con `codigo` y ejecuta `f` dentro de él. Usa el
/// proyecto indicado si existe; si no, crea uno temporal que se borra al terminar.
pub(crate) fn en_proyecto<T>(
    codigo: &str,
    project_dir: Option<&std::path::Path>,
    f: impl FnOnce(&std::path::Path) -> T,
) -> Result<T, String> {
    if let Some(dir) = project_dir
        && dir.exists()
    {
        let main_rs = dir.join("src/main.rs");
        let lib_rs = dir.join("src/lib.rs");
        let target_file = if main_rs.exists() {
            main_rs
        } else if lib_rs.exists() {
            lib_rs
        } else {
            main_rs
        };

        if let Some(parent) = target_file.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        std::fs::write(&target_file, codigo)
            .map_err(|e| format!("Error guardando cambios en disco: {e}"))?;
        return Ok(f(dir));
    }

    // Sin proyecto físico válido: plantilla Cargo temporal.
    let run =
        TemporaryRun::create().map_err(|e| format!("Error creando directorio temporal: {e}"))?;
    Command::new("cargo")
        .args(["init", "--bin", "--quiet"])
        .current_dir(&run.directory)
        .output()
        .map_err(|e| format!("Error inicializando proyecto cargo temporal: {e}"))?;
    std::fs::write(run.directory.join("src/main.rs"), codigo)
        .map_err(|e| format!("Error escribiendo código fuente: {e}"))?;
    Ok(f(&run.directory))
}

pub(crate) fn ejecutar_codigo_cargo_run(
    codigo: &str,
    project_dir: Option<&std::path::Path>,
) -> String {
    let result = en_proyecto(codigo, project_dir, |dir| {
        Command::new("cargo").arg("run").current_dir(dir).output()
    });
    match result {
        Err(message) => message,
        Ok(Err(e)) => format!("Error ejecutando 'cargo run': {e}"),
        Ok(Ok(output)) => {
            format_cargo_process_output(&output.stdout, &output.stderr, output.status.success())
        }
    }
}

fn format_cargo_process_output(stdout: &[u8], stderr: &[u8], success: bool) -> String {
    let stdout_str = String::from_utf8_lossy(stdout);
    let stderr_str = String::from_utf8_lossy(stderr);
    let mut result = String::new();

    if !stderr_str.is_empty() {
        result.push_str(&stderr_str);
        if !result.ends_with('\n') {
            result.push('\n');
        }
    }

    if !stdout_str.is_empty() {
        result.push_str(&stdout_str);
    }

    if result.trim().is_empty() {
        if success {
            "El programa terminó exitosamente sin salidas.".to_owned()
        } else {
            "El proceso terminó con error sin salidas adicionales.".to_owned()
        }
    } else {
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temporary_runs_use_distinct_directories_and_clean_up() {
        let first = TemporaryRun::create().expect("se crea el primer directorio");
        let second = TemporaryRun::create().expect("se crea el segundo directorio");
        assert_ne!(first.directory, second.directory);

        let first_path = first.directory.clone();
        assert!(first_path.is_dir());
        drop(first);
        assert!(!first_path.exists());
    }
}
