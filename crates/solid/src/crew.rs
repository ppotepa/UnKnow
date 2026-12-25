//! Work shared out among threads so that nobody can tell how many there were.
//!
//! A job writes only what is its own (rows of a buffer, a map, a slot for its answer) and reads what no job writes. So
//! the order in which jobs are done, and who does them, changes nothing. Threads live as long as one call: nothing
//! is left running, and what they read may be borrowed.
use std::cell::Cell;
use std::sync::Mutex;

thread_local! {
    /// What a test hands to `worth` in the place of the least its caller says; 0: nothing, the caller's counts.
    static LEAST: Cell<usize> = const { Cell::new(0) };
}

/// Until the value given back is dropped, `worth` on this thread starts a thread for every `least` points, whatever its
/// callers say: so that a test can have a small picture shared out too.
#[cfg(test)]
pub(crate) fn sharing_from(least: usize) -> impl Drop {
    struct Before(usize);
    impl Drop for Before {
        fn drop(&mut self) {
            LEAST.set(self.0);
        }
    }
    Before(LEAST.replace(least))
}

/// Does every job once, on at most `n` threads, the caller's own among them. `desk` makes what a thread keeps from one
/// job to the next: room to write in, never anything a result hangs on.
pub(crate) fn each<T: Send, S>(n: usize, jobs: Vec<T>, desk: impl Fn() -> S + Sync, work: impl Fn(&mut S, T) + Sync) {
    let n = n.min(jobs.len());
    if n <= 1 {
        let mut own = desk();
        jobs.into_iter().for_each(|job| work(&mut own, job));
        return;
    }
    let queue = Mutex::new(jobs.into_iter());
    // a thread that fell over ends the whole call anyway, so a lock it left behind is as good as any
    let next = || queue.lock().unwrap_or_else(|e| e.into_inner()).next();
    let run = || {
        let mut own = desk();
        while let Some(job) = next() {
            work(&mut own, job);
        }
    };
    std::thread::scope(|s| {
        for _ in 1..n {
            s.spawn(run);
        }
        run();
    });
}

/// How many threads are worth starting for so many points, `least` of them to a thread.
pub(crate) fn worth(n: usize, points: usize, least: usize) -> usize {
    let least = match LEAST.get() {
        0 => least,
        handed => handed,
    };
    n.min(points / least.max(1)).max(1)
}

/// How many rows go into one job: some more jobs than threads, since rows differ in their work.
pub(crate) fn rows_of(n: usize, rows: usize) -> usize {
    if n <= 1 {
        rows.max(1)
    } else {
        rows.div_ceil(n * 4).max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_job_is_done_once_by_any_number_of_threads() {
        for n in [0, 1, 2, 5, 12, 40] {
            let mut out = vec![0_u32; 23];
            let jobs = out.chunks_mut(3).enumerate().collect();
            each(n, jobs, || 0, |_, (at, own): (usize, &mut [u32])| own.iter_mut().enumerate().for_each(|(i, v)| *v += (at * 3 + i) as u32));
            assert_eq!(out, (0..23).collect::<Vec<_>>());
        }
        each(4, Vec::<u8>::new(), || (), |_, _| unreachable!());
        assert_eq!((worth(12, 1, 1000), worth(12, 10, 1000), worth(3, 5000, 1000)), (1, 1, 3));
        {
            let _share = sharing_from(2);
            assert_eq!((worth(12, 1, 1000), worth(12, 10, 1000)), (1, 5));
        }
        assert_eq!(worth(12, 10, 1000), 1);
    }
}
