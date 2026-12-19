//! The port an endpoint scan reports its stages through. It carries counts and fixed names only,
//! never text from a server, so a sink cannot leak what a probe read.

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

/// The stage events of one endpoint scan. A sink must tolerate calls out of order: targets run in
/// parallel and finish in any order.
pub trait ProbeProgress: Sync {
    /// The targets are read; `count` of them.
    fn targets_read(&self, count: usize);

    /// A probe of a target starts.
    fn probe_started(&self, step: &ProbeStep<'_>);

    /// The target at `target_index` (1-based) is done.
    fn target_finished(&self, target_index: usize);
}

/// The sink that reports nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoProbeProgress;

impl ProbeProgress for NoProbeProgress {
    fn targets_read(&self, _count: usize) {}

    fn probe_started(&self, _step: &ProbeStep<'_>) {}

    fn target_finished(&self, _target_index: usize) {}
}
