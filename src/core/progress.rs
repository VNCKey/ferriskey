//! Progreso del estudiante en el curso: qué retos del Code Lab ha superado.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// Retos superados por sesión. Las sesiones se identifican por su id estable
/// (por ejemplo `"lifetimes"`), no por su posición en el curso, para que
/// reordenar el curso no desordene el progreso guardado.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Progress {
    #[serde(default)]
    done: BTreeMap<String, BTreeSet<usize>>,
    /// Número de retos de cada sesión la última vez que se completó uno.
    #[serde(default)]
    totals: BTreeMap<String, usize>,
}

impl Progress {
    pub fn is_done(&self, session: &str, step: usize) -> bool {
        self.done
            .get(session)
            .is_some_and(|steps| steps.contains(&step))
    }

    /// Retos superados de una sesión.
    pub fn done_count(&self, session: &str) -> usize {
        self.done.get(session).map_or(0, BTreeSet::len)
    }

    /// `true` si se superaron todos los retos de la sesión.
    pub fn is_finished(&self, session: &str) -> bool {
        self.totals
            .get(session)
            .is_some_and(|&total| total > 0 && self.done_count(session) >= total)
    }

    /// Número de retos de una sesión, conocido en cuanto se supera el primero.
    pub fn total_of(&self, session: &str) -> Option<usize> {
        self.totals.get(session).copied()
    }

    /// La sesión por la que seguir, entre las dadas en el orden del curso: la
    /// primera empezada y sin terminar o, si no hay, la primera sin terminar.
    pub fn next_session<'a>(&self, ids: impl Iterator<Item = &'a str> + Clone) -> Option<&'a str> {
        ids.clone()
            .find(|id| self.done_count(id) > 0 && !self.is_finished(id))
            .or_else(|| ids.clone().find(|id| !self.is_finished(id)))
    }

    /// Retos superados en todo el curso.
    pub fn total_done(&self) -> usize {
        self.done.values().map(BTreeSet::len).sum()
    }

    /// Sesiones con todos sus retos superados.
    pub fn finished_count(&self) -> usize {
        self.totals
            .keys()
            .filter(|session| self.is_finished(session))
            .count()
    }

    /// Borra todo el progreso.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Marca un reto como superado. Devuelve `true` si hubo algún cambio.
    pub fn mark_done(&mut self, session: &str, step: usize, total: usize) -> bool {
        let inserted = self
            .done
            .entry(session.to_owned())
            .or_default()
            .insert(step);
        let previous = self.totals.insert(session.to_owned(), total);
        inserted || previous != Some(total)
    }
}

#[cfg(test)]
mod tests {
    use super::Progress;

    #[test]
    fn marking_a_step_is_idempotent() {
        let mut progress = Progress::default();
        assert!(progress.mark_done("lifetimes", 0, 3));
        assert!(!progress.mark_done("lifetimes", 0, 3));
        assert!(progress.is_done("lifetimes", 0));
        assert!(!progress.is_done("lifetimes", 1));
        assert!(!progress.is_done("traits", 0));
    }

    #[test]
    fn a_session_is_finished_when_every_step_is_done() {
        let mut progress = Progress::default();
        progress.mark_done("traits", 0, 2);
        assert!(!progress.is_finished("traits"));
        progress.mark_done("traits", 1, 2);
        assert!(progress.is_finished("traits"));
        assert_eq!(progress.done_count("traits"), 2);
    }

    #[test]
    fn totals_count_steps_and_finished_sessions() {
        let mut progress = Progress::default();
        progress.mark_done("traits", 0, 2);
        progress.mark_done("traits", 1, 2);
        progress.mark_done("memory", 0, 3);
        assert_eq!(progress.total_done(), 3);
        assert_eq!(progress.finished_count(), 1);
        progress.reset();
        assert_eq!(progress.total_done(), 0);
        assert!(!progress.is_finished("traits"));
    }

    #[test]
    fn the_next_session_is_the_one_in_progress_or_the_first_unfinished() {
        let ids = ["a", "b", "c"];
        let mut progress = Progress::default();
        assert_eq!(progress.next_session(ids.iter().copied()), Some("a"));

        progress.mark_done("a", 0, 1); // a terminada
        assert_eq!(progress.next_session(ids.iter().copied()), Some("b"));

        progress.mark_done("c", 0, 2); // c empezada: gana a b, que no se ha tocado
        assert_eq!(progress.next_session(ids.iter().copied()), Some("c"));
        assert_eq!(progress.total_of("c"), Some(2));

        progress.mark_done("b", 0, 1);
        progress.mark_done("c", 1, 2);
        assert_eq!(progress.next_session(ids.iter().copied()), None);
    }

    #[test]
    fn old_snapshots_without_progress_still_load() {
        let progress: Progress = serde_json::from_str("{}").unwrap();
        assert_eq!(progress, Progress::default());
        let round_trip: Progress =
            serde_json::from_str(&serde_json::to_string(&progress).unwrap()).unwrap();
        assert_eq!(round_trip, progress);
    }
}
