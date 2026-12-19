//! The checks this release does not perform (FR-026). Every result lists them.

use crate::groups_load::GroupTable;
use crate::probe_result::{ProbeResult, TargetStatus};
use crate::target::Target;

/// The release whose probes this build runs.
pub(crate) const RELEASE_PHASE: u8 = 1;
/// The sentence written for a check of a later release.
pub(crate) const LATER_RELEASE: &str = "not tested by this version";
/// Checks of a later release that are not key exchange groups.
const LATER_CHECKS: [&str; 4] = ["TLS 1.0", "TLS 1.1", "TLS 1.2", "TLS 1.2 RSA key transport"];

/// What no endpoint scan looks at, whatever the release.
const LIMITS: [&str; 7] = [
    "The origin server behind a CDN or proxy that ends the TLS connection.",
    "Addresses of a name other than the one probed.",
    "Key exchange groups outside the probed set, such as MLKEM512, secp521r1 and x448.",
    "Cipher suites, session resumption and client certificate authentication paths.",
    "STARTTLS and protocols other than TLS.",
    "Certificate revocation.",
    "Certificates other than the leaf, and leaf keys such as DSA, get no finding.",
];

/// The names of the checks not performed, in a fixed order.
pub(crate) fn checks(table: &GroupTable) -> Vec<String> {
    let later_groups = table
        .groups()
        .iter()
        .filter(|group| group.phase > RELEASE_PHASE)
        .map(|group| group.name.clone());
    LATER_CHECKS
        .iter()
        .map(|check| (*check).to_string())
        .chain(later_groups)
        .chain(LIMITS.iter().map(|limit| (*limit).to_string()))
        .collect()
}

/// The result of a target that no probe measured.
pub fn not_probed(
    table: &GroupTable,
    target: Target,
    status: TargetStatus,
    reason: &'static str,
) -> ProbeResult {
    let mut result = ProbeResult::without_probes(target, status, reason);
    result.not_measured = checks(table);
    result
}
