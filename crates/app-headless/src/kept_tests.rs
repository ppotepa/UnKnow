//! Test bodies run on threads that live as long as the test binary (decision 485). The chat lab keeps the town of a
//! scene on the thread that built it, and libtest gives every test a new thread, so every test built its towns again:
//! 97 to 99 percent of a chat-lab test. [`on_kept`] hands the body to an idle thread of this pool, whose kept towns
//! serve it by copy. It is for tests that only talk to sessions: one that reads the counts of towns built and copied,
//! or that loads or sets something no script can set, stays on its own thread.
//!
//! As `chat --batch` does between scripts, each body starts from the switches a new thread has, and a thread whose
//! body panicked or loaded a grammar is ended, so nothing one test leaves behind reaches the next.

use std::cell::RefCell;
use std::panic::{self, AssertUnwindSafe};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Mutex, Once, PoisonError};

use lingua::bridge::Switches;

use crate::dialogs::play;

type Job = Box<dyn FnOnce() + Send>;

/// The threads with nothing to do, each by the sender of its jobs.
static IDLE: Mutex<Vec<Sender<Job>>> = Mutex::new(Vec::new());

thread_local! {
    /// Where the last panic of this thread was raised.
    static AT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// Runs `body` on a kept thread and waits for it; a panic of the body is raised here with its message and place.
pub(crate) fn on_kept(body: impl FnOnce() + Send + 'static) {
    note_panics();
    let (done, result) = mpsc::channel::<Option<String>>();
    let idle = IDLE.lock().unwrap_or_else(PoisonError::into_inner).pop();
    let thread = idle.unwrap_or_else(start);
    let again = thread.clone();
    let job: Job = Box::new(move || {
        let said = panic::catch_unwind(AssertUnwindSafe(body)).err().map(|payload| {
            let message = payload.downcast_ref::<String>().cloned()
                .or_else(|| payload.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            format!("{message}\n(on a kept thread, at {})", AT.with_borrow(String::clone))
        });
        // Free before the test goes on, so that the next one finds this thread. A thread not handed back ends.
        if said.is_none() && !play::language_loaded() {
            IDLE.lock().unwrap_or_else(PoisonError::into_inner).push(again);
        }
        let _ = done.send(said);
    });
    thread.send(job).expect("the kept thread is gone");
    if let Some(said) = result.recv().expect("the kept thread stopped") {
        panic!("{said}");
    }
}

/// A new thread of the pool; it ends when no sender of its jobs is left.
fn start() -> Sender<Job> {
    let (jobs, next): (Sender<Job>, Receiver<Job>) = mpsc::channel();
    // The reader recurses: the stack `chat --batch` gives its threads.
    std::thread::Builder::new()
        .name("kept-town".into())
        .stack_size(16 << 20)
        .spawn(move || {
            let english = lingua::tongues::english();
            // The composer is the process's and is left as it is.
            let new_thread = Switches { composer: None, ..english.switches() };
            for job in next {
                english.apply(&new_thread);
                job();
            }
        })
        .expect("no thread for the pool");
    jobs
}

fn note_panics() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let previous = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            let at = info.location().map(ToString::to_string).unwrap_or_default();
            AT.set(at);
            previous(info);
        }));
    });
}

mod tests {
    use super::*;

    #[test]
    fn a_body_runs_to_its_end_and_a_panic_of_it_reaches_the_test() {
        let (tx, rx) = mpsc::channel();
        on_kept(move || tx.send(std::thread::current().name().map(str::to_string)).unwrap());
        assert_eq!(rx.recv().unwrap().as_deref(), Some("kept-town"));
        let failed = panic::catch_unwind(|| on_kept(|| panic!("as said {}", 7))).unwrap_err();
        let message = failed.downcast_ref::<String>().unwrap();
        assert!(message.starts_with("as said 7\n"), "{message}");
    }
}
