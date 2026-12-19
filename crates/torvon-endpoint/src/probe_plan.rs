//! Which probes a target gets, in which order, and what their outcomes add up to.

use std::net::IpAddr;
use std::time::Duration;

use crate::groups_load::{Group, GroupClass, GroupTable, ProbeKind};
use crate::not_measured::{checks, not_probed, RELEASE_PHASE};
use crate::probe::{HandshakeProbe, Outcome, ProbeRequest};
use crate::probe_result::{ProbeResult, TargetStatus};
use crate::probe_tally::Tally;
use crate::progress::{ProbeProgress, ProbeStep};
use crate::target::Target;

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
    /// Where stages are reported.
    pub progress: &'a dyn ProbeProgress,
    /// The limit for each connection step.
    pub timeout: Duration,
}

impl Scanner<'_> {
    /// Probes `target` at the first of `addresses`, which must be sorted. One connection per
    /// group and one for the browser offer, one after the other. A target whose first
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
        let host_port = target.host_port();
        let mut tally = Tally::default();
        for (number, offer) in offers.iter().enumerate() {
            self.progress.probe_started(&ProbeStep {
                target_index: position.index,
                target_count: position.count,
                host_port: &host_port,
                probe_index: number + 1,
                probe_count: offers.len(),
                probe_name: offer.name,
            });
            let outcome = self.probe.probe(&ProbeRequest {
                target: &target,
                address,
                groups: offer.groups.clone(),
                allow_tls12: offer.allow_tls12,
                timeout: self.timeout,
            });
            if let (0, Outcome::Failed(failure)) = (number, &outcome) {
                tally.give_up(*failure);
                break;
            }
            tally.record(offer.tests, &outcome);
        }
        self.progress.target_finished(position.index);
        let mut result = tally.into_result(self.table, target);
        result.address = Some(address);
        result.other_addresses = others.to_vec();
        result.not_measured = checks(self.table);
        result
    }

    /// One offer per group this release completes a handshake for, then the browser offer.
    fn offers(&self) -> Vec<Offer<'_>> {
        let mut offers: Vec<Offer<'_>> = self
            .table
            .groups()
            .iter()
            .filter(|g| g.phase <= RELEASE_PHASE && g.probe == ProbeKind::Rustls)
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
