//! The painter's thread. It draws what stands still, for the street and for the insides, one job after another, while
//! the game's thread shows what is finished. Each scene writes down what it wants (a `Wish`, the first thing first);
//! the thread always works from the last one written, so what is no longer wanted is never drawn. What is finished goes
//! back over each scene's own channel.

use crate::inside::{InsideWish, Maker as InsideMaker};
use crate::street::{Maker as StreetMaker, StreetWish};
use solid::View;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

/// What `make` gives for each of `jobs`, in their order, worked out on so many threads.
pub(crate) fn each<T: Sync, R: Send>(threads: usize, jobs: &[T], make: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let run = || {
        let mut out = Vec::new();
        while let Some((n, job)) = Some(next.fetch_add(1, Ordering::Relaxed)).and_then(|n| Some((n, jobs.get(n)?))) {
            out.push((n, make(job)));
        }
        out
    };
    let mut all = std::thread::scope(|s| {
        let others: Vec<_> = (1..threads.min(jobs.len())).map(|_| s.spawn(run)).collect();
        let mut all = run();
        for t in others {
            all.extend(t.join().unwrap_or_else(|e| std::panic::resume_unwind(e)));
        }
        all
    });
    all.sort_by_key(|a| a.0);
    all.into_iter().map(|a| a.1).collect()
}

/// Views that are no longer shown. Their layers are drawn on again, and what is too much is let go on the painter's
/// thread: to give back the room of a large picture takes longer than the game's thread has.
#[derive(Clone, Default)]
pub(crate) struct Spares(Arc<Mutex<Vec<View>>>);
impl Spares {
    fn open(&self) -> MutexGuard<'_, Vec<View>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
    pub fn put(&self, view: View) {
        self.open().push(view);
    }
    pub fn take(&self) -> Option<View> {
        self.open().pop()
    }
    /// Lets all but two go.
    pub fn trim(&self) {
        let much = {
            let mut all = self.open();
            let keep = all.len().min(2);
            all.split_off(keep)
        };
        drop(much);
    }
}

/// What a scene wants drawn.
pub(crate) enum Work {
    Street(Arc<StreetWish>),
    Inside(Arc<InsideWish>),
}

/// What is wanted now.
#[derive(Default)]
struct Wanted {
    street: Option<Arc<StreetWish>>,
    inside: Option<Arc<InsideWish>>,
    /// The insides come first.
    indoors: bool,
    /// Counts the wishes.
    news: u64,
    stop: bool,
}
#[derive(Default)]
struct Desk {
    wanted: Mutex<Wanted>,
    bell: Condvar,
    /// The thread waits for a wish.
    idle: AtomicBool,
}
impl Desk {
    fn open(&self) -> MutexGuard<'_, Wanted> {
        self.wanted.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The thread; it ends when this is dropped.
pub(crate) struct Worker {
    desk: Arc<Desk>,
    thread: Option<JoinHandle<()>>,
}
impl Worker {
    pub fn new(street: StreetMaker, inside: InsideMaker) -> Worker {
        let desk = Arc::new(Desk::default());
        let theirs = desk.clone();
        let thread = std::thread::Builder::new().name("setting".into()).spawn(move || run(&theirs, street, inside));
        Worker { desk, thread: Some(thread.expect("a thread for the pictures")) }
    }
    /// Writes down what is wanted; `indoors`: the insides come first.
    pub fn post(&self, works: impl Iterator<Item = Work>, indoors: bool) {
        let mut wanted = self.desk.open();
        let before = wanted.news;
        for work in works {
            match work {
                Work::Street(w) => wanted.street = Some(w),
                Work::Inside(w) => wanted.inside = Some(w),
            }
            wanted.news += 1;
        }
        if wanted.indoors != indoors {
            (wanted.indoors, wanted.news) = (indoors, wanted.news + 1);
        }
        if wanted.news != before {
            self.desk.bell.notify_one();
        }
    }
    /// Whether the thread has nothing to do now, so that what moves may be drawn with all threads there are.
    pub fn idle(&self) -> bool {
        self.desk.idle.load(Ordering::Relaxed)
    }
    /// Whether the thread is still at work. It ends before its time only by a fault of its own.
    pub fn lives(&self) -> bool {
        self.thread.as_ref().is_some_and(|t| !t.is_finished())
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.desk.open().stop = true;
        self.desk.bell.notify_one();
        if let Some(thread) = self.thread.take() {
            // a fault of the thread was told when it happened
            let _ = thread.join();
        }
    }
}

fn run(desk: &Desk, mut street: StreetMaker, mut inside: InsideMaker) {
    loop {
        let (out, rooms, indoors, news) = {
            let wanted = desk.open();
            if wanted.stop {
                return;
            }
            (wanted.street.clone(), wanted.inside.clone(), wanted.indoors, wanted.news)
        };
        let mut outdoors = || out.as_deref().is_some_and(|w| street.step(w));
        let mut within = || rooms.as_deref().is_some_and(|w| inside.step(w));
        let busy = if indoors { within() } else { outdoors() } || if indoors { outdoors() } else { within() };
        if !busy {
            desk.idle.store(true, Ordering::Relaxed);
            let wait = desk.bell.wait_while(desk.open(), |w| w.news == news && !w.stop);
            drop(wait.unwrap_or_else(PoisonError::into_inner));
            desk.idle.store(false, Ordering::Relaxed);
        }
    }
}
