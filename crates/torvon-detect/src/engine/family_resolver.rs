//! The family of a finding, decided from the rule's `family` and the algorithm name.

use regex::bytes::Regex;
use torvon_cbom::Family;
use torvon_rules::{FamilyRule, Rule};

use super::engine_error::EngineError;
use super::whole_name::whole_name_regex;

/// The compiled form of a rule's `family`.
#[derive(Debug)]
pub struct FamilyResolver(Compiled);

#[derive(Debug)]
enum Compiled {
    None,
    Fixed(Family),
    ByName(Vec<(Family, Regex)>),
}

impl FamilyResolver {
    /// Compiles the family patterns of `rule`; each matches a whole name, in any letter case.
    pub fn new(rule: &Rule) -> Result<Self, EngineError> {
        let compiled = match &rule.family {
            None => Compiled::None,
            Some(FamilyRule::Fixed(family)) => Compiled::Fixed(*family),
            Some(FamilyRule::ByName(names)) => Compiled::ByName(
                names
                    .iter()
                    .map(|(family, pattern)| {
                        let regex = whole_name_regex(pattern).ok_or_else(|| {
                            EngineError::new(&rule.id, "a family pattern does not compile")
                        })?;
                        Ok((*family, regex))
                    })
                    .collect::<Result<_, EngineError>>()?,
            ),
        };
        Ok(Self(compiled))
    }

    /// The family of `algorithm`; `None` when the rule is not vulnerable.
    #[must_use]
    pub fn resolve(&self, algorithm: &str) -> Option<Family> {
        match &self.0 {
            Compiled::None => None,
            Compiled::Fixed(family) => Some(*family),
            Compiled::ByName(names) => {
                let mut matching = names
                    .iter()
                    .filter(|(_, pattern)| pattern.is_match(algorithm.as_bytes()));
                // No match and two matches are both "not proven".
                match (matching.next(), matching.next()) {
                    (Some((family, _)), None) => Some(*family),
                    _ => Some(Family::Unknown),
                }
            }
        }
    }
}
