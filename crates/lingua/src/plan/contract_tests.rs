//! The neutral contract of [`LanguagePort`], tested with an artificial adapter that knows no English:
//! `read`, `read_direct`, `read_turn` and `read_listener`, its refusals, and the listener it is given.
//!
//! Packets L06 (stage 1 and the non-breaking part of stage 2: `read_for_listener`). The default of `read_listener` still builds the old English `Analysis`
//! beside the neutral graph (a migration bridge for the town). Tests here pin what must hold in
//! every stage (the graph is the adapter's own, one read per call, no state shared between
//! listeners) and, separately, what the bridge does today, so that the stage that removes it has
//! one test to turn around (`neutral_read_listener_gives_no_english_analysis_for_a_foreign_refusal`).

use super::turn::{Scope, TurnReadings};
use super::{Candidate, Gap, LanguagePort, ListenerHints, Readings, Wording};
use crate::english::{Engine, LanguageContext, LanguageEngine};
use crate::mcl::{Context, Manner, Message};
use std::cell::RefCell;

/// An adapter for a made-up language: it hails with "Friend, hail.", refuses one line it names
/// and declines every other. It writes down each text its `read` was given.
struct Foreign {
    log: RefCell<Vec<String>>,
}

/// The line the adapter understands.
const HAIL: &str = "Friend, hail.";
/// A line English reads and this adapter refuses with a gap.
const ENGLISH_ONLY: &str = "Do you have bread?";
/// A line nobody covers.
const SHRUG: &str = "Hmm.";

fn greeting() -> Message {
    Message::parse("mcl1 Greet sp:speaker ad:addressee c:Sure s:None | n0 En unknown").unwrap()
}

impl Foreign {
    fn new() -> Self {
        Self { log: RefCell::new(Vec::new()) }
    }

    fn reads(&self) -> usize {
        self.log.borrow().len()
    }
}

impl LanguagePort for Foreign {
    fn read(&self, text: &str, _: &Context) -> Readings {
        self.log.borrow_mut().push(text.to_string());
        match text {
            HAIL => Readings {
                candidates: vec![Candidate { source: 0..text.len(), meaning: greeting(), confidence: 100 }],
                gaps: Vec::new(),
            },
            ENGLISH_ONLY => Readings { candidates: Vec::new(), gaps: vec![Gap::Unsupported(0..text.len())] },
            _ => Readings::default(),
        }
    }

    fn word(&self, message: &Message, _: &Context, _: Manner) -> Option<Wording> {
        (message == &greeting()).then(|| Wording { text: HAIL.to_string(), lost: Vec::new() })
    }
}

/// A listener that knows everything, and one that has not learnt a single word.
fn listeners() -> (LanguageContext, LanguageContext) {
    let knows_all = LanguageContext::everything();
    let mut knows_none = LanguageContext::everything();
    knows_none.knows.clear();
    (knows_all, knows_none)
}

#[test]
fn a_foreign_adapter_reads_the_same_line_through_read_read_direct_and_read_turn() {
    let (port, context) = (Foreign::new(), Context::default());
    let readings = port.read(HAIL, &context);
    assert!(readings.gaps.is_empty());
    assert_eq!(readings.candidates.len(), 1);
    let candidate = &readings.candidates[0];
    assert_eq!((candidate.source.clone(), candidate.confidence), (0..HAIL.len(), 100));
    assert_eq!(candidate.meaning, greeting());
    assert_eq!(port.read_direct(HAIL, &context), readings);

    let turns = port.read_turn(HAIL, &context);
    assert!(!turns.declined && !turns.truncated && turns.gaps.is_empty());
    let turn = turns.only().expect("one complete turn");
    assert_eq!(turn.confidence, 100);
    assert_eq!(turn.moves.len(), 1);
    assert_eq!((turn.moves[0].source.clone(), turn.moves[0].scope), (0..HAIL.len(), Scope::Direct));
    assert_eq!(turn.moves[0].meaning, greeting());
    // read, read_direct (through read) and read_turn (through both): one read each, nothing more.
    assert_eq!(port.reads(), 3);
}

