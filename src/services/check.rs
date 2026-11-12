//! Comprobación del código del estudiante con `cargo check` (y, si hace
//! falta, `cargo run`) fuera del hilo de la interfaz.

use std::path::Path;

use crate::core::diagnostic::{Diagnostic, parse_cargo_json};
use crate::services::{process, runner};

/// Resultado de una comprobación.
#[derive(Debug, Default)]
pub struct CheckReport {
    pub diagnostics: Vec<Diagnostic>,
    /// `true` si el código compila (puede tener avisos).
    pub compiled: bool,
    /// Salida del programa, solo si se pidió ejecutarlo y compiló.
    pub program_output: Option<String>,
    /// Fallo al preparar o lanzar Cargo (no un error del código).
    pub failure: Option<String>,
}

/// Comprueba `code` en el proyecto indicado (o en uno temporal). Con
/// `run_program` ejecuta además el programa cuando compila.
pub fn check_code(code: &str, project_dir: Option<&Path>, run_program: bool) -> CheckReport {
    let result = runner::en_proyecto(code, project_dir, |dir| {
        let output = match process::run_cargo(&["check", "--message-format=json", "--quiet"], dir) {
            Ok(output) => output,
            Err(error) => {
                return CheckReport {
                    failure: Some(format!("No se pudo ejecutar cargo check: {error}")),
                    ..CheckReport::default()
                };
            }
        };
        let stdout = process::captured_text(&output.stdout);
        let compiled = output.status.success();
        let program_output = (run_program && compiled).then(|| {
            process::run_cargo(&["run", "--quiet"], dir)
                .map(|run| process::captured_text(&run.stdout))
                .unwrap_or_default()
        });
        CheckReport {
            diagnostics: parse_cargo_json(&stdout),
            compiled,
            program_output,
            failure: None,
        }
    });
    result.unwrap_or_else(|failure| CheckReport {
        failure: Some(failure),
        ..CheckReport::default()
    })
}

#[cfg(test)]
mod tests {
    use super::check_code;
    use crate::core::diagnostic::Severity;

    /// Prueba de integración con la cadena de herramientas de Rust instalada.
    #[test]
    fn reports_unused_variables_and_compile_errors() {
        let warning = check_code("fn main() {\n    let sin_usar = 1;\n}\n", None, false);
        assert!(warning.compiled, "{warning:?}");
        assert!(
            warning
                .diagnostics
                .iter()
                .any(|d| d.severity == Severity::Warning && d.unused && d.line == 2),
            "{warning:?}"
        );

        let error = check_code("fn main() {\n    let x: u8 = \"hola\";\n}\n", None, false);
        assert!(!error.compiled);
        assert!(
            error
                .diagnostics
                .iter()
                .any(|d| d.severity == Severity::Error && d.line == 2),
            "{error:?}"
        );
    }

    #[test]
    fn runs_the_program_only_when_asked_and_it_compiles() {
        let code = "fn main() {\n    println!(\"hola\");\n}\n";
        let report = check_code(code, None, true);
        assert!(
            report
                .program_output
                .as_deref()
                .unwrap_or_default()
                .contains("hola")
        );
        assert!(check_code(code, None, false).program_output.is_none());
    }
}
