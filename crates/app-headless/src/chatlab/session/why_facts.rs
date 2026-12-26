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

pub(super) fn read_status(trace: Option<&ReadTrace>) -> &'static str {
    match trace {
        None => "unobserved",
        Some(read) if read.analysis.readings.is_empty() => "empty",
        Some(read) if read.analysis.unsupported.is_some() => "partial",
        Some(_) => "read",
    }
}

pub(super) fn read_rejections(trace: Option<&ReadTrace>) -> String {
    let Some(list) = trace.and_then(|trace| trace.rejections.as_ref()) else {
        return "unobserved".into();
    };
    let samples: Vec<_> = list.samples.iter().map(|item| format!("{}:{} {}..{} {} {}..{}",
        item.stage, item.candidate, item.span.0, item.span.1, item.reason, item.lost.0, item.lost.1)).collect();
    format!("observed={}{}", list.total,
        if samples.is_empty() { String::new() } else { format!(" | {}", samples.join(" | ")) })
}

pub(super) fn read_alternatives(trace: Option<&ReadTrace>) -> String {
    trace.filter(|read| read.rejections.is_some()).map_or_else(|| "unobserved".into(), |read| joined(&read.alternatives))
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
        crate::kept_tests::on_kept(|| {
        assert_eq!(chosen_moves(None), "none");
        assert_eq!(observer_moves(None), "none");
        assert_eq!(used_moves(None), "none");
        assert_eq!(tied(None), "0");
        assert_eq!(limit(None), "none");
        })
    }

    /// A trace that carries `observed` and nothing else of interest: controlled data for the facts, no town.
    fn trace(observed: Option<Observed>) -> ReadTrace {
        ReadTrace {
            reader: "graph",
            choice: None,
            composition: None,
            graph: None,
            earlier: None,
            child_spans: Vec::new(),
            observed,
            rejections: None,
            alternatives: Vec::new(),
            line: 1,
            listener: kernel::PersonId(0),
            text: String::new(),
            conv: false,
            cx: lingua::speech_plan::LanguageContext::everything(),
            analysis: Default::default(),
        }
    }

    #[test]
    fn interpret_trace_distinguishes_unobserved_and_empty() {
        assert_eq!(read_status(None), "unobserved");
        assert_eq!(read_status(Some(&trace(None))), "empty");
    }

    #[test]
    fn interpret_trace_connects_heard_input_and_delivered_reply() {
        let mut session = Session::new(Scene::default()).unwrap();
        let reply = session.apply("Hello.");
        let why = session.apply("/why");
        assert_eq!(value(&why, "read_status").as_deref(), Some("read"));
        assert!(value(&why, "initiative").is_some());
        assert!(value(&why, "appraisals").is_some());
        assert_eq!(why, session.apply("/why"));
        let spans = value(&why, "heard_token_spans").unwrap();
        assert!(spans.starts_with("0..5"), "{spans}");
        let heard = value(&why, "heard_answers").unwrap();
        assert!(reply.iter().any(|e| matches!(e, Event::Say { text, .. } if text == &heard)), "{reply:?}");
        let key = value(&why, "trace_key").unwrap();
        assert_eq!(key.split(':').count(), 3);
        session.apply("Hello.");
        let next = session.apply("/why");
        assert_ne!(value(&next, "trace_key").as_deref(), Some(key.as_str()));
    }

    #[test]
    fn lost_constraint_trace_keeps_both_tied_alternatives() {
        let mut session = Session::new(Scene::default()).unwrap();
        for line in ["I do not zzq the vvk and I am hungry.", "I do zzq the vvk and I am hungry.",
            "I am hungry.", "What is a zzq?", "I fought with John."] {
            session.apply(line);
        }
        let why = session.apply("/why");
        assert_eq!(value(&why, "tied").as_deref(), Some("2"));
        let alternatives = value(&why, "reading_alternatives").unwrap();
        assert!(alternatives.contains("0 confidence=") && alternatives.contains("1 confidence="), "{alternatives}");
        assert_eq!(value(&why, "chosen_moves").as_deref(), Some("none"));
    }

    fn observed(moves: &[&str], tied: usize, chosen: bool, limit: Limit, used: Option<&[&str]>) -> Observed {
        Observed {
            verdict: town::speech::observe::Verdict::Several,
            moves: moves.iter().map(|m| m.to_string()).collect(),
            tied,
            chosen,
            limit,
            used: used.map(|u| u.iter().map(|m| m.to_string()).collect()),
        }
    }

    /// The five facts, in the order of `/why`: chosen, observer, used, tied, limit.
    fn facts(o: Option<Observed>) -> [String; 5] {
        let t = trace(o);
        let t = Some(&t);
        [chosen_moves(t), observer_moves(t), used_moves(t), tied(t), limit(t).to_string()]
    }

    #[test]
    fn a_trace_without_an_observation_is_none_everywhere_and_is_not_a_full_choice() {
        crate::kept_tests::on_kept(|| {
        // The observation is kept for the player's lines only (`route.rs`: `player.then(|| observe(..))`); a trace of
        // anyone else's line has none, and the look says so instead of a count of zero turns tied.
        assert_eq!(facts(None), ["none", "none", "none", "0", "none"]);
        })
    }

    #[test]
    fn one_complete_turn_is_a_full_choice_and_its_moves_are_the_listeners() {
        crate::kept_tests::on_kept(|| {
        let o = observed(&["Assert a", "Ask b"], 1, true, Limit::None, Some(&["Assert a", "Ask b"]));
        assert_eq!(facts(Some(o)), ["Assert a || Ask b", "Assert a || Ask b", "Assert a || Ask b", "1", "none"]);
        })
    }

    #[test]
    fn a_real_tie_has_observer_moves_but_no_chosen_moves() {
        crate::kept_tests::on_kept(|| {
        let o = observed(&["Assert a"], 2, false, Limit::None, Some(&["Assert z"]));
        // The first of two equals is shown as the observer's, never as the turn that stands; the used moves differ.
        assert_eq!(facts(Some(o)), ["none", "Assert a", "Assert z", "2", "none"]);
        })
    }

    #[test]
    fn one_candidate_with_a_gap_is_not_a_choice_although_nothing_is_tied() {
        crate::kept_tests::on_kept(|| {
        // `tied` counts turns at the best confidence and `chosen` also needs nothing unread: one candidate (`tied` 1)
        // with a gap is `chosen` false. So `chosen_moves` none does not mean `tied` is not 1 (`plan/turn.rs: only`).
        let o = observed(&["Assert a"], 1, false, Limit::None, None);
        assert_eq!(facts(Some(o)), ["none", "Assert a", "none", "1", "none"]);
        })
    }

    #[test]
    fn a_search_cut_short_says_unspecified_and_keeps_the_first_turn_apart() {
        crate::kept_tests::on_kept(|| {
        let cut = observed(&["Assert a"], 1, false, Limit::Unspecified, Some(&["Assert a"]));
        assert_eq!(facts(Some(cut)), ["none", "Assert a", "Assert a", "1", "unspecified"]);
        // A cut and a tie together: both facts are kept, neither hides the other.
        let both = observed(&["Assert a"], 3, false, Limit::Unspecified, None);
        assert_eq!(facts(Some(both)), ["none", "Assert a", "none", "3", "unspecified"]);
        })
    }

    #[test]
    fn a_turn_refused_for_its_length_has_no_moves_and_an_unspecified_limit() {
        crate::kept_tests::on_kept(|| {
        // `read_turn_at`: over the word budget the whole turn is refused (no turns, an unsupported gap, `truncated`).
        let o = observed(&[], 0, false, Limit::Unspecified, None);
        assert_eq!(facts(Some(o)), ["none", "none", "none", "0", "unspecified"]);
        // The same refusal with an unsupported span in the analysis says `unsupported` only when no limit was seen.
        let mut t = trace(Some(observed(&[], 0, false, Limit::None, None)));
        t.analysis.unsupported = Some((0, 4));
        assert_eq!(limit(Some(&t)), "unsupported");
        t.observed = Some(observed(&[], 0, false, Limit::Unspecified, None));
        assert_eq!(limit(Some(&t)), "unspecified", "the limit comes first");
        // No observation at all, and an unsupported span: still the span.
        t.observed = None;
        assert_eq!(limit(Some(&t)), "unsupported");
        })
    }

    #[test]
    fn why_keeps_the_observers_moves_apart_from_the_used_ones() {
        crate::kept_tests::on_kept(|| {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("He took it, but he didn't steal it.");
        let why = s.apply("/why");
        let observer = value(&why, "observer_moves").expect("an observer_moves key");
        let chosen = value(&why, "chosen_moves").expect("a chosen_moves key");
        let tied = value(&why, "tied").expect("a tied key");
        assert!(value(&why, "used_moves").is_some());
        // The moves are the listener's only when the observer chose one turn. A chosen turn has exactly one at the best
        // confidence; a chosen `none` can have `tied` of 1 (one candidate with a gap) or more, so only the first holds.
        if chosen != "none" {
            assert_eq!((chosen.as_str(), tied.as_str()), (observer.as_str(), "1"), "{why:?}");
        } else {
            assert!(tied.parse::<usize>().is_ok(), "{why:?}");
        }
        })
    }

    #[test]
    fn why_after_a_line_over_the_word_budget_reports_no_moves_and_never_a_guessed_cause() {
        crate::kept_tests::on_kept(|| {
        // 242 words, far over the 24-word budget of the chart (`graph::MAX_WORDS`): the whole turn is refused (`read_turn_at`), so there are no moves of any kind to show.
        let long = std::iter::repeat("He took it and").take(60).collect::<Vec<_>>().join(" ") + " he left.";
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply(&long);
        let why = s.apply("/why");
        let limit = value(&why, "limit").expect("a limit key");
        assert!(["none", "unspecified", "unsupported"].contains(&limit.as_str()), "{limit}");
        assert!(!["turns", "moves"].contains(&limit.as_str()), "the cause is never guessed: {limit}");
        for key in ["chosen_moves", "observer_moves"] {
            assert_eq!(value(&why, key).as_deref(), Some("none"), "{key}: a refused turn has no moves to show");
        }
        assert_eq!(value(&why, "tied").as_deref(), Some("0"));
        })
    }

    #[test]
    fn what_was_observed_at_the_player_only_is_shown_for_the_one_listener_asked() {
        crate::kept_tests::on_kept(|| {
        // The look takes the last trace of the line the player said; a second look and a second line keep the same keys.
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("Hello.");
        let keys = |why: &[Event]| why.iter().filter_map(|e| if let Event::Why { key, .. } = e { Some(key.clone()) } else { None }).collect::<Vec<_>>();
        let first = keys(&s.apply("/why"));
        s.apply("Where is the inn?");
        assert_eq!(keys(&s.apply("/why")), first, "the same facts in the same order");
        })
    }

    #[test]
    fn why_is_the_same_when_asked_twice() {
        crate::kept_tests::on_kept(|| {
        let mut s = Session::new(Scene::default()).unwrap();
        s.apply("Hello.");
        assert_eq!(s.apply("/why"), s.apply("/why"));
        })
    }
}
