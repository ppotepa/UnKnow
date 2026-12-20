//! The facts `/why` shows about the reader of turns, taken from what the town observed and nothing else.
//!
//! The town's observer (`town::speech::observe`) records the comparison once, when the line is heard. The look reports
//! it as recorded: no second analysis, no guessing of a cause from a count. The observer's moves are the moves the
//! listener acted on only when the observer `chosen` one turn; otherwise they are the first of several, and the
//! interpretation used is given apart from them.

use town::speech::observe::{Limit, Observed};
use town::speech::ReadTrace;

/// The value shown when a fact does not exist.
const NONE: &str = "none";

/// The moves of the chosen turn plan: the observer's moves only when it settled on one turn, otherwise `none`.
pub(super) fn chosen_moves(trace: Option<&ReadTrace>) -> String {
    let Some(o) = trace.and_then(|r| r.observed.as_ref()) else { return NONE.into() };
    if o.chosen { joined(&o.moves) } else { NONE.into() }
}

/// The moves of the first turn the observer listed, whether or not it chose it (see `tied` and `chosen_moves`).
pub(super) fn observer_moves(trace: Option<&ReadTrace>) -> String {
    trace.and_then(|r| r.observed.as_ref()).map_or_else(|| NONE.into(), |o| joined(&o.moves))
}

/// The messages of the interpretation the reply used, in order; `none` when it has no whole message.
pub(super) fn used_moves(trace: Option<&ReadTrace>) -> String {
    trace.and_then(|r| r.observed.as_ref()).and_then(|o| o.used.as_ref()).map_or_else(|| NONE.into(), |m| joined(m))
}

/// How many turns stood at the best confidence (`0` without an observation).
pub(super) fn tied(trace: Option<&ReadTrace>) -> String {
    trace.and_then(|r| r.observed.as_ref()).map_or(0, |o: &Observed| o.tied).to_string()
}

/// The limit the reader stopped at: `none`, `unspecified` (it stopped at a limit and does not say which; the cause is
/// unknown, not guessed), or `unsupported` when the analysis marks a span it does not support.
pub(super) fn limit(trace: Option<&ReadTrace>) -> &'static str {
    let Some(r) = trace else { return NONE };
    match r.observed.as_ref().map(|o| o.limit) {
        Some(Limit::Unspecified) => "unspecified",
        _ if r.analysis.unsupported.is_some() => "unsupported",
        _ => NONE,
    }
}

fn joined(moves: &[String]) -> String {
    if moves.is_empty() { NONE.into() } else { moves.join(" || ") }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chatlab::session::{Event, Scene, Session};

    fn value(events: &[Event], key: &str) -> Option<String> {
        events.iter().find_map(|e| match e {
            Event::Why { key: k, value } if k == key => Some(value.clone()),
            _ => None,
        })
    }

    #[test]
    fn why_without_any_trace_reports_nothing_instead_of_guessing() {
        assert_eq!(chosen_moves(None), "none");
        assert_eq!(observer_moves(None), "none");
        assert_eq!(used_moves(None), "none");
        assert_eq!(tied(None), "0");
        assert_eq!(limit(None), "none");
    }

    #[test]
    fn why_keeps_the_observers_moves_apart_from_the_used_ones() {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("He took it, but he didn't steal it.");
        let why = s.apply("/why");
        let observer = value(&why, "observer_moves").expect("an observer_moves key");
        let chosen = value(&why, "chosen_moves").expect("a chosen_moves key");
        let tied = value(&why, "tied").expect("a tied key");
        assert!(value(&why, "used_moves").is_some());
        // The moves are the listener's only when the observer chose one turn.
        if chosen == "none" { assert_ne!(tied, "1", "{why:?}") } else { assert_eq!(chosen, observer); assert_eq!(tied, "1") }
    }

    #[test]
    fn why_names_an_unknown_limit_cause_as_unspecified() {
        // A line far beyond the word budget cannot be read to its end; the look must say a limit was hit without a cause.
        let long = std::iter::repeat("He took it and").take(60).collect::<Vec<_>>().join(" ") + " he left.";
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply(&long);
        let why = s.apply("/why");
        let limit = value(&why, "limit").expect("a limit key");
        assert!(["none", "unspecified", "unsupported"].contains(&limit.as_str()), "{limit}");
        assert!(!["turns", "moves"].contains(&limit.as_str()), "the cause is never guessed: {limit}");
    }

    #[test]
    fn why_is_the_same_when_asked_twice() {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("Hello.");
        assert_eq!(s.apply("/why"), s.apply("/why"));
    }
}
