//! Turns a hit whose captures are resolved into a finding of the file.

use torvon_cbom::AssetKind;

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
    let family = compiled.family_resolver.resolve(&algorithm);
    // Family and track read the name as written; the entry may then name the asset itself.
    let entry = compiled.variant_resolver.entry(&algorithm);
    let asset = entry.and_then(|entry| entry.asset).unwrap_or(rule.asset);
    let (algorithm, written) = match entry.and_then(|entry| entry.name.clone()) {
        Some(name) => (name, Some(algorithm)),
        None => (algorithm, None),
    };
    found.findings.push(RawFinding {
        asset,
        material: entry.and_then(|entry| entry.material).or(rule.material),
        name_as_written: written,
        rule: rule.clone(),
        line,
        key_size,
        size_is_own: true,
        key_family: None,
        family,
        algorithm,
        track: resolved.track,
        status: resolved.status,
        primitive: resolved.primitive.filter(|_| asset == AssetKind::Algorithm),
        note: None,
    });
    found.findings.last_mut()
}
