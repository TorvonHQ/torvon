//! Hand-made scan results shared by the report tests.
#![allow(dead_code)] // each test crate uses a part of this module
#![allow(clippy::expect_used)] // integration tests fail loudly when setup fails

use torvon_cbom::{
    AssetKind, CbomContent, Context, CryptoAsset, Finding, Location, Place, Pqc, Primitive,
    Severity,
};
use torvon_detect::ScanSummary;
use torvon_report::{Report, ReportInput};
use torvon_rules::{LoadedRuleSet, RuleSet};

/// The tool line the fixtures build reports with.
pub const TOOL: &str = "torvon 0.1.0 (abc1234) cyclonedx-1.6 rules-0";

pub struct FindingSeed {
    pub rule: &'static str,
    pub severity: Severity,
    pub language: &'static str,
    pub file: &'static str,
    pub line: u32,
    pub context: Context,
}

pub const fn seed(
    rule: &'static str,
    severity: Severity,
    language: &'static str,
    file: &'static str,
    line: u32,
) -> FindingSeed {
    FindingSeed {
        rule,
        severity,
        language,
        file,
        line,
        context: Context::Main,
    }
}

pub fn content(specs: &[FindingSeed]) -> CbomContent {
    let mut content = CbomContent::default();
    for item in specs {
        let place = Location::new(item.file, Some(item.line));
        let asset = CryptoAsset::new(
            AssetKind::Algorithm,
            "RSA",
            Primitive::Signature,
            Some(1024),
            vec![place.clone()],
        )
        .expect("valid asset");
        content.assets.push(asset);
        content.findings.push(Finding {
            name_as_written: None,
            asset: content.assets.len() - 1,
            rule_id: item.rule.to_string(),
            track: None,
            severity: item.severity,
            status: None,
            language: item.language.to_string(),
            place: place.into(),
            recommendation: format!("fix {}", item.rule),
            context: item.context,
            pqc: Pqc::NotFlagged,
            family: None,
        });
    }
    content
}

pub fn build(content: &CbomContent, summary: &ScanSummary, rules: &dyn RuleSet) -> Report {
    let input = ReportInput {
        content,
        summary,
        rules,
        tool: TOOL,
    };
    Report::build(&input).expect("report builds")
}

pub fn empty_rules() -> LoadedRuleSet {
    LoadedRuleSet::default()
}

/// The file location of a seeded finding, to change it in place.
pub fn file_of(finding: &mut Finding) -> &mut Location {
    match &mut finding.place {
        Place::File(location) => location,
        Place::Endpoint(_) => unreachable!("seeded findings are in files"),
    }
}

/// Two findings of the rule `R`; the second one has a note after the recommendation.
pub fn one_rule_with_a_note() -> CbomContent {
    let mut content = content(&[
        seed("R", Severity::High, "go", "a.go", 1),
        seed("R", Severity::High, "go", "b.go", 2),
    ]);
    content.findings[1].recommendation = "fix R (kind argument)".to_string();
    content
}
