//! Hand-written oracle pairs of the five productive families (packet B03B): Exchange, Transfer, Movement, Handling
//! and Production. Each pair changes one slot: the line gives the graph that is expected, the graph gives the lines
//! that are accepted and the readings that are prohibited. "for two coins" is the amount, "for John" is the
//! beneficiary; "from" is the source; "to" is the recipient. A clause that drops a role it was given is a gap, never
//! a line that reads back as another message. Written by reading the source; not compiled or run. A pair that the
//! reader cannot give yet is `#[ignore]`d with the reason, and stays here as the claim.

use crate::english::adapt::reading_to_mcl;
use crate::english::compose::Style;
use crate::english::constructions::{nobody, say, say_in, Gap, Who};
use crate::english::{Engine, LanguageContext, LanguageEngine, Register};
use crate::mcl::legend;
use crate::mcl::{Ent, Message, Node, NodeId, Role};

/// The header of a statement as the reader gives it.
const H: &str = "sp:speaker ad:addressee c:Sure s:None";

fn parity(e: &Ent) -> Option<bool> {
    match e {
        Ent::Person(n) => Some(n % 2 == 1),
        _ => None,
    }
}

fn said(m: &Message) -> Result<String, Gap> {
    let (speaker, addressee) = (Ent::Speaker, Ent::Addressee);
    let who = Who { speaker: &speaker, addressee: &addressee, sex: &parity, name: &nobody };
    say(m, &who, Style { contract: true })
}

fn said_polite(m: &Message) -> Result<String, Gap> {
    let (speaker, addressee) = (Ent::Speaker, Ent::Addressee);
    let who = Who { speaker: &speaker, addressee: &addressee, sex: &parity, name: &nobody };
    say_in(m, &who, Style { contract: true }, Register::Polite)
}

/// The message a statement of the table means: `body` is the nodes after the header.
fn statement(body: &str) -> Message {
    let m = Message::parse(&format!("mcl1 Assert {H} | {body}")).unwrap_or_else(|e| panic!("{body}: {e:?}"));
    m.validate().unwrap_or_else(|e| panic!("{body}: {e:?}"));
    m
}

/// The first reading of a line by the English reader, as the town's listener takes it.
fn read(line: &str) -> Message {
    let analysis = Engine.analyze(line, &LanguageContext::everything());
    let reading = analysis.readings.first().unwrap_or_else(|| panic!("{line}: no reading: {analysis:?}"));
    reading_to_mcl(reading).0
}

/// The meanings of every move of every turn of the graph reading of a line.
fn graph(line: &str) -> Vec<Message> {
    let (read, _) = crate::english::turns::read_turn(line, &LanguageContext::everything());
    read.turns.iter().flat_map(|t| t.moves.iter().map(|m| m.meaning.clone())).collect()
}

/// What a node is, in a few plain words: a name, a thing with its amount, coins.
fn fill(m: &Message, id: NodeId) -> String {
    match &m.nodes[id.0 as usize] {
        Node::En(Ent::Speaker) => "speaker".to_string(),
        Node::En(Ent::Addressee) => "addressee".to_string(),
        Node::En(Ent::Unknown) => "unknown".to_string(),
        Node::En(Ent::Asked) => "asked".to_string(),
        Node::En(Ent::Name(k)) => format!("name {}", m.names.get(*k as usize).cloned().unwrap_or_default()),
        Node::En(Ent::Desc { concept, count, given, .. }) => {
            let count = count.map(|c| format!(" x{c}")).unwrap_or_default();
            format!("{}{count}{}", legend::entry(*concept).name, if *given { " given" } else { "" })
        }
        Node::En(Ent::Kind(c)) => format!("kind {}", legend::entry(*c).name),
        Node::Nu { n, coins } => format!("{n}{}", if *coins { "c" } else { "" }),
        other => format!("{other:?}"),
    }
}

/// What fills a role of the root event.
fn role(m: &Message, r: Role) -> Option<String> {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    roles.iter().find(|(x, _)| *x == r).map(|(_, id)| fill(m, *id))
}

fn event(m: &Message) -> String {
    match m.nodes.first() {
        Some(Node::Ev { concept, .. }) => legend::entry(*concept).name.to_string(),
        other => format!("{other:?}"),
    }
}

fn negative(m: &Message) -> bool {
    matches!(m.nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.negative)
}

/// The roles of the root event that are present, from the list given.
fn present(m: &Message, of: &[Role]) -> Vec<Role> {
    of.iter().copied().filter(|r| role(m, *r).is_some()).collect()
}

const COMPLEMENTS: [Role; 4] = [Role::Source, Role::Amount, Role::Beneficiary, Role::Recipient];

