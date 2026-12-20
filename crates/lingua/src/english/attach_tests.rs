//! Tests of the generic preposition arm (audit v2 D-09, wave 2): a preposition with no arm of its own takes its
//! role from the table of families (docs/lingua.md section 21), and only a preposition the table does not name
//! reads a place. Written by reading the source; not compiled or run in wave 2.

use super::analyze::{generic_kind, generic_reading, Generic};
use super::families::{Families, Kind};
use super::*;
use crate::mcl::{Ent, Message, Node, Role};

/// The families used by the tests of `families.rs`, with the attachment each test adds.
const BASE: &str = "family Exchange buyer:person seller:person goods:goods price:money site:place\n\
    view Buy family Exchange event Buy agent=buyer source=seller theme=goods amount=price place=site\n\
    view Sell family Exchange event Sell agent=seller recipient=buyer theme=goods amount=price place=site\n\
    converse Buy Sell\n";

/// The message of the first reading of a line, read by the English reader.
fn message_of(line: &str) -> Message {
    let analysis = Engine.analyze(line, &LanguageContext::everything());
    let reading = analysis.readings.first().unwrap_or_else(|| panic!("{line}: no reading"));
    let (m, _) = super::adapt::reading_to_mcl(reading);
    m.validate().expect(line);
    m
}

/// Whether the root event of the message holds the role.
fn has_role(m: &Message, role: Role) -> bool {
    matches!(&m.nodes[0], Node::Ev { roles, .. } if roles.iter().any(|(r, _)| *r == role))
}

/// The name that fills a role of the root event, if the role is filled by a name.
fn named(m: &Message, role: Role) -> Option<String> {
    let Node::Ev { roles, .. } = &m.nodes[0] else { return None };
    let (_, id) = roles.iter().find(|(r, _)| *r == role)?;
    match m.nodes[usize::from(id.0)] {
        Node::En(Ent::Name(n)) => Some(m.names[usize::from(n)].clone()),
        _ => None,
    }
}

#[test]
fn a_preposition_with_an_attach_line_fills_its_role() {
    // The shipped table has no `attach Buy on money price`: languages/en/families.txt does not hold that line, and
    // the packet forbids editing the file. So "I will buy bread on money." cannot be read with the shipped table
    // here. The table is given as text instead, and the decision of the generic arm is tested on it.
    let table = Families::parse(&format!("{BASE}attach Buy on money price\n")).expect("the text is read");
    let buy = table.view_named("Buy");
    assert_eq!(generic_reading(&table, buy, "on", Some(Kind::Money)), Generic::Role(Role::Amount));
    // the same preposition with a kind the table does not name keeps the place reading
    assert_eq!(generic_reading(&table, buy, "on", Some(Kind::Goods)), Generic::Place);
    // a deed with no view keeps the place reading whatever the table says
    assert_eq!(generic_reading(&table, None, "on", Some(Kind::Money)), Generic::Place);
    // "money" is the coin concept of the lexicon, and it is the kind `money` in the table
    let money = Arg::Thing { concept: Concept::Coin, det: Det::Bare, referent: None };
    assert_eq!(generic_kind(&money), Some(Kind::Money));
}

#[test]
fn a_preposition_without_one_keeps_its_place_reading() {
    // "in" with a place has the shipped line `attach Meet in place site`, which carries the place.
    let m = message_of("I will meet Bran in the square.");
    assert!(has_role(&m, Role::Place), "{m:?}");
    // A table with no line for the preposition reads a place, as before.
    let table = Families::parse(BASE).expect("the text is read");
    assert_eq!(generic_reading(&table, table.view_named("Buy"), "on", Some(Kind::Money)), Generic::Place);
    assert_eq!(generic_reading(&table, table.view_named("Buy"), "at", Some(Kind::Place)), Generic::Place);
}

#[test]
fn the_built_in_arms_are_unchanged() {
    // "for" with a person is the beneficiary (roles_tests reads the same line this way)
    assert_eq!(named(&message_of("I buy bread for John."), Role::Beneficiary).as_deref(), Some("John"));
    // "to" with a person and no movement is the recipient of the sale
    assert_eq!(named(&message_of("I sell bread to John."), Role::Recipient).as_deref(), Some("John"));
    // "to" and "from" with a thing or a place keep their place reading
    assert!(has_role(&message_of("I walk to the farm."), Role::Place));
    assert!(has_role(&message_of("I come from the farm."), Role::Place));
}

// The whole parser on a table of the test's own (audit v2 D-09, L03). `TestTable` gives the thread a table in place of
// the English one, so "on" can be a preposition of the table without touching `languages/en/families.txt`. Written by
// reading the source; not compiled or run.

use super::attach::TestTable;

/// The roles of the first deed of a message: how many times each is held.
fn count_role(m: &Message, role: Role) -> usize {
    match &m.nodes[0] {
        Node::Ev { roles, .. } => roles.iter().filter(|(r, _)| *r == role).count(),
        _ => 0,
    }
}

/// The first reading of a line with what the conversion lost, read by the English reader on the table set.
fn read_first(line: &str) -> (Message, bool) {
    let analysis = Engine.analyze(line, &LanguageContext::everything());
    let reading = analysis.readings.first().unwrap_or_else(|| panic!("{line}: no reading: {analysis:?}"));
    let (m, loss) = super::adapt::reading_to_mcl(reading);
    (m, !loss.0.is_empty())
}

