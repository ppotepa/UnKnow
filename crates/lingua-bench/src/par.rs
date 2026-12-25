//! A sweep over a corpus on several threads, with the results in the order of the items (decision 496). This crate is a
//! tool, not a core crate: its reports are the same to the byte whatever the number of threads, because each item is
//! read alone and the results are put back in order.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

/// More threads than this spend more processor seconds on shared cores than they save in wall time.
const MOST: usize = 8;

/// The reader goes deep; a spawned thread gets as much stack as this.
const STACK: usize = 16 << 20;

/// The threads of a sweep: `RUST_TEST_THREADS` when the build slot sets it, else the processors, at most [`MOST`].
fn threads() -> usize {
    let asked = std::env::var("RUST_TEST_THREADS").ok().and_then(|v| v.parse().ok());
    let most = asked.unwrap_or_else(|| thread::available_parallelism().map_or(1, usize::from));
    most.clamp(1, MOST)
}

/// `f` of every item, in the order of the items.
pub(crate) fn map<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    map_on(threads(), items, f)
}

fn map_on<T: Sync, R: Send>(count: usize, items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    if count < 2 || items.len() < 2 {
        return items.iter().map(f).collect();
    }
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        loop {
            let at = next.fetch_add(1, Ordering::Relaxed);
            let Some(item) = items.get(at) else { return done };
            done.push((at, f(item)));
        }
    };
    let mut all: Vec<(usize, R)> = thread::scope(|scope| {
        let handles: Vec<_> = (0..count.min(items.len()))
            .map(|_| thread::Builder::new().stack_size(STACK).spawn_scoped(scope, work).expect("a thread of the sweep"))
            .collect();
        handles.into_iter().flat_map(|h| h.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))).collect()
    });
    all.sort_by_key(|(at, _)| *at);
    all.into_iter().map(|(_, result)| result).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_results_keep_the_order_of_the_items_on_any_number_of_threads() {
        let items: Vec<usize> = (0..300).collect();
        let want: Vec<usize> = items.iter().map(|n| n * n).collect();
        for count in [1, 2, 7] {
            assert_eq!(map_on(count, &items, |n| n * n), want, "{count} threads");
        }
        assert!(map_on(4, &[] as &[usize], |n| *n).is_empty());
    }
}
