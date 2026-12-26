//! Raw findings to the contract: one asset and one finding per detection. The contract's
//! mapping merges equal assets, so one asset ends up with every place it is used.

use torvon_cbom::{
    CbomContent, ContractError, Coverage, CryptoAsset, Finding, Location, Primitive,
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
                track: raw.track.map(rule_values::track),
                severity: rule_values::severity(severity_of(raw)),
                status: raw.status.map(rule_values::status),
                language: file.language.name().to_string(),
                place: place.into(),
                recommendation: recommendation_of(raw),
                context: file.context,
                pqc: raw.rule.pqc,
                family: raw.family,
            });
        }
    }
    content.check()?;
    Ok(content)
}

/// The rule's recommendation, with the note of this finding after it.
fn recommendation_of(raw: &RawFinding) -> String {
    match &raw.note {
        Some(note) => format!("{} {note}", raw.rule.recommendation),
        None => raw.rule.recommendation.clone(),
    }
}

fn asset_of(raw: &RawFinding, place: Location) -> Result<CryptoAsset, ContractError> {
    let primitive = raw.primitive.unwrap_or(Primitive::Unknown);
    CryptoAsset::new(
        raw.rule.asset,
        raw.algorithm.clone(),
        primitive,
        raw.key_size,
        vec![place],
    )
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use torvon_cbom::{Context, Coverage, Family, Pqc, Primitive};
    use torvon_rules::{ContextWords, Language, Pattern, Rule, Severity, Status, Track};

    use super::assemble;
    use crate::analysis::AnalyzedFile;
    use crate::engine::{FileAnalysis, RawFinding};
    use crate::language::SourceLanguage;

    #[test]
    fn a_finding_keeps_its_own_track_status_and_primitive() {
        let pattern = Pattern::Query {
            expression: "(string) @algorithm".to_string(),
            context: ContextWords::default(),
        };
        let mut rule = Rule::new("r-ts", Language::Ts, pattern, Severity::High, "fix");
        rule.pqc = Pqc::Vulnerable;
        let raw = RawFinding {
            rule: Arc::new(rule),
            line: 3,
            key_size: None,
            algorithm: "x25519".to_string(),
            family: Some(Family::EllipticCurve),
            track: Some(Track::A),
            status: Some(Status::Collectable),
            primitive: Some(Primitive::KeyAgree),
            note: None,
        };
        let file = AnalyzedFile {
            path: "src/a.ts".to_string(),
            language: SourceLanguage::Ts,
            context: Context::Main,
            analysis: FileAnalysis {
                findings: vec![raw],
                ..FileAnalysis::default()
            },
        };
        let content = assemble(&[file], &[], Coverage::default()).expect("valid content");
        let finding = &content.findings[0];
        assert_eq!(finding.track, Some(torvon_cbom::Track::A));
        assert_eq!(finding.status, Some(torvon_cbom::Status::CollectableToday));
        assert_eq!(content.assets[0].primitive, Primitive::KeyAgree);
    }
}
