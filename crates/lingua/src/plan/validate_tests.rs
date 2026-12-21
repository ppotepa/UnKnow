//! The shape of a turn as a reading of one text (packet B02D): byte boundaries, slot targets, the most moves and
//! turns, and what a refusal leaves of an attached analysis. Nothing is mended: a turn that breaks its shape is
//! dropped, and what is left says it may not be the whole answer.

use super::turn::{Bond, Link, Move, Open, Scope, Slot, Turn, TurnReadings, MAX_MOVES, MAX_TURNS};
use super::{Gap, ListenerReading, Standing};
use crate::english::{compat, Analysis, Engine, LanguageContext, LanguageEngine, Role as EnglishRole};
use crate::mcl::{Message, Node, NodeId, Role};

const TEXT: &str = "Do you sell flour?";

fn offer() -> Message {
    Message::parse("mcl1 Offer sp:speaker ad:addressee c:Sure s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 | n1 En speaker | n2 En D Flour | n3 En addressee").unwrap()
}

fn one(source: std::ops::Range<usize>) -> Move {
    Move { source, scope: Scope::Direct, meaning: offer(), slots: Vec::new(), marks: Default::default() }
}

fn turn(confidence: u8) -> Turn {
    Turn { moves: vec![one(0..TEXT.len())], links: Vec::new(), confidence }
}

fn readings(turns: Vec<Turn>) -> TurnReadings {
    TurnReadings { turns, gaps: Vec::new(), declined: false, truncated: false }
}

#[test]
fn a_move_must_lie_in_the_text_from_one_character_to_another() {
    let text = "h\u{e9}llo";
    let at = |source| Turn { moves: vec![one(source)], links: Vec::new(), confidence: 80 };
    assert_eq!(at(0..3).validate_in(text), Ok(()));
    assert_eq!(at(0..text.len()).validate_in(text), Ok(()));
    assert_eq!(at(0..2).validate_in(text), Err("move source"), "the end is inside the accented letter");
    assert_eq!(at(2..4).validate_in(text), Err("move source"), "the start is inside it");
    assert_eq!(at(0..text.len() + 1).validate_in(text), Err("move source"));
    #[allow(clippy::reversed_empty_ranges)]
    let backwards = 4..2;
    assert_eq!(at(backwards).validate_in(text), Err("move source"));
    // the shape alone, without the text, has nothing to say about the bytes
    assert_eq!(at(0..99).validate(), Ok(()));
}

#[test]
fn a_slot_must_name_an_event_a_role_of_it_and_an_entity_as_its_target() {
    let slot = |event: u8, role, open, source| Slot { event: NodeId(event), role, open, source };
    let with = |slot: Slot| Turn { moves: vec![Move { slots: vec![slot], ..one(0..TEXT.len()) }], links: Vec::new(), confidence: 80 };
    let end = TEXT.len()..TEXT.len();
    // n0 is the event, n2 the thing sold, an entity
    assert_eq!(with(slot(0, Role::Theme, Open::Indefinite, 12..17)).validate_in(TEXT), Ok(()));
    // a role the meaning needs and the line does not give is not in the message at all
    assert_eq!(with(slot(0, Role::Amount, Open::Missing, end.clone())).validate_in(TEXT), Ok(()));
    assert_eq!(with(slot(0, Role::Amount, Open::Unknown, end.clone())).validate_in(TEXT), Err("slot role"));
    // an entity is no event; a node that does not exist is no event either
    assert_eq!(with(slot(2, Role::Theme, Open::Indefinite, end.clone())).validate_in(TEXT), Err("slot target"));
    assert_eq!(with(slot(9, Role::Theme, Open::Indefinite, end.clone())).validate_in(TEXT), Err("slot"));
    // the words that stand for it are in the text
    assert_eq!(with(slot(0, Role::Theme, Open::Indefinite, 12..99)).validate_in(TEXT), Err("slot source"));

    // a role held by a number, or by a part not understood, is no entity to settle
    let mut number = with(slot(0, Role::Theme, Open::Unknown, 12..17));
    number.moves[0].meaning.nodes[2] = Node::Nu { n: 2, coins: false };
    assert!(number.moves[0].meaning.validate().is_ok(), "the meaning itself is fine");
    assert_eq!(number.validate_in(TEXT), Err("slot target"));
    let mut cut = Turn { moves: vec![one(0..TEXT.len())], links: Vec::new(), confidence: 80 };
    cut.moves[0].meaning.nodes[2] = Node::Nx { start: 12, len: 5 };
    assert_eq!(cut.validate_in(TEXT), Ok(()));
    cut.moves[0].meaning.nodes[2] = Node::Nx { start: 12, len: 99 };
    assert!(cut.moves[0].meaning.validate().is_ok());
    assert_eq!(cut.validate_in(TEXT), Err("part not understood"));
}

