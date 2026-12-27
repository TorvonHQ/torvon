//! Which severity a key size gives a finding.

use torvon_cbom::{Family, Pqc};
use torvon_rules::{KeySizeSeverity, Severity};

use super::found::RawFinding;

/// The severity of a finding: the band's for a small key, else the rule's.
#[must_use]
pub fn severity_of(finding: &RawFinding) -> Severity {
    band_of(finding).map_or(finding.rule.severity, |band| band.severity)
}

/// The size band that applies to `finding`: it carries a size of its own that is under the
/// band, and the key is a vulnerable one whose strength is that size. An elliptic curve or a
/// symmetric size is never judged by these numbers.
#[must_use]
pub fn band_of(finding: &RawFinding) -> Option<&KeySizeSeverity> {
    let band = finding.rule.severity_by_key_size.as_ref()?;
    let own = (finding.rule.pqc == Pqc::Vulnerable)
        .then_some(finding.family)
        .flatten();
    let small = finding.size_is_own && finding.key_size? < band.below;
    let sized = own
        .or(finding.key_family)
        .is_some_and(Family::is_sized_by_bits);
    (small && sized).then_some(band)
}
