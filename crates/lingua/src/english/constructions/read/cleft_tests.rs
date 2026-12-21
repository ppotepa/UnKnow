//! Tests of the focus a cleft puts forward (R3). Written by reading the source; not compiled or run.

use super::*;
use crate::english::turns;
use crate::plan::turn::Scope;

fn cx() -> LanguageContext {
    LanguageContext::everything()
}

#[test]
fn a_cleft_gives_the_words_it_put_first_and_the_plain_clause() {
    let found = detect("It was the baker who sold bread.", &cx()).expect("a cleft");
    assert_eq!(found.focus, ["the", "baker"]);
    assert_eq!(found.text, "the baker sold bread.");
    let what = detect("What I need is a warm bed.", &cx()).expect("a cleft of what");
    assert_eq!(what.focus, ["a", "warm", "bed"]);
    assert!(detect("The baker sold bread.", &cx()).is_none());
}

#[test]
fn the_focus_of_a_cleft_lies_on_the_node_of_the_agent_it_put_forward() {
    let read = turns::read_turn("It was the baker who sold bread.", &cx()).0;
    let turn = read.turns.first().expect("the cleft is read as its plain clause");
    let mv = &turn.moves[0];
    assert_eq!(mv.scope, Scope::Direct);
    let focus = mv.marks.focus.expect("the focus is kept beside the meaning");
    assert_eq!(focus.kind, FocusKind::Cleft);
    let Some(crate::mcl::Node::Ev { roles, .. }) = mv.meaning.nodes.get(0) else { panic!("no event: {}", mv.meaning.spell()) };
    assert_eq!(roles.iter().find(|(r, _)| *r == Role::Agent).map(|(_, n)| *n), Some(focus.node));
    assert_eq!(mv.marks.focus_lost, None);
    assert_eq!(turn.validate(), Ok(()));
}

#[test]
fn a_focus_that_cannot_be_put_on_a_node_is_an_explicit_loss() {
    let found = detect("It was the baker who sold bread.", &cx()).expect("a cleft");
    // a message with no event has no node for the focus to lie on
    let greeting = Message::parse("mcl1 Greet sp:speaker ad:addressee c:Sure s:None | n0 En unknown").unwrap();
    let marks = place(&found, &cx(), &greeting);
    assert_eq!(marks.focus, None);
    assert_eq!(marks.focus_lost, Some(FocusKind::Cleft));
}

#[test]
fn a_plain_clause_has_no_focus_and_no_loss() {
    let read = turns::read_turn("The baker sold bread.", &cx()).0;
    for turn in &read.turns {
        for mv in &turn.moves {
            assert_eq!(mv.marks.focus, None);
            assert_eq!(mv.marks.focus_lost, None);
        }
    }
}
