//! When a scan reports a count: every `step` files, widened so a tree of any size makes at most
//! `MAX_COUNT_LINES` calls.

use super::progress::MAX_COUNT_LINES;

/// Files between two count calls on a small tree.
const BASE_STEP: usize = 1000;

/// The number of files between two count calls for a tree of `total` files.
#[must_use]
pub fn progress_step(total: usize) -> usize {
    BASE_STEP.max(total.div_ceil(MAX_COUNT_LINES))
}

/// True when the worker that finished file number `done` reports a count.
#[must_use]
pub fn is_due(done: usize, step: usize) -> bool {
    done.is_multiple_of(step)
}

/// True when the scan thread closes with a count of `total`: the last worker call fell short.
#[must_use]
pub fn closing_call_due(total: usize, step: usize) -> bool {
    total > 0 && !total.is_multiple_of(step)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The counts a scan of `total` files reports, in order.
    fn schedule(total: usize) -> Vec<usize> {
        let step = progress_step(total);
        let mut calls: Vec<usize> = (1..=total).filter(|done| is_due(*done, step)).collect();
        if closing_call_due(total, step) {
            calls.push(total);
        }
        calls
    }

    #[test]
    fn an_empty_tree_makes_no_call() {
        assert!(schedule(0).is_empty());
    }

    #[test]
    fn every_size_stays_within_the_cap_and_ends_on_the_total() {
        for total in [
            1, 999, 1000, 1001, 2500, 39_999, 40_000, 40_001, 120_000, 10_000_000,
        ] {
            let calls = schedule(total);
            assert!(
                !calls.is_empty() && calls.len() <= MAX_COUNT_LINES,
                "{total}: {} calls",
                calls.len()
            );
            assert!(calls.windows(2).all(|pair| pair[0] < pair[1]), "{total}");
            assert_eq!(calls.last(), Some(&total), "{total}");
        }
    }

    #[test]
    fn a_small_tree_reports_every_thousand() {
        assert_eq!(schedule(2500), vec![1000, 2000, 2500]);
        assert_eq!(schedule(1000), vec![1000]);
    }
}
