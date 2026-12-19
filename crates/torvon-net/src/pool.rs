//! Runs one piece of work per item, a bounded number at a time, on scoped threads (FR-004).

use std::sync::{Mutex, PoisonError};
use std::thread;

/// Applies `work` to every item, at most `limit` at once. `work` gets the item's position. The
/// results come back in the order of the items, whatever order they finished in.
pub fn in_parallel<T, R>(items: Vec<T>, limit: usize, work: impl Fn(usize, T) -> R + Sync) -> Vec<R>
where
    T: Send,
    R: Send,
{
    let workers = limit.min(items.len()).max(1);
    let queue = Mutex::new(items.into_iter().enumerate());
    let done = Mutex::new(Vec::new());
    thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| loop {
                // The lock is released before the work starts.
                let next = queue.lock().unwrap_or_else(PoisonError::into_inner).next();
                let Some((position, item)) = next else {
                    break;
                };
                let result = work(position, item);
                let mut finished = done.lock().unwrap_or_else(PoisonError::into_inner);
                finished.push((position, result));
            });
        }
    });
    let mut done = done.into_inner().unwrap_or_else(PoisonError::into_inner);
    done.sort_by_key(|(position, _)| *position);
    done.into_iter().map(|(_, result)| result).collect()
}
