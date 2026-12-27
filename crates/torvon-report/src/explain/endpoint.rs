//! What `scan endpoint -v` writes for one target.

use std::time::Duration;

use torvon_endpoint::FinishedTarget;

use super::seconds;
use crate::display_text::visible;

/// One probe of a target, with how it ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProbeLine {
    /// What was offered.
    pub name: String,
    /// How the probe ended, in fixed words.
    pub answer: String,
    /// How long it took.
    pub time: Duration,
}

/// The lines of `target`. A target with no probe has its reason.
#[must_use]
pub fn target_lines(target: &FinishedTarget<'_>, probes: &[ProbeLine]) -> Vec<String> {
    let name = format!(
        "[{}/{}] {}",
        target.index,
        target.count,
        visible(target.host_port)
    );
    let Some(address) = target.address.filter(|_| !probes.is_empty()) else {
        return vec![format!("{name}: {}", target.reason)];
    };
    let total: Duration = probes.iter().map(|probe| probe.time).sum();
    let plural = if probes.len() == 1 { "" } else { "s" };
    let mut lines = vec![format!(
        "{name} at {address}: {} probe{plural} in {}",
        probes.len(),
        seconds(total)
    )];
    lines.extend(probes.iter().map(|probe| {
        format!(
            "  {:<27}{:<30}{} ms",
            probe.name,
            probe.answer,
            probe.time.as_millis()
        )
    }));
    lines
}
