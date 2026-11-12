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
    fn old_snapshots_without_progress_still_load() {
        let progress: Progress = serde_json::from_str("{}").unwrap();
        assert_eq!(progress, Progress::default());
        let round_trip: Progress =
            serde_json::from_str(&serde_json::to_string(&progress).unwrap()).unwrap();
        assert_eq!(round_trip, progress);
    }
}
