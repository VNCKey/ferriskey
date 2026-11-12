//! Code Lab: el banco de prácticas que comparten todas las sesiones.
//!
//! [`CodeLab`] guarda el progreso de una sesión y dibuja el shell (editor,
//! terminal y panel lateral). Los retos se describen como datos con
//! [`Challenge`].

pub mod challenge;
pub mod drawer;
pub mod shell;
pub mod toolbar;

use eframe::egui;

use crate::app::AppContext;

pub use challenge::{Challenge, ChallengeKind, Guide, GuideStep, show_challenge};
use shell::{CodeLabConfig, mostrar_code_lab_shell};

/// Progreso de una sesión dentro de su Code Lab.
#[derive(Debug, Default)]
pub struct CodeLab {
    step: usize,
}

impl CodeLab {
    /// Dibuja el Code Lab con el enunciado estándar de cada reto.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        app: &mut AppContext,
        key: &'static str,
        challenges: &[Challenge],
    ) {
        self.show_with_quiz(ui, app, key, challenges, |_, _, _| {});
    }

    /// Igual que [`CodeLab::show`], pero delega en `quiz` el dibujo de los
    /// retos de tipo [`ChallengeKind::Quiz`].
    pub fn show_with_quiz(
        &mut self,
        ui: &mut egui::Ui,
        app: &mut AppContext,
        key: &'static str,
        challenges: &[Challenge],
        quiz: impl FnOnce(&mut egui::Ui, &mut AppContext, egui::Color32),
    ) {
        self.show_custom(
            ui,
            app,
            key,
            challenges.len(),
            |ui, app, step, orange, cyan| {
                let Some(challenge) = challenges.get(step) else {
                    return;
                };
                match challenge.kind {
                    ChallengeKind::Quiz => quiz(ui, app, orange),
                    ChallengeKind::Practice | ChallengeKind::Guided(_) => {
                        show_challenge(ui, app, step + 1, challenge, orange, cyan);
                    }
                }
            },
        );
    }

    /// Dibuja el shell y deja que la sesión pinte las instrucciones del reto
    /// `step`. Los dos colores son los acentos naranja y cian del shell.
    pub fn show_custom(
        &mut self,
        ui: &mut egui::Ui,
        app: &mut AppContext,
        key: &'static str,
        total: usize,
        content: impl FnOnce(&mut egui::Ui, &mut AppContext, usize, egui::Color32, egui::Color32),
    ) {
        let step = self.step.min(total.saturating_sub(1));
        let outcome = mostrar_code_lab_shell(
            ui,
            app,
            CodeLabConfig {
                key,
                drawer_open: app.ui.mostrar_explorer_drawer,
                drawer_tab: app.ui.codelab_drawer_tab,
                output_open: app.ui.mostrar_console_drawer,
                navigation_step: step,
                navigation_total: total,
            },
            |ui, app, orange, cyan| content(ui, app, step, orange, cyan),
        );

        app.ui.mostrar_explorer_drawer = outcome.drawer_open;
        app.ui.codelab_drawer_tab = outcome.drawer_tab;
        app.ui.mostrar_console_drawer = outcome.output_open;
        self.step = next_step(step, outcome.navigation_delta, total);
    }
}

/// Reto resultante de aplicar un desplazamiento de `delta` sobre `step`.
fn next_step(step: usize, delta: i8, total: usize) -> usize {
    let last = total.saturating_sub(1);
    match delta {
        -1 => step.saturating_sub(1),
        1 => step.saturating_add(1).min(last),
        _ => step.min(last),
    }
}

#[cfg(test)]
mod tests {
    use super::next_step;

    #[test]
    fn navigation_stays_within_bounds() {
        assert_eq!(next_step(0, -1, 3), 0);
        assert_eq!(next_step(0, 1, 3), 1);
        assert_eq!(next_step(2, 1, 3), 2);
        assert_eq!(next_step(5, 0, 3), 2);
        assert_eq!(next_step(0, 1, 0), 0);
    }
}
