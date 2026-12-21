//! Standing and deeds are two questions (cards F137, F133, F138; R5.1 S1.2). `TurnReadings::standing` says what the
//! adapter did with a line (read, refused, passed on); `protects_deeds` says whether a deed may follow from it. They are
//! asked apart and answered apart: a line can be read and still protect every deed, and no standing ever lets a
//! tie, a cut search or an incomplete answer authorize one. `validate_in` runs on the very text that was heard.

use super::turn::{Move, Open, Scope, Slot, Turn, TurnReadings, MAX_MOVES};
use super::{Gap, LanguagePort, ListenerFacts, ListenerReading, Readings, SearchStop, Standing, Wording};
use crate::english::{compat, graph, Analysis, Engine, LanguageContext, LanguageEngine};
use crate::mcl::{Context, Manner, Message, Node, NodeId, Role};
use std::cell::Cell;

fn offer() -> Message {
    Message::parse("mcl1 Offer sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 | n1 En speaker | n2 En D Flour | n3 En addressee").unwrap()
}

fn question() -> Message {
    Message::parse("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Bread").unwrap()
}

fn turn_of(meaning: Message, source: std::ops::Range<usize>, confidence: u8) -> Turn {
    Turn { moves: vec![Move { source, scope: Scope::Direct, meaning, slots: Vec::new(), marks: Default::default() }], links: Vec::new(), confidence }
}

fn broken() -> Turn {
    let one = Move { source: 0..4, scope: Scope::Direct, meaning: offer(), slots: Vec::new(), marks: Default::default() };
    Turn { moves: vec![one; MAX_MOVES + 1], links: Vec::new(), confidence: 99 }
}

fn answer(turns: Vec<Turn>, gaps: Vec<Gap>, truncated: bool) -> TurnReadings {
    TurnReadings { turns, gaps, declined: false, truncated }
}

/// Standing is the adapter's answer; protection is the caller's guard on deeds. The table gives both for each answer.
#[test]
fn what_the_adapter_did_with_a_line_and_whether_a_deed_may_follow_are_answered_apart() {
    let all = 0..4;
    let conversion = Gap::Conversion(all.clone());
    let unknown = Gap::Unknown(all.clone());
    let cut = Gap::SearchLimit(all.clone(), SearchStop::EdgeVisits);
    let sell = || turn_of(offer(), all.clone(), 80);
    let flour = || turn_of(offer(), all.clone(), 60);
    let other = || turn_of(Message::parse("mcl1 Offer sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 | n1 En speaker | n2 En D Bread | n3 En addressee").unwrap(), all.clone(), 80);
    // (answer, standing, protects deeds)
    let table: Vec<(&str, TurnReadings, Standing, bool)> = vec![
        ("nothing at all", TurnReadings::default(), Standing::PassedOn, true),
        ("declined", TurnReadings::declined(), Standing::PassedOn, true),
        ("a conversion gap alone", answer(vec![], vec![conversion.clone()], false), Standing::PassedOn, true),
        ("an unknown word alone", answer(vec![], vec![unknown.clone()], false), Standing::Refused, true),
        ("a conversion gap beside an unknown word", answer(vec![], vec![conversion.clone(), unknown.clone()], false), Standing::Refused, true),
        ("a conversion gap beside a cut search", answer(vec![], vec![conversion.clone()], true), Standing::Refused, true),
        ("a search limit gap alone", answer(vec![], vec![cut.clone()], false), Standing::Refused, true),
        ("a turn that is no turn", answer(vec![broken()], vec![], false), Standing::Refused, true),
        ("one complete order", answer(vec![sell()], vec![], false), Standing::Read, false),
        ("one complete question", answer(vec![turn_of(question(), all.clone(), 90)], vec![], false), Standing::Read, true),
        ("an order and a tie of the same confidence", answer(vec![sell(), other()], vec![], false), Standing::Read, true),
        ("an order and a worse one", answer(vec![sell(), flour()], vec![], false), Standing::Read, false),
        ("an order from a search cut short", answer(vec![sell()], vec![cut], true), Standing::Read, true),
        ("an order with an unknown word beside it", answer(vec![sell()], vec![unknown], false), Standing::Read, true),
        ("an order with a conversion gap beside it", answer(vec![sell()], vec![conversion], false), Standing::Read, true),
        ("an order beside a turn that is no turn", answer(vec![broken(), sell()], vec![], false), Standing::Read, true),
    ];
    assert!(table.len() >= 16, "the table has all its rows");
    let mut refused = 0;
    for (name, read, standing, protects) in &table {
        assert_eq!(read.standing(), *standing, "{name}");
        assert_eq!(graph::standing(read), *standing, "{name}: the chart's name for the same rule");
        assert_eq!(ListenerReading { turns: read.clone(), ..ListenerReading::default() }.standing(), *standing, "{name}");
        assert_eq!(read.protects_deeds(), *protects, "{name}");
        // no standing but a lone complete order ever lets a deed through, and a refusal or a pass never does
        if *standing != Standing::Read {
            assert!(read.protects_deeds(), "{name}: no deed without a reading");
            // a lone malformed turn is the one a refusal leaves standing, and it must not pass `validate`
            assert!(read.only().is_none_or(|turn| turn.validate().is_err()), "{name}: no valid turn stands alone");
            refused += usize::from(*standing == Standing::Refused);
        }
    }
    assert_eq!(refused, 5, "five of the rows are refusals");
    assert_eq!(table.iter().filter(|row| !row.1.protects_deeds()).count(), 2, "only two rows allow a deed to be checked");
}

