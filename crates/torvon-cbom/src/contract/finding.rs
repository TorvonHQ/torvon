//! A reported issue about an asset.

use super::contract_error::ContractError;
use super::place::Place;
use super::pqc::{Family, Pqc};
use super::string_enum::string_enum;

string_enum! {
    /// Which migration track the finding belongs to.
    Track {
        /// Key exchange.
        A => "A",
        /// Signature.
        B => "B",
    }
}

string_enum! {
    /// How serious the finding is. The mapping from rules to severity is decided elsewhere.
    Severity {
        /// Critical.
        Critical => "critical",
        /// High.
        High => "high",
        /// Medium.
        Medium => "medium",
        /// Low.
        Low => "low",
        /// Informational.
        Informational => "informational",
    }
}

string_enum! {
    /// How exposed the asset is.
    Status {
        /// Traffic protected by it can be recorded today.
        CollectableToday => "collectable-today",
        /// A long-lived signature that could be forged.
        LongLivedForgeable => "long-lived-forgeable",
        /// An ephemeral signature that could be forged.
        EphemeralForgeable => "ephemeral-forgeable",
    }
}

string_enum! {
    /// Whether the finding is in production code or in test code.
    Context {
        /// Production code.
        Main => "main",
        /// A test directory or test file.
        Test => "test",
    }
}

/// A finding about one asset at one place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Position of the asset in `CbomContent::assets`.
    pub asset: usize,
    /// Stable identifier of the rule that fired.
    pub rule_id: String,
    /// Migration track, when the rule states one.
    pub track: Option<Track>,
    /// Severity.
    pub severity: Severity,
    /// Exposure, when the rule states one.
    pub status: Option<Status>,
    /// Language identifier of the scanned file (`java`, `go`, `csharp`, `ts`, `python`, `manifest`).
    pub language: String,
    /// Where the rule fired: a file, or a network endpoint. Its location is one of the
    /// asset's locations.
    pub place: Place,
    /// Catalog text on what to do; may be empty.
    pub recommendation: String,
    /// Production code or test code.
    pub context: Context,
    /// Post-quantum classification.
    pub pqc: Pqc,
    /// Algorithm family; Torvon writes one exactly for vulnerable findings.
    pub family: Option<Family>,
    /// The name as the source writes it; present only when it differs from the asset name.
    pub name_as_written: Option<String>,
}

impl Finding {
    /// Checks the rules a finding must meet by itself.
    pub fn check(&self) -> Result<(), ContractError> {
        if self.rule_id.trim().is_empty() {
            return Err(ContractError::EmptyRuleId);
        }
        if self.family.is_some() && self.pqc != Pqc::Vulnerable {
            return Err(ContractError::FamilyWithoutVulnerable);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{Context, ContractError, Finding, Pqc, Severity, Status, Track};
    use crate::contract::{Location, Place};

    fn finding(rule_id: &str) -> Finding {
        Finding {
            name_as_written: None,
            asset: 0,
            rule_id: rule_id.to_string(),
            track: Some(Track::B),
            severity: Severity::High,
            status: Some(Status::LongLivedForgeable),
            language: "java".to_string(),
            place: Place::File(Location::new("a.java", None)),
            recommendation: String::new(),
            context: Context::Main,
            pqc: Pqc::NotFlagged,
            family: None,
        }
    }

    #[test]
    fn enum_values_round_trip_through_their_text() {
        for value in Track::ALL {
            assert_eq!(Track::parse(value.as_str()), Some(*value));
        }
        for value in Severity::ALL {
            assert_eq!(Severity::parse(value.as_str()), Some(*value));
        }
        for value in Status::ALL {
            assert_eq!(Status::parse(value.as_str()), Some(*value));
        }
        for value in Context::ALL {
            assert_eq!(Context::parse(value.as_str()), Some(*value));
        }
    }

    #[test]
    fn a_family_needs_a_vulnerable_finding() {
        let mut found = finding("JAVA-RSA");
        found.family = Some(super::Family::Rsa);
        assert_eq!(found.check(), Err(ContractError::FamilyWithoutVulnerable));
        found.pqc = Pqc::Vulnerable;
        assert_eq!(found.check(), Ok(()));
    }

    #[test]
    fn a_finding_needs_a_rule_id() {
        assert_eq!(finding("").check(), Err(ContractError::EmptyRuleId));
        assert_eq!(finding("JAVA-RSA-WEAK").check(), Ok(()));
    }
}
