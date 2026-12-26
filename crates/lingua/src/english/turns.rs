//! A line as a turn of moves (docs/lingua.md section 22), built from the readers that exist: the
//! local questions of `composition` and the sequence of messages the analysis of `Engine` holds.
//!
//! A line is cut into sentences, in order. Each sentence is read by the composition when it is a
//! complete composition, and otherwise by the messages of the analysis that stand in it; either way
//! its moves keep the bytes they came from. A sentence nobody reads leaves a [`Gap`] over its range
//! and takes nothing away from the others. A complete composition of the whole line wins as it does
//! in the town: its turns of the best rank are the readings.
//!
//! Nothing is tuned: a turn has the confidence of its least sure move, and two turns of the same
//! confidence stay two turns.

use std::cmp::Reverse;
use std::ops::Range;

use super::graph;
use super::{adapt, attach, composition, lexicon, questions, sequence, Analysis, Arg, Concept as EConcept, Det, Engine, LanguageContext, LanguageEngine, Reading};
use crate::mcl::{legend, Act, Concept, Ent, Message, Node, NodeId, Op, Source};
use crate::plan::turn::{Bond, Link, BEFORE, Move, Open, Scope, Slot, Turn, TurnReadings, MAX_MOVES, MAX_TURNS};
use crate::plan::Gap;

mod links;
use self::links::link_clauses;
use self::links::denial;
use self::links::move_of;
use self::links::move_in;
use self::links::add_gap;
use self::links::shift;
use self::links::composed_parts;
use self::links::messages_of;
use self::links::message_part;
mod quotes;
mod scope;
use self::scope::scope_by_clause;
pub use self::scope::{scope_pass, set_scope_pass};
use self::quotes::quoted_part;
use self::quotes::wrapper_parts;
pub(super) use self::quotes::asks_truth;
use self::quotes::led_parts;
mod parts;
#[cfg(test)]
mod partial_tests;
#[cfg(test)]
use self::parts::stopped_at_limit;
pub(super) use self::parts::read_turn;
use self::parts::MAX_LEADS;
use self::parts::read_turn_at;

/// One way to take one sentence, or a whole line: its moves, the links between them by their places
/// in `moves`, and the confidence of the least sure of them.
#[derive(Clone, Debug)]
struct Part {
    moves: Vec<Move>,
    links: Vec<Link>,
    confidence: u8,
}

impl Part {
    fn empty() -> Part {
        Part { moves: Vec::new(), links: Vec::new(), confidence: 100 }
    }

    /// This part, then the other, in the order said.
    fn then(&self, other: &Part) -> Part {
        let base = self.moves.len() as u8;
        let mut links = self.links.clone();
        // a link from what was said before runs from the last move said, once there is one
        let before = if base == 0 { BEFORE } else { base - 1 };
        links.extend(other.links.iter().map(|l| Link { from: if l.from == BEFORE { before } else { l.from + base }, to: l.to + base, ..*l }));
        let mut moves = self.moves.clone();
        moves.extend(other.moves.iter().cloned());
        Part { moves, links, confidence: self.confidence.min(other.confidence) }
    }

    fn turn(self) -> Turn {
        Turn { moves: self.moves, links: self.links, confidence: self.confidence }
    }
}

/// The words that join one clause to another, and what each says. The word introduces the clause
/// after it, and a link runs from the clause it hangs on to the clause it introduces: "A because B"
/// and "because B, A" are both a link from A to B. Of a link `before` and `after` the clause it runs
/// from is the one that comes before or after the other.
const CONNECTIVES: [(&str, Bond); 12] = [
    ("and", Bond::And),
    ("or", Bond::Or),
    ("but", Bond::But),
    ("because", Bond::Because),
    ("so", Bond::SoThat),
    ("if", Bond::If),
    ("unless", Bond::Unless),
    ("before", Bond::Before),
    ("after", Bond::After),
    ("while", Bond::While),
    ("although", Bond::Although),
    ("though", Bond::Although),
];

/// The bond a word of this text says, the first one there is.
fn bond_in(text: &str) -> Option<Bond> {
    text.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).find_map(|w| {
        let w = w.to_ascii_lowercase();
        CONNECTIVES.iter().find(|(word, _)| *word == w).map(|(_, bond)| *bond)
    })
}

/// A bond that makes its clauses a supposition: neither is said as so.
fn supposes(bond: Bond) -> bool {
    matches!(bond, Bond::If | Bond::Unless)
}

