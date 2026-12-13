//! One call site, one finding: a rule hit without a value gives way to a hit of the same rule
//! on the same node with one, a rule that matched one value twice keeps its fuller match, and
//! a generic anti-pattern rule gives way to any other rule that matched the same node. Pure
//! policy over positions; it reads no source.

use std::collections::{BTreeMap, BTreeSet};

/// Byte offset of the `@finding` node, and of the `@algorithm` node when there is one.
type Site = (usize, Option<usize>);

/// A hit of one rule, placed by the node it is reported on and the value node it captured.
pub struct RuleSiteCandidate<T> {
    /// Index of the rule.
    pub rule: usize,
    /// Where the hit is reported, and which value it captured.
    pub site: Site,
    /// How many values the hit resolved.
    pub fullness: usize,
    /// True for a rule of a generic anti-pattern, which gives way to any other rule.
    pub generic: bool,
    /// What is kept.
    pub payload: T,
}

/// Drops a candidate without a value when `valued` holds its rule and node: the rule matched
/// an optional value there, so its default does not apply. `valued` names every hit that
/// captured a value, kept or not, so a value the scan cannot resolve gives no finding rather
/// than the default. The hit with a value wins whatever the fullness. Order is kept.
#[must_use]
pub fn drop_valueless_at_valued_sites<T>(
    candidates: Vec<RuleSiteCandidate<T>>,
    valued: &BTreeSet<(usize, usize)>,
) -> Vec<RuleSiteCandidate<T>> {
    candidates
        .into_iter()
        .filter(|c| c.site.1.is_some() || !valued.contains(&(c.rule, c.site.0)))
        .collect()
}

/// Keeps, of the candidates one rule has on one site and one value, the fullest; the first
/// wins a tie. Hits on other values of the same node (the elements of an array) are all kept.
/// Order is kept.
#[must_use]
pub fn keep_fullest_per_rule_site<T>(
    candidates: Vec<RuleSiteCandidate<T>>,
) -> Vec<RuleSiteCandidate<T>> {
    // Rule and site, then the fullness and position of the best candidate so far.
    let mut best: BTreeMap<(usize, Site), (usize, usize)> = BTreeMap::new();
    for (position, candidate) in candidates.iter().enumerate() {
        let entry = best
            .entry((candidate.rule, candidate.site))
            .or_insert((candidate.fullness, position));
        if candidate.fullness > entry.0 {
            *entry = (candidate.fullness, position);
        }
    }
    let kept: BTreeSet<usize> = best.values().map(|(_, position)| *position).collect();
    candidates
        .into_iter()
        .enumerate()
        .filter(|(position, _)| kept.contains(position))
        .map(|(_, candidate)| candidate)
        .collect()
}

/// Keeps the payload of every candidate except a generic one whose node (byte offset) is also
/// the node of a specific one. Order is kept.
#[must_use]
pub fn drop_generic_at_specific_sites<T>(candidates: Vec<RuleSiteCandidate<T>>) -> Vec<T> {
    let specific_sites: BTreeSet<usize> = candidates
        .iter()
        .filter(|candidate| !candidate.generic)
        .map(|candidate| candidate.site.0)
        .collect();
    candidates
        .into_iter()
        .filter(|c| !(c.generic && specific_sites.contains(&c.site.0)))
        .map(|candidate| candidate.payload)
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{
        drop_generic_at_specific_sites, drop_valueless_at_valued_sites, keep_fullest_per_rule_site,
        RuleSiteCandidate, Site,
    };

    fn candidate(
        rule: usize,
        site: Site,
        fullness: usize,
        payload: &str,
    ) -> RuleSiteCandidate<&str> {
        RuleSiteCandidate {
            rule,
            site,
            fullness,
            generic: false,
            payload,
        }
    }

    /// A candidate of rule `rule` on node `site`, generic or not.
    fn ranked(rule: usize, generic: bool, site: usize, payload: &str) -> RuleSiteCandidate<&str> {
        RuleSiteCandidate {
            generic,
            ..candidate(rule, (site, None), 1, payload)
        }
    }

    fn payloads(kept: Vec<RuleSiteCandidate<&str>>) -> Vec<&str> {
        kept.into_iter()
            .map(|candidate| candidate.payload)
            .collect()
    }

    #[test]
    fn one_rule_on_one_value_keeps_its_fullest_match() {
        let kept = payloads(keep_fullest_per_rule_site(vec![
            candidate(0, (5, Some(9)), 1, "without size"),
            candidate(0, (5, Some(9)), 2, "with size"),
            candidate(0, (20, Some(25)), 1, "elsewhere"),
        ]));
        assert_eq!(kept, ["with size", "elsewhere"]);
    }

    #[test]
    fn each_value_of_one_node_is_kept() {
        let kept = payloads(keep_fullest_per_rule_site(vec![
            candidate(0, (5, Some(6)), 1, "RS256"),
            candidate(0, (5, Some(14)), 1, "ES256"),
            candidate(0, (5, Some(22)), 1, "PS384"),
        ]));
        assert_eq!(kept, ["RS256", "ES256", "PS384"]);
    }

    #[test]
    fn a_tie_keeps_the_first_and_other_rules_are_untouched() {
        let kept = payloads(keep_fullest_per_rule_site(vec![
            candidate(0, (5, None), 1, "a"),
            candidate(0, (5, None), 1, "b"),
            candidate(1, (5, None), 1, "c"),
        ]));
        assert_eq!(kept, ["a", "c"]);
    }

    #[test]
    fn a_hit_without_a_value_yields_to_one_with_a_value_on_the_same_node() {
        let valued = BTreeSet::from([(0, 5), (2, 60)]);
        let kept = drop_valueless_at_valued_sites(
            vec![
                candidate(0, (5, None), 2, "default with a size"),
                candidate(0, (5, Some(30)), 1, "written"),
                candidate(1, (5, None), 1, "other rule"),
                candidate(0, (40, None), 1, "default elsewhere"),
                candidate(2, (60, None), 1, "default of an unresolved value"),
            ],
            &valued,
        );
        assert_eq!(
            payloads(kept),
            ["written", "other rule", "default elsewhere"]
        );
    }

    #[test]
    fn a_generic_candidate_yields_to_a_specific_one_on_the_same_site() {
        let kept = drop_generic_at_specific_sites(vec![
            ranked(0, true, 5, "generic"),
            ranked(1, false, 5, "specific"),
        ]);
        assert_eq!(kept, ["specific"]);
    }

    #[test]
    fn a_generic_candidate_alone_or_elsewhere_is_kept() {
        let kept = drop_generic_at_specific_sites(vec![
            ranked(0, true, 5, "a"),
            ranked(1, false, 9, "b"),
            ranked(0, true, 9, "c"),
        ]);
        assert_eq!(kept, ["a", "b"]);
    }

    #[test]
    fn two_specific_candidates_on_one_site_are_both_kept() {
        let kept = drop_generic_at_specific_sites(vec![
            ranked(0, false, 5, "a"),
            ranked(1, false, 5, "b"),
        ]);
        assert_eq!(kept, ["a", "b"]);
    }
}
