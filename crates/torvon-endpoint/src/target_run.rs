//! One target from the list to its finished result: refused, unresolved or probed.

use crate::not_measured::not_probed;
use crate::probe_plan::{Position, Scanner};
use crate::probe_result::{ProbeResult, TargetStatus};
use crate::progress::FinishedTarget;
use crate::resolver::{ResolveError, Resolver};
use crate::target::Target;
use crate::terminator::identify_terminator;
use crate::terminator_rules::Providers;

/// What every target of a run goes through.
#[derive(Clone, Copy)]
pub struct TargetRunner<'a> {
    /// What probes a resolved target.
    pub scanner: Scanner<'a>,
    /// What turns its name into addresses.
    pub resolver: &'a dyn Resolver,
    /// The providers a leaf certificate is matched against.
    pub providers: &'a Providers,
}

impl TargetRunner<'_> {
    /// The result of `target`, reported as finished whether it was probed or not.
    pub fn run(&self, target: Target, position: Position) -> ProbeResult {
        let host_port = target.host_port();
        let result = self.measure(target, position);
        self.scanner.progress.target_finished(&FinishedTarget {
            index: position.index,
            count: position.count,
            host_port: &host_port,
            address: result.address,
            reason: result.reason,
        });
        result
    }

    /// An invalid target is never resolved or connected to.
    fn measure(&self, target: Target, position: Position) -> ProbeResult {
        let table = self.scanner.table;
        if let Some(reason) = target.invalid_reason() {
            return not_probed(table, target, TargetStatus::Invalid, reason);
        }
        let addresses = match self.resolver.resolve(target.host(), target.port()) {
            Ok(addresses) => addresses,
            Err(error) => {
                let (status, reason) = match error {
                    ResolveError::NotFound => {
                        (TargetStatus::Unreachable, "the name did not resolve")
                    }
                    ResolveError::TimedOut => {
                        (TargetStatus::Timeout, "resolving the name timed out")
                    }
                };
                return not_probed(table, target, status, reason);
            }
        };
        let mut result = self.scanner.scan(target, &addresses, position);
        result.terminator =
            identify_terminator(&result.chain, &result.response_headers, self.providers);
        result
    }
}