/// A bond whose word opens a clause that may stand first: "If you sell it, I will buy it."
fn depends(bond: Bond) -> bool {
    matches!(bond, Bond::Because | Bond::If | Bond::Unless | Bond::Before | Bond::After | Bond::While | Bond::Although)
}

/// The stricter of two scopes: the later in the order of `Scope`, which is the farther from being said for itself.
fn stricter(a: Scope, b: Scope) -> Scope {
    a.max(b)
}

/// Split a direct contrast only at an explicit "but". Older readings keep
/// the clauses in source order under a link.
fn contrast_children(reading: &Reading, words: &str) -> Option<(super::Content, super::Content)> {
    let c = reading.utt.content.as_ref()?;
    if let Some(link) = &c.link {
        if link.op != Op::And || link.others.len() != 1 || !sequence::words_of(words, 0).iter().any(|word| word.0 == "but") {
            return None;
        }
        let mut first = c.clone();
        first.link = None;
        return Some((first, link.others[0].clone()));
    }
    let m = c.frame.as_ref()?.message.as_deref()?;
    let (a, b) = contrast_events(m, words)?;
    Some((super::speech::plan_of_heard(&a)?.utt.content?, super::speech::plan_of_heard(&b)?.utt.content?))
}

/// Canonical And has no source order. Two asserted events with opposite
/// polarity have one unambiguous alignment when only one clause is negated.
fn contrast_events(m: &Message, words: &str) -> Option<(Message, Message)> {
    use graph::classes::{classify, has};
    let Node::Op { op: Op::And, args } = m.nodes.first()? else { return None };
    let [a, b] = args.as_slice() else { return None };
    if m.act != Act::Assert || m.source != Source::None
        || m.nodes.iter().filter(|n| matches!(n, Node::Ev { .. })).count() != 2
    {
        return None;
    }
    let negative = |id: NodeId| match m.nodes.get(id.0 as usize)? {
        Node::Ev { attrs, .. } => Some(attrs.negative),
        _ => None,
    };
    let first = negative(*a)?;
    if first == negative(*b)? { return None; }
    let tokens = classify(words);
    let mut joins = tokens.iter().filter(|w| w.text == "but");
    let at = joins.next()?.span.0;
    let mut denied = tokens.iter().filter(|w| has(w, "NOT"));
    let left = denied.next()?.span.0 < at;
    if joins.next().is_some() || denied.next().is_some() { return None; }
    let (a, b) = if first == left { (*a, *b) } else { (*b, *a) };
    Some((crate::mcl::profile::with_root(m, a), crate::mcl::profile::with_root(m, b)))
}

/// The words that report what somebody said or asked.
const SAYS: [&str; 6] = word_list!(TURNS_SAYS);
const OBJECTS: [&str; 6] = word_list!(TURNS_OBJECTS);

/// "he said that ...", "she asked if ...": where what is said starts, and whether it is a question.
struct Wrapper {
    asked: bool,
    /// By the speaker's own "I asked if ...": asked about, not reported.
    own: bool,
    from: usize,
}

/// What a sentence is led by.
#[derive(Clone, Copy)]
enum Lead {
    /// A word that links the sentence to what was said before: "But", "That's why", "As I was saying,".
    Link(Bond),
    /// "No," before a whole statement: a denial of what was said before, then the statement.
    Denial,
    /// "Is it true that ...": the statement after it, asked whether it holds. The claim keeps its own roles.
    Whether,
}

/// Prepositions that open a phrase of a coordination: "to the mill and then to the inn".
const PHRASE_PREPS: [&str; 9] = word_list!(TURNS_PHRASE_PREPS);

#[test]
fn the_turn_budget_counts_contractions_and_numbers_but_not_end_marks() {
    let cut = |line: &str| stopped_at_limit(line, &sequence::sentences(line));
    let line = format!("{} 1? Hello!", "bread ".repeat(graph::MAX_WORDS - 2));
    assert!(!cut(&line));
    assert!(cut(&line.replace("Hello", "I'm")));
}

#[test]
fn the_if_shortcut_keeps_the_listeners_analysis_for_a_line_it_does_not_span() {
    let settings = LanguageContext::everything();
    // Two sentences: the conditional question reading cannot stand for the whole line.
    let line = "If you have flour, I will take five bags. How old are you?";
    assert_eq!(sequence::sentences(line).len(), 2);
    let (turns, analysis) = read_turn(line, &settings);
    let plain = Engine.analyze(line, &settings);
    assert_eq!(analysis.readings.len(), plain.readings.len());
    assert_eq!(analysis.readings.first().map(|r| r.utt.act.clone()), plain.readings.first().map(|r| r.utt.act.clone()));
    assert!(!turns.turns.is_empty() || !turns.gaps.is_empty() || turns.truncated || turns.declined, "the line is read in the normal way, sentence by sentence");
}

