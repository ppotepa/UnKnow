//! Optional evidence of actual exclusions in one listener's read. No parser is run for a trace.

use std::cell::RefCell;

const LIMIT: usize = 16;

/// One failed constraint, in byte ranges of the heard line. The candidate number
/// is its original zero-based index in this search, before filtering.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Rejected {
    pub stage: &'static str,
    pub candidate: usize,
    pub span: (usize, usize),
    pub reason: &'static str,
    pub lost: (usize, usize),
}

/// Counts all observed exclusions. Only the first LIMIT events are kept, sorted
/// for export. An absent observation is represented separately by the caller.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rejections {
    pub total: usize,
    pub samples: Vec<Rejected>,
}

thread_local! {
    static CURRENT: RefCell<Option<(String, Rejections)>> = const { RefCell::new(None) };
}

/// Observe one read, restoring an enclosing observation even during unwinding.
pub fn capture<T>(text: &str, read: impl FnOnce() -> T) -> (T, Rejections) {
    struct Restore(Option<(String, Rejections)>);
    impl Drop for Restore {
        fn drop(&mut self) {
            CURRENT.set(self.0.take());
        }
    }
    let _guard = Restore(CURRENT.replace(Some((text.to_owned(), Rejections::default()))));
    let result = read();
    let (_, mut evidence) = CURRENT.take().expect("active read");
    evidence.samples.sort_unstable();
    (result, evidence)
}

/// A rewritten line or a recursive read of a substring has different offsets.
/// Only candidates on the actual input can contribute to this trace.
pub(crate) fn reject(text: &str, stage: &'static str, candidate: usize, span: (usize, usize),
                     reason: &'static str, lost: (usize, usize)) {
    CURRENT.with_borrow_mut(|state| {
        let Some((line, evidence)) = state else { return };
        if line != text || line.get(span.0..span.1).is_none() || line.get(lost.0..lost.1).is_none() {
            return;
        }
        evidence.total += 1;
        if evidence.samples.len() < LIMIT {
            evidence.samples.push(Rejected { stage, candidate, span, reason, lost });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::english::port::English;
    use crate::mcl::Context;
    use crate::plan::LanguagePort;

    #[test]
    fn lost_constraint_trace() {
        let reader = English::without_settings();
        let read = |s: &str| reader.read_turn(s, &Context::default());
        let line = "I do not zzq the vvk and I am hungry.";
        let (actual, rejected) = capture(line, || read(line));
        assert_eq!(actual, read(line));
        assert!(rejected.samples.iter().any(|r| r.reason == "negation" && r.lost == (5, 8)
            && r.span == (25, 36) && r.candidate == 1), "{rejected:?}");
        let plain = "I do zzq the vvk and I am hungry.";
        let (actual, rejected) = capture(plain, || read(plain));
        assert_eq!(actual, read(plain));
        assert!(rejected.samples.iter().all(|r| r.reason != "negation"));
        assert!(rejected.samples.iter().any(|r| r.reason == "unknown-token"), "{rejected:?}");
        let retained = "I am not hungry.";
        let (actual, rejected) = capture(retained, || read(retained));
        assert_eq!(actual, read(retained));
        assert!(rejected.samples.iter().all(|r| r.reason != "negation"));
        let ambiguous = "I fought with John.";
        let (actual, _) = capture(ambiguous, || read(ambiguous));
        assert_eq!(actual, read(ambiguous));
        assert_eq!(actual.turns.len(), 2);
        assert_ne!(actual.turns[0].moves[0].meaning, actual.turns[1].moves[0].meaning);
    }

    #[test]
    fn lost_constraint_trace_bounds_and_separates_reads() {
        let record = |i| reject("line", "chart", i, (0, 4), "unknown-token", (0, 4));
        let (nested, outer) = capture("line", || {
            record(40);
            let (_, nested) = capture("line", || {
                for i in (0..25).rev() { record(i); }
            });
            reject("other", "chart", 0, (0, 5), "unknown-token", (0, 5));
            record(1);
            nested
        });
        assert_eq!((nested.total, nested.samples.len()), (25, LIMIT));
        assert_eq!(nested.samples[0].candidate, 9);
        assert_eq!(outer.total, 2);
        assert_eq!(outer.samples[0].candidate, 1);
        assert_eq!(capture("line", || ()).1, Rejections::default());
    }
}
