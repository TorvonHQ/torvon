//! Which findings a target has. Reports, the CBOM and `--fail-on` all ask here.

use crate::certificate_findings::certificate_class;
use crate::groups_load::GroupTable;
use crate::probe_result::ProbeResult;
use crate::taxonomy::classify;
use crate::taxonomy_load::{Taxonomy, TaxonomyClass};

/// The findings of one target.
#[derive(Debug, Clone)]
pub struct TargetFindings<'a> {
    /// About the key exchange, the most severe first.
    pub key_exchange: Vec<&'a TaxonomyClass>,
    /// About the key of the leaf certificate.
    pub certificate: Option<&'a TaxonomyClass>,
}

/// The findings of `result`.
pub fn findings_of<'a>(
    result: &ProbeResult,
    table: &GroupTable,
    taxonomy: &'a Taxonomy,
) -> TargetFindings<'a> {
    let found = classify(result, table, taxonomy);
    TargetFindings {
        key_exchange: found.rows,
        certificate: certificate_class(result, taxonomy),
    }
}

impl<'a> TargetFindings<'a> {
    /// Key exchange and certificate findings as one list, the most severe first and in the
    /// order of the taxonomy between equal severities.
    pub fn by_severity(&self) -> Vec<&'a TaxonomyClass> {
        let mut all: Vec<&TaxonomyClass> = self
            .key_exchange
            .iter()
            .copied()
            .chain(self.certificate)
            .collect();
        // Stable, and the taxonomy lists `kx-` before `cert-` within a severity.
        all.sort_by_key(|class| class.severity);
        all
    }
}