#[test]
fn the_if_shortcut_still_serves_a_conditional_that_is_the_whole_line() {
    let settings = LanguageContext::everything();
    let line = "If you have bread, I will take two.";
    assert_eq!(sequence::sentences(line).len(), 1);
    // Whatever reading wins, the line is read: the shortcut is not a way to lose it.
    let (turns, _) = read_turn(line, &settings);
    assert!(!turns.turns.is_empty() || !turns.gaps.is_empty());
}

#[test]
fn theft_negation_and_reporting_keep_order_scope_and_steal_identity() {
    let cx = LanguageContext::everything();
    let (contrast, _) = read_turn("He took it, but he didn't steal it.", &cx);
    assert!(!contrast.turns.is_empty(), "{contrast:?}");
    let turn = &contrast.turns[0];
    assert_eq!(turn.moves.len(), 2, "{turn:?}");
    assert_eq!(turn.moves[0].scope, Scope::Direct);
    assert_eq!(turn.moves[1].scope, Scope::Direct);
    assert_eq!(turn.links.first().map(|link| link.bond), Some(Bond::But));
    assert!(turn.moves.iter().all(|mv| mv.slots.iter().any(|slot| slot.open == Open::Anaphor)));
    assert!(turn.moves[1].slots.iter().any(|slot| slot.open == Open::Missing));
    assert!(!turn.moves.iter().any(Move::can_act));
    assert_eq!(event_name(&turn.moves[0].meaning), Some("Take"));
    assert_eq!(event_name(&turn.moves[1].meaning), Some("Steal"));
    assert!(matches!(turn.moves[1].meaning.nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.negative));

    let (outside, _) = read_turn("I didn't say he stole it.", &cx);
    assert!(!outside.turns.is_empty(), "{outside:?}");
    let outside = &outside.turns[0].moves[0];
    assert_eq!(outside.scope, Scope::Reported);
    assert!(outside.slots.iter().any(|slot| slot.open == Open::Anaphor));
    assert!(!outside.meaning.nodes.iter().any(|node| matches!(node, Node::En(Ent::Person(_)))));
    let Node::Op { op: Op::Not, args } = &outside.meaning.nodes[0] else { panic!("{:?}", outside.meaning) };
    let Node::Op { op: Op::Says, args: said } = &outside.meaning.nodes[usize::from(args[0].0)] else { panic!("{:?}", outside.meaning) };
    assert_eq!(event_name_at(&outside.meaning, said[1]), Some("Steal"));

    let (inside, _) = read_turn("I said he didn't steal it.", &cx);
    assert!(!inside.turns.is_empty(), "{inside:?}");
    let inside = &inside.turns[0].moves[0];
    assert_eq!(inside.scope, Scope::Reported);
    assert_eq!(event_name_at(&inside.meaning, NodeId(2)), Some("Steal"));
    assert!(matches!(inside.meaning.nodes.get(2), Some(Node::Ev { attrs, .. }) if attrs.negative));

    let (quoted, _) = read_turn("\"He took it, but he didn't steal it.\"", &cx);
    assert_eq!(quoted.turns[0].moves.len(), 1, "{quoted:?}");
    assert_eq!(quoted.turns[0].moves[0].scope, Scope::Quoted);
}

#[test]
fn contrast_clause_slots_keep_absolute_offsets_after_an_earlier_sentence() {
    let line = "Hello. He took it, but he didn't steal it.";
    let (readings, _) = read_turn(line, &LanguageContext::everything());
    let turn = readings.turns.first().expect("a turn");
    assert_eq!(turn.moves.len(), 3, "{turn:?}");
    assert_eq!(turn.moves[1].scope, Scope::Direct);
    assert_eq!(turn.moves[2].scope, Scope::Direct);
    assert!(turn.links.iter().any(|link| link.from == 1 && link.to == 2 && link.bond == Bond::But));
    let expected = [line.find("He took").unwrap()..line.find("He took").unwrap() + 2,
        line.find("it,").unwrap()..line.find("it,").unwrap() + 2,
        line.find("he didn't").unwrap()..line.find("he didn't").unwrap() + 2,
        line.rfind("it").unwrap()..line.rfind("it").unwrap() + 2];
    let mut actual: Vec<Range<usize>> = turn.moves[1..]
        .iter()
        .flat_map(|mv| mv.slots.iter().filter(|slot| slot.open == Open::Anaphor).map(|slot| slot.source.clone()))
        .collect();
    actual.sort_by_key(|span| span.start);
    assert_eq!(actual, expected);
    assert!(actual.iter().all(|span| line.get(span.clone()).is_some()));
}