/// One pair of the line side: a line, the event it means, and the complements it has (none of the others).
fn line_pair(line: &str, event_name: &str, wants: &[(Role, &str)]) {
    let m = read(line);
    assert_eq!(event(&m), event_name, "{line}: {}", m.spell());
    for (r, v) in wants {
        let got = role(&m, *r);
        assert_eq!(got.as_deref(), Some(*v), "{line}: {r:?} in {}", m.spell());
    }
    let extra: Vec<Role> = present(&m, &COMPLEMENTS).into_iter().filter(|r| !wants.iter().any(|(w, _)| w == r)).collect();
    assert!(extra.is_empty(), "{line}: prohibited readings {extra:?} in {}", m.spell());
}

// ------------------------------------------------------------------------------------- Exchange

#[test]
fn exchange_the_line_that_changes_one_slot_changes_one_role() {
    // "for" with money is the amount; "for" with a person is the beneficiary; "from" is the source
    line_pair("I buy bread for two coins.", "Buy", &[(Role::Theme, "Bread"), (Role::Amount, "2c")]);
    line_pair("I buy bread for John.", "Buy", &[(Role::Theme, "Bread"), (Role::Beneficiary, "name John")]);
    line_pair("I buy bread from John.", "Buy", &[(Role::Theme, "Bread"), (Role::Source, "name John")]);
    // the seller's view: "to" is the recipient; "for" with a person is still the beneficiary, never the recipient
    line_pair("I sell bread to John.", "Sell", &[(Role::Theme, "Bread"), (Role::Recipient, "name John")]);
    line_pair("I sell bread for two coins.", "Sell", &[(Role::Theme, "Bread"), (Role::Amount, "2c")]);
    line_pair("I sell bread for John.", "Sell", &[(Role::Theme, "Bread"), (Role::Beneficiary, "name John")]);
}

/// A statement of the exchange as a graph, the line the composer says, and the roles the line must read back with.
fn exchange_round(body: &str, must: &[(Role, &str)], phrase: &[&str], never: &[&str]) {
    let m = statement(body);
    let line = said(&m).unwrap_or_else(|g| panic!("{body}: {g:?}"));
    for p in phrase {
        assert!(line.contains(p), "{line}: the line leaves out `{p}`");
    }
    for n in never {
        assert!(!line.contains(n), "{line}: the line has the prohibited `{n}`");
    }
    let back = read(&line);
    assert_eq!(event(&back), event(&m), "{line}");
    for (r, v) in must {
        assert_eq!(role(&back, *r).as_deref(), Some(*v), "{line}: {r:?} in {}", back.spell());
    }
    let extra: Vec<Role> = present(&back, &COMPLEMENTS).into_iter().filter(|r| !must.iter().any(|(w, _)| w == r)).collect();
    assert!(extra.is_empty(), "{line}: read back with {extra:?} in {}", back.spell());
}

#[test]
fn exchange_the_graph_is_said_with_the_slot_of_its_role_and_reads_back_alike() {
    exchange_round(
        "n0 Ev Buy agent:n1 theme:n2 amount:n3 t:now | n1 En speaker | n2 En D Bread | n3 Nu 2c",
        &[(Role::Amount, "2c")],
        &["buy", "for two coins"],
        &[],
    );
    exchange_round(
        "n0 Ev Buy agent:n1 theme:n2 beneficiary:n3 t:now | n1 En speaker | n2 En D Bread | n3 En name:0 | names John",
        &[(Role::Beneficiary, "name John")],
        &["buy", "for John"],
        &["coins"],
    );
    exchange_round(
        "n0 Ev Buy agent:n1 theme:n2 source:n3 t:now | n1 En speaker | n2 En D Bread | n3 En D Baker given",
        &[(Role::Source, "Baker given")],
        &["from the baker"],
        &["for the baker"],
    );
    exchange_round(
        "n0 Ev Sell agent:n1 theme:n2 recipient:n3 t:now | n1 En speaker | n2 En D Bread | n3 En name:0 | names John",
        &[(Role::Recipient, "name John")],
        &["sell", "John"],
        &["for John"],
    );
    exchange_round(
        "n0 Ev Sell agent:n1 theme:n2 amount:n3 t:now | n1 En speaker | n2 En D Bread | n3 Nu 1c",
        &[(Role::Amount, "1c")],
        &["sell", "for one coin"],
        &[],
    );
}

