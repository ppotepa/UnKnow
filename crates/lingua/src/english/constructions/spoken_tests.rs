//! Tests of speaking from the rows of the grammar (R3). Written by reading the source; not compiled or run.
//!
//! The grammar is `languages/en/constructions/questions-*.ron` with `direction both` added under one row, loaded for this thread; the
//! messages are written by hand as MCL text, not taken from the parser.

use super::*;
use crate::english::compose::Style;
use crate::english::constructions::{nobody, say, CONSTRUCTIONS};
use crate::english::{graph, realize, LanguageContext};
use crate::mcl::{select, Message};

const QUESTIONS: &str = include_str!(concat!(env!("OUT_DIR"), "/en/questions.txt"));
const ON: Style = Style { contract: true };

/// The question grammar as it only reads: the rows that say a direction in the package lose that line, so that these tests
/// choose the speaking rows themselves.
fn reading_only() -> String {
    QUESTIONS.lines().filter(|l| !l.trim().starts_with("direction ")).map(|l| format!("{l}\n")).collect()
}

/// The question grammar with `direction both` under the named construction.
fn grammar_saying(name: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in reading_only().lines() {
        out.push_str(line);
        out.push('\n');
        let t = line.trim();
        if line.starts_with("construction ") {
            inside = t == format!("construction {name}");
        } else if inside && t.starts_with("seq") {
            out.push_str("  direction both\n");
        }
    }
    out
}

fn who() -> Who<'static> {
    Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &|_| None, name: &nobody }
}

fn going(tense: &str, who: &str) -> Message {
    Message::parse(&format!(
        "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Go agent:n1 goal:n2 t:{tense} a:ong | n1 En {who} | n2 En asked"
    ))
    .unwrap()
}

fn text_of(m: &Message) -> Option<String> {
    match construct(m, &who(), ON, Register::Plain)?.as_slice() {
        [Piece::Text(t)] => Some(t.clone()),
        _ => None,
    }
}

fn read_back(text: &str) -> Message {
    let view = graph::view(text, &LanguageContext::everything());
    Message::parse(&view.message.unwrap_or_else(|| panic!("{text}: the grammar reads no message"))).unwrap()
}

fn event_of(m: &Message) -> (crate::mcl::Concept, Vec<(crate::mcl::Role, crate::mcl::Node)>) {
    let (ev, _) = select::root_event(m).unwrap();
    let Node::Ev { concept, roles, .. } = &m.nodes[usize::from(ev.0)] else { panic!("no event") };
    (*concept, roles.iter().map(|(r, id)| (*r, m.nodes[usize::from(id.0)].clone())).collect())
}

#[test]
fn a_message_is_spoken_from_a_row_and_read_back_to_the_same_act_event_and_roles() {
    graph::load(&grammar_saying("q-go-where")).unwrap();
    let meant = going("now", "addressee");
    let text = text_of(&meant).expect("the row speaks the message");
    assert_eq!(text, "Where are you going?");
    let back = read_back(&text);
    assert_eq!(back.act, meant.act);
    assert_eq!(event_of(&back), event_of(&meant), "{text}");
}

#[test]
fn the_row_says_the_tense_and_the_person_of_the_message() {
    graph::load(&grammar_saying("q-go-where")).unwrap();
    assert_eq!(text_of(&going("past", "addressee")).as_deref(), Some("Where were you going?"));
    assert_eq!(text_of(&going("now", "speaker")).as_deref(), Some("Where am I going?"));
    let back = read_back("Where were you going?");
    let Node::Ev { attrs, .. } = &back.nodes[0] else { panic!("no event") };
    assert_eq!(attrs.tense.map(|t| t.0), Some(crate::mcl::Tense::Past));
}

#[test]
fn a_row_that_only_reads_does_not_speak_and_leaves_the_table_whole() {
    graph::load(&reading_only()).unwrap();
    assert!(spoken_rows().is_empty());
    assert!(text_of(&going("now", "addressee")).is_none());
    assert_eq!(without_row().len(), CONSTRUCTIONS.len());
    graph::load(&grammar_saying("q-go-where")).unwrap();
    assert_eq!(spoken_rows(), ["q-go-where"]);
    assert!(without_row().iter().all(|c| c.act != Act::AskWh), "the row covers the wh-question act");
}

#[test]
fn a_message_the_recipe_does_not_mean_is_left_to_the_table() {
    graph::load(&grammar_saying("q-go-where")).unwrap();
    // another act, another event, a role the row does not bind, a place asked where the row fixes a goal
    let ask_if = Message::parse("mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Go agent:n1 goal:n2 t:now a:ong | n1 En addressee | n2 En asked").unwrap();
    let come = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Come agent:n1 goal:n2 t:now a:ong | n1 En addressee | n2 En asked").unwrap();
    let with_place = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Go agent:n1 goal:n2 place:n3 t:now a:ong | n1 En addressee | n2 En asked | n3 En D Inn").unwrap();
    let no_aspect = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Go agent:n1 goal:n2 t:now | n1 En addressee | n2 En asked").unwrap();
    for other in [ask_if, come, with_place, no_aspect] {
        assert!(text_of(&other).is_none(), "{}", other.spell());
    }
}

#[test]
fn the_switch_puts_the_row_before_the_table() {
    graph::load(&grammar_saying("q-go-where")).unwrap();
    let meant = going("now", "addressee");
    assert!(realize::from_grammar(), "on by default");
    realize::set_from_grammar(true);
    let said = say(&meant, &who(), ON);
    realize::set_from_grammar(false);
    assert_eq!(said.as_deref(), Ok("Where are you going?"));
    // a message with no row still goes the table's way with the switch on
    realize::set_from_grammar(true);
    let hello = Message::parse("mcl1 Greet sp:speaker ad:addressee c:Sure s:None | n0 En unknown").unwrap();
    let plain = say(&hello, &who(), ON);
    realize::set_from_grammar(false);
    assert_eq!(plain, say(&hello, &who(), ON));
    realize::set_from_grammar(true);
}
