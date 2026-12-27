//! What the scan says about the post-quantum migration: counts over every finding, listed or
//! not, and the analyzed languages where post-quantum use is not detected.

use torvon_cbom::{CbomContent, Context, Family, Finding, Pqc, Track};
use torvon_rules::RuleSet;

use super::coverage::LanguageCoverage;

/// Said with the counts in every format that shows them, so zero is never read as an all-clear.
pub const PQC_LIMIT: &str = "These counts cover only what the rules and the analyzed languages \
    detect. Neither an unmarked finding nor a count of zero shows that nothing is vulnerable. \
    A post-quantum or hybrid count says nothing about standardization or correct use.";

/// Counts by post-quantum classification. Declared libraries are never classified.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PqcSummary {
    /// Vulnerable findings of the key exchange track.
    pub key_exchange: u32,
    /// Vulnerable findings of the signature track.
    pub signature: u32,
    /// Vulnerable findings whose rule states no track.
    pub undetermined: u32,
    /// Vulnerable findings in test code, of any track.
    pub vulnerable_in_tests: u32,
    families: [u32; Family::ALL.len()],
    /// Findings of post-quantum use.
    pub post_quantum: u32,
    /// Findings of a classical and a post-quantum algorithm combined.
    pub hybrid: u32,
    /// Cryptographic findings that are not marked.
    pub not_flagged: u32,
    /// Declared libraries, which are not classified.
    pub libraries_not_classified: u32,
    /// Analyzed languages with no post-quantum rule, in catalogue order.
    pub no_post_quantum_detection: Vec<&'static str>,
}

fn bump(count: &mut u32) {
    *count = count.saturating_add(1);
}

impl PqcSummary {
    /// Every vulnerable finding.
    #[must_use]
    pub fn vulnerable(&self) -> u32 {
        self.key_exchange
            .saturating_add(self.signature)
            .saturating_add(self.undetermined)
    }

    /// Vulnerable findings of one family.
    #[must_use]
    pub fn of_family(&self, family: Family) -> u32 {
        self.families[family as usize]
    }

    pub(super) fn of(
        content: &CbomContent,
        languages: &[LanguageCoverage],
        rules: &dyn RuleSet,
    ) -> Self {
        let mut summary = Self {
            libraries_not_classified: u32::try_from(content.libraries.len()).unwrap_or(u32::MAX),
            no_post_quantum_detection: without_post_quantum(languages, rules),
            ..Self::default()
        };
        for finding in &content.findings {
            summary.add(finding);
        }
        summary
    }

    fn add(&mut self, finding: &Finding) {
        match finding.pqc {
            Pqc::Vulnerable => self.add_vulnerable(finding),
            Pqc::PostQuantum => bump(&mut self.post_quantum),
            Pqc::Hybrid => bump(&mut self.hybrid),
            Pqc::NotFlagged => bump(&mut self.not_flagged),
        }
    }

    fn add_vulnerable(&mut self, finding: &Finding) {
        if finding.context == Context::Test {
            bump(&mut self.vulnerable_in_tests);
        }
        match finding.track {
            Some(Track::A) => bump(&mut self.key_exchange),
            Some(Track::B) => bump(&mut self.signature),
            None => bump(&mut self.undetermined),
        }
        // A CBOM read from elsewhere may lack the family; it still has to add up.
        let family = finding.family.unwrap_or(Family::Unknown);
        bump(&mut self.families[family as usize]);
    }
}

fn without_post_quantum(languages: &[LanguageCoverage], rules: &dyn RuleSet) -> Vec<&'static str> {
    languages
        .iter()
        .filter(|language| language.files_analyzed > 0)
        .filter(|language| {
            !rules.rules().iter().any(|rule| {
                rule.language.as_str() == language.language && rule.pqc == Pqc::PostQuantum
            })
        })
        .map(|language| language.language)
        .collect()
}