#[test]
fn a_foreign_refusal_stays_a_gap_or_a_decline_and_never_becomes_a_reading() {
    let (port, context) = (Foreign::new(), Context::default());

    let refused = port.read(ENGLISH_ONLY, &context);
    assert!(refused.candidates.is_empty());
    assert_eq!(refused.gaps, vec![Gap::Unsupported(0..ENGLISH_ONLY.len())]);
    let turns = port.read_turn(ENGLISH_ONLY, &context);
    assert!(turns.turns.is_empty() && !turns.declined, "a gap is an answer, not a decline: {turns:?}");
    assert_eq!(turns.gaps, refused.gaps);
    assert!(turns.only().is_none() && turns.protects_deeds());

    let unknown = port.read_turn(SHRUG, &context);
    assert_eq!(unknown, TurnReadings::declined());
    assert!(unknown.protects_deeds());
}

#[test]
fn read_listener_hands_over_the_graph_of_the_adapter_and_asks_it_once() {
    let (port, context) = (Foreign::new(), Context::default());
    let (knows_all, knows_none) = listeners();
    for line in [HAIL, ENGLISH_ONLY, SHRUG] {
        for listener in [&knows_all, &knows_none] {
            let before = port.reads();
            let (graph, _) = port.read_listener(line, &context, listener);
            assert_eq!(port.reads(), before + 1, "read_listener asked the adapter once for {line:?}");
            // The adapter's own turn reading, whatever the listener's vocabulary is.
            assert_eq!(graph, port.read_turn(line, &context), "{line:?}");
        }
    }
}

#[test]
fn two_listeners_do_not_leak_into_each_other() {
    let (port, context) = (Foreign::new(), Context::default());
    let (knows_all, knows_none) = listeners();
    let ask = |listener: &LanguageContext| port.read_listener(ENGLISH_ONLY, &context, listener);

    let first = ask(&knows_all);
    let other = ask(&knows_none);
    let again = ask(&knows_all);
    let last = ask(&knows_none);

    // The graph is the adapter's and does not depend on who listens.
    assert!([&other, &again, &last].iter().all(|r| r.0 == first.0));
    // Each answer is made from its own listener alone: the same listener gives the same answer
    // before and after the other one was asked, and a fresh adapter agrees.
    assert_eq!(first, again);
    assert_eq!(other, last);
    assert_eq!(other, Foreign::new().read_listener(ENGLISH_ONLY, &context, &knows_none));
    assert_eq!(first.1, Engine.analyze(ENGLISH_ONLY, &knows_all));
    assert_eq!(other.1, Engine.analyze(ENGLISH_ONLY, &knows_none));
    assert_ne!(first.1, other.1, "the vocabulary of the listener has to matter to the bridge");
}

/// Pins the bridge as it is: an adapter that refuses a line still gets an English `Analysis` of it from
/// the default `read_listener`. Stage 2 removes the bridge; this test is then deleted with it.
#[test]
fn read_listener_default_still_attaches_the_english_analysis_to_a_foreign_refusal() {
    let (port, context) = (Foreign::new(), Context::default());
    let (knows_all, _) = listeners();
    let (graph, analysis) = port.read_listener(ENGLISH_ONLY, &context, &knows_all);
    assert!(graph.turns.is_empty() && !graph.gaps.is_empty());
    assert_eq!(analysis, Engine.analyze(ENGLISH_ONLY, &knows_all));
    assert!(!analysis.readings.is_empty(), "English reads what the foreign adapter refused: {analysis:?}");
}