/// The text the turn was read from is the text it is checked against: a turn read from a longer line is no reading of the
/// shorter line that was heard.
#[test]
fn a_turn_read_from_a_longer_line_is_dropped_for_the_clipped_line_that_was_heard() {
    let full = "Sell me flour, please.";
    let heard = &full[..full.find(',').unwrap()];
    let read = answer(vec![turn_of(offer(), 0..full.len(), 90)], vec![], false);
    assert_eq!(read.standing(), Standing::Read);
    assert_eq!(read.clone().checked(full), read, "a reading of this very text stays as it was");
    let clipped = read.checked(heard);
    assert!(clipped.turns.is_empty() && clipped.truncated && !clipped.declined, "{clipped:?}");
    assert_eq!(clipped.standing(), Standing::Refused);
    assert!(clipped.protects_deeds() && clipped.only().is_none());
}

/// Every span of a turn lies on byte boundaries of the heard text, not only the span of its moves. Each case has its valid
/// control, so that the failure is the boundary and nothing else.
#[test]
fn a_slot_and_a_part_not_understood_must_lie_on_characters_of_the_heard_text() {
    let text = "Do you sell \u{17c}\u{f3}\u{142}\u{107}?";
    let at = text.find('\u{17c}').expect("the accented word");
    let (inside, end) = (at + 1, text.len() - 1);
    assert!(!text.is_char_boundary(inside) && text.is_char_boundary(at) && text.is_char_boundary(end));
    let slot = |source: std::ops::Range<usize>| Slot { event: NodeId(0), role: Role::Theme, open: Open::Indefinite, source };
    let with = |slot: Slot| Turn { moves: vec![Move { slots: vec![slot], ..turn_of(offer(), 0..text.len(), 80).moves.remove(0) }], links: Vec::new(), confidence: 80 };
    assert_eq!(with(slot(at..end)).validate_in(text), Ok(()), "control");
    assert_eq!(with(slot(inside..end)).validate_in(text), Err("slot source"), "the start is inside a letter");
    assert_eq!(with(slot(at..end - 1)).validate_in(text), Err("slot source"), "the end is inside a letter");
    let part = |start: usize, len: usize| {
        let mut turn = turn_of(offer(), 0..text.len(), 80);
        turn.moves[0].meaning.nodes[2] = Node::Nx { start: start as u16, len: len as u16 };
        turn
    };
    assert_eq!(part(at, 2).validate_in(text), Ok(()), "control: the first letter is two bytes");
    assert_eq!(part(inside, 2).validate_in(text), Err("part not understood"));
    assert_eq!(part(at, 1).validate_in(text), Err("part not understood"));
    // the same turns, through `checked`, are refused for the text and never mended
    for turn in [with(slot(inside..end)), part(inside, 2)] {
        let read = answer(vec![turn], vec![], false).checked(text);
        assert_eq!((read.standing(), read.truncated, read.turns.len()), (Standing::Refused, true, 0));
    }
}

