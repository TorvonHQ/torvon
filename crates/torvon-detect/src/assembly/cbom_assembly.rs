//! Raw findings to the contract: one asset and one finding per detection. The contract's
//! mapping merges equal assets, so one asset ends up with every place it is used.

use torvon_cbom::{
    AssetKind, CbomContent, ContractError, Coverage, CryptoAsset, Finding, Location, Primitive,
};

use super::{library_assembly, rule_values};
use crate::analysis::{AnalyzedFile, ReadManifest};
use crate::engine::{severity_of, RawFinding};

/// Builds the content for `files`, which must be in the order the source listed them.
pub fn assemble(
    files: &[AnalyzedFile],
    manifests: &[ReadManifest],
    coverage: Coverage,
) -> Result<CbomContent, ContractError> {
    let mut content = CbomContent {
        libraries: library_assembly::libraries(manifests),
        coverage: Some(coverage),
        ..CbomContent::default()
    };
    for file in files {
        for raw in &file.analysis.findings {
            let place = Location::new(file.path.as_str(), Some(raw.line));
            content.assets.push(asset_of(raw, place.clone())?);
            content.findings.push(Finding {
                asset: content.assets.len() - 1,
                rule_id: raw.rule.id.clone(),
                track: raw.rule.track.map(rule_values::track),
                severity: rule_values::severity(severity_of(raw)),
                status: raw.rule.status.map(rule_values::status),
                language: file.language.name().to_string(),
                location: place,
                recommendation: raw.rule.recommendation.clone(),
                context: file.context,
                pqc: raw.rule.pqc,
                family: raw.family,
            });
        }
    }
    content.check()?;
    Ok(content)
}

fn asset_of(raw: &RawFinding, place: Location) -> Result<CryptoAsset, ContractError> {
    let primitive = if raw.rule.asset == AssetKind::Algorithm {
        raw.rule.primitive.unwrap_or(Primitive::Unknown)
    } else {
        Primitive::Unknown
    };
    CryptoAsset::new(
        raw.rule.asset,
        raw.algorithm.clone(),
        primitive,
        raw.key_size,
        vec![place],
    )
}
