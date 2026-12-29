//! The finding of the key of the leaf.

use torvon_cbom::Family;

use crate::certificate_finding::{About, CertificateFinding};
use crate::certificate_info::CertificateInfo;
use crate::probe_result::ProbeResult;
use crate::taxonomy_load::{Taxonomy, TaxonomyClass};

/// Rule id of a leaf key that a quantum computer could break.
const CLASSICAL_KEY: &str = "cert-classical-key";
/// Rule id of a post-quantum leaf key.
const POST_QUANTUM_KEY: &str = "cert-post-quantum-key";

fn class_id(leaf: &CertificateInfo) -> Option<&'static str> {
    let key = leaf.key_algorithm.as_str();
    if matches!(key, "rsa" | "ecdsa" | "ed25519" | "ed448") {
        Some(CLASSICAL_KEY)
    } else if key.starts_with("ml-dsa-") || key.starts_with("slh-dsa-") {
        Some(POST_QUANTUM_KEY)
    } else {
        None
    }
}

pub(crate) fn leaf_key_finding<'a>(
    result: &ProbeResult,
    taxonomy: &'a Taxonomy,
) -> Option<CertificateFinding<'a>> {
    let leaf = result.chain.first()?;
    let class = certificate_class(result, taxonomy)?;
    let of_the_key = match leaf.key_algorithm.as_str() {
        "rsa" => Family::Rsa,
        _ => Family::EllipticCurve,
    };
    let family = (class.id == CLASSICAL_KEY).then_some(of_the_key);
    Some(CertificateFinding {
        class,
        position: 0,
        family,
        about: About::LeafKey,
    })
}

/// The class of the leaf key; `None` without a chain or for an algorithm not known.
pub fn certificate_class<'a>(
    result: &ProbeResult,
    taxonomy: &'a Taxonomy,
) -> Option<&'a TaxonomyClass> {
    let leaf = result.chain.first()?;
    class_id(leaf).and_then(|id| taxonomy.class(id))
}