// ---- the English analysis behind a port that answers a conversion gap (cards F052, F133) ----

const LINE: &str = "Do you have bread?";

/// What the scripted adapter answers for `LINE`.
#[derive(Clone, Copy, Debug)]
enum Answer {
    /// A reading it cannot state as a meaning without a loss, and nothing else.
    ConversionOnly,
    /// The same, and an unknown word beside it.
    ConversionAndUnknown,
}

/// An adapter that answers as scripted, may keep an English analysis beside the answer, and counts its reads.
struct Scripted {
    answer: Answer,
    attach: bool,
    reads: Cell<usize>,
}

impl LanguagePort for Scripted {
    fn read(&self, _: &str, _: &Context) -> Readings {
        Readings::default()
    }

    fn word(&self, _: &Message, _: &Context, _: Manner) -> Option<Wording> {
        None
    }

    fn read_turn(&self, _: &str, _: &Context) -> TurnReadings {
        self.reads.set(self.reads.get() + 1);
        let mut gaps = vec![Gap::Conversion(0..LINE.len())];
        if matches!(self.answer, Answer::ConversionAndUnknown) {
            gaps.push(Gap::Unknown(12..17));
        }
        answer(Vec::new(), gaps, false)
    }

    fn read_for_listener(&self, text: &str, context: &Context, _: &super::ListenerView<'_>) -> ListenerReading {
        let attached = if self.attach { compat::attach(Engine.analyze(text, &LanguageContext::everything())) } else { Default::default() };
        ListenerReading { turns: self.read_turn(text, context), hints: Default::default(), attached }.checked(text)
    }
}

/// Old behaviour (before 15370dc7): a conversion gap alone refused the line, so the attached reading was stripped to
/// hints and the town asked "Say that again?" for lines the older reader understands ("See you later!").
#[test]
fn a_conversion_gap_alone_keeps_the_attached_english_reading_and_asks_the_port_once() {
    let everything = LanguageContext::everything();
    let fresh = Engine.analyze(LINE, &everything);
    assert!(!fresh.readings.is_empty(), "English has a reading of the line to keep");
    let facts = ListenerFacts::default();
    for attach in [true, false] {
        let port = Scripted { answer: Answer::ConversionOnly, attach, reads: Cell::new(0) };
        let reading = port.read_for_listener(LINE, &Context::default(), &facts.view());
        assert_eq!(reading.standing(), Standing::PassedOn, "attach={attach}");
        assert!(!compat::refused(&reading), "attach={attach}");
        assert!(reading.turns.protects_deeds() && reading.turns.only().is_none(), "attach={attach}: no turn, no deed");
        let given = compat::analysis_for(&reading, LINE, &everything);
        // kept as it is when the adapter kept it, made once by the consumer when it did not: never the port again
        assert_eq!(given, fresh, "attach={attach}");
        assert_eq!(port.reads.get(), 1, "attach={attach}: one primary read, no fallback read of the port");
    }
}

#[test]
fn a_conversion_gap_beside_another_gap_is_a_refusal_that_leaves_only_what_is_unclear() {
    let everything = LanguageContext::everything();
    let mut kept = Engine.analyze(LINE, &everything);
    assert!(!kept.readings.is_empty());
    kept.unknown = vec![(12, 17)];
    let facts = ListenerFacts::default();
    let port = Scripted { answer: Answer::ConversionAndUnknown, attach: false, reads: Cell::new(0) };
    let bare = port.read_for_listener(LINE, &Context::default(), &facts.view());
    assert_eq!(bare.standing(), Standing::Refused);
    // a refusal with nothing attached is the empty analysis, and English is not asked in its place
    assert_eq!(compat::analysis_for(&bare, LINE, &everything), Analysis::default());
    let with = ListenerReading { attached: compat::attach(kept.clone()), hints: compat::hints_of(&kept), ..bare };
    let given = compat::analysis_for(&with, LINE, &everything);
    assert!(given.readings.is_empty() && given.sentences.is_empty() && given.alternatives.is_empty(), "{given:?}");
    assert_eq!(given.unknown, vec![(12, 17)]);
    assert_eq!(port.reads.get(), 1);
}
