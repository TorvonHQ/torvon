//! The findings above informational, added up by the name they are listed under.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use torvon_cbom::{Context, Pqc, Primitive, Severity, Track};

use super::shown_name;
use crate::model::{above_informational, FindingView};

/// What the quantum risk of a finding applies to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Use {
    Signature,
    KeyExchange,
    Encryption,
    Undetermined,
}

impl Use {
    /// The use of a vulnerable finding: what its primitive proves, else its track.
    fn of(finding: &FindingView) -> Self {
        Self::from(finding.primitive, finding.track)
    }

    fn from(primitive: Primitive, track: Option<Track>) -> Self {
        match primitive {
            Primitive::Signature => Self::Signature,
            Primitive::Pke => Self::Encryption,
            Primitive::KeyAgree | Primitive::Kem => Self::KeyExchange,
            _ => match track {
                Some(Track::B) => Self::Signature,
                Some(Track::A) => Self::KeyExchange,
                None => Self::Undetermined,
            },
        }
    }

    pub(super) const fn word(self) -> &'static str {
        match self {
            Self::Signature => "signature",
            Self::KeyExchange => "key exchange",
            Self::Encryption => "encryption",
            Self::Undetermined => "undetermined",
        }
    }
}

/// One line of the summary.
#[derive(Debug, Default)]
pub(super) struct AlgorithmLine {
    pub(super) name: String,
    pub(super) uses: BTreeSet<Use>,
    /// Findings outside tests.
    pub(super) main: u32,
    /// Findings in tests.
    pub(super) test: u32,
    worst_main: Option<Severity>,
    worst_test: Option<Severity>,
}

impl AlgorithmLine {
    fn add(&mut self, finding: &FindingView) {
        if finding.pqc == Pqc::Vulnerable {
            self.uses.insert(Use::of(finding));
        }
        let (count, worst) = match finding.context {
            Context::Main => (&mut self.main, &mut self.worst_main),
            Context::Test => (&mut self.test, &mut self.worst_test),
        };
        *count = count.saturating_add(1);
        // `Severity` is declared most severe first.
        *worst = Some(worst.map_or(finding.severity, |seen| seen.min(finding.severity)));
    }

    /// The worst severity outside tests, or in tests for a name found only there.
    pub(super) fn worst(&self) -> Option<Severity> {
        self.worst_main.or(self.worst_test)
    }
}

/// The lines in report order: outside tests first, then by severity, vulnerable, count, name.
pub(super) fn all(findings: &[FindingView]) -> Vec<AlgorithmLine> {
    let mut by_name: BTreeMap<String, AlgorithmLine> = BTreeMap::new();
    for finding in findings {
        if above_informational(finding.severity) {
            let name = shown_name::of(finding);
            by_name.entry(name).or_default().add(finding);
        }
    }
    let mut lines: Vec<AlgorithmLine> = by_name
        .into_iter()
        .map(|(name, line)| AlgorithmLine { name, ..line })
        .collect();
    // Stable: names that are equal in everything else stay in name order.
    lines.sort_by_key(|line| {
        (
            line.main == 0,
            line.worst(),
            line.uses.is_empty(),
            Reverse(line.main),
        )
    });
    lines
}

#[cfg(test)]
mod tests {
    use torvon_cbom::{Primitive, Track};

    use super::Use;

    #[test]
    fn the_primitive_decides_and_the_track_only_fills_a_gap() {
        for (primitive, track, word) in [
            (Primitive::Signature, Some(Track::A), "signature"),
            (Primitive::Pke, Some(Track::B), "encryption"),
            (Primitive::KeyAgree, Some(Track::B), "key exchange"),
            (Primitive::Kem, None, "key exchange"),
            (Primitive::Unknown, Some(Track::B), "signature"),
            (Primitive::Unknown, Some(Track::A), "key exchange"),
            (Primitive::Unknown, None, "undetermined"),
        ] {
            assert_eq!(
                Use::from(primitive, track).word(),
                word,
                "{primitive:?} {track:?}"
            );
        }
    }
}
