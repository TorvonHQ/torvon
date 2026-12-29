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

/// Properties of the components of a network endpoint scan.
pub mod endpoint {
    /// Prefix of the checks not performed: `torvon:not-measured:<n>`.
    pub const NOT_MEASURED_PREFIX: &str = super::NOT_MEASURED_PREFIX;
    /// Where the component came from; `network` on every endpoint component.
    pub const SOURCE: &str = "torvon:source";
    /// The endpoint as `host:port`.
    pub const ENDPOINT: &str = "torvon:endpoint";
    /// The address probed.
    pub const ADDRESS: &str = "torvon:address";
    /// The server name sent, or `none`.
    pub const SNI: &str = "torvon:sni";
    /// How probing the target ended.
    pub const STATUS: &str = "torvon:status";
    /// The fixed reason code of the status.
    pub const STATUS_REASON: &str = "torvon:status-reason";
    /// Prefix of the answers per key exchange group: `torvon:group:<name>`.
    pub const GROUP_PREFIX: &str = "torvon:group:";
    /// The group a browser-like offer negotiated, or `none`.
    pub const NEGOTIATED_GROUP: &str = "torvon:negotiated-group";
    /// Prefix of the answers per TLS version: `torvon:version:<tls-version>`.
    pub const VERSION_PREFIX: &str = "torvon:version:";
    /// Whether TLS 1.2 or lower RSA key transport is accepted.
    pub const RSA_KEY_TRANSPORT: &str = "torvon:rsa-key-transport";
    /// Position of a certificate in the chain; `0` is the leaf.
    pub const CHAIN_POSITION: &str = "torvon:chain-position";
    /// Subject name of a certificate.
    pub const CERT_SUBJECT: &str = "torvon:cert:subject";
    /// Issuer name of a certificate.
    pub const CERT_ISSUER: &str = "torvon:cert:issuer";
    /// Key algorithm of a certificate.
    pub const CERT_KEY_ALGORITHM: &str = "torvon:cert:key-algorithm";
    /// Curve of an elliptic curve key.
    pub const CERT_CURVE: &str = "torvon:cert:curve";
    /// Algorithm a certificate is signed with.
    pub const CERT_SIGNATURE_ALGORITHM: &str = "torvon:cert:signature-algorithm";
    /// Start of validity, UTC.
    pub const CERT_NOT_BEFORE: &str = "torvon:cert:not-before";
    /// End of validity, UTC.
    pub const CERT_NOT_AFTER: &str = "torvon:cert:not-after";
    /// SHA-256 of the certificate.
    pub const CERT_SHA256: &str = "torvon:cert:sha256";
    /// Whether the policies of the leaf indicate public trust, on the leaf.
    pub const PUBLIC_TRUST: &str = "torvon:public-trust";
    /// Where a P-256 CA key was found in the chain, on the leaf.
    pub const P256_CA: &str = "torvon:p256-ca";
    /// What the P-256 result rests on; only when a key was found.
    pub const P256_CA_EVIDENCE: &str = "torvon:p256-ca-evidence";
    /// Verdict of the chain validation, on the leaf.
    pub const VALIDATION: &str = "torvon:validation";
    /// The reason of the validation verdict.
    pub const VALIDATION_REASON: &str = "torvon:validation-reason";
    /// Provider that terminated the connection, or `unknown`.
    pub const TERMINATOR: &str = "torvon:terminator";
    /// Kind of the terminator; absent when unknown.
    pub const TERMINATOR_KIND: &str = "torvon:terminator-kind";
    /// Prefix of the evidence rule ids: `torvon:terminator-evidence:<n>`.
    pub const TERMINATOR_EVIDENCE_PREFIX: &str = "torvon:terminator-evidence:";
    /// `true` when the origin behind the terminator was not measured.
    pub const ORIGIN_NOT_MEASURED: &str = "torvon:origin-not-measured";
    /// `true` when the server asked for a client certificate.
    pub const CLIENT_AUTH_REQUESTED: &str = "torvon:client-auth-requested";
    /// Prefix of the addresses not measured: `torvon:other-address:<n>`.
    pub const OTHER_ADDRESS_PREFIX: &str = "torvon:other-address:";
}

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
    /// Network endpoint of the finding, in place of `file` and `line`.
    pub const ENDPOINT: &str = "endpoint";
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
    /// The algorithm name as the source writes it; optional.
    pub const NAME_AS_WRITTEN: &str = "name-as-written";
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

/// Finding fields that every group must carry with a non-empty value. The place is checked
/// apart: exactly one of `file` and `endpoint`.
pub const REQUIRED_FINDING_FIELDS: &[&str] = &[field::RULE_ID, field::SEVERITY, field::LANGUAGE];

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