#[test]
fn eight_moves_make_a_turn_and_nine_do_not() {
    let moves = |n| Turn { moves: vec![one(0..TEXT.len()); n], links: vec![Link { from: 0, to: 1, bond: Bond::And, explicit: true }], confidence: 80 };
    assert_eq!(moves(MAX_MOVES).validate_in(TEXT), Ok(()));
    assert_eq!(moves(MAX_MOVES + 1).validate_in(TEXT), Err("number of moves"));
    assert_eq!(moves(0).validate_in(TEXT), Err("number of moves"));
}

#[test]
fn sixteen_turns_stay_and_seventeen_are_cut_with_a_note_that_one_may_be_missing() {
    let many = |n: usize| readings((0..n).map(|i| turn(100 - i as u8)).collect());
    let sixteen = many(MAX_TURNS).checked(TEXT);
    assert_eq!((sixteen.turns.len(), sixteen.truncated, sixteen.only().is_some()), (MAX_TURNS, false, true));
    assert_eq!(sixteen, many(MAX_TURNS), "a reading that is as it must be comes back as it was");
    let seventeen = many(MAX_TURNS + 1).checked(TEXT);
    assert_eq!(seventeen.turns.len(), MAX_TURNS);
    assert!(seventeen.truncated && seventeen.only().is_none() && seventeen.protects_deeds());
    // the best sixteen stay
    assert_eq!(seventeen.turns.iter().map(|t| t.confidence).collect::<Vec<_>>(), (0..MAX_TURNS).map(|i| 100 - i as u8).collect::<Vec<_>>());
}

#[test]
fn a_turn_that_breaks_its_shape_is_dropped_and_what_is_left_is_not_the_whole_answer() {
    let nine = Turn { moves: vec![one(0..TEXT.len()); MAX_MOVES + 1], links: Vec::new(), confidence: 99 };
    let outside = Turn { moves: vec![one(0..TEXT.len() + 1)], links: Vec::new(), confidence: 98 };
    let kept = readings(vec![nine.clone(), turn(70), outside.clone()]).checked(TEXT);
    assert_eq!(kept.turns, vec![turn(70)]);
    assert!(kept.truncated && !kept.declined);
    assert!(kept.only().is_none(), "one reading was lost, so the survivor is not the only one");
    // a reader that declined and then gave nothing valid has not declined: it covered the line
    let all = TurnReadings { declined: true, ..readings(vec![nine, outside]) }.checked(TEXT);
    assert!(all.turns.is_empty() && all.truncated && !all.declined);
    // two turns of the same confidence keep the reader's order, and a worse one before a better one is put after it
    let (a, b) = (Turn { confidence: 60, ..turn(60) }, Turn { moves: vec![one(0..2)], ..turn(60) });
    assert_eq!(readings(vec![a.clone(), b.clone()]).checked(TEXT).turns, vec![a.clone(), b.clone()]);
    assert_eq!(readings(vec![turn(50), turn(90)]).checked(TEXT).turns.iter().map(|t| t.confidence).collect::<Vec<_>>(), [90, 50]);
    // asking twice changes nothing
    let once = readings(vec![turn(50), Turn { confidence: 101, ..turn(1) }, turn(90)]).checked(TEXT);
    assert_eq!(once.clone().checked(TEXT), once);
}

#[test]
fn a_reading_whose_turns_are_none_is_a_refusal_and_never_a_reading() {
    let nine = Turn { moves: vec![one(0..TEXT.len()); MAX_MOVES + 1], links: Vec::new(), confidence: 99 };
    let broken = ListenerReading { turns: readings(vec![nine.clone()]), ..ListenerReading::default() };
    assert_eq!(broken.standing(), Standing::Refused);
    let mixed = ListenerReading { turns: readings(vec![nine, turn(50)]), ..ListenerReading::default() };
    assert_eq!(mixed.standing(), Standing::Read);
    // `checked` keeps the refusal a refusal and the hints as they were
    let checked = broken.clone().checked(TEXT);
    assert_eq!(checked.standing(), Standing::Refused);
    assert!(checked.turns.turns.is_empty() && checked.turns.truncated);
    assert_eq!(checked.hints, broken.hints);
    assert_eq!(ListenerReading::default().standing(), Standing::PassedOn);
}

