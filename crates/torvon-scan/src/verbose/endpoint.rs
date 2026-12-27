//! What `scan endpoint -v` writes: the lines of a target, together, when it is done.

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use torvon_endpoint::{FinishedTarget, ProbeAnswer, ProbeStep};
use torvon_report::explain::endpoint::{target_lines, ProbeLine};

/// The probes of the targets that are not done yet.
#[derive(Default)]
pub struct TargetLines {
    running: Mutex<HashMap<usize, Vec<ProbeLine>>>,
}

impl TargetLines {
    /// Keeps one probe of the target of `step`.
    pub fn add(&self, step: &ProbeStep<'_>, answer: &ProbeAnswer, time: Duration) {
        let mut running = self.running.lock().unwrap_or_else(PoisonError::into_inner);
        running
            .entry(step.target_index)
            .or_default()
            .push(ProbeLine {
                name: step.probe_name.to_string(),
                answer: answer.words(),
                time,
            });
    }

    /// The lines of `target`, which is forgotten.
    pub fn finish(&self, target: &FinishedTarget<'_>) -> Vec<String> {
        let probes = self
            .running
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(&target.index)
            .unwrap_or_default();
        target_lines(target, &probes)
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use torvon_endpoint::{FinishedTarget, ProbeAnswer, ProbeStep};

    use super::TargetLines;

    fn step(target: usize, name: &str) -> ProbeStep<'_> {
        ProbeStep {
            target_index: target,
            target_count: 2,
            host_port: "a.example:443",
            probe_index: 1,
            probe_count: 2,
            probe_name: name,
        }
    }

    fn finished(index: usize, address: bool) -> FinishedTarget<'static> {
        FinishedTarget {
            index,
            count: 2,
            host_port: "a.example:443",
            address: address.then(|| "192.0.2.10".parse().ok()).flatten(),
            reason: "the name did not resolve",
        }
    }

    #[test]
    fn the_lines_of_a_target_are_together_even_when_targets_interleave() {
        let lines = TargetLines::default();
        let time = Duration::from_millis(31);
        lines.add(&step(1, "X25519"), &ProbeAnswer::Accepted(None), time);
        lines.add(&step(2, "secp384r1"), &ProbeAnswer::NotRun, time);
        lines.add(&step(1, "TLS 1.0"), &ProbeAnswer::NotAccepted(None), time);
        let first = lines.finish(&finished(1, true));
        assert_eq!(
            first,
            [
                "[1/2] a.example:443 at 192.0.2.10: 2 probes in 0.1s",
                "  X25519                     accepted                      31 ms",
                "  TLS 1.0                    not accepted                  31 ms",
            ]
        );
    }

    #[test]
    fn a_target_with_no_probe_has_one_line_with_the_reason() {
        let lines = TargetLines::default();
        assert_eq!(
            lines.finish(&finished(2, false)),
            ["[2/2] a.example:443: the name did not resolve"]
        );
    }
}
