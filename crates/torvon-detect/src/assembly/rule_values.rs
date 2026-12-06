//! Rule values to contract values. The two sets spell a few names differently.

use torvon_rules::{Severity, Status, Track};

/// The contract severity for a rule severity: `info` is `informational` in the contract.
#[must_use]
pub const fn severity(value: Severity) -> torvon_cbom::Severity {
    match value {
        Severity::Critical => torvon_cbom::Severity::Critical,
        Severity::High => torvon_cbom::Severity::High,
        Severity::Medium => torvon_cbom::Severity::Medium,
        Severity::Low => torvon_cbom::Severity::Low,
        Severity::Info => torvon_cbom::Severity::Informational,
    }
}

/// The contract track for a rule track.
#[must_use]
pub const fn track(value: Track) -> torvon_cbom::Track {
    match value {
        Track::A => torvon_cbom::Track::A,
        Track::B => torvon_cbom::Track::B,
    }
}

/// The contract status for a rule status.
#[must_use]
pub const fn status(value: Status) -> torvon_cbom::Status {
    match value {
        Status::Collectable => torvon_cbom::Status::CollectableToday,
        Status::ForgeableLongLived => torvon_cbom::Status::LongLivedForgeable,
        Status::ForgeableEphemeral => torvon_cbom::Status::EphemeralForgeable,
    }
}

#[cfg(test)]
mod tests {
    use super::{severity, status, track};
    use torvon_rules::{Severity, Status, Track};

    #[test]
    fn every_severity_has_its_contract_name() {
        let pairs = [
            (Severity::Critical, "critical"),
            (Severity::High, "high"),
            (Severity::Medium, "medium"),
            (Severity::Low, "low"),
            (Severity::Info, "informational"),
        ];
        for (value, text) in pairs {
            assert_eq!(severity(value).as_str(), text);
        }
        assert_eq!(Severity::ALL.len(), pairs.len());
    }

    #[test]
    fn every_status_maps_to_the_contract_text() {
        let pairs = [
            (Status::Collectable, "collectable-today"),
            (Status::ForgeableLongLived, "long-lived-forgeable"),
            (Status::ForgeableEphemeral, "ephemeral-forgeable"),
        ];
        for (value, text) in pairs {
            assert_eq!(status(value).as_str(), text);
        }
        assert_eq!(Status::ALL.len(), pairs.len());
    }

    #[test]
    fn tracks_keep_their_letters() {
        assert_eq!(track(Track::A).as_str(), "A");
        assert_eq!(track(Track::B).as_str(), "B");
    }
}
