//! One call site, one finding: a generic anti-pattern rule gives way to any other rule that
//! matched the same node. Pure policy over positions; it reads no source.

use std::collections::BTreeSet;

/// Keeps every candidate except a generic one whose site (byte offset of the node) is also the
/// site of a specific one. Each candidate is `(is_generic, site, payload)`; order is kept.
#[must_use]
pub fn drop_generic_at_specific_sites<T>(candidates: Vec<(bool, usize, T)>) -> Vec<T> {
    let specific_sites: BTreeSet<usize> = candidates
        .iter()
        .filter(|(generic, ..)| !generic)
        .map(|(_, site, _)| *site)
        .collect();
    candidates
        .into_iter()
        .filter(|(generic, site, _)| !(*generic && specific_sites.contains(site)))
        .map(|(.., payload)| payload)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::drop_generic_at_specific_sites;

    #[test]
    fn a_generic_candidate_yields_to_a_specific_one_on_the_same_site() {
        let kept =
            drop_generic_at_specific_sites(vec![(true, 5, "generic"), (false, 5, "specific")]);
        assert_eq!(kept, ["specific"]);
    }

    #[test]
    fn a_generic_candidate_alone_or_elsewhere_is_kept() {
        let kept =
            drop_generic_at_specific_sites(vec![(true, 5, "a"), (false, 9, "b"), (true, 9, "c")]);
        assert_eq!(kept, ["a", "b"]);
    }

    #[test]
    fn two_specific_candidates_on_one_site_are_both_kept() {
        let kept = drop_generic_at_specific_sites(vec![(false, 5, "a"), (false, 5, "b")]);
        assert_eq!(kept, ["a", "b"]);
    }
}
