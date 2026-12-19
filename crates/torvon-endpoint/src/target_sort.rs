//! The order and the uniqueness of targets (FR-021).

use crate::target::Target;

/// The key two targets are compared by: host, port and the server name that will be sent.
fn key(target: &Target) -> (&str, u16, Option<&str>) {
    (target.host(), target.port(), target.effective_sni())
}

/// Sorts `targets` by host, port and server name, and keeps the first of any that share all
/// three, so the same targets in any order give the same list.
pub fn sort_targets(mut targets: Vec<Target>) -> Vec<Target> {
    targets.sort_by(|a, b| key(a).cmp(&key(b)));
    targets.dedup_by(|later, earlier| key(later) == key(earlier));
    targets
}
