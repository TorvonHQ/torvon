//! Everything a CBOM carries: assets and the findings about them.

use super::contract_error::ContractError;
use super::coverage::Coverage;
use super::crypto_asset::{AssetKind, CryptoAsset};
use super::finding::Finding;
use super::library::LibraryFinding;

/// The assets and findings of one scan, before any ordering or merging.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CbomContent {
    /// Assets, possibly with repeats that the mapping merges.
    pub assets: Vec<CryptoAsset>,
    /// Findings, each pointing at an asset by position.
    pub findings: Vec<Finding>,
    /// Libraries declared in dependency manifests.
    pub libraries: Vec<LibraryFinding>,
    /// What the scan covered; absent for a document that does not say.
    pub coverage: Option<Coverage>,
}

impl CbomContent {
    /// Checks that every finding is sound and points at an existing asset.
    pub fn check(&self) -> Result<(), ContractError> {
        for finding in &self.findings {
            finding.check()?;
            if finding.asset >= self.assets.len() {
                return Err(ContractError::UnknownAsset);
            }
        }
        let untyped = |a: &CryptoAsset| a.kind == AssetKind::Material && a.material_type.is_none();
        if self.assets.iter().any(untyped) {
            return Err(ContractError::MaterialWithoutType);
        }
        for library in &self.libraries {
            library.check()?;
        }
        if let Some(coverage) = &self.coverage {
            coverage.check()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{CbomContent, ContractError};
    use crate::contract::{
        AssetKind, Context, CryptoAsset, Finding, Location, Place, Pqc, Primitive, Severity,
        Status, Track,
    };

    fn content(asset_index: usize) -> CbomContent {
        let place = Location::new("a.go", Some(1));
        let asset = CryptoAsset::new(
            AssetKind::Algorithm,
            "ECDSA",
            Primitive::Signature,
            None,
            vec![place.clone()],
        )
        .expect("valid asset");
        let finding = Finding {
            name_as_written: None,
            asset: asset_index,
            rule_id: "GO-ECDSA".to_string(),
            track: Some(Track::B),
            severity: Severity::Medium,
            status: Some(Status::EphemeralForgeable),
            language: "go".to_string(),
            place: Place::File(place),
            recommendation: String::new(),
            context: Context::Main,
            pqc: Pqc::NotFlagged,
            family: None,
        };
        CbomContent {
            assets: vec![asset],
            findings: vec![finding],
            libraries: Vec::new(),
            coverage: None,
        }
    }

    #[test]
    fn a_finding_must_point_at_an_existing_asset() {
        assert_eq!(content(0).check(), Ok(()));
        assert_eq!(content(1).check(), Err(ContractError::UnknownAsset));
    }
}
