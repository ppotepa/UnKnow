//! The neutral contract of [`LanguagePort`], tested with an artificial adapter that knows no English:
//! `read`, `read_direct`, `read_turn` and `read_for_listener`, its refusals, and the listener it is given.
//!
//! Packets L06 and B02C. The port takes a [`ListenerView`] (contract C2) and gives a [`ListenerReading`]: no English type
//! crosses it, and the old `read_listener`, which ran the English engine for any adapter, is gone. What every stage
//! must hold is tested with the foreign adapter (the graph is the adapter's own, one read per call, no state shared
//! between listeners). What the English side still offers a consumer of the old analysis (`english::compat`) is
//! tested at the end, as compatibility. Refusal, delegation and the fixture adapter are in `fixture_tests`.

use super::turn::{Scope, TurnReadings};
use super::{Candidate, Gap, LanguagePort, ListenerFacts, ListenerHints, ListenerReading, Readings, Standing, ViewMention, ViewReferent, Wording};
use crate::concepts::Concept;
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

/// A listener that knows and says everything, and one that has not learnt a single word.
fn listeners() -> (ListenerFacts, ListenerFacts) {
    let every = Concept::every();
    (ListenerFacts { knows: every.clone(), says: every, ..ListenerFacts::default() }, ListenerFacts::default())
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
fn read_for_listener_hands_over_the_graph_of_the_adapter_and_asks_it_once() {
    let (port, context) = (Foreign::new(), Context::default());
    let (knows_all, knows_none) = listeners();
    for line in [HAIL, ENGLISH_ONLY, SHRUG] {
        for listener in [&knows_all, &knows_none] {
            let before = port.reads();
            let reading = port.read_for_listener(line, &context, &listener.view());
            assert_eq!(port.reads(), before + 1, "one read of the adapter for {line:?}");
            // The adapter's own turn reading, whatever the listener's vocabulary is.
            assert_eq!(reading.turns, port.read_turn(line, &context), "{line:?}");
            assert_eq!(reading.hints, ListenerHints::default());
        }
    }
}

#[test]
fn two_listeners_do_not_leak_into_each_other() {
    let (port, context) = (Foreign::new(), Context::default());
    let (knows_all, knows_none) = listeners();
    let ask = |listener: &ListenerFacts| port.read_for_listener(ENGLISH_ONLY, &context, &listener.view());

    let first = ask(&knows_all);
    let other = ask(&knows_none);
    let again = ask(&knows_all);
    let last = ask(&knows_none);

    // The graph is the adapter's and does not depend on who listens; each answer is made from its own listener
    // alone, so asking in another order, or on a fresh adapter, gives the same answers.
    assert!(!first.turns.gaps.is_empty(), "the line is refused, and the refusal is what is compared");
    assert_eq!(first, other);
    assert_eq!(first, again);
    assert_eq!(other, last);
    assert_eq!(other, Foreign::new().read_for_listener(ENGLISH_ONLY, &context, &knows_none.view()));
    assert_eq!(port.reads(), 4);
}

/// A refusal by a neutral adapter leaves nothing of English behind: no hint, no attachment, whoever listens.
#[test]
fn a_neutral_adapters_refusal_carries_no_english_hint_and_no_attachment() {
    let (port, context) = (Foreign::new(), Context::default());
    let (knows_all, knows_none) = listeners();
    for listener in [&knows_all, &knows_none] {
        let reading = port.read_for_listener(ENGLISH_ONLY, &context, &listener.view());
        assert_eq!(reading.standing(), Standing::Refused);
        assert!(reading.hints.is_empty(), "no English interpretation hides behind {ENGLISH_ONLY:?}: {reading:?}");
        assert!(reading.attached.is_empty(), "{reading:?}");
    }
}

/// O02.01: a consumer written against the neutral port and the public meaning types alone compiles, and the
/// signature of the read has no English type in it.
#[test]
fn a_consumer_of_the_neutral_port_alone_reads_and_the_signature_names_no_english_type() {
    fn consume(port: &dyn LanguagePort, text: &str, facts: &ListenerFacts) -> (Standing, ListenerHints) {
        let reading: ListenerReading = port.read_for_listener(text, &Context::default(), &facts.view());
        (reading.standing(), reading.hints)
    }
    let (knows_all, _) = listeners();
    assert_eq!(consume(&Foreign::new(), HAIL, &knows_all).0, Standing::Read);
    assert_eq!(consume(&Foreign::new(), ENGLISH_ONLY, &knows_all).0, Standing::Refused);
    assert_eq!(consume(&Foreign::new(), SHRUG, &knows_all).0, Standing::PassedOn);

    // The type of each field of what goes in and what comes out, as the compiler spells it.
    fn name<T>(_: &T) -> &'static str {
        std::any::type_name::<T>()
    }
    let facts = ListenerFacts::default();
    let view = facts.view();
    let referent = ViewReferent { id: 1, concept: None, person: false, name: None };
    let mention = ViewMention { kind: super::MentionKind::Thing, concept: Concept::Bread, name: None, id: None, coins: None, plural: false, quality: None, ago: 0, said: super::Attachment::default() };
    let reading = ListenerReading::default();
    let names = [
        name(&view.knows), name(&view.says), name(&view.referents), name(&view.mentions), name(&view.prior),
        name(&view.speaker_name), name(&view.addressee_name), name(&view.part_of_day), name(&view.here), name(&view.taught),
        name(&referent.concept), name(&referent.name), name(&mention.kind), name(&mention.concept), name(&mention.said),
        name(&reading.turns), name(&reading.hints), name(&reading.attached), name(&view), name(&reading), name(&referent),
    ];
    assert!(names[0].contains("concepts::Concept"), "the audit sees the real type names: {names:?}");
    for named in names {
        assert!(!named.contains("english"), "an English type in the public read: {named}");
    }
}

