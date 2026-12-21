//! The open question remembers that it asks for a name (RAPORT A2). Written by reading the source; not compiled or run.

use super::*;
use lingua::marks::Register;

const ME: PersonId = PersonId(3);
const VISITOR: PersonId = PersonId(40);

fn name_question(at: GameTime) -> Open {
    let plan = crate::reply::naming::ask_name(Register::Plain);
    Open::of(&crate::test_tongue::tongue().said(&plan).0, at, ME, VISITOR).expect("a question for one role").naming(&plan)
}

fn common_noun() -> Message {
    Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 En D Name").expect("a fragment")
}

fn tom() -> Message {
    let mut m = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 En D Name").expect("a fragment");
    m.nodes[0] = Node::En(Ent::Name(0));
    m.names.push("Tom".to_string());
    m
}

#[test]
fn the_question_what_is_your_name_is_kept_as_a_question_for_a_name() {
    assert!(name_question(GameTime(1)).names);
}

#[test]
fn a_common_noun_does_not_fill_a_name_question_and_is_refused_as_one() {
    // before: "Name." (a thing) filled the question, and "Tom." (a person) did not
    let mut opens = vec![name_question(GameTime(1))];
    assert!(bind(&mut opens, &common_noun(), GameTime(2), ME, VISITOR).is_none());
    assert_eq!(opens.len(), 1, "the question stays open");
    assert!(refused_as_name(&opens, &common_noun(), GameTime(2), ME, VISITOR));
}

#[test]
fn a_name_fills_a_name_question() {
    let mut opens = vec![name_question(GameTime(1))];
    assert!(!refused_as_name(&opens, &tom(), GameTime(2), ME, VISITOR));
    let full = bind(&mut opens, &tom(), GameTime(2), ME, VISITOR).expect("the name fills the question");
    assert!(full.names.iter().any(|n| n == "Tom"));
    assert!(opens.is_empty(), "the question is taken off");
}

#[test]
fn a_question_that_is_not_for_a_name_takes_a_noun_as_before() {
    let m = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 t:past | n1 En asked | n2 En D Bread given | n3 En addressee").expect("a question");
    let open = Open::of(&m, GameTime(1), ME, VISITOR).expect("one asked agent");
    assert!(!open.names);
    assert!(!refused_as_name(&[open], &common_noun(), GameTime(2), ME, VISITOR));
}

#[test]
fn a_completed_line_drops_the_name_question() {
    let mut opens = vec![name_question(GameTime(1))];
    drop_names(&mut opens, ME, VISITOR);
    assert!(opens.is_empty());
}
