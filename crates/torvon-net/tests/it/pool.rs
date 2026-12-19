//! The bound on targets in flight and the order of the results.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use torvon_net::in_parallel;

#[test]
fn never_more_than_the_limit_and_results_keep_the_order_of_the_items() {
    let (now, most) = (AtomicUsize::new(0), AtomicUsize::new(0));
    let results = in_parallel((0..8u64).collect(), 2, |_, item| {
        let flying = now.fetch_add(1, Ordering::SeqCst) + 1;
        most.fetch_max(flying, Ordering::SeqCst);
        // Earlier items take longer, so they finish out of order.
        thread::sleep(Duration::from_millis(5 * (8 - item)));
        now.fetch_sub(1, Ordering::SeqCst);
        item
    });
    assert_eq!(results, (0..8).collect::<Vec<u64>>());
    assert_eq!(most.load(Ordering::SeqCst), 2);
}

#[test]
fn nothing_to_do_gives_nothing() {
    assert!(in_parallel(Vec::<u8>::new(), 4, |_, item| item).is_empty());
}
