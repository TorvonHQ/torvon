//! How one probe ended, in a fixed set of words. No text from a server.

use crate::first_reply::{Ended, LegacyReply};
use crate::probe::{ConnectFailure, Outcome, TlsVersion};
use crate::probe_result::{Acceptance, Behaviour};

/// The answer of one probe.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProbeAnswer {
    /// The offer was taken; the version is known when a handshake completed.
    Accepted(Option<TlsVersion>),
    /// A handshake completed with a group the offer did not test.
    Used(String, TlsVersion),
    /// The server answered and did not take the offer, in the way recorded when it is known.
    NotAccepted(Option<Behaviour>),
    /// The offer was reset or left unanswered.
    NoAnswer(Behaviour),
    /// No connection was made.
    NoConnection(ConnectFailure),
    /// An answer came that says nothing.
    Unusable,
    /// The probe was not run.
    NotRun,
}

impl ProbeAnswer {
    fn of_behaviour(behaviour: Behaviour) -> Self {
        match behaviour {
            Behaviour::Reset | Behaviour::Timeout => Self::NoAnswer(behaviour),
            Behaviour::Alert | Behaviour::Closed | Behaviour::OlderVersion => {
                Self::NotAccepted(Some(behaviour))
            }
        }
    }

    /// The answer to an offer of `group` alone, or of the browser offer when `group` is `None`.
    pub(crate) fn of_outcome(group: Option<&str>, outcome: &Outcome) -> Self {
        match outcome {
            Outcome::Completed {
                negotiated_group,
                version,
                ..
            } if group == Some(negotiated_group.as_str()) => Self::Accepted(Some(*version)),
            Outcome::Completed {
                negotiated_group,
                version,
                ..
            } => Self::Used(negotiated_group.clone(), *version),
            Outcome::Refused(behaviour) => Self::of_behaviour(*behaviour),
            Outcome::Failed(failure) => Self::NoConnection(*failure),
            Outcome::NotRun(_) => Self::NotRun,
        }
    }

    /// The answer to a legacy offer.
    pub(crate) fn of_reply(reply: &LegacyReply) -> Self {
        match (reply.answer, reply.ended) {
            (Acceptance::Accepted, _) => Self::Accepted(None),
            (_, Some(Ended::NotConnected(failure))) => Self::NoConnection(failure),
            (_, Some(Ended::Server(behaviour))) => Self::of_behaviour(behaviour),
            (Acceptance::NotAccepted, None) => Self::NotAccepted(None),
            (Acceptance::NotMeasured(_), None) => Self::Unusable,
        }
    }

    /// The words written for this answer.
    pub fn words(&self) -> String {
        match self {
            Self::Accepted(None) => "accepted".to_string(),
            Self::Accepted(Some(version)) => format!("accepted, {}", version.as_str()),
            Self::Used(group, version) => format!("used {group}, {}", version.as_str()),
            Self::NotAccepted(behaviour) => not_accepted(*behaviour).to_string(),
            Self::NoAnswer(Behaviour::Reset) => "no answer: connection reset".to_string(),
            Self::NoAnswer(_) => "no answer: timeout".to_string(),
            Self::NoConnection(failure) => no_connection(*failure).to_string(),
            Self::Unusable => "no usable answer".to_string(),
            Self::NotRun => "not run".to_string(),
        }
    }
}

const fn not_accepted(behaviour: Option<Behaviour>) -> &'static str {
    match behaviour {
        Some(Behaviour::Alert) => "not accepted: TLS alert",
        Some(Behaviour::Closed) => "not accepted: connection closed",
        Some(Behaviour::OlderVersion) => "not accepted: older version",
        Some(Behaviour::Reset | Behaviour::Timeout) | None => "not accepted",
    }
}

const fn no_connection(failure: ConnectFailure) -> &'static str {
    match failure {
        ConnectFailure::Refused => "no connection: refused",
        ConnectFailure::Unreachable => "no connection: unreachable",
        ConnectFailure::TimedOut => "no connection: timed out",
        ConnectFailure::NotTls => "no connection: not TLS",
    }
}

#[cfg(test)]
mod tests {
    use super::ProbeAnswer;
    use crate::probe::{ConnectFailure, TlsVersion};
    use crate::probe_result::Behaviour;

    #[test]
    fn every_answer_has_its_own_words() {
        use ProbeAnswer as A;
        let cases = [
            (A::Accepted(None), "accepted"),
            (A::Accepted(Some(TlsVersion::Tls13)), "accepted, TLS 1.3"),
            (
                A::Used("X25519".into(), TlsVersion::Tls12),
                "used X25519, TLS 1.2",
            ),
            (A::NotAccepted(None), "not accepted"),
            (A::of_behaviour(Behaviour::Alert), "not accepted: TLS alert"),
            (
                A::of_behaviour(Behaviour::Closed),
                "not accepted: connection closed",
            ),
            (
                A::of_behaviour(Behaviour::OlderVersion),
                "not accepted: older version",
            ),
            (
                A::of_behaviour(Behaviour::Reset),
                "no answer: connection reset",
            ),
            (A::of_behaviour(Behaviour::Timeout), "no answer: timeout"),
            (
                A::NoConnection(ConnectFailure::Refused),
                "no connection: refused",
            ),
            (
                A::NoConnection(ConnectFailure::Unreachable),
                "no connection: unreachable",
            ),
            (
                A::NoConnection(ConnectFailure::TimedOut),
                "no connection: timed out",
            ),
            (
                A::NoConnection(ConnectFailure::NotTls),
                "no connection: not TLS",
            ),
            (A::Unusable, "no usable answer"),
            (A::NotRun, "not run"),
        ];
        for (answer, words) in cases {
            assert_eq!(answer.words(), words, "{answer:?}");
        }
    }
}
