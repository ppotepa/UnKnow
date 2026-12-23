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
    // The shipped table has no `attach Buy on money price`: languages/en/semantics/families.ron does not hold that line, and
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
    // the constructions give the origin as the source, and no second copy of it as a place
    assert!(has_role(&message_of("I come from the farm."), Role::Source));
}

// The whole parser on a table of the test's own (audit v2 D-09, L03). `TestTable` gives the thread a table in place of
// the English one, so "on" can be a preposition of the table without touching `languages/en/semantics/families.ron`. Written by
// reading the source; not compiled or run.

use super::attach::TestTable;

/// The roles of the first deed of a message: how many times each is held.
fn count_role(m: &Message, role: Role) -> usize {
    match &m.nodes[0] {
        Node::Ev { roles, .. } => roles.iter().filter(|(r, _)| *r == role).count(),
        _ => 0,
    }
}

/// The nodes of every `Buy` event of a message, wherever it stands (also under an operator).
fn buy_events(m: &Message) -> Vec<usize> {
    let buy = crate::mcl::legend::concept("Buy");
    m.nodes.iter().enumerate().filter(|(_, n)| matches!(n, Node::Ev { concept, .. } if Some(*concept) == buy)).map(|(i, _)| i).collect()
}

/// The nodes that fill `role` of the event at `ev`, one for each time the role is held.
fn role_nodes(m: &Message, ev: usize, role: Role) -> Vec<&Node> {
    match &m.nodes[ev] {
        Node::Ev { roles, .. } => roles.iter().filter(|(r, _)| *r == role).map(|(_, id)| &m.nodes[usize::from(id.0)]).collect(),
        _ => Vec::new(),
    }
}

/// The number a node says: a counted amount of coins, or a description counted.
fn number_of(n: &Node) -> Option<u32> {
    match n {
        Node::Nu { n, .. } => Some(*n),
        Node::En(Ent::Desc { count: Some(c), .. }) => Some(u32::from(*c)),
        _ => None,
    }
}

fn is_bread(n: &Node) -> bool {
    matches!(n, Node::En(Ent::Desc { concept, .. }) if crate::mcl::legend::name_of(*concept) == "Bread")
}

/// What a message holds of a priced buy: at least one `Buy`, and in each exactly one `Amount` (of the value, or of no
/// number at all when the line gave none: no price is invented) and one `Theme`, the bread; the message is valid.
fn check_priced_buy(m: &Message, value: Option<u32>, what: &str) {
    m.validate().unwrap_or_else(|e| panic!("{what}: invalid message {e:?}: {m:?}"));
    let buys = buy_events(m);
    assert!(!buys.is_empty(), "{what}: no Buy event in {m:?}");
    for ev in buys {
        let amounts = role_nodes(m, ev, Role::Amount);
        assert_eq!(amounts.len(), 1, "{what}: exactly one Amount in {m:?}");
        match value {
            Some(v) => assert_eq!(number_of(amounts[0]), Some(v), "{what}: the Amount is the number said: {m:?}"),
            None => assert!(number_of(amounts[0]).is_none(), "{what}: `money` with no number invents no price: {m:?}"),
        }
        let themes = role_nodes(m, ev, Role::Theme);
        assert!(themes.len() == 1 && is_bread(themes[0]), "{what}: the Theme is the bread: {m:?}");
    }
}

/// The meanings of every move of every turn of the graph reading of a line.
fn graph_meanings(line: &str) -> Vec<Message> {
    let (read, _) = super::turns::read_turn(line, &LanguageContext::everything());
    read.turns.iter().flat_map(|t| t.moves.iter().map(|m| m.meaning.clone())).collect()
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
    // the table is the older reader's: the constructions, which read first, do not take it
    super::read::set_graph_first(false);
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
    // Two lines, two paths each: the older analysis (`reading_to_mcl`) and the turn graph (`read_turn`, `attach`).
    for (line, value) in [("I will buy bread on 3 coins.", Some(3)), ("I will buy bread on money.", None)] {
        let (older, lost) = read_first(line);
        assert!(!lost, "{line}: {older:?}");
        check_priced_buy(&older, value, &format!("{line} (older reading)"));
        let meanings = graph_meanings(line);
        assert!(!meanings.is_empty(), "{line}: the graph read no move, so nothing below would be checked");
        for m in &meanings {
            check_priced_buy(m, value, &format!("{line} (graph)"));
            assert!(!has_role(m, Role::Place), "{line}: the phrase is not made a place: {m:?}");
        }
    }
}

