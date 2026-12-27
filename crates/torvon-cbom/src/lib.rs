//! torvon-cbom: the CBOM contract, its `CycloneDX` 1.6 mapping and the validator.
//!
//! Only the items re-exported here are public; the modules behind them are private.

mod build_stamp;
mod contract;
mod mapping;
mod property_names;
mod serial_number;
mod validation;

/// Names of the properties on the components of a network endpoint scan.
pub use property_names::endpoint as endpoint_properties;

pub use build_stamp::{BuildStamp, InvalidEpoch};
pub use contract::{
    AssetKind, CbomContent, Context, ContractError, Coverage, CryptoAsset, EndpointAsset,
    EndpointRef, Family, Finding, IncompleteEntry, IncompleteReason, LibraryFinding, Location,
    MaterialType, Mode, PackageType, Place, Pqc, Primitive, Relation, Severity, Status, Track,
    CONTRACT_VERSION, MAX_INCOMPLETE_ENTRIES, MAX_INCOMPLETE_PATH_BYTES,
};
pub use mapping::{
    contract_version_of, from_cbom_json, from_document, normalize, to_cbom_json, ReadError,
};
pub use validation::{
    validate_cbom, InputProblem, Verdict, Violation, MAX_CBOM_BYTES, MAX_VIOLATIONS,
};

/// `CycloneDX` specification version that the CBOM contract targets.
pub const CYCLONEDX_SPEC_VERSION: &str = "1.6";

#[cfg(test)]
mod tests {
    use super::CYCLONEDX_SPEC_VERSION;

    #[test]
    fn contract_targets_cyclonedx_1_6() {
        assert_eq!(CYCLONEDX_SPEC_VERSION, "1.6");
    }
}
