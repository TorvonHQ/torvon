//! The finding of a chain: it is about the leaf key only (FR-012).

use crate::certificate_info::CertificateInfo;
use crate::probe_result::ProbeResult;
use crate::taxonomy_load::{Taxonomy, TaxonomyClass};

/// Rule id of a leaf key that a quantum computer could break.
pub(crate) const CLASSICAL_KEY: &str = "cert-classical-key";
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

/// The class of the leaf key; `None` without a chain or for an algorithm not known.
pub fn certificate_class<'a>(
    result: &ProbeResult,
    taxonomy: &'a Taxonomy,
) -> Option<&'a TaxonomyClass> {
    let leaf = result.chain.first()?;
    class_id(leaf).and_then(|id| taxonomy.class(id))
}
