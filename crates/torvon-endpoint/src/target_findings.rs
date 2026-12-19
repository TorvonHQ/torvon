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
        key_exchange: found
            .row
            .into_iter()
            .chain(found.transport_failure)
            .collect(),
        certificate: certificate_class(result, taxonomy),
    }
}
