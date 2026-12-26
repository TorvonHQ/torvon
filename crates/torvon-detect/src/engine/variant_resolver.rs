//! The track, status and primitive of a finding, decided from the rule's `by_algorithm`
//! entries and the algorithm name.

use regex::bytes::Regex;
use torvon_cbom::{AssetKind, Primitive};
use torvon_rules::{AlgorithmVariant, Rule, Status, Track};

use super::engine_error::EngineError;
use super::whole_name::whole_name_regex;

/// The values a finding carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Resolved {
    /// Quantum threat track.
    pub track: Option<Track>,
    /// Collectable or forgeable.
    pub status: Option<Status>,
    /// What the algorithm is for; `None` for an asset that is not an algorithm.
    pub primitive: Option<Primitive>,
}

/// The compiled `by_algorithm` entries of one rule, with the rule's own values.
#[derive(Debug)]
pub struct VariantResolver {
    own: Resolved,
    entries: Vec<(Regex, AlgorithmVariant)>,
}

impl VariantResolver {
    /// Compiles the entry patterns of `rule`; each matches a whole name, in any letter case.
    pub fn new(rule: &Rule) -> Result<Self, EngineError> {
        let entries = rule
            .by_algorithm
            .iter()
            .map(|variant| {
                let regex = whole_name_regex(&variant.pattern).ok_or_else(|| {
                    EngineError::new(&rule.id, "a by_algorithm pattern does not compile")
                })?;
                Ok((regex, variant.clone()))
            })
            .collect::<Result<_, EngineError>>()?;
        let algorithm = rule.asset == AssetKind::Algorithm;
        Ok(Self {
            own: Resolved {
                track: rule.track,
                status: rule.status,
                primitive: algorithm.then(|| rule.primitive.unwrap_or(Primitive::Unknown)),
            },
            entries,
        })
    }

    /// The entry that applies to `algorithm`: the first that matches it.
    #[must_use]
    pub fn entry(&self, algorithm: &str) -> Option<&AlgorithmVariant> {
        self.entries
            .iter()
            .find(|(pattern, _)| pattern.is_match(algorithm.as_bytes()))
            .map(|(_, variant)| variant)
    }

    /// The values for `algorithm`: those of the first entry that matches it, over the rule's.
    #[must_use]
    pub fn resolve(&self, algorithm: &str) -> Resolved {
        let Some(variant) = self.entry(algorithm) else {
            return self.own;
        };
        Resolved {
            track: variant.track.or(self.own.track),
            status: variant.status.or(self.own.status),
            primitive: self
                .own
                .primitive
                .map(|own| variant.primitive.unwrap_or(own)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Resolved, VariantResolver};
    use torvon_cbom::{AssetKind, Primitive};
    use torvon_rules::{
        AlgorithmVariant, ContextWords, Language, Pattern, Rule, Severity, Status, Track,
    };

    fn rule_with(entries: Vec<AlgorithmVariant>) -> Rule {
        let pattern = Pattern::Query {
            expression: "(string) @algorithm".to_string(),
            context: ContextWords::default(),
        };
        let mut rule = Rule::new("r", Language::Ts, pattern, Severity::High, "fix");
        rule.by_algorithm = entries;
        rule
    }

    fn entry(pattern: &str, track: Track, primitive: Primitive) -> AlgorithmVariant {
        AlgorithmVariant {
            name: None,
            asset: None,
            material: None,
            pattern: pattern.to_string(),
            track: Some(track),
            status: (track == Track::A).then_some(Status::Collectable),
            primitive: Some(primitive),
        }
    }

    #[test]
    fn the_first_matching_entry_applies_to_the_whole_name_in_any_case() {
        let rule = rule_with(vec![
            entry("rsa-pss|ed25519", Track::B, Primitive::Signature),
            entry("x25519|dh", Track::A, Primitive::KeyAgree),
            entry("ed.*", Track::A, Primitive::Pke),
        ]);
        let resolver = VariantResolver::new(&rule).expect("compiles");
        let ed = resolver.resolve("ED25519");
        assert_eq!(ed.track, Some(Track::B));
        assert_eq!(ed.primitive, Some(Primitive::Signature));
        let dh = resolver.resolve("dh");
        assert_eq!(
            dh,
            Resolved {
                track: Some(Track::A),
                status: Some(Status::Collectable),
                primitive: Some(Primitive::KeyAgree),
            }
        );
        assert_eq!(resolver.resolve("dhx").track, None, "whole name only");
    }

    #[test]
    fn no_entry_or_no_match_keeps_the_rule_values() {
        let mut rule = rule_with(Vec::new());
        rule.track = Some(Track::B);
        let plain = VariantResolver::new(&rule)
            .expect("compiles")
            .resolve("rsa");
        assert_eq!(plain.track, Some(Track::B));
        assert_eq!(plain.primitive, Some(Primitive::Unknown));
        let rule = rule_with(vec![entry("x25519", Track::A, Primitive::KeyAgree)]);
        let missed = VariantResolver::new(&rule)
            .expect("compiles")
            .resolve("rsa");
        assert_eq!((missed.track, missed.status), (None, None));
        assert_eq!(missed.primitive, Some(Primitive::Unknown));
    }

    #[test]
    fn an_entry_keeps_the_rule_value_it_does_not_set() {
        let mut rule = rule_with(vec![AlgorithmVariant {
            name: None,
            asset: None,
            material: None,
            pattern: "ec".to_string(),
            track: None,
            status: None,
            primitive: Some(Primitive::Signature),
        }]);
        rule.track = Some(Track::B);
        let resolved = VariantResolver::new(&rule).expect("compiles").resolve("ec");
        assert_eq!(resolved.track, Some(Track::B));
        assert_eq!(resolved.primitive, Some(Primitive::Signature));
    }

    #[test]
    fn a_non_algorithm_asset_has_no_primitive() {
        let mut rule = rule_with(Vec::new());
        rule.asset = AssetKind::Protocol;
        rule.primitive = None;
        let resolved = VariantResolver::new(&rule)
            .expect("compiles")
            .resolve("TLSv1");
        assert_eq!(resolved.primitive, None);
    }

    #[test]
    fn a_pattern_that_does_not_compile_names_the_rule() {
        let rule = rule_with(vec![entry("(", Track::B, Primitive::Signature)]);
        let error = VariantResolver::new(&rule).expect_err("refused");
        assert!(error.to_string().contains('r'));
    }
}
