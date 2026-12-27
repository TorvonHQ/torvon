//! Builds the finding of one value. Every name it holds comes from the rules; from the file
//! come only lines and a key size that passed the text guard.

use regex::Regex;
use torvon_cbom::{AssetKind, Primitive};
use torvon_rules::UsageOutcome;
use tree_sitter::Node;

use super::blocks::{attribute, Module};
use super::table::Reading;
use super::value::{literal, Argument};
use crate::engine::found::RawFinding;
use crate::engine::language_engine::CompiledRule;
use crate::engine::text_guard;

/// What the recommendation says when the value is the documented default.
pub const DEFAULT_NOTE: &str = "The value may be a default: the argument is not set.";

/// What it says when another argument decides the value.
pub const FIXED_NOTE: &str = "Another argument of the resource fixes this value.";

/// A value and where it was found.
pub struct Site<'a, 't, 's> {
    pub module: &'a Module<'t, 's>,
    /// The body that holds the argument, and so its siblings.
    pub body: Option<Node<'t>>,
    pub text: &'a str,
    pub line: u32,
    /// What to say about where the value came from.
    pub note: Option<&'static str>,
}

impl Site<'_, '_, '_> {
    /// The value of a sibling, or its documented default, and whether the default was taken.
    fn sibling(&self, name: &str, default: Option<&String>) -> Option<(String, bool)> {
        let written = self
            .body
            .and_then(|body| attribute(body, self.module.source, name));
        match literal(written, self.module) {
            Argument::Literal { text, .. } => Some((text, false)),
            Argument::Absent if !self.module.partial => default.map(|d| (d.clone(), true)),
            _ => None,
        }
    }

    fn outcome<'r>(&self, reading: &'r Reading) -> Option<(&'r UsageOutcome, bool)> {
        let usage = reading.usage.as_ref()?;
        let (value, defaulted) = self.sibling(&usage.argument, usage.default.as_ref())?;
        let outcome = reading.entry.on_usage.iter().find(|o| o.usage == value)?;
        Some((outcome, defaulted))
    }

    /// The `size` group of the value, or of the sibling the entry names, and whether that
    /// sibling is absent and its default was read.
    fn key_size(&self, reading: &Reading) -> (Option<u32>, bool) {
        let (Some(pattern), Some(from)) = (&reading.size, &reading.entry.size) else {
            return (size_in(&reading.pattern, self.text), false);
        };
        let Some((value, defaulted)) = self.sibling(&from.argument, from.default.as_ref()) else {
            return (None, false);
        };
        let size = size_in(pattern, &value);
        (size, defaulted && size.is_some())
    }

    /// The finding of `reading` for this value.
    pub fn finding(&self, compiled: &CompiledRule, reading: &Reading) -> RawFinding {
        let rule = &compiled.rule;
        let entry = &reading.entry;
        let (outcome, default_usage) = match self.outcome(reading) {
            Some((outcome, defaulted)) => (Some(outcome), defaulted),
            None => (None, false),
        };
        let algorithm = outcome
            .and_then(|o| o.algorithm.clone())
            .unwrap_or_else(|| entry.algorithm.clone());
        let primitive = outcome
            .and_then(|o| o.primitive)
            .or(entry.primitive)
            .or(rule.primitive)
            .unwrap_or(Primitive::Unknown);
        let (key_size, default_size) = self.key_size(reading);
        RawFinding {
            rule: rule.clone(),
            line: self.line,
            key_size,
            asset: rule.asset,
            material: rule.material,
            name_as_written: None,
            size_is_own: true,
            key_family: None,
            family: compiled.family_resolver.resolve(&algorithm),
            algorithm,
            track: outcome.and_then(|o| o.track).or(entry.track).or(rule.track),
            status: outcome
                .and_then(|o| o.status)
                .or(entry.status)
                .or(rule.status),
            primitive: (rule.asset == AssetKind::Algorithm).then_some(primitive),
            note: self
                .note
                .or((default_size || default_usage).then_some(DEFAULT_NOTE))
                .map(str::to_string),
        }
    }
}

fn size_in(pattern: &Regex, value: &str) -> Option<u32> {
    let found = pattern.captures(value)?;
    text_guard::key_size(found.name("size")?.as_str())
}

/// The finding of a value that could not be determined, naming the resource type and argument
/// as the declaration spells them.
pub fn unresolved(
    compiled: &CompiledRule,
    line: u32,
    resource: &str,
    argument: &str,
) -> RawFinding {
    let rule = &compiled.rule;
    let algorithm = rule.algorithm.clone().unwrap_or_default();
    RawFinding {
        rule: rule.clone(),
        line,
        key_size: None,
        asset: rule.asset,
        material: rule.material,
        name_as_written: None,
        size_is_own: true,
        key_family: None,
        family: compiled.family_resolver.resolve(&algorithm),
        algorithm,
        track: rule.track,
        status: rule.status,
        primitive: rule.primitive,
        note: Some(format!("({resource} {argument})")),
    }
}
