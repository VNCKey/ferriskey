//! Code Lab: el banco de prácticas que comparten todas las sesiones.
//!
//! [`CodeLab`] guarda el progreso de una sesión y dibuja el shell: encabezado,
//! lista de retos, editor, salida y panel del reto. Los retos se describen como
//! datos con [`Challenge`]; una sesión nunca dibuja el shell por su cuenta.

pub mod challenge;
mod editor;
mod header;
mod output;
pub mod shell;
mod side_panel;
mod steps;

use eframe::egui;

use crate::app::AppContext;

pub use challenge::{Challenge, ChallengeKind, Guide, GuideStep, Support, show_challenge};

/// Pestaña activa del panel derecho.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SideTab {
    #[default]
    Statement,
    Hints,
    Solution,
    /// Chat con el profesor IA.
    Teacher,
}

/// Datos de un reto que necesita el shell, sin importar de dónde vengan.
pub(crate) struct StepInfo {
    pub title: String,
    pub quiz: bool,
    pub support: Support,
}

/// Progreso de una sesión dentro de su Code Lab.
#[derive(Debug, Default)]
pub struct CodeLab {
    pub(crate) step: usize,
    pub(crate) tab: SideTab,
    /// Pistas del reto actual que el estudiante ya ha pedido.
    pub(crate) hints_shown: usize,
    /// Reto cuyo código inicial ya se cargó en el editor.
    pub(crate) starter_for: Option<usize>,
}

impl CodeLab {
    /// Dibuja el Code Lab con el enunciado estándar de cada reto; `quiz` pinta
    /// los retos de tipo [`ChallengeKind::Quiz`].
    pub fn show_with_quiz(
        &mut self,
        ui: &mut egui::Ui,
        app: &mut AppContext,
        key: &'static str,
        challenges: &[Challenge],
        quiz: impl FnOnce(&mut egui::Ui, &mut AppContext, egui::Color32),
    ) {
        let steps: Vec<StepInfo> = challenges
            .iter()
            .map(|challenge| StepInfo {
                title: challenge.title.to_owned(),
                quiz: matches!(challenge.kind, ChallengeKind::Quiz),
                support: challenge.support,
            })
            .collect();
        let total = challenges.len();

        self.show_steps(
            ui,
            app,
            key,
            &steps,
            |ui, app, step, accent, _accent_alt| {
                let Some(challenge) = challenges.get(step) else {
                    return;
                };
                match challenge.kind {
                    ChallengeKind::Quiz => quiz(ui, app, accent),
                    ChallengeKind::Practice | ChallengeKind::Guided(_) => {
                        show_challenge(ui, app, key, step + 1, total, challenge);
                    }
                }
            },
        );
    }

    /// Dibuja el shell y deja que la sesión pinte las instrucciones del reto
    /// `step`. `titles` da el título de cada reto y si es una evaluación. Los
    /// dos colores son el acento principal y el secundario.
    pub fn show_custom(
        &mut self,
        ui: &mut egui::Ui,
        app: &mut AppContext,
        key: &'static str,
        titles: &[(&'static str, bool)],
        content: impl FnOnce(&mut egui::Ui, &mut AppContext, usize, egui::Color32, egui::Color32),
    ) {
        let steps: Vec<StepInfo> = titles
            .iter()
            .map(|&(title, quiz)| StepInfo {
                title: title.to_owned(),
                quiz,
                support: Support::NONE,
            })
            .collect();
        self.show_steps(ui, app, key, &steps, content);
    }

    fn show_steps(
        &mut self,
        ui: &mut egui::Ui,
        app: &mut AppContext,
        key: &'static str,
        steps: &[StepInfo],
        content: impl FnOnce(&mut egui::Ui, &mut AppContext, usize, egui::Color32, egui::Color32),
    ) {
        self.step = self.step.min(steps.len().saturating_sub(1));
        let before = self.step;

        shell::mostrar_code_lab_shell(ui, app, self, key, steps, |ui, app, step| {
            content(
                ui,
                app,
                step,
                crate::ui::Colors::accent(),
                crate::ui::Colors::accent_alt(),
            );
        });

        if self.step != before {
            self.go_to(self.step);
        }
    }

    /// Cambia de reto y deja el panel derecho como al abrir uno nuevo.
    pub(crate) fn go_to(&mut self, step: usize) {
        self.step = step;
        self.tab = SideTab::Statement;
        self.hints_shown = 0;
        self.starter_for = None;
    }
}

/// Comprueba con Cargo que los retos con salida esperada están bien escritos:
/// su solución los supera y su código inicial todavía no.
#[cfg(test)]
pub(crate) fn assert_checkable_challenges(challenges: &[Challenge]) {
    use crate::services::check::check_code;

    for challenge in challenges {
        let support = challenge.support;
        let Some(expected) = support.expects else {
            continue;
        };
        let solution = support.solution.unwrap_or_else(|| {
            panic!(
                "«{}» espera una salida pero no tiene solución",
                challenge.title
            )
        });
        let solved = check_code(solution, None, true);
        assert!(
            solved.compiled
                && solved
                    .program_output
                    .as_deref()
                    .unwrap_or_default()
                    .contains(expected),
            "la solución de «{}» no supera su comprobación: {solved:?}",
            challenge.title
        );

        let starter = check_code(support.starter_code, None, true);
        let already_passes = starter.compiled
            && starter
                .program_output
                .as_deref()
                .unwrap_or_default()
                .contains(expected);
        assert!(
            !already_passes,
            "el código inicial de «{}» ya supera el reto",
            challenge.title
        );
    }
}

#[cfg(test)]
mod tests {
    use super::CodeLab;

    #[test]
    fn changing_step_resets_the_side_panel() {
        let mut lab = CodeLab {
            hints_shown: 2,
            ..CodeLab::default()
        };
        lab.go_to(3);
        assert_eq!((lab.step, lab.hints_shown), (3, 0));
    }
}
