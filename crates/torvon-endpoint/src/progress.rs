//! The port an endpoint scan reports its stages through. It carries counts, times, fixed words
//! and the target as the user wrote it, never text from a server.

use std::net::IpAddr;
use std::time::Duration;

use crate::probe_answer::ProbeAnswer;

/// One probe of one target, as the progress line shows it: `[i/N] host:port · probe k/K: name`.
#[derive(Debug, Clone, Copy)]
pub struct ProbeStep<'a> {
    /// The 1-based position of the target in the sorted list.
    pub target_index: usize,
    /// How many targets there are.
    pub target_count: usize,
    /// The target as `host:port`.
    pub host_port: &'a str,
    /// The 1-based position of the probe among the target's probes.
    pub probe_index: usize,
    /// How many probes the target has.
    pub probe_count: usize,
    /// The fixed name of the probe.
    pub probe_name: &'a str,
}

/// A target that is done, probed or not.
#[derive(Debug, Clone, Copy)]
pub struct FinishedTarget<'a> {
    /// The 1-based position of the target in the sorted list.
    pub index: usize,
    /// How many targets there are.
    pub count: usize,
    /// The target as `host:port`.
    pub host_port: &'a str,
    /// The address probed, when the name resolved.
    pub address: Option<IpAddr>,
    /// The fixed sentence that goes with its status.
    pub reason: &'static str,
}

/// The stage events of one endpoint scan. A sink must tolerate calls out of order: targets run in
/// parallel and finish in any order.
pub trait ProbeProgress: Sync {
    /// The targets are read; `count` of them.
    fn targets_read(&self, count: usize);

    /// A probe of a target starts.
    fn probe_started(&self, step: &ProbeStep<'_>);

    /// The probe of `step` ended with `answer` after `time`.
    fn probe_finished(&self, step: &ProbeStep<'_>, answer: &ProbeAnswer, time: Duration);

    /// A target is done.
    fn target_finished(&self, target: &FinishedTarget<'_>);
}

/// The sink that reports nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoProbeProgress;

impl ProbeProgress for NoProbeProgress {
    fn targets_read(&self, _count: usize) {}

    fn probe_started(&self, _step: &ProbeStep<'_>) {}

    fn probe_finished(&self, _step: &ProbeStep<'_>, _answer: &ProbeAnswer, _time: Duration) {}

    fn target_finished(&self, _target: &FinishedTarget<'_>) {}
}