/// The neutral contract: a refusal by a neutral adapter leaves no English reading behind, whoever listens,
/// and the adapter is asked once. The old `read_listener` bridge above is kept only until the town switches.
#[test]
fn read_for_listener_gives_the_adapters_graph_and_no_english_hints_for_a_foreign_refusal() {
    let (port, context) = (Foreign::new(), Context::default());
    let (knows_all, knows_none) = listeners();
    for line in [HAIL, ENGLISH_ONLY, SHRUG] {
        for listener in [&knows_all, &knows_none] {
            let before = port.reads();
            let reading = port.read_for_listener(line, &context, listener);
            assert_eq!(port.reads(), before + 1, "one read of the adapter for {line:?}");
            assert_eq!(reading.turns, port.read_turn(line, &context), "{line:?}");
            assert!(reading.hints.is_empty(), "no English interpretation hides behind {line:?}: {reading:?}");
            assert_eq!(reading.hints, ListenerHints::default());
        }
    }
}

#[test]
fn read_for_listener_does_not_leak_between_two_listeners() {
    let (port, context) = (Foreign::new(), Context::default());
    let (knows_all, knows_none) = listeners();
    let first = port.read_for_listener(ENGLISH_ONLY, &context, &knows_all);
    let other = port.read_for_listener(ENGLISH_ONLY, &context, &knows_none);
    let again = port.read_for_listener(ENGLISH_ONLY, &context, &knows_all);
    assert_eq!(first, other);
    assert_eq!(first, again);
}

#[test]
fn english_read_for_listener_keeps_its_graph_and_projects_its_analysis_to_hints() {
    use crate::english::{compat, port::English};
    let context = Context::default();
    let (knows_all, knows_none) = listeners();
    let adapter = English::without_settings();
    for listener in [&knows_all, &knows_none] {
        let reading = adapter.read_for_listener(ENGLISH_ONLY, &context, listener);
        let (turns, analysis) = adapter.read_listener(ENGLISH_ONLY, &context, listener);
        assert_eq!(reading.turns, turns);
        assert_eq!(reading.hints, compat::hints_of(&analysis));
    }
    // Same projection from the explicit compatibility adapter: a listener who knows nothing hears unknown words.
    let hints = compat::hints_of(&compat::analysis_of(ENGLISH_ONLY, &knows_none));
    assert!(!hints.unknown.is_empty() || !hints.class_only.is_empty() || !hints.missing.is_empty());
}

/// An adapter's refusal is told from a line it passes on, and the English analysis follows that: kept by the English
/// adapter, made once for a line passed on, never made behind a refusal (card L41).
#[test]
fn a_refusal_is_told_from_a_pass_and_no_english_analysis_hides_behind_a_refusal() {
    use crate::english::compat;
    use crate::plan::Standing;
    let (port, context) = (Foreign::new(), Context::default());
    let (knows_all, _) = listeners();
    let hail = port.read_for_listener(HAIL, &context, &knows_all);
    let refused = port.read_for_listener(ENGLISH_ONLY, &context, &knows_all);
    let passed = port.read_for_listener(SHRUG, &context, &knows_all);
    assert_eq!((hail.standing(), refused.standing(), passed.standing()), (Standing::Read, Standing::Refused, Standing::PassedOn));
    // The refusal gets an empty analysis, and the adapter was asked once for it.
    assert_eq!(compat::analysis_for(&refused, ENGLISH_ONLY, &knows_all), crate::english::Analysis::default());
    assert!(compat::analysis_in(&refused).is_none());
    // A line passed on is read by English, once, by the consumer.
    assert_eq!(compat::analysis_for(&passed, SHRUG, &knows_all), Engine.analyze(SHRUG, &knows_all));
}

#[test]
fn the_english_adapter_keeps_its_own_analysis_and_it_is_the_one_read_listener_gives() {
    use crate::english::{compat, port::English};
    let context = Context::default();
    let (knows_all, knows_none) = listeners();
    let adapter = English::without_settings();
    for listener in [&knows_all, &knows_none] {
        let reading = adapter.read_for_listener(ENGLISH_ONLY, &context, listener);
        let (_, analysis) = adapter.read_listener(ENGLISH_ONLY, &context, listener);
        assert_eq!(compat::analysis_in(&reading), Some(&analysis));
        assert_eq!(compat::analysis_for(&reading, ENGLISH_ONLY, listener), analysis);
    }
}