#[test]
fn exchange_a_clause_never_drops_a_role_it_was_given() {
    // the three complements of the purchase at once: said whole, or not said at all
    let m = statement(
        "n0 Ev Buy agent:n1 theme:n2 source:n3 amount:n4 beneficiary:n5 t:now | n1 En speaker | n2 En D Bread | n3 En D Baker given | n4 Nu 2c | n5 En name:0 | names John",
    );
    match said(&m) {
        Err(_) => {}
        Ok(line) => {
            let back = read(&line);
            for r in [Role::Source, Role::Amount, Role::Beneficiary] {
                assert!(role(&back, r).is_some(), "{line}: dropped {r:?}: {}", back.spell());
            }
        }
    }
}

// ------------------------------------------------------------------------------------- Transfer

#[test]
fn transfer_the_dative_alternation_keeps_the_recipient_and_the_theme() {
    line_pair("I lend bread to John.", "Lend", &[(Role::Theme, "Bread"), (Role::Recipient, "name John")]);
    line_pair("I borrow bread from John.", "Borrow", &[(Role::Theme, "Bread"), (Role::Source, "name John")]);
    for body in [
        "n0 Ev Give agent:n1 theme:n2 recipient:n3 t:now | n1 En speaker | n2 En D Bread | n3 En name:0 | names John",
        "n0 Ev Lend agent:n1 theme:n2 recipient:n3 t:now | n1 En speaker | n2 En D Bread | n3 En name:0 | names John",
    ] {
        let m = statement(body);
        let line = said(&m).unwrap_or_else(|g| panic!("{body}: {g:?}"));
        let back = read(&line);
        assert_eq!(role(&back, Role::Recipient).as_deref(), Some("name John"), "{line}: {}", back.spell());
        assert_eq!(role(&back, Role::Theme).as_deref(), Some("Bread"), "{line}: {}", back.spell());
        assert!(!line.contains("for John"), "{line}");
    }
}

// ------------------------------------------------------------------------------------- Movement

#[test]
fn movement_the_goal_is_said_with_to_and_read_back_as_the_goal() {
    let back = read("I went to the farm yesterday.");
    assert_eq!(event(&back), "Go");
    assert_eq!(role(&back, Role::Goal).as_deref(), Some("Farm given"));
    assert_eq!(role(&back, Role::Source), None);
    let m = statement("n0 Ev Go agent:n1 goal:n2 t:now | n1 En speaker | n2 En D Farm given");
    let line = said(&m).unwrap_or_else(|g| panic!("{g:?}"));
    assert!(line.contains("to the farm"), "{line}");
    assert_eq!(role(&read(&line), Role::Goal).as_deref(), Some("Farm given"), "{line}");
}

#[test]
fn movement_the_source_is_read_from_the_preposition_and_not_as_the_goal() {
    let back = read("I come from the farm.");
    assert_eq!(event(&back), "Come");
    assert_eq!(role(&back, Role::Source).as_deref(), Some("Farm given"), "{}", back.spell());
    // "Come" needs a goal (the legend), so the message holds one; the prohibited reading is the farm as that goal
    assert_ne!(role(&back, Role::Goal).as_deref(), Some("Farm given"), "{}", back.spell());
    let back = read("I go from the farm to the inn.");
    assert_eq!(role(&back, Role::Source).as_deref(), Some("Farm given"), "{}", back.spell());
    assert_eq!(role(&back, Role::Goal).as_deref(), Some("Inn given"), "{}", back.spell());
}

// ------------------------------------------------------------------------------------- Handling

#[test]
fn handling_the_holder_is_the_source() {
    line_pair("I take bread from John.", "Take", &[(Role::Theme, "Bread"), (Role::Source, "name John")]);
    let m = statement("n0 Ev Take agent:n1 theme:n2 source:n3 t:now | n1 En speaker | n2 En D Bread | n3 En name:0 | names John");
    let line = said(&m).unwrap_or_else(|g| panic!("{g:?}"));
    assert!(line.contains("from John"), "{line}");
    assert_eq!(role(&read(&line), Role::Source).as_deref(), Some("name John"), "{line}");
}

// ------------------------------------------------------------------------------------- Production

#[test]
fn production_the_product_is_the_theme_and_nothing_is_added_to_it() {
    line_pair("I make bread.", "Make", &[(Role::Theme, "Bread")]);
    let m = statement("n0 Ev Make agent:n1 theme:n2 t:now | n1 En speaker | n2 En D Bread");
    let line = said(&m).unwrap_or_else(|g| panic!("{g:?}"));
    let back = read(&line);
    assert_eq!((event(&back), role(&back, Role::Theme)), ("Make".to_string(), Some("Bread".to_string())), "{line}");
}

#[test]
fn production_the_material_after_from_is_the_source() {
    line_pair("I make a bowl from clay.", "Make", &[(Role::Theme, "Bowl"), (Role::Source, "Clay")]);
}