// ---- compatibility: what the English side offers a consumer of the old analysis ----

mod compatibility {
    use super::*;
    use crate::english::{compat, port::English, Engine, LanguageContext, LanguageEngine};

    fn english(cx: &LanguageContext) -> ListenerFacts {
        crate::english::listener_facts(cx)
    }

    fn contexts() -> (LanguageContext, LanguageContext) {
        let knows_all = LanguageContext::everything();
        let mut knows_none = LanguageContext::everything();
        knows_none.knows.clear();
        (knows_all, knows_none)
    }

    #[test]
    fn the_english_analysis_follows_the_vocabulary_of_the_listener() {
        let (knows_all, knows_none) = contexts();
        let (first, other) = (Engine.analyze(ENGLISH_ONLY, &knows_all), Engine.analyze(ENGLISH_ONLY, &knows_none));
        assert!(!first.readings.is_empty(), "English reads what the foreign adapter refused: {first:?}");
        assert_ne!(first, other, "the vocabulary of the listener has to matter to the analysis");
        assert_eq!(compat::analysis_of(ENGLISH_ONLY, &knows_none), other);
    }

    #[test]
    fn english_read_for_listener_keeps_its_graph_and_projects_its_analysis_to_hints() {
        let context = Context::default();
        let (knows_all, knows_none) = contexts();
        let adapter = English::without_settings();
        for listener in [&knows_all, &knows_none] {
            let reading = adapter.read_for_listener(ENGLISH_ONLY, &context, &english(listener).view());
            let (turns, analysis) = adapter.read_english(ENGLISH_ONLY, &context, listener);
            assert_eq!(reading.turns, turns.checked(ENGLISH_ONLY));
            assert_eq!(crate::plan::ListenerHints { partial: None, ..reading.hints.clone() }, compat::hints_of(&analysis));
        }
        // A listener who knows nothing hears unknown words.
        let hints = compat::hints_of(&compat::analysis_of(ENGLISH_ONLY, &knows_none));
        assert!(!hints.unknown.is_empty() || !hints.class_only.is_empty() || !hints.missing.is_empty());
    }

    /// An adapter's refusal is told from a line it passes on, and the English analysis follows that: kept by the
    /// English adapter, made once for a line passed on, never made behind a refusal (card L41).
    #[test]
    fn a_refusal_is_told_from_a_pass_and_no_english_analysis_hides_behind_a_refusal() {
        let (port, context) = (Foreign::new(), Context::default());
        let (knows_all, _) = contexts();
        let facts = listeners().0;
        let hail = port.read_for_listener(HAIL, &context, &facts.view());
        let refused = port.read_for_listener(ENGLISH_ONLY, &context, &facts.view());
        let passed = port.read_for_listener(SHRUG, &context, &facts.view());
        assert_eq!((hail.standing(), refused.standing(), passed.standing()), (Standing::Read, Standing::Refused, Standing::PassedOn));
        // The refusal gets an empty analysis, and the adapter was asked once for each line.
        assert_eq!(compat::analysis_for(&refused, ENGLISH_ONLY, &knows_all), crate::english::Analysis::default());
        assert!(compat::analysis_in(&refused).is_none() && compat::refused(&refused));
        assert_eq!(port.reads(), 3);
        // A line passed on is read by English, once, by the consumer; a line read has no English analysis to give.
        assert_eq!(compat::analysis_for(&passed, SHRUG, &knows_all), Engine.analyze(SHRUG, &knows_all));
        assert_eq!(compat::analysis_for(&hail, HAIL, &knows_all), crate::english::Analysis::default());
    }

    #[test]
    fn the_english_adapter_keeps_its_own_analysis_and_it_is_the_one_read_for_listener_gives() {
        let context = Context::default();
        let (knows_all, knows_none) = contexts();
        let adapter = English::without_settings();
        for listener in [&knows_all, &knows_none] {
            let reading = adapter.read_for_listener(ENGLISH_ONLY, &context, &english(listener).view());
            let (_, analysis) = adapter.read_english(ENGLISH_ONLY, &context, listener);
            assert_eq!(compat::analysis_in(&reading), Some(&analysis));
            // Read or passed on: the analysis of the adapter, not another one.
            if reading.standing() != Standing::Refused {
                assert_eq!(compat::analysis_for(&reading, ENGLISH_ONLY, listener), analysis);
            }
        }
    }
}
