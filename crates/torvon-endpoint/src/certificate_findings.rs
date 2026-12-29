//! The findings of a chain.

use crate::certificate_finding::CertificateFinding;
use crate::chain_verdict::verdict_finding;
use crate::leaf_key_finding::leaf_key_finding;
use crate::p256_finding::p256_finding;
use crate::probe_result::ProbeResult;
use crate::taxonomy_load::Taxonomy;
use crate::weak_certificate::weak_findings;

/// Every finding about the certificates, in the order of the taxonomy.
pub fn certificate_findings<'a>(
    result: &ProbeResult,
    taxonomy: &'a Taxonomy,
) -> Vec<CertificateFinding<'a>> {
    let mut found: Vec<CertificateFinding<'a>> = leaf_key_finding(result, taxonomy)
        .into_iter()
        .chain(p256_finding(result, taxonomy))
        .chain(weak_findings(result, taxonomy))
        .chain(verdict_finding(result, taxonomy))
        .collect();
    found.sort_by_key(|finding| {
        let listed = taxonomy.classes().iter();
        listed.into_iter().position(|c| c.id == finding.class.id)
    });
    found
}
