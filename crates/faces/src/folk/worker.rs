//! The threads that build poses, so that the frame's thread builds none: what is wanted goes into their queue, what is
//! built is taken from them at the next call. They run the same code on the same `Spec` as a build on the calling thread.
//!
//! Building a pose shares nothing between threads but atomic counters and what is made once and only read after.
//!
//! The drawings of a pose cannot leave the thread that made them, so they are dropped here; a painter makes them again
//! from the `Spec` (`drawing`).

use super::pose::{self, Key, Pose, Spec};
use std::collections::{HashSet, VecDeque};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

/// How many threads build poses.
const THREADS: usize = 2;
/// The most wishes kept waiting behind those of the last call; older ones are forgotten, and asked again if wanted.
const WAITING: usize = 128;

#[derive(Default)]
struct Shared {
    /// To be built, the next first.
    queue: VecDeque<(Key, Arc<Spec>)>,
    /// What is being built, one for each thread at most.
    busy: Vec<Key>,
    /// Built and not yet taken.
    done: Vec<(Key, Pose)>,
    quit: bool,
    /// A thread has ended.
    gone: bool,
    /// A test keeps the threads from taking more.
    #[cfg(test)]
    held: bool,
}

#[derive(Default)]
struct Board {
    shared: Mutex<Shared>,
    /// There is something to build, or an end to it.
    wanted: Condvar,
    /// A pose is done, or a thread is gone.
    built: Condvar,
}

impl Board {
    fn lock(&self) -> MutexGuard<'_, Shared> {
        // nothing is built under the lock: what it holds is whole whoever panicked
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Says that a thread has ended, also by a panic, so that nobody waits for it.
struct Gone<'a>(&'a Board);

impl Drop for Gone<'_> {
    fn drop(&mut self) {
        self.0.lock().gone = true;
        self.0.built.notify_all();
    }
}

fn work(board: &Board) {
    let _gone = Gone(board);
    let mut shared = board.lock();
    while !shared.quit {
        #[cfg(test)]
        let next = if shared.held { None } else { shared.queue.pop_front() };
        #[cfg(not(test))]
        let next = shared.queue.pop_front();
        let Some((key, spec)) = next else {
            shared = board.wanted.wait(shared).unwrap_or_else(PoisonError::into_inner);
            continue;
        };
        shared.busy.push(key.clone());
        drop(shared);
        let (pose, _drawn) = pose::make(spec);
        shared = board.lock();
        shared.busy.retain(|k| *k != key);
        shared.done.push((key, pose));
        board.built.notify_all();
    }
}

/// The threads and their queue. Dropping it ends them and waits for that.
pub(super) struct Worker {
    board: Arc<Board>,
    threads: Vec<JoinHandle<()>>,
}

impl Worker {
    pub fn start() -> Worker {
        let board = Arc::new(Board::default());
        let threads = (1..=THREADS)
            .map(|n| {
                let theirs = Arc::clone(&board);
                std::thread::Builder::new().name(format!("poses {n}")).spawn(move || work(&theirs)).expect("a thread for the poses")
            })
            .collect();
        Worker { board, threads }
    }

    /// Puts the wishes of this call before all older ones, in their order. Nothing is queued twice, and what is being
    /// built or waits to be taken is not asked again.
    pub fn ask(&self, wishes: &[(Key, Arc<Spec>)]) {
        let mut shared = self.board.lock();
        let mut asked: HashSet<&Key> = HashSet::new();
        let mut queue = VecDeque::with_capacity(wishes.len());
        for (key, spec) in wishes {
            if !shared.busy.contains(key) && !shared.done.iter().any(|(k, _)| k == key) && asked.insert(key) {
                queue.push_back((key.clone(), Arc::clone(spec)));
            }
        }
        let most = queue.len().max(WAITING);
        queue.extend(shared.queue.drain(..).filter(|(key, _)| !asked.contains(key)));
        queue.truncate(most);
        shared.queue = queue;
        self.board.wanted.notify_all();
    }

    /// What has been built since the last time.
    pub fn take(&self) -> Vec<(Key, Pose)> {
        let mut shared = self.board.lock();
        assert!(!shared.gone, "a thread of the poses has died");
        std::mem::take(&mut shared.done)
    }

    /// The same, waiting until there is something; nothing only if nothing is wanted.
    pub fn wait(&self) -> Vec<(Key, Pose)> {
        let mut shared = self.board.lock();
        while shared.done.is_empty() && (!shared.busy.is_empty() || !shared.queue.is_empty()) {
            assert!(!shared.gone, "a thread of the poses has died");
            shared = self.board.built.wait(shared).unwrap_or_else(PoisonError::into_inner);
        }
        assert!(!shared.gone, "a thread of the poses has died");
        std::mem::take(&mut shared.done)
    }

    #[cfg(test)]
    pub fn hold(&self, held: bool) {
        self.board.lock().held = held;
        self.board.wanted.notify_all();
    }

    #[cfg(test)]
    pub fn queued(&self) -> Vec<Key> {
        self.board.lock().queue.iter().map(|(key, _)| key.clone()).collect()
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.board.lock().quit = true;
        self.board.wanted.notify_all();
        for thread in self.threads.drain(..) {
            // a panic of a thread has been seen or no longer matters
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
#[path = "worker_tests.rs"]
mod tests;