#[test]
fn contrast_keeps_the_denial_with_its_own_event_in_either_order() {
    let cx = LanguageContext::everything();
    for (line, left, right) in [
        ("He took it, but he didn't steal it.", ("Take", false), ("Steal", true)),
        ("He didn't steal it, but he took it.", ("Steal", true), ("Take", false)),
        ("He stole it, but he didn't take it.", ("Steal", false), ("Take", true)),
        ("He took it, but he didn't take it.", ("Take", false), ("Take", true)),
    ] {
        let (turns, _) = read_turn(line, &cx);
        let turn = turns.only().expect("a single clear contrast");
        assert_eq!(turn.moves.len(), 2, "{line}");
        for (mv, (name, denied)) in turn.moves.iter().zip([left, right]) {
            assert_eq!(event_name(&mv.meaning), Some(name), "{line}");
            assert!(matches!(mv.meaning.nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.negative == denied), "{line}");
            assert!(mv.slots.iter().all(|slot| slot.source.start >= mv.source.start && slot.source.end <= mv.source.end), "{line}");
            assert!(!mv.can_act(), "{line}");
        }
    }
    let a = Engine.analyze("He took it, but he didn't steal it.", &cx);
    let summary = a.readings[0].utt.content.as_ref().unwrap();
    assert!(matches!((summary.pred, summary.neg), (EConcept::Steal, true) | (EConcept::Take, false)));
    for line in ["He took it, and he didn't steal it.", "He took it, but he stole it."] {
        let (ordinary, _) = read_turn(line, &cx);
        let turn = ordinary.only().expect("a single joined statement");
        assert_eq!(turn.moves.len(), 1, "{line}");
        assert!(!turn.links.iter().any(|l| l.bond == Bond::But), "{line}");
    }
}

