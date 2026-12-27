//! Stable order and merging of assets and findings, so output never depends on input order.

use crate::contract::{
    AssetKind, CbomContent, CryptoAsset, EndpointAsset, Finding, LibraryFinding, Location,
    MaterialType, Mode, Primitive,
};
use std::collections::{BTreeMap, BTreeSet};

/// What makes two assets the same asset.
type AssetKey = (
    AssetKind,
    String,
    Primitive,
    Option<u32>,
    Option<Mode>,
    Option<MaterialType>,
    Option<EndpointAsset>,
);

fn key_of(asset: &CryptoAsset) -> AssetKey {
    (
        asset.kind,
        asset.algorithm.clone(),
        asset.primitive,
        asset.key_size,
        asset.mode,
        asset.material_type,
        asset.endpoint.clone(),
    )
}

/// The asset a key stands for, with every place it was seen.
fn asset_of((key, places): (AssetKey, BTreeSet<Location>)) -> CryptoAsset {
    let (kind, algorithm, primitive, key_size, mode, material_type, endpoint) = key;
    CryptoAsset {
        kind,
        algorithm,
        primitive,
        key_size,
        mode,
        material_type,
        locations: places.into_iter().collect(),
        endpoint,
    }
}

/// Merges equal assets, sorts assets, locations and findings, and re-points findings.
///
/// A finding's own location is added to its asset, so it is always one of the asset's locations.
/// The content must pass `CbomContent::check`.
pub fn normalize(content: &CbomContent) -> CbomContent {
    let mut merged: BTreeMap<AssetKey, BTreeSet<Location>> = BTreeMap::new();
    for asset in &content.assets {
        merged
            .entry(key_of(asset))
            .or_default()
            .extend(asset.locations.iter().cloned());
    }
    for finding in &content.findings {
        if let Some(asset) = content.assets.get(finding.asset) {
            if let Some(places) = merged.get_mut(&key_of(asset)) {
                places.insert(finding.place.as_location());
            }
        }
    }
    let position: BTreeMap<AssetKey, usize> = merged
        .keys()
        .enumerate()
        .map(|(index, key)| (key.clone(), index))
        .collect();
    let assets = merged.into_iter().map(asset_of).collect();
    let mut findings = content.findings.clone();
    for finding in &mut findings {
        if let Some(asset) = content.assets.get(finding.asset) {
            finding.asset = position.get(&key_of(asset)).copied().unwrap_or(0);
        }
    }
    sort_findings(&mut findings);
    CbomContent {
        assets,
        findings,
        libraries: sorted_libraries(&content.libraries),
        coverage: content.coverage.clone().map(|mut coverage| {
            coverage.incomplete.sort();
            coverage.incomplete.dedup();
            coverage
        }),
    }
}

/// Findings by place, rule and asset; the classification breaks the remaining ties.
fn sort_findings(findings: &mut [Finding]) {
    // Borrowed keys: the target decides how many findings there are, so none is cloned.
    findings.sort_by(|a, b| {
        (&a.place, &a.rule_id, a.asset, a.pqc, a.family)
            .cmp(&(&b.place, &b.rule_id, b.asset, b.pqc, b.family))
    });
}

/// Libraries by place, rule and package, without exact repeats.
fn sorted_libraries(libraries: &[LibraryFinding]) -> Vec<LibraryFinding> {
    let mut sorted = libraries.to_vec();
    sorted.sort_by_cached_key(|found| {
        (
            found.location.clone(),
            found.rule_id.clone(),
            found.package_type.as_str(),
            found.package.clone(),
            found.resolved_version.clone(),
            found.version_spec.clone(),
            found.relation.as_str(),
            found.context.as_str(),
            found.recommendation.clone(),
        )
    });
    sorted.dedup();
    sorted
}

#[cfg(test)]
mod tests {
    use super::normalize;
    use crate::contract::{
        AssetKind, CbomContent, Context, CryptoAsset, Finding, Location, Place, Pqc, Primitive,
        Severity, Status, Track,
    };

    fn asset(algorithm: &str, file: &str) -> CryptoAsset {
        CryptoAsset::new(
            AssetKind::Algorithm,
            algorithm,
            Primitive::Signature,
            None,
            vec![Location::new(file, Some(1))],
        )
        .expect("valid asset")
    }

    fn finding(asset: usize, file: &str, rule: &str) -> Finding {
        Finding {
            name_as_written: None,
            asset,
            rule_id: rule.to_string(),
            track: Some(Track::B),
            severity: Severity::High,
            status: Some(Status::LongLivedForgeable),
            language: "go".to_string(),
            place: Place::File(Location::new(file, Some(1))),
            recommendation: String::new(),
            context: Context::Main,
            pqc: Pqc::NotFlagged,
            family: None,
        }
    }

    #[test]
    fn equal_assets_merge_and_collect_every_location() {
        let content = CbomContent {
            assets: vec![asset("ECDSA", "b.go"), asset("ECDSA", "a.go")],
            findings: vec![],
            libraries: vec![],
            coverage: None,
        };
        let normal = normalize(&content);
        assert_eq!(normal.assets.len(), 1);
        assert_eq!(normal.assets[0].locations.len(), 2);
        assert_eq!(normal.assets[0].locations[0].file, "a.go");
    }

    #[test]
    fn input_order_does_not_change_the_result() {
        let first = CbomContent {
            assets: vec![asset("RSA", "a.go"), asset("ECDSA", "b.go")],
            findings: vec![finding(0, "a.go", "R1"), finding(1, "b.go", "R2")],
            libraries: vec![],
            coverage: None,
        };
        let second = CbomContent {
            assets: vec![asset("ECDSA", "b.go"), asset("RSA", "a.go")],
            findings: vec![finding(0, "b.go", "R2"), finding(1, "a.go", "R1")],
            libraries: vec![],
            coverage: None,
        };
        assert_eq!(normalize(&first), normalize(&second));
    }

    #[test]
    fn a_finding_location_is_added_to_its_asset() {
        let content = CbomContent {
            assets: vec![asset("RSA", "a.go")],
            findings: vec![finding(0, "z.go", "R1")],
            libraries: vec![],
            coverage: None,
        };
        let normal = normalize(&content);
        assert!(normal.assets[0]
            .locations
            .contains(&Location::new("z.go", Some(1))));
    }

    #[test]
    fn coverage_is_carried_and_its_entries_are_sorted() {
        use crate::contract::{Coverage, IncompleteEntry, IncompleteReason};
        let entry = |file: &str| IncompleteEntry {
            file: file.to_string(),
            reason: IncompleteReason::TooLarge,
        };
        let content = CbomContent {
            coverage: Some(Coverage {
                files_analyzed: 3,
                incomplete: vec![entry("b"), entry("a")],
                ..Coverage::default()
            }),
            ..CbomContent::default()
        };
        let coverage = normalize(&content).coverage.expect("coverage carried");
        assert_eq!(coverage.files_analyzed, 3);
        assert_eq!(coverage.incomplete[0].file, "a");
    }

    #[test]
    fn findings_sort_by_file_line_and_rule() {
        let content = CbomContent {
            assets: vec![asset("RSA", "a.go")],
            findings: vec![finding(0, "b.go", "R1"), finding(0, "a.go", "R2")],
            libraries: vec![],
            coverage: None,
        };
        let normal = normalize(&content);
        assert_eq!(
            normal.findings[0].place.file().map(|l| l.file.as_str()),
            Some("a.go")
        );
    }
}
