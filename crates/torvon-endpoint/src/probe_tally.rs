//! What the outcomes of one target's probes say about it.

use crate::certificate_info::{certificate_info, CertificateInfo};
use crate::chain_path::{chain_path, MAX_CHAIN};
use crate::first_reply::LegacyOffer;
use crate::groups_load::GroupTable;
use crate::not_measured::NOT_TESTED;
use crate::p256_ca::p256_ca;
use crate::probe::{CertificateBytes, ConnectFailure, Outcome, TlsVersion};
use crate::probe_result::{
    Acceptance, Behaviour, ChainValidation, GroupAnswer, ProbeResult, TargetStatus,
};
use crate::public_trust::public_trust;
use crate::target::Target;

const NOT_CONNECTED: &str = "the connection could not be made";

/// The outcomes seen so far.
#[derive(Default)]
pub(crate) struct Tally {
    answers: Vec<(String, GroupAnswer)>,
    versions_seen: Vec<TlsVersion>,
    browser: Option<(String, ChainValidation)>,
    first_validation: Option<ChainValidation>,
    /// The chain of the browser offer, or else of the first handshake that completed.
    chain: Vec<CertificateBytes>,
    client_auth_requested: bool,
    headers: Vec<(String, String)>,
    legacy: Vec<(LegacyOffer, Acceptance)>,
    timeouts: usize,
    refusals: usize,
    gave_up: Option<ConnectFailure>,
}

impl Tally {
    /// The first connection failed: nothing else is tried.
    pub(crate) fn give_up(&mut self, failure: ConnectFailure) {
        self.gave_up = Some(failure);
    }

    pub(crate) fn gave_up(&self) -> bool {
        self.gave_up.is_some()
    }

    /// Adds the answer to a legacy offer.
    pub(crate) fn record_legacy(&mut self, offer: LegacyOffer, answer: Acceptance) {
        self.legacy.push((offer, answer));
    }

    fn legacy_answer(&self, offer: LegacyOffer) -> Acceptance {
        let found = self.legacy.iter().find(|(asked, _)| *asked == offer);
        found.map_or(Acceptance::NotMeasured(NOT_TESTED), |(_, answer)| *answer)
    }

    /// Adds the outcome of the offer that tests `group`, or of the browser offer.
    pub(crate) fn record(&mut self, group: Option<&str>, outcome: &Outcome) {
        if let Outcome::Completed {
            negotiated_group,
            version,
            validation,
            client_auth_requested,
            chain,
            response_headers,
        } = outcome
        {
            self.headers.extend_from_slice(response_headers);
            self.versions_seen.push(*version);
            self.first_validation.get_or_insert(*validation);
            self.client_auth_requested |= client_auth_requested;
            if group.is_none() || self.chain.is_empty() {
                self.chain.clone_from(chain);
            }
            if group.is_none() {
                self.browser = Some((negotiated_group.clone(), *validation));
            }
        }
        if let Outcome::Refused(behaviour) = outcome {
            self.refusals += 1;
            self.timeouts += usize::from(*behaviour == Behaviour::Timeout);
        }
        if let Some(group) = group {
            self.answers
                .push((group.to_string(), answer_of(group, outcome)));
        }
    }

    fn status(&self) -> (TargetStatus, &'static str) {
        if let Some(failure) = self.gave_up {
            return match failure {
                ConnectFailure::Refused => (TargetStatus::Refused, "the connection was refused"),
                ConnectFailure::Unreachable => (TargetStatus::Unreachable, "no route to the host"),
                ConnectFailure::TimedOut => (TargetStatus::Timeout, "the connection timed out"),
                ConnectFailure::NotTls => (TargetStatus::TlsError, "the answer was not TLS"),
            };
        }
        let legacy = self.legacy.iter().any(|(_, a)| *a == Acceptance::Accepted);
        if !self.versions_seen.is_empty() || legacy {
            return (TargetStatus::Ok, "the target was measured");
        }
        if self.refusals > 0 && self.timeouts == self.refusals {
            return (TargetStatus::Timeout, "no offer was answered in time");
        }
        (TargetStatus::TlsError, "no offer completed a handshake")
    }

    /// The result; groups no probe asked about are listed as not measured.
    pub(crate) fn into_result(self, table: &GroupTable, target: Target) -> ProbeResult {
        let (status, reason) = self.status();
        let mut result = ProbeResult::without_probes(target, status, reason);
        if self.gave_up.is_some() {
            return result;
        }
        result.groups = table
            .groups()
            .iter()
            .map(|group| {
                let answer = self.answers.iter().find(|(name, _)| *name == group.name);
                let missing = GroupAnswer::NotMeasured(NOT_TESTED);
                (group.name.clone(), answer.map_or(missing, |(_, a)| *a))
            })
            .collect();
        result.versions = self.versions();
        result.rsa_key_transport = self.legacy_answer(LegacyOffer::RsaKeyTransport);
        result.client_auth_requested = self.client_auth_requested;
        read_certificates(&mut result, &self.chain);
        result.response_headers = self.headers;
        let browser = self.browser;
        result.validation = browser
            .as_ref()
            .map(|(_, validation)| *validation)
            .or(self.first_validation)
            .unwrap_or(ChainValidation::NotRun);
        result.default_negotiated = browser.map(|(group, _)| group);
        result
    }
}

/// Everything that needs the certificate bytes, which are dropped with the tally.
fn read_certificates(result: &mut ProbeResult, chain: &[CertificateBytes]) {
    result.chain = read_chain(chain);
    result.chain_path = chain_path(chain);
    result.public_trust = public_trust(chain);
    result.p256_ca = p256_ca(&result.chain_path, &result.chain, result.public_trust);
}

/// The metadata of each certificate.
fn read_chain(chain: &[CertificateBytes]) -> Vec<CertificateInfo> {
    chain
        .iter()
        .take(MAX_CHAIN)
        .enumerate()
        .map(|(position, der)| certificate_info(position, der.as_slice()))
        .collect()
}

fn answer_of(group: &str, outcome: &Outcome) -> GroupAnswer {
    match outcome {
        Outcome::Completed {
            negotiated_group, ..
        } if negotiated_group == group => GroupAnswer::Accepted,
        Outcome::Completed { .. } => {
            GroupAnswer::NotMeasured("the handshake used a group that was not offered")
        }
        Outcome::Refused(behaviour) => GroupAnswer::NotAccepted(*behaviour),
        Outcome::Failed(_) => GroupAnswer::NotMeasured(NOT_CONNECTED),
        Outcome::NotRun(reason) => GroupAnswer::NotMeasured(reason),
    }
}

impl Tally {
    /// TLS 1.3 is inferred from the handshakes; a handshake in TLS 1.2 also settles that one.
    fn versions(&self) -> Vec<(&'static str, Acceptance)> {
        let tls13 = if self.versions_seen.contains(&TlsVersion::Tls13) {
            Acceptance::Accepted
        } else if self.versions_seen.is_empty() {
            Acceptance::NotMeasured("no handshake completed")
        } else {
            Acceptance::NotAccepted
        };
        let older = |version: TlsVersion, offer: LegacyOffer| {
            let answer = if self.versions_seen.contains(&version) {
                Acceptance::Accepted
            } else {
                self.legacy_answer(offer)
            };
            (version.as_str(), answer)
        };
        vec![
            older(TlsVersion::Tls10, LegacyOffer::Tls10),
            older(TlsVersion::Tls11, LegacyOffer::Tls11),
            older(TlsVersion::Tls12, LegacyOffer::Tls12),
            (TlsVersion::Tls13.as_str(), tls13),
        ]
    }
}
