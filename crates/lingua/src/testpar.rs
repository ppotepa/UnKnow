//! Test helper: runs the independent iterations of a test loop on several threads.

/// Runs `f` on every item, a chunk of them on each thread (test code only), and gives the results in the order
/// of the items; a panic in a chunk is passed on with its message.
pub(crate) fn in_parallel<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(items.len()).max(1);
    let f = &f;
    std::thread::scope(|s| {
        let jobs: Vec<_> = items.chunks(items.len().div_ceil(threads).max(1)).map(|c| s.spawn(move || c.iter().map(f).collect::<Vec<R>>())).collect();
        jobs.into_iter().flat_map(|j| j.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    })
}