#[test]
fn a_conflict_keeps_the_amount_of_the_table_rule_in_either_order_and_loses_the_count_of_coins() {
    // Two phrases claim the one Amount: "on money", attached by the table's explicit rule, and "on 3 coins", the
    // count the reading holds of its own. The explicit rule wins whatever the order of the phrases; the count is
    // reported lost ("coins"), not made a second Amount, not a place, and no price is invented for "money".
    let _table = TestTable::set(Families::parse(&format!("{WIDE}attach Buy on money price\n")).expect("the text is read"));
    for line in ["I will buy bread on 3 coins on money.", "I will buy bread on money on 3 coins."] {
        let (older, lost) = read_first(line);
        assert!(lost, "{line}: the count that found no room is lost: {older:?}");
        check_priced_buy(&older, None, &format!("{line} (older reading)"));
        // Whatever the graph reads of it holds the same one amount and is no place.
        for m in graph_meanings(line) {
            check_priced_buy(&m, None, &format!("{line} (graph)"));
            assert!(!has_role(&m, Role::Place), "{m:?}");
        }
    }
}

#[test]
fn without_the_rule_the_graph_and_the_older_reading_hold_the_same_amounts() {
    // The control: the shipped table has no `attach Buy on money price`; the graph must not add what the older reading lacks.
    for line in ["I will buy bread on money.", "I will buy bread on 3 coins.", "I will buy bread."] {
        let (older, _) = read_first(line);
        let older_amounts: usize = buy_events(&older).into_iter().map(|ev| role_nodes(&older, ev, Role::Amount).len()).sum();
        for m in graph_meanings(line) {
            let amounts: usize = buy_events(&m).into_iter().map(|ev| role_nodes(&m, ev, Role::Amount).len()).sum();
            assert_eq!(amounts, older_amounts, "{line}: {m:?}");
        }
    }
    // A message with no price takes none through `attach`, with or without the table's rule.
    let plain = message_of("I will buy bread.");
    for variant in super::attach::attach(&plain, "I will buy bread.", 0).variants {
        assert!(buy_events(&variant).into_iter().all(|ev| role_nodes(&variant, ev, Role::Amount).is_empty()), "{variant:?}");
    }
    let _table = TestTable::set(Families::parse(&format!("{WIDE}attach Buy on money price\n")).expect("the text is read"));
    for variant in super::attach::attach(&plain, "I will buy bread.", 0).variants {
        assert!(buy_events(&variant).into_iter().all(|ev| role_nodes(&variant, ev, Role::Amount).is_empty()), "no price is invented: {variant:?}");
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

// ---------------------------------------------------------------------------------------- movement (B03B)
// "from" and "to" of a place are the source and the goal of the deed when the table carries them so. Written by
// reading the source; not compiled or run.

/// The concept a role of the root event is filled by, when it is a description ("Farm", "Inn").
fn kind_in(m: &Message, role: Role) -> Option<String> {
    let Node::Ev { roles, .. } = &m.nodes[0] else { return None };
    let (_, id) = roles.iter().find(|(r, _)| *r == role)?;
    match &m.nodes[usize::from(id.0)] {
        Node::En(Ent::Desc { concept, .. }) => Some(crate::mcl::legend::entry(*concept).name.to_string()),
        _ => None,
    }
}

fn deed(m: &Message) -> String {
    match &m.nodes[0] {
        Node::Ev { concept, .. } => crate::mcl::legend::entry(*concept).name.to_string(),
        other => format!("{other:?}"),
    }
}

#[test]
fn from_and_to_of_a_place_are_the_source_and_the_goal_of_a_movement() {
    // (line, the deed, the place it leaves, the place it ends at): go and come, departure and arrival, and what is carried to
    for (line, event, source, goal) in [
        ("I come from the farm.", "Come", Some("Farm"), None),
        ("I go to the inn.", "Go", None, Some("Inn")),
        ("I come to the inn.", "Come", None, Some("Inn")),
        ("I go from the farm to the inn.", "Go", Some("Farm"), Some("Inn")),
        ("I come from the inn to the farm.", "Come", Some("Inn"), Some("Farm")),
        ("I leave from the farm.", "Leave", Some("Farm"), None),
        ("I arrive at the inn.", "Arrive", None, Some("Inn")),
        ("I bring bread to the inn.", "Bring", None, Some("Inn")),
    ] {
        let m = message_of(line);
        assert_eq!(deed(&m), event, "{line}: {}", m.spell());
        assert_eq!(kind_in(&m, Role::Source).as_deref(), source, "{line}: the source in {}", m.spell());
        assert_eq!(kind_in(&m, Role::Goal).as_deref(), goal, "{line}: the goal in {}", m.spell());
    }
}

#[test]
fn the_place_after_from_is_never_the_goal_and_the_place_after_to_is_never_the_source() {
    // the prohibited readings: one place cannot fill both ends, and two phrases fill one role each
    let m = message_of("I go from the farm to the inn.");
    assert_eq!((count_role(&m, Role::Source), count_role(&m, Role::Goal)), (1, 1), "{}", m.spell());
    assert_ne!(kind_in(&m, Role::Source), kind_in(&m, Role::Goal), "{}", m.spell());
    let m = message_of("I come from the farm.");
    assert_ne!(kind_in(&m, Role::Goal).as_deref(), Some("Farm"), "the origin is not the destination: {}", m.spell());
}

#[test]
fn a_person_after_to_or_from_is_not_a_movement_end_and_the_flat_place_stays() {
    // a person is no place of the table: the families bind no typed end for them, and the older reading of the person stays
    // (a name after "go to" is the place the way ends at, as it was before the typed roles)
    let analysis = Engine.analyze("I go to John.", &LanguageContext::everything());
    let content = analysis.readings.first().and_then(|r| r.utt.content.as_ref()).expect("a reading");
    assert!(content.participants.is_empty(), "no typed end for a person: {:?}", content.participants);
    let m = message_of("I go to John.");
    assert_eq!(named(&m, Role::Goal).as_deref(), Some("John"), "{}", m.spell());
    // the message says the origin once, as the source
    let m = message_of("I come from the farm.");
    assert!(has_role(&m, Role::Source), "{}", m.spell());
    // the same reading, said flat, keeps the place it always had
    let analysis = Engine.analyze("I come from the farm.", &LanguageContext::everything());
    let content = analysis.readings.first().and_then(|r| r.utt.content.as_ref()).expect("a reading");
    assert_eq!(content.place, Arg::Thing { concept: Concept::Farm, det: Det::The, referent: None });
    assert_eq!(content.participants.len(), 1, "one typed role: {:?}", content.participants);
}

#[test]
fn for_mira_is_a_beneficiary_and_for_two_coins_is_a_price_never_the_other_role() {
    // the minimal pair: only the phrase after "for" changes, so only the role it fills changes
    let person = message_of("I buy bread for Mira.");
    assert_eq!(named(&person, Role::Beneficiary).as_deref(), Some("Mira"), "{}", person.spell());
    assert_eq!(count_role(&person, Role::Amount), 0, "a person is no price: {}", person.spell());
    let money = message_of("I buy bread for two coins.");
    check_priced_buy(&money, Some(2), "for two coins");
    assert_eq!(count_role(&money, Role::Beneficiary), 0, "a price is no beneficiary: {}", money.spell());
    assert_eq!(count_role(&money, Role::Amount), 1, "{}", money.spell());
}