#[test]
fn a_conversion_gap_alone_passes_the_line_on_and_any_other_answer_with_it_refuses() {
    // a reading the adapter holds but cannot state as a meaning without loss: no turn, and no refusal of the line
    let conversion = Gap::Conversion(0..TEXT.len());
    let alone = TurnReadings { gaps: vec![conversion.clone()], ..TurnReadings::default() };
    assert_eq!(alone.standing(), Standing::PassedOn);
    assert_eq!(ListenerReading { turns: alone.clone(), ..ListenerReading::default() }.standing(), Standing::PassedOn);
    // with a valid turn the line is read
    let with_turn = TurnReadings { gaps: vec![conversion.clone()], ..readings(vec![turn(80)]) };
    assert_eq!(with_turn.standing(), Standing::Read);
    // with any other gap, a search cut short, or a dropped turn it is a refusal
    let with_unknown = TurnReadings { gaps: vec![conversion.clone(), Gap::Unknown(0..2)], ..TurnReadings::default() };
    assert_eq!(with_unknown.standing(), Standing::Refused);
    let cut = TurnReadings { truncated: true, ..alone.clone() };
    assert_eq!(cut.standing(), Standing::Refused);
    let nine = Turn { moves: vec![one(0..TEXT.len()); MAX_MOVES + 1], links: Vec::new(), confidence: 99 };
    let broken = TurnReadings { gaps: vec![conversion], ..readings(vec![nine]) };
    assert_eq!(broken.standing(), Standing::Refused);
}

/// An English analysis with candidates in it and with every kind of unclear thing said.
fn analysis_with_everything() -> Analysis {
    let mut analysis = Engine.analyze("Do you have bread?", &LanguageContext::everything());
    assert!(!analysis.readings.is_empty(), "the analysis the test attaches has a reading to authorize: {analysis:?}");
    analysis.unknown = vec![(3, 6)];
    analysis.class_only = vec![(7, 11)];
    analysis.missing = vec![EnglishRole::Thing];
    analysis.unsupported = Some((0, 2));
    analysis.ambiguous_ref = true;
    analysis
}

fn attached(turns: TurnReadings, analysis: Analysis) -> ListenerReading {
    ListenerReading { turns, hints: compat::hints_of(&analysis), attached: compat::attach(analysis) }
}

#[test]
fn an_analysis_attached_to_a_refusal_gives_no_candidate_and_keeps_what_is_unclear() {
    let context = LanguageContext::everything();
    let line = "Do you have bread?";
    for turns in [
        TurnReadings { gaps: vec![Gap::Unsupported(0..line.len())], ..TurnReadings::default() },
        TurnReadings { truncated: true, ..TurnReadings::default() },
    ] {
        let reading = attached(turns, analysis_with_everything());
        assert_eq!(reading.standing(), Standing::Refused);
        assert!(compat::analysis_in(&reading).is_some_and(|kept| !kept.readings.is_empty()), "the analysis is attached");
        let given = compat::analysis_for(&reading, line, &context);
        // nothing that could authorize an action or seed what the listener knows
        assert!(given.readings.is_empty() && given.sentences.is_empty() && given.alternatives.is_empty(), "{given:?}");
        assert!(given.seq == Analysis::default().seq && given.marks.is_empty());
        // what repairs the line stays
        assert_eq!((given.unknown.clone(), given.class_only.clone(), given.missing.clone()), (vec![(3, 6)], vec![(7, 11)], vec![EnglishRole::Thing]));
        assert_eq!((given.unsupported, given.ambiguous_ref), (Some((0, 2)), true));
        assert!(compat::refused(&reading));
    }
    // an attachment with nothing unclear in it is the empty analysis, the mark of a refusal for the town
    let bare = Engine.analyze(line, &context);
    let candidates = Analysis { readings: bare.readings.clone(), sentences: bare.sentences.clone(), ..Analysis::default() };
    assert!(!candidates.readings.is_empty());
    let reading = attached(TurnReadings { truncated: true, ..TurnReadings::default() }, candidates);
    assert!(reading.hints.is_empty());
    assert_eq!(compat::analysis_for(&reading, line, &context), Analysis::default());
}

#[test]
fn an_analysis_is_kept_whole_for_a_reading_and_for_a_pass_and_made_once_only_when_none_is_attached() {
    let context = LanguageContext::everything();
    let line = "Do you have bread?";
    let whole = analysis_with_everything();
    let read = attached(readings(vec![turn(80)]), whole.clone());
    assert_eq!(read.standing(), Standing::Read);
    assert_eq!(compat::analysis_for(&read, line, &context), whole);
    let passed = attached(TurnReadings::declined(), whole.clone());
    assert_eq!(passed.standing(), Standing::PassedOn);
    assert_eq!(compat::analysis_for(&passed, line, &context), whole);
    // nothing attached: a pass is read by English, once, by whoever asks; a refusal never is
    let blank = |turns| ListenerReading { turns, ..ListenerReading::default() };
    let fresh = compat::analysis_for(&blank(TurnReadings::declined()), line, &context);
    assert_eq!(fresh, Engine.analyze(line, &context));
    assert!(!fresh.readings.is_empty());
    let refusal = TurnReadings { gaps: vec![Gap::Unsupported(0..line.len())], ..TurnReadings::default() };
    assert_eq!(compat::analysis_for(&blank(refusal), line, &context), Analysis::default());
}