/// An exchange family whose price, beneficiary and place the views carry, and a role (`helper`) only `Sell` carries.
const WIDE: &str = "family Exchange buyer:person seller:person goods:goods price:money site:place beneficiary:person helper:person\n\
    view Buy family Exchange event Buy agent=buyer source=seller theme=goods amount=price place=site beneficiary=beneficiary\n\
    view Sell family Exchange event Sell agent=seller recipient=buyer theme=goods amount=price place=site beneficiary=helper\n\
    converse Buy Sell\n";

#[test]
fn a_synthetic_preposition_fills_the_amount_once_through_the_whole_parser() {
    // Without the line the shipped table gives "on" no role: the phrase is a place, as before.
    let (before, _) = read_first("I will buy bread on money.");
    assert_eq!(count_role(&before, Role::Amount), 0, "{before:?}");
    let _table = TestTable::set(Families::parse(&format!("{WIDE}attach Buy on money price\n")).expect("the text is read"));
    let (m, lost) = read_first("I will buy bread on money.");
    m.validate().expect("a valid message");
    assert!(!lost, "{m:?}");
    // the right role, exactly once, and the phrase is no place
    assert_eq!(count_role(&m, Role::Amount), 1, "{m:?}");
    assert!(!has_role(&m, Role::Place), "{m:?}");
    assert!(has_role(&m, Role::Theme), "the bread keeps its role: {m:?}");
}

#[test]
fn a_role_already_held_is_not_filled_again_and_is_not_made_a_place() {
    let _table = TestTable::set(Families::parse(&format!("{WIDE}attach Buy on money price\n")).expect("the text is read"));
    let (m, lost) = read_first("I will buy bread on money on money.");
    assert_eq!(count_role(&m, Role::Amount), 1, "{m:?}");
    assert!(!has_role(&m, Role::Place), "the conflict is not a place: {m:?}");
    assert!(lost, "the second phrase is lost, not placed: {m:?}");
}

#[test]
fn a_person_and_a_place_take_the_role_the_table_names() {
    let _table = TestTable::set(Families::parse(&format!("{WIDE}attach Buy on person beneficiary\nattach Buy on place site\n")).expect("the text is read"));
    let (m, lost) = read_first("I will buy bread on John.");
    assert!(!lost, "{m:?}");
    assert_eq!(named(&m, Role::Beneficiary).as_deref(), Some("John"), "{m:?}");
    assert!(!has_role(&m, Role::Place), "{m:?}");
    let (m, lost) = read_first("I will buy bread on the farm.");
    assert!(!lost, "{m:?}");
    assert_eq!(count_role(&m, Role::Place), 1, "{m:?}");
}

#[test]
fn an_animal_takes_a_being_role_and_a_kind_without_a_rule_keeps_its_place() {
    let table = Families::parse(&format!("{WIDE}attach Buy on person beneficiary\n")).expect("the text is read");
    let buy = table.view_named("Buy");
    let wolf = Arg::Thing { concept: Concept::Wolf, det: Det::The, referent: None };
    assert_eq!(generic_kind(&wolf), Some(Kind::Animal));
    // the table names no animal for "on": the place reading stays
    assert_eq!(generic_reading(&table, buy, "on", generic_kind(&wolf)), Generic::Place);
    // no rule for the preposition at all
    assert_eq!(generic_reading(&table, buy, "beside", Some(Kind::Person)), Generic::Place);
}

#[test]
fn a_role_the_view_cannot_carry_is_not_relabelled_and_the_clause_is_not_read() {
    // `helper` is carried by `Sell` only: "attach Buy on person helper" is declared and cannot be said by `Buy`.
    let table = Families::parse(&format!("{WIDE}attach Buy on person helper\n")).expect("the text is read");
    assert_eq!(generic_reading(&table, table.view_named("Buy"), "on", Some(Kind::Person)), Generic::Unsupported);
    let _table = TestTable::set(table);
    let analysis = Engine.analyze("I will buy bread on John.", &LanguageContext::everything());
    assert!(analysis.unsupported.is_some(), "{analysis:?}");
    assert!(analysis.readings.iter().all(|r| {
        let (m, _) = super::adapt::reading_to_mcl(r);
        !has_role(&m, Role::Place) && !has_role(&m, Role::Beneficiary)
    }), "{analysis:?}");
}

#[test]
fn the_turn_graph_holds_the_amount_once_as_the_older_reading_does() {
    let _table = TestTable::set(Families::parse(&format!("{WIDE}attach Buy on money price\n")).expect("the text is read"));
    let (read, analysis) = super::turns::read_turn("I will buy bread on money.", &LanguageContext::everything());
    assert!(!read.turns.is_empty(), "{read:?}");
    let older = analysis.readings.first().map(|r| super::adapt::reading_to_mcl(r).0).expect("the older reading");
    assert_eq!(count_role(&older, Role::Amount), 1, "{older:?}");
    for turn in &read.turns {
        for mv in &turn.moves {
            assert!(count_role(&mv.meaning, Role::Amount) <= 1, "a role is held once: {mv:?}");
            assert!(!has_role(&mv.meaning, Role::Place), "the phrase is not made a place: {mv:?}");
        }
    }
}

#[test]
fn the_shipped_table_still_gives_the_same_roles_after_a_test_table_is_dropped() {
    {
        let _table = TestTable::set(Families::parse(&format!("{WIDE}attach Buy on money price\n")).expect("the text is read"));
        assert_eq!(count_role(&read_first("I will buy bread on money.").0, Role::Amount), 1);
    }
    assert_eq!(count_role(&read_first("I will buy bread on money.").0, Role::Amount), 0);
    assert_eq!(named(&read_first("I buy bread for John.").0, Role::Beneficiary).as_deref(), Some("John"));
}
