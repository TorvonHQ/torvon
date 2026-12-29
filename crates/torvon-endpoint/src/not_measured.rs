//! The checks a result does not answer (FR-026). Every result lists them.

use crate::first_reply::LegacyOffer;
use crate::groups_load::{GroupTable, ProbeKind};
use crate::probe_result::{Acceptance, ProbeResult, TargetStatus};
use crate::target::Target;

/// The sentence written for a check that was not made.
pub(crate) const NOT_TESTED: &str = "not tested";

/// What no endpoint scan looks at, whatever it answers.
const LIMITS: [&str; 8] = [
    "The origin server behind a CDN or proxy that ends the TLS connection.",
    "Addresses of a name other than the one probed.",
    "Key exchange groups outside the probed set, such as MLKEM512, secp521r1 and x448.",
    "Cipher suites, session resumption and client certificate authentication paths.",
    "STARTTLS and protocols other than TLS.",
    "Certificate revocation.",
    "Certificates of the chain are judged only for P-256 CA keys, weak RSA keys, RSA PKCS#1 v1.5 signatures with MD5 or SHA-1, ECDSA signatures with SHA-1 and the validation verdict, and leaf keys such as DSA get no key finding.",
    "Paths a client may build with certificates the server did not send, and certificates the server may hold for other clients.",
];

/// The checks not performed for `result`, in a fixed order: the legacy checks without an
/// answer, the groups this tool never probes and the limits of every scan.
pub(crate) fn not_measured(table: &GroupTable, result: &ProbeResult) -> Vec<String> {
    let answered = |offer: LegacyOffer| {
        let answer = match offer {
            LegacyOffer::RsaKeyTransport => Some(result.rsa_key_transport),
            _ => result
                .versions
                .iter()
                .find(|(version, _)| *version == offer.name())
                .map(|(_, answer)| *answer),
        };
        matches!(answer, Some(Acceptance::Accepted | Acceptance::NotAccepted))
    };
    let legacy = LegacyOffer::ALL
        .into_iter()
        .filter(|offer| !answered(*offer))
        .map(|offer| offer.name().to_string());
    let never = table
        .groups()
        .iter()
        .filter(|group| group.probe == ProbeKind::Never)
        .map(|group| group.name.clone());
    legacy
        .chain(never)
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
    result.not_measured = not_measured(table, &result);
    result
}
