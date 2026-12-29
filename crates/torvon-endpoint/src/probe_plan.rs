//! Which probes a target gets, in which order, and what their outcomes add up to.

use std::net::IpAddr;
use std::time::{Duration, Instant};

use crate::first_reply::{FirstReplyProbe, LegacyOffer, LegacyRequest};
use crate::groups_load::{Group, GroupClass, GroupTable, ProbeKind};
use crate::not_measured::{not_measured, not_probed};
use crate::probe::{HandshakeProbe, Outcome, ProbeRequest};
use crate::probe_answer::ProbeAnswer;
use crate::probe_result::{Acceptance, ProbeResult, TargetStatus};
use crate::probe_tally::Tally;
use crate::progress::{ProbeProgress, ProbeStep};
use crate::target::Target;
use crate::trust::TrustSource;

/// The name the progress line shows for the offer of a current browser.
const BROWSER_OFFER: &str = "browser default";

/// Where a target stands among the targets of a run.
#[derive(Debug, Clone, Copy)]
pub struct Position {
    /// The 1-based position in the sorted list.
    pub index: usize,
    /// How many targets there are.
    pub count: usize,
}

/// One offer to make.
struct Offer<'a> {
    name: &'a str,
    groups: Vec<String>,
    allow_tls12: bool,
    /// The group whose answer this offer gives; `None` for the browser offer.
    tests: Option<&'a str>,
}

/// Runs the probes of one target.
#[derive(Clone, Copy)]
pub struct Scanner<'a> {
    /// The groups to probe.
    pub table: &'a GroupTable,
    /// What performs one probe.
    pub probe: &'a dyn HandshakeProbe,
    /// What asks for the old versions and RSA key transport.
    pub first_reply: &'a dyn FirstReplyProbe,
    /// Where stages are reported.
    pub progress: &'a dyn ProbeProgress,
    /// The limit for each connection step.
    pub timeout: Duration,
    /// Whether the browser offer is followed by one `HEAD /` (FR-006).
    pub http_probe: bool,
    /// Where the roots the probe checks chains against come from.
    pub trust: TrustSource,
}

impl Scanner<'_> {
    /// Probes `target` at the first of `addresses`, which must be sorted. One connection per
    /// group, one for the browser offer and one per legacy check, one after the other. A target whose first
    /// connection fails is given up.
    pub fn scan(&self, target: Target, addresses: &[IpAddr], position: Position) -> ProbeResult {
        let Some((&address, others)) = addresses.split_first() else {
            return not_probed(
                self.table,
                target,
                TargetStatus::Unreachable,
                "the name has no address",
            );
        };
        let offers = self.offers();
        let count = offers.len() + LegacyOffer::ALL.len();
        let host_port = target.host_port();
        let step = |number: usize, name| ProbeStep {
            target_index: position.index,
            target_count: position.count,
            host_port: &host_port,
            probe_index: number + 1,
            probe_count: count,
            probe_name: name,
        };
        let mut tally = Tally::default();
        for (number, offer) in offers.iter().enumerate() {
            let outcome = self.ask(&target, address, offer, &step(number, offer.name));
            if let (0, Outcome::Failed(failure)) = (number, &outcome) {
                tally.give_up(*failure);
                break;
            }
            tally.record(offer.tests, &outcome);
        }
        if !tally.gave_up() {
            for (number, offer) in LegacyOffer::ALL.into_iter().enumerate() {
                let step = step(offers.len() + number, offer.name());
                tally.record_legacy(offer, self.ask_legacy(&target, address, offer, &step));
            }
        }
        let mut result = tally.into_result(self.table, target);
        result.address = Some(address);
        result.trust_source = self.trust;
        result.other_addresses = others.to_vec();
        result.not_measured = not_measured(self.table, &result);
        result
    }

    /// One handshake, reported before and after.
    fn ask(
        &self,
        target: &Target,
        address: IpAddr,
        offer: &Offer<'_>,
        step: &ProbeStep<'_>,
    ) -> Outcome {
        self.progress.probe_started(step);
        let started = Instant::now();
        let outcome = self.probe.probe(&ProbeRequest {
            target,
            address,
            groups: offer.groups.clone(),
            allow_tls12: offer.allow_tls12,
            head_request: self.http_probe && offer.tests.is_none(),
            timeout: self.timeout,
        });
        let answer = ProbeAnswer::of_outcome(offer.tests, &outcome);
        self.progress
            .probe_finished(step, &answer, started.elapsed());
        outcome
    }

    /// One of the old versions or RSA key transport, reported before and after.
    fn ask_legacy(
        &self,
        target: &Target,
        address: IpAddr,
        offer: LegacyOffer,
        step: &ProbeStep<'_>,
    ) -> Acceptance {
        self.progress.probe_started(step);
        let started = Instant::now();
        let reply = self.first_reply.first_reply(&LegacyRequest {
            target,
            address,
            offer,
            timeout: self.timeout,
        });
        let answer = ProbeAnswer::of_reply(&reply);
        self.progress
            .probe_finished(step, &answer, started.elapsed());
        reply.answer
    }

    /// One offer per group this tool completes a handshake for, then the browser offer.
    fn offers(&self) -> Vec<Offer<'_>> {
        let mut offers: Vec<Offer<'_>> = self
            .table
            .groups()
            .iter()
            .filter(|g| g.probe == ProbeKind::Rustls)
            .map(alone)
            .collect();
        offers.push(Offer {
            name: BROWSER_OFFER,
            groups: self.table.browser_default().to_vec(),
            allow_tls12: true,
            tests: None,
        });
        offers
    }
}

/// The offer of one group by itself.
fn alone(group: &Group) -> Offer<'_> {
    Offer {
        name: &group.name,
        groups: vec![group.name.clone()],
        allow_tls12: group.class == GroupClass::Classical,
        tests: Some(&group.name),
    }
}
