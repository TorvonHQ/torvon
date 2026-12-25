//! Turns a hit whose captures are resolved into a finding of the file.

use super::found::{FileAnalysis, RawFinding};
use super::language_engine::CompiledRule;
use super::text_guard;

/// The values a hit captured, resolved and filtered.
#[derive(Default)]
pub struct Captured {
    pub algorithm: Option<String>,
    pub key_size: Option<String>,
}

impl Captured {
    /// How many values the hit resolved: of two hits of one rule on one value, the fuller one
    /// is kept.
    #[must_use]
    pub fn fullness(&self) -> usize {
        usize::from(self.algorithm.is_some()) + usize::from(self.key_size.is_some())
    }
}

/// Records a finding, or counts it as rejected when no algorithm name can be kept.
pub fn keep<'a>(
    compiled: &CompiledRule,
    line: u32,
    captured: &Captured,
    found: &'a mut FileAnalysis,
) -> Option<&'a mut RawFinding> {
    let rule = &compiled.rule;
    let (algorithm, key_size) = if rule.redact {
        (rule.algorithm.clone(), None)
    } else {
        let name = captured
            .algorithm
            .as_deref()
            .and_then(text_guard::algorithm)
            .or_else(|| rule.algorithm.clone());
        (
            name,
            captured.key_size.as_deref().and_then(text_guard::key_size),
        )
    };
    let Some(algorithm) = algorithm else {
        found.rejected += 1;
        return None;
    };
    let resolved = compiled.variant_resolver.resolve(&algorithm);
    found.findings.push(RawFinding {
        rule: rule.clone(),
        line,
        key_size,
        family: compiled.family_resolver.resolve(&algorithm),
        algorithm,
        track: resolved.track,
        status: resolved.status,
        primitive: resolved.primitive,
        note: None,
    });
    found.findings.last_mut()
}
