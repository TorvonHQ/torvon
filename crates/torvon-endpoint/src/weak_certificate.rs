//! The certificates of the path that are weak today, apart from the quantum risk.

use torvon_cbom::Family;

use crate::certificate_finding::{About, CertificateFinding};
use crate::certificate_info::CertificateInfo;
use crate::chain_path::ChainStep;
use crate::probe_result::ProbeResult;
use crate::taxonomy_load::Taxonomy;

/// Rule id of an RSA key that is too small.
const WEAK_KEY: &str = "cert-weak-key";
/// Rule id of a signature made with a hash that has practical collisions.
const WEAK_SIGNATURE: &str = "cert-weak-signature";
/// The smallest RSA key that gets no finding.
const MIN_RSA_BITS: u32 = 2048;

/// Whether the certificate has an RSA key that is too small. A size that was not read is not.
fn has_small_rsa_key(certificate: &CertificateInfo) -> bool {
    certificate.key_algorithm == "rsa"
        && certificate.key_bits.is_some_and(|bits| bits < MIN_RSA_BITS)
}

fn weak_key(_: &ChainStep, certificate: &CertificateInfo) -> Option<Family> {
    has_small_rsa_key(certificate).then_some(Family::Rsa)
}

/// The family that signed; the signature of a self-issued certificate is not relied on.
fn weak_signature(step: &ChainStep, certificate: &CertificateInfo) -> Option<Family> {
    if step.self_issued {
        return None;
    }
    match certificate.signature_algorithm.as_str() {
        "rsa-pkcs1-md5" | "rsa-pkcs1-sha1" => Some(Family::Rsa),
        "ecdsa-with-sha1" => Some(Family::EllipticCurve),
        _ => None,
    }
}

type Check = fn(&ChainStep, &CertificateInfo) -> Option<Family>;

/// The finding of `id` on the first certificate of the path that has the problem.
fn first<'a>(
    result: &ProbeResult,
    taxonomy: &'a Taxonomy,
    id: &str,
    at_leaf: About,
    check: Check,
) -> Option<CertificateFinding<'a>> {
    let (position, family) = result.chain_path.steps.iter().find_map(|step| {
        let certificate = result.chain.get(step.position)?;
        check(step, certificate).map(|family| (step.position, family))
    })?;
    let about = if position == 0 { at_leaf } else { About::Chain };
    Some(CertificateFinding {
        class: taxonomy.class(id)?,
        position,
        family: Some(family),
        about,
    })
}

/// At most one finding for a small key and one for a weak signature, leaf first.
pub(crate) fn weak_findings<'a>(
    result: &ProbeResult,
    taxonomy: &'a Taxonomy,
) -> impl Iterator<Item = CertificateFinding<'a>> {
    let key = first(result, taxonomy, WEAK_KEY, About::LeafKey, weak_key);
    let signature = first(
        result,
        taxonomy,
        WEAK_SIGNATURE,
        About::LeafSignature,
        weak_signature,
    );
    key.into_iter().chain(signature)
}
