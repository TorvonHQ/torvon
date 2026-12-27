//! Raw findings to the contract: one asset and one finding per detection. The contract's
//! mapping merges equal assets, so one asset ends up with every place it is used.

use torvon_cbom::{
    AssetKind, CbomContent, ContractError, Coverage, CryptoAsset, Finding, Location, Primitive,
};
use torvon_rules::NameCatalogue;

use super::{library_assembly, rule_values};
use crate::analysis::{AnalyzedFile, ReadManifest};
use crate::engine::{band_of, mode_of, severity_of, RawFinding};

/// Builds the content for `files`, which must be in the order the source listed them.
pub fn assemble(
    files: &[AnalyzedFile],
    manifests: &[ReadManifest],
    coverage: Coverage,
    names: &NameCatalogue,
) -> Result<CbomContent, ContractError> {
    let mut content = CbomContent {
        libraries: library_assembly::libraries(manifests),
        coverage: Some(coverage),
        ..CbomContent::default()
    };
    for file in files {
        for raw in &file.analysis.findings {
            let place = Location::new(file.path.as_str(), Some(raw.line));
            let (name, name_as_written) = naming(raw, names);
            content.assets.push(asset_of(raw, name, place.clone())?);
            content.findings.push(Finding {
                name_as_written,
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

/// The rule's recommendation, or the text of the size band when it applies and has one, with
/// the note of this finding after it.
fn recommendation_of(raw: &RawFinding) -> String {
    let text = band_of(raw)
        .and_then(|band| band.recommendation.as_deref())
        .unwrap_or(&raw.rule.recommendation);
    match &raw.note {
        Some(note) => format!("{text} {note}"),
        None => text.to_string(),
    }
}

/// The name of the asset, and the written name when the two differ. The canonical name is
/// given here, last, so that rules, variants and families read the name as written.
fn naming(raw: &RawFinding, names: &NameCatalogue) -> (String, Option<String>) {
    let name = names
        .canonical(&raw.algorithm, raw.rule.language)
        .filter(|_| raw.asset == AssetKind::Algorithm)
        .unwrap_or(&raw.algorithm);
    let written = raw.name_as_written.as_ref().unwrap_or(&raw.algorithm);
    (name.to_string(), (written != name).then(|| written.clone()))
}

fn asset_of(raw: &RawFinding, name: String, place: Location) -> Result<CryptoAsset, ContractError> {
    let primitive = raw.primitive.unwrap_or(Primitive::Unknown);
    let mode = mode_of(&name, primitive);
    let asset = CryptoAsset::new(raw.asset, name, primitive, raw.key_size, vec![place])?;
    Ok(asset.with_mode(mode).with_material(raw.material))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use torvon_cbom::{Context, Coverage, Family, Pqc, Primitive};
    use torvon_rules::{
        ContextWords, Language, NameCatalogue, Pattern, Rule, Severity, Status, Track,
    };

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
            size_is_own: true,
            asset: torvon_cbom::AssetKind::Algorithm,
            material: None,
            name_as_written: None,
            key_family: None,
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
            elapsed: std::time::Duration::ZERO,
            analysis: FileAnalysis {
                findings: vec![raw],
                ..FileAnalysis::default()
            },
        };
        let content = assemble(&[file], &[], Coverage::default(), &NameCatalogue::default())
            .expect("valid content");
        let finding = &content.findings[0];
        assert_eq!(finding.track, Some(torvon_cbom::Track::A));
        assert_eq!(finding.status, Some(torvon_cbom::Status::CollectableToday));
        assert_eq!(content.assets[0].primitive, Primitive::KeyAgree);
    }
}