// ------------------------------------------------------------------------------------- the question of a question

#[test]
fn can_you_tell_me_where_is_the_polite_direct_question_and_the_polite_graph_is_said_with_could() {
    let m = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 place:n2 | n1 En D Inn given | n2 En asked")
        .unwrap_or_else(|e| panic!("{e:?}"));
    for line in ["Can you tell me where the inn is?", "Could you tell me where the inn is?"] {
        // the reader and the message are compared with what the line implies written out
        assert_eq!(crate::mcl::implied::fill(read(line)).spell(), crate::mcl::implied::fill(m.clone()).spell(), "{line}");
    }
    assert_eq!(said_polite(&m).as_deref(), Ok("Could you tell me where the inn is?"));
    // the direct question is the same graph said in the plain register, and it does not ask softly
    let plain = said(&m).unwrap_or_else(|g| panic!("{g:?}"));
    assert!(plain.ends_with('?') && !plain.starts_with("Could you tell"), "{plain}");
    // prohibited reading: the place is asked, it is not the place of an event that has the inn as its agent
    assert_eq!(role(&read("Can you tell me where the inn is?"), Role::Place).as_deref(), Some("asked"));
}

// ------------------------------------------------------------------------------------- the told shortage

#[test]
fn a_told_shortage_is_a_located_negative_have_with_no_holder() {
    // `there-is` is the construction in `chart-1.ron`; `meaning.rs` reads its "no" as the negation of a stock
    for (line, place) in [("There is no bread at the inn.", Some("Inn given")), ("There is no bread in the inn.", Some("Inn given")), ("There is no bread.", None)] {
        let found = graph(line);
        assert_eq!(found.len(), 1, "{line}: {found:?}");
        let m = &found[0];
        m.validate().unwrap_or_else(|e| panic!("{line}: {e:?}"));
        assert_eq!(event(m), "Have", "{line}: {}", m.spell());
        assert!(negative(m), "{line}: {}", m.spell());
        assert_eq!(role(m, Role::Agent).as_deref(), Some("unknown"), "{line}: no holder is told: {}", m.spell());
        assert!(role(m, Role::Theme).is_some_and(|t| t.starts_with("Bread")), "{line}: {}", m.spell());
        assert_eq!(role(m, Role::Place).as_deref(), place, "{line}: {}", m.spell());
    }
}

#[test]
fn a_told_presence_is_not_a_shortage() {
    // only "no" lacks: the positive line keeps the meaning it had, and is never a negative Have
    for line in ["There is bread at the inn.", "There is some bread at the inn."] {
        for m in graph(line) {
            assert!(!(event(&m) == "Have" && negative(&m)), "{line}: {}", m.spell());
        }
    }
}

// ------------------------------------------------------------------------------------- held-out lemmas and wrong kinds

/// A lemma that `families.ron` gives a sense of and that no pair above uses reads as the event of its view with the roles
/// the view carries: the data does it, no handler names the verb. The reading side is checked here from the line, apart
/// from the generated side (`exchange_the_graph_is_said_with_the_slot_of_its_role_and_reads_back_alike`), so a mapping
/// that is wrong the same way in both directions is not proved by a round trip.
#[test]
fn a_held_out_lemma_of_a_family_reads_as_the_event_of_its_view_with_the_roles_of_the_view() {
    line_pair("I purchase bread for two coins.", "Buy", &[(Role::Theme, "Bread"), (Role::Amount, "2c")]);
    line_pair("I purchase bread from John.", "Buy", &[(Role::Theme, "Bread"), (Role::Source, "name John")]);
    line_pair("I bake bread.", "Make", &[(Role::Theme, "Bread")]);
}

/// A phrase of a kind the view does not take after a preposition is no role of it: whatever reading the line has, it
/// does not put the inn in the seller's or the beneficiary's place (no reading at all is also an answer).
#[test]
fn a_phrase_of_the_wrong_kind_fills_no_role_the_view_takes_only_of_another_kind() {
    let mut read_at_least_once = false;
    for (line, wrong) in [("I buy bread from the inn.", Role::Source), ("I buy bread for the inn.", Role::Beneficiary), ("I sell bread to the inn.", Role::Recipient)] {
        for reading in Engine.analyze(line, &LanguageContext::everything()).readings {
            read_at_least_once = true;
            let m = reading_to_mcl(&reading).0;
            assert_ne!(role(&m, wrong).as_deref(), Some("Inn given"), "{line}: the inn fills {wrong:?} in {}", m.spell());
        }
    }
    assert!(read_at_least_once, "no line was read at all: the check never looked at a reading");
}
