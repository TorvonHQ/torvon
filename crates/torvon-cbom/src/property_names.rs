//! Every `torvon:` property name, in one place. These names are public contract.
//!
//! Neutral ground: `mapping/` (which writes the names) and `validation/` (which checks
//! them) both depend on this module, and it depends on neither.

/// Prefix of every Torvon property.
pub const NAMESPACE: &str = "torvon:";
/// In `metadata.properties`: the contract version that wrote the file.
pub const CONTRACT_VERSION_PROPERTY: &str = "torvon:contract-version";
/// On the tool component: the `CycloneDX` version the tool targets.
pub const CYCLONEDX_VERSION: &str = "torvon:cyclonedx-version";
/// On an asset component: key size in bits.
pub const KEY_SIZE: &str = "torvon:key-size";
/// Prefix of the finding properties: `torvon:finding:<n>:<field>`.
pub const FINDING_PREFIX: &str = "torvon:finding:";
/// In `metadata.properties`: source files read and searched.
pub const FILES_ANALYZED: &str = "torvon:files-analyzed";
/// In `metadata.properties`: searched files whose parse had errors.
pub const FILES_WITH_PARSE_ERRORS: &str = "torvon:files-with-parse-errors";
/// Prefix of the incomplete-entry properties: `torvon:incomplete:<n>:<field>`.
pub const INCOMPLETE_PREFIX: &str = "torvon:incomplete:";
/// In `metadata.properties`: entries beyond the ones named.
pub const INCOMPLETE_MORE: &str = "torvon:incomplete-more";

/// In `metadata.properties`: identifiers of the searched languages, comma-separated.
pub const SEARCHED_LANGUAGES: &str = "torvon:searched-languages";
/// Prefix of the not-measured sentences: `torvon:not-measured:<n>`.
pub const NOT_MEASURED_PREFIX: &str = "torvon:not-measured:";

/// Field names of a finding property.
pub mod field {
    /// Rule identifier.
    pub const RULE_ID: &str = "rule-id";
    /// Migration track.
    pub const TRACK: &str = "track";
    /// Severity.
    pub const SEVERITY: &str = "severity";
    /// Exposure status.
    pub const STATUS: &str = "status";
    /// Language of the scanned file.
    pub const LANGUAGE: &str = "language";
    /// File of the finding.
    pub const FILE: &str = "file";
    /// Line of the finding; optional.
    pub const LINE: &str = "line";
    /// Recommendation text; optional.
    pub const RECOMMENDATION: &str = "recommendation";
    /// Production or test code; optional, `main` when absent.
    pub const CONTEXT: &str = "context";
    /// Post-quantum classification; optional, `not-flagged` when absent.
    pub const PQC: &str = "pqc";
    /// Algorithm family of a vulnerable finding; optional.
    pub const FAMILY: &str = "family";
    /// Package manager of a library finding.
    pub const PACKAGE_TYPE: &str = "package-type";
    /// Direct, transitive or unknown, for a library finding.
    pub const RELATION: &str = "relation";
    /// Version text a manifest wrote; optional.
    pub const VERSION_SPEC: &str = "version-spec";
}

/// Field names of an incomplete-entry property.
pub mod incomplete_field {
    /// Relative path of the entry.
    pub const FILE: &str = "file";
    /// Why the entry is incomplete.
    pub const REASON: &str = "reason";
}

/// Finding fields that every group must carry with a non-empty value.
pub const REQUIRED_FINDING_FIELDS: &[&str] = &[
    field::RULE_ID,
    field::SEVERITY,
    field::LANGUAGE,
    field::FILE,
];

/// The property name of `field` for finding number `index`.
pub fn finding_property(index: usize, field: &str) -> String {
    format!("{FINDING_PREFIX}{index}:{field}")
}

/// The property name of `field` for incomplete entry number `index`.
pub fn incomplete_property(index: usize, field: &str) -> String {
    format!("{INCOMPLETE_PREFIX}{index}:{field}")
}

#[cfg(test)]
mod tests {
    use super::{finding_property, incomplete_property};

    #[test]
    fn a_finding_property_name_has_the_documented_form() {
        assert_eq!(finding_property(3, "rule-id"), "torvon:finding:3:rule-id");
    }

    #[test]
    fn an_incomplete_property_name_has_the_documented_form() {
        assert_eq!(incomplete_property(2, "file"), "torvon:incomplete:2:file");
    }
}
