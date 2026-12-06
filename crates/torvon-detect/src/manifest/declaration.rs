//! What a manifest parser returns for one dependency, before it is matched.

use torvon_cbom::Relation;

/// One declared package. `package` is repository text and leaves only when a catalogue entry
/// lists it; the versions have already passed the version rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Declaration {
    pub(super) package: String,
    pub(super) resolved_version: Option<String>,
    pub(super) version_spec: Option<String>,
    pub(super) relation: Relation,
    /// 1-based line of the declaration.
    pub(super) line: u32,
}
