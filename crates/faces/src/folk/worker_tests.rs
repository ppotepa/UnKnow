use super::super::grain::NEAR;
use super::super::{Known, Shown};
use super::*;
use crate::figure::Stance;
use art::people::{Action, Person};
use std::time::Duration;

/// Wishes for some people who stand, each with a key of their own.
fn wishes(people: usize) -> Vec<(Key, Arc<Spec>)> {
    (0..people as u64)
        .map(|i| {
            let who = Known::new(&Person::from_seed(i * 7 + 1), i);
            let one = Shown { id: i as u32, who: &who, stance: Stance::at(0, Action::Idle), at: [0.0; 3], turn: 0.0, passed: 0.0, clock: 0.7, hauls: false, with: None, on: None };
            let spec = Spec::new(&one, None, NEAR);
            (spec.key(), Arc::new(spec))
        })
        .collect()
}

/// Everything the threads still have to give.
fn all(worker: &Worker) -> Vec<(Key, Pose)> {
    let mut built = Vec::new();
    loop {
        let more = worker.wait();
        if more.is_empty() {
            return built;
        }
        built.extend(more);
    }
}

/// Whether every wish came back once and nothing else did.
fn each_once(wanted: &[(Key, Arc<Spec>)], built: &[(Key, Pose)]) -> bool {
    built.len() == wanted.len() && wanted.iter().all(|(key, _)| built.iter().filter(|(k, _)| k == key).count() == 1)
}

#[test]
fn a_wish_asked_again_while_it_waits_or_is_built_is_built_once() {
    let wanted = wishes(3 * THREADS);
    let worker = Worker::start();
    worker.hold(true);
    let twice: Vec<(Key, Arc<Spec>)> = wanted.iter().chain(&wanted).cloned().collect();
    worker.ask(&twice);
    worker.ask(&wanted);
    assert_eq!(worker.queued().len(), wanted.len());
    worker.hold(false);
    // nothing is taken yet: each wish now waits, is being built or is done
    for _ in 0..50 {
        worker.ask(&wanted);
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(each_once(&wanted, &all(&worker)));
}

#[test]
fn all_wishes_of_a_call_come_back_from_the_threads() {
    let wanted = wishes(30);
    let worker = Worker::start();
    worker.ask(&wanted);
    assert!(each_once(&wanted, &all(&worker)));
    assert!(worker.queued().is_empty());
}

#[test]
fn held_nothing_is_built_and_released_all_of_it_is() {
    let wanted = wishes(3 * THREADS);
    let worker = Worker::start();
    worker.hold(true);
    worker.ask(&wanted);
    std::thread::sleep(Duration::from_millis(100));
    assert!(worker.take().is_empty());
    assert_eq!(worker.queued().len(), wanted.len());
    worker.hold(false);
    assert!(each_once(&wanted, &all(&worker)));
}

#[test]
fn dropping_the_worker_with_a_full_queue_returns() {
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let worker = Worker::start();
        worker.ask(&wishes(WAITING));
        drop(worker);
        tell.send(()).unwrap();
    });
    told.recv_timeout(Duration::from_secs(60)).expect("the drop returns");
}
