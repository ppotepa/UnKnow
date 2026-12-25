//! The thread that builds poses, so that the frame's thread builds none: what is wanted goes into its queue, what is
//! built is taken from it at the next call. It runs the same code on the same `Spec` as a build on the calling thread.
//!
//! The drawings of a pose cannot leave the thread that made them, so they are dropped here; a painter makes them again
//! from the `Spec` (`drawing`).

use super::pose::{self, Key, Pose, Spec};
use std::collections::{HashSet, VecDeque};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

/// The most wishes kept waiting behind those of the last call; older ones are forgotten, and asked again if wanted.
const WAITING: usize = 64;

#[derive(Default)]
struct Shared {
    /// To be built, the next first.
    queue: VecDeque<(Key, Arc<Spec>)>,
    /// What is being built.
    busy: Option<Key>,
    /// Built and not yet taken.
    done: Vec<(Key, Pose)>,
    quit: bool,
    /// The thread has ended.
    gone: bool,
    /// A test keeps the thread from taking more.
    #[cfg(test)]
    held: bool,
}

#[derive(Default)]
struct Board {
    shared: Mutex<Shared>,
    /// There is something to build, or an end to it.
    wanted: Condvar,
    /// A pose is done, or the thread is gone.
    built: Condvar,
}

impl Board {
    fn lock(&self) -> MutexGuard<'_, Shared> {
        // nothing is built under the lock: what it holds is whole whoever panicked
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Says that the thread has ended, also by a panic, so that nobody waits for it.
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
        shared.busy = Some(key.clone());
        drop(shared);
        let (pose, _drawn) = pose::make(spec);
        shared = board.lock();
        shared.busy = None;
        shared.done.push((key, pose));
        board.built.notify_all();
    }
}

/// The thread and its queue. Dropping it ends the thread and waits for that.
pub(super) struct Worker {
    board: Arc<Board>,
    thread: Option<JoinHandle<()>>,
}

impl Worker {
    pub fn start() -> Worker {
        let board = Arc::new(Board::default());
        let theirs = Arc::clone(&board);
        let thread = std::thread::Builder::new().name("poses".into()).spawn(move || work(&theirs)).expect("a thread for the poses");
        Worker { board, thread: Some(thread) }
    }

    /// Puts the wishes of this call before all older ones, in their order. Nothing is queued twice, and what is being
    /// built or waits to be taken is not asked again.
    pub fn ask(&self, wishes: &[(Key, Arc<Spec>)]) {
        let mut shared = self.board.lock();
        let mut asked: HashSet<&Key> = HashSet::new();
        let mut queue = VecDeque::with_capacity(wishes.len());
        for (key, spec) in wishes {
            if shared.busy.as_ref() != Some(key) && !shared.done.iter().any(|(k, _)| k == key) && asked.insert(key) {
                queue.push_back((key.clone(), Arc::clone(spec)));
            }
        }
        let most = queue.len().max(WAITING);
        queue.extend(shared.queue.drain(..).filter(|(key, _)| !asked.contains(key)));
        queue.truncate(most);
        shared.queue = queue;
        self.board.wanted.notify_one();
    }

    /// What has been built since the last time.
    pub fn take(&self) -> Vec<(Key, Pose)> {
        let mut shared = self.board.lock();
        assert!(!shared.gone, "the thread of the poses has died");
        std::mem::take(&mut shared.done)
    }

    /// The same, waiting until there is something; nothing only if nothing is wanted.
    pub fn wait(&self) -> Vec<(Key, Pose)> {
        let mut shared = self.board.lock();
        while shared.done.is_empty() && (shared.busy.is_some() || !shared.queue.is_empty()) {
            assert!(!shared.gone, "the thread of the poses has died");
            shared = self.board.built.wait(shared).unwrap_or_else(PoisonError::into_inner);
        }
        assert!(!shared.gone, "the thread of the poses has died");
        std::mem::take(&mut shared.done)
    }

    #[cfg(test)]
    pub fn hold(&self, held: bool) {
        self.board.lock().held = held;
        self.board.wanted.notify_one();
    }

    #[cfg(test)]
    pub fn queued(&self) -> Vec<Key> {
        self.board.lock().queue.iter().map(|(key, _)| key.clone()).collect()
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.board.lock().quit = true;
        self.board.wanted.notify_one();
        if let Some(thread) = self.thread.take() {
            // a panic of the thread has been seen or no longer matters
            let _ = thread.join();
        }
    }
}
