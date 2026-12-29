//! The finding of a chain that did not validate.

use crate::certificate_finding::{About, CertificateFinding};
use crate::certificate_info::CertificateInfo;
use crate::probe_result::{ChainValidation, ProbeResult, ValidationFailure};
use crate::public_trust::PublicTrust;
use crate::taxonomy_load::Taxonomy;
use crate::trust::TrustSource;

/// The RSA key sizes the verifier accepts. Its lower bound is not the weak-key rule's, which
/// is free to rise.
const VERIFIER_RSA_BITS: std::ops::RangeInclusive<u32> = 2048..=8192;

/// Whether a certificate on the path has an RSA key of a size the verifier does not accept.
fn on_a_refused_key(result: &ProbeResult) -> bool {
    let refused = |c: &CertificateInfo| {
        let bits = c.key_bits.filter(|_| c.key_algorithm == "rsa");
        bits.is_some_and(|bits| !VERIFIER_RSA_BITS.contains(&bits))
    };
    let mut steps = result.chain_path.steps.iter();
    steps.any(|step| result.chain.get(step.position).is_some_and(refused))
}

/// The rule of a verdict, when the verdict says something about the server.
fn rule_of(result: &ProbeResult, failure: ValidationFailure) -> Option<&'static str> {
    match failure {
        ValidationFailure::Expired => Some("cert-expired"),
        // Without a server name there is no name for the certificate to have.
        ValidationFailure::NameMismatch => {
            result.target.effective_sni().map(|_| "cert-name-mismatch")
        }
        // The verifier rejects a correct signature made with an RSA key under 2048 bits or
        // over 8192 bits.
        ValidationFailure::BadSignature => {
            (!on_a_refused_key(result)).then_some("cert-bad-signature")
        }
        // An internal CA that only this machine lacks is not a problem of the server.
        ValidationFailure::UntrustedIssuer => {
            let expected = result.public_trust == PublicTrust::Indicated
                || result.trust_source == TrustSource::File;
            expected.then_some("cert-untrusted-issuer")
        }
        ValidationFailure::Other => None,
    }
}

/// At most one finding, on the leaf.
pub(crate) fn verdict_finding<'a>(
    result: &ProbeResult,
    taxonomy: &'a Taxonomy,
) -> Option<CertificateFinding<'a>> {
    let ChainValidation::Invalid(failure) = result.validation else {
        return None;
    };
    result.chain.first()?;
    Some(CertificateFinding {
        class: taxonomy.class(rule_of(result, failure)?)?,
        position: 0,
        family: None,
        about: About::Chain,
    })
}