#[test]
fn reading_regression_daily() {
    use crate::mcl::Role;
    let cx = LanguageContext::everything();
    for (line, act, verb, daily) in [
        ("Do I come here every day?", Act::AskIf, "Come", true),
        ("I give a loaf every day.", Act::Assert, "Give", true),
        ("I give a loaf.", Act::Assert, "Give", false),
    ] {
        let (turns, _) = read_turn(line, &cx);
        let mv = &turns.turns[0].moves[0];
        assert_eq!(mv.meaning.act, act, "{line}");
        assert_eq!(event_name(&mv.meaning), Some(verb), "{line}");
        let Some(Node::Ev { roles, .. }) = mv.meaning.nodes.first() else { panic!("{line}") };
        let time = roles.iter().any(|(role, id)| *role == Role::Time
            && matches!(mv.meaning.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Daily"));
        assert_eq!(time, daily, "{line}");
    }
}

#[test]
fn a_self_repair_in_a_line_keeps_the_mended_clause_and_its_span_before_the_comma() {
    let cx = LanguageContext::everything();
    let line = "I want two loaves, sorry, three.";
    let comma = line.find(',').unwrap();
    let (repaired, _) = read_turn(line, &cx);
    let (by_hand, _) = read_turn("I want three loaves.", &cx);
    let (said, _) = read_turn("I want two loaves.", &cx);
    let (mended, hand, two) = (repaired.turns.first().expect("a turn"), by_hand.turns.first().expect("the turn written whole"), said.turns.first().expect("the clause alone"));
    assert_ne!(hand.moves[0].meaning, two.moves[0].meaning, "the amount is the one thing that differs");
    assert!(mended.moves.iter().all(|mv| mv.source.end <= comma && line.get(mv.source.clone()).is_some()), "{mended:?}");
    assert_eq!(mended.moves[0].meaning, hand.moves[0].meaning, "{mended:?}");
}

#[test]
fn a_disputed_self_repair_leaves_no_move_that_could_act() {
    let cx = LanguageContext::everything();
    let line = "I want two loaves for three coins, sorry, four.";
    let (read, _) = read_turn(line, &cx);
    assert!(!read.turns.is_empty() || !read.gaps.is_empty(), "the clause is understood or its gap is named: {read:?}");
    assert!(read.turns.iter().all(|turn| turn.moves.iter().all(|mv| !mv.can_act())), "nobody chose the amount for the speaker: {read:?}");
}

#[test]
fn two_questions_joined_by_and_keep_both_moves_in_the_order_said() {
    let cx = LanguageContext::everything();
    let line = "Where is the inn and who works at the inn?";
    let (read, _) = read_turn(line, &cx);
    let turn = read.turns.first().unwrap_or_else(|| panic!("a turn: {read:?}"));
    assert_eq!(turn.moves.len(), 2, "{turn:?}");
    assert!(turn.moves.iter().all(|mv| mv.scope == Scope::Direct && matches!(mv.meaning.act, Act::AskWh)), "{turn:?}");
    let (first, second) = (&turn.moves[0].source, &turn.moves[1].source);
    assert!(first.start < first.end && first.end <= second.start && second.end <= line.len(), "{first:?} {second:?}");
    assert!(line[first.clone()].starts_with("Where"), "{:?}", &line[first.clone()]);
    assert!(line[second.clone()].contains("who works"), "{:?}", &line[second.clone()]);
}

#[test]
fn a_question_about_a_place_and_one_about_who_owns_it_keep_both_moves_in_the_order_said() {
    let line = "Where is the mill and who owns it?";
    let (read, _) = read_turn(line, &LanguageContext::everything());
    let turn = read.turns.first().unwrap_or_else(|| panic!("a turn: {read:?}"));
    assert_eq!(turn.moves.len(), 2, "{turn:?}");
    assert!(turn.moves.iter().all(|mv| mv.scope == Scope::Direct && !mv.can_act()), "two questions, nothing to carry out: {turn:?}");
    let (first, second) = (&turn.moves[0].source, &turn.moves[1].source);
    assert!(first.end <= second.start && second.end <= line.len(), "{first:?} {second:?}");
    assert!(line[first.clone()].starts_with("Where"), "{:?}", &line[first.clone()]);
    assert!(line[second.clone()].contains("who owns"), "{:?}", &line[second.clone()]);
}

#[test]
fn a_second_request_that_is_not_read_is_named_and_the_first_is_kept() {
    // "runs" has no construction that takes "it" (the lexicon has no verb "run": only "who runs this shop" is read), so the
    // second request may be no move; it is then a named gap that covers its words, and the first request is still a move.
    let line = "Where is the mill and who runs it?";
    let who = line.find("who runs").expect("the second request");
    let (read, _) = read_turn(line, &LanguageContext::everything());
    let turn = read.turns.first().unwrap_or_else(|| panic!("the first request is kept: {read:?}"));
    assert!(line[turn.moves[0].source.clone()].starts_with("Where"), "{turn:?}");
    assert!(turn.moves.iter().all(|mv| !mv.can_act()), "{turn:?}");
    if turn.moves.len() == 2 {
        assert!(turn.moves[0].source.end <= turn.moves[1].source.start && line[turn.moves[1].source.clone()].contains("who runs"), "{turn:?}");
    } else {
        let covers = |range: &Range<usize>| range.start <= who && range.end > who;
        assert!(
            read.gaps.iter().any(|g| matches!(g, Gap::Unknown(r) | Gap::Unsupported(r) | Gap::Conversion(r) | Gap::AmbiguousReading(r) | Gap::SearchLimit(r, _) if covers(r))),
            "the second request is neither a move nor a gap: {read:?}"
        );
    }
}

#[test]
fn a_fourth_coordinated_question_is_a_gap_over_its_words_and_never_dropped_in_silence() {
    let line = "Where is the inn and who works at the inn and is the mill open and where is the mill?";
    let from = line.find("where is the mill").expect("the fourth question");
    let (read, _) = read_turn(line, &LanguageContext::everything());
    assert!(read.gaps.iter().any(|g| matches!(g, Gap::Unsupported(r) if r.start == from && r.end <= line.len())), "{read:?}");
    assert!(read.truncated, "{read:?}");
}

#[cfg(test)]
fn event_name(message: &Message) -> Option<&'static str> { event_name_at(message, NodeId(0)) }

#[cfg(test)]
fn event_name_at(message: &Message, at: NodeId) -> Option<&'static str> {
    match message.nodes.get(usize::from(at.0)) {
        Some(Node::Ev { concept, .. }) => Some(legend::name_of(*concept)),
        _ => None,
    }
}
