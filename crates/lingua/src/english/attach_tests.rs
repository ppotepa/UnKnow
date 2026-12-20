//! Tests of the generic preposition arm (audit v2 D-09, wave 2): a preposition with no arm of its own takes its
//! role from the table of families (docs/lingua.md#prepositions-and-attachments), and only a preposition the table does not name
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
