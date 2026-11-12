//! Estado de la última comprobación del código (`cargo check`).

use std::sync::{Arc, Mutex};

use crate::core::diagnostic::Diagnostic;
use crate::services::check::CheckReport;

/// Reto que se está comprobando con el botón **Comprobar**.
#[derive(Clone, Copy, Debug)]
pub struct Target {
    pub session: &'static str,
    pub step: usize,
    pub total: usize,
    /// Texto que debe aparecer en la salida del programa.
    pub expects: Option<&'static str>,
}

/// Resultado de comprobar un reto.
#[derive(Clone, Debug)]
pub struct Verdict {
    pub session: &'static str,
    pub step: usize,
    pub total: usize,
    pub passed: bool,
    pub message: String,
}

struct Job {
    slot: Arc<Mutex<Option<CheckReport>>>,
    code: String,
    target: Option<Target>,
}

/// Última comprobación y la que está en marcha, si la hay.
#[derive(Default)]
pub struct CheckState {
    pub diagnostics: Vec<Diagnostic>,
    /// Código al que se refieren `diagnostics`; si el editor cambió, están desactualizados.
    pub checked_code: String,
    pub compiled: Option<bool>,
    pub running: bool,
    pub verdict: Option<Verdict>,
    job: Option<Job>,
}

impl CheckState {
    /// Prepara una comprobación y devuelve el hueco donde el hilo dejará el informe.
    pub fn start(
        &mut self,
        code: String,
        target: Option<Target>,
    ) -> Arc<Mutex<Option<CheckReport>>> {
        let slot = Arc::new(Mutex::new(None));
        self.running = true;
        self.job = Some(Job {
            slot: Arc::clone(&slot),
            code,
            target,
        });
        slot
    }

    /// El hilo no pudo arrancar: abandona la comprobación.
    pub fn abort(&mut self) {
        self.running = false;
        self.job = None;
    }

    /// Recoge el informe si el hilo ya terminó: `None` si sigue en marcha;
    /// `Some(veredicto)` al terminar, con veredicto solo si era de un reto.
    pub fn collect(&mut self) -> Option<Option<Verdict>> {
        let job = self.job.as_ref()?;
        let report = job.slot.lock().ok()?.take()?;
        let job = self.job.take()?;
        self.running = false;
        self.checked_code = job.code;
        self.compiled = Some(report.compiled);
        self.diagnostics = report.diagnostics;

        let Some(target) = job.target else {
            return Some(None);
        };
        let (passed, message) = judge(
            &report.failure,
            self.compiled == Some(true),
            report.program_output.as_deref(),
            target,
        );
        let verdict = Verdict {
            session: target.session,
            step: target.step,
            total: target.total,
            passed,
            message,
        };
        self.verdict = Some(verdict.clone());
        Some(Some(verdict))
    }

    /// Los avisos y errores solo valen mientras el código no haya cambiado.
    pub fn fresh_diagnostics(&self, code: &str) -> &[Diagnostic] {
        if self.checked_code == code {
            &self.diagnostics
        } else {
            &[]
        }
    }

    /// Veredicto del reto indicado, si ya se comprobó.
    pub fn verdict_for(&self, session: &str, step: usize) -> Option<&Verdict> {
        self.verdict
            .as_ref()
            .filter(|verdict| verdict.session == session && verdict.step == step)
    }
}

/// Decide si el reto está superado y qué decirle al estudiante.
fn judge(
    failure: &Option<String>,
    compiled: bool,
    output: Option<&str>,
    target: Target,
) -> (bool, String) {
    if let Some(failure) = failure {
        return (false, failure.clone());
    }
    if !compiled {
        return (
            false,
            "El código no compila. Corrige los errores marcados en el editor.".to_owned(),
        );
    }
    match target.expects {
        Some(expected) if !output.unwrap_or_default().contains(expected) => (
            false,
            format!("Compila, pero la salida no contiene «{expected}»."),
        ),
        _ => (true, "¡Reto superado!".to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::{Target, judge};

    const TARGET: Target = Target {
        session: "foundations",
        step: 1,
        total: 6,
        expects: Some("hola"),
    };

    #[test]
    fn a_failure_or_a_compile_error_never_passes() {
        assert!(!judge(&Some("sin cargo".into()), true, Some("hola"), TARGET).0);
        assert!(!judge(&None, false, None, TARGET).0);
    }

    #[test]
    fn the_expected_text_must_appear_in_the_output() {
        assert!(judge(&None, true, Some("¡hola, Ferris!"), TARGET).0);
        assert!(!judge(&None, true, Some("adiós"), TARGET).0);
        let without_expectation = Target {
            expects: None,
            ..TARGET
        };
        assert!(judge(&None, true, None, without_expectation).0);
    }
}
