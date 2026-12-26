use know::context::Context;
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::mcl::Message;
use lingua::say::{Np, Say};

use super::{bare_unknown, of_work, open_for_more, open_role, reason_of, returned};
use crate::reply::Turn;

fn told(nodes: &str) -> Message {
    Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {nodes}")).unwrap_or_else(|e| panic!("{nodes}: {e:?}"))
}

#[test]
fn the_open_part_of_a_told_event_is_asked_once() {
    let m = told("n0 Ev Steal agent:n1 theme:n2 source:n3 t:past | n1 En unknown | n2 En D Purse of:n4 | n3 En unknown | n4 En speaker");
    let mut ctx = Context::new(1);
    assert!(open_role(&m, &mut ctx).is_some());
    assert!(open_role(&m, &mut ctx).is_none());
}

#[test]
fn at_most_one_own_move_a_turn() {
    let asks = Say::new(Act::AskWh(lingua::acts::Wh::What), Concept::Name).owner(Np::Addressee).thing(Np::Asked).plan();
    assert!(!open_for_more(&Turn::one(asks, None, 0)), "a turn that asks already asks no more");
    let tells = Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Bare(Concept::Bread)).plan();
    assert!(open_for_more(&Turn::one(tells, None, 0)));
}

#[test]
fn no_own_need_on_an_unrelated_line() {
    assert!(!of_work(&told("n0 Ev Be theme:n1 place:n2 t:now | n1 En D Forge given | n2 En asked")));
    assert!(!of_work(&told("n0 Ev Like agent:n1 theme:n2 t:now | n1 En speaker | n2 En D Fish")));
    assert!(of_work(&told("n0 Ev Need agent:n1 theme:n2 t:now | n1 En speaker | n2 En D Work")));
}

fn asked(nodes: &str) -> Message {
    Message::parse(&format!("mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | {nodes}")).unwrap_or_else(|e| panic!("{nodes}: {e:?}"))
}

#[test]
fn a_question_of_how_one_is_is_returned_once_and_no_question_of_wares() {
    let mut ctx = Context::new(1);
    let sad = asked("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En addressee | n2 En D Sad");
    assert_eq!(returned(&sad, &mut ctx), Some(sad.clone()));
    assert!(returned(&sad, &mut ctx).is_none(), "the same question once in a talk");
    assert!(returned(&asked("n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Bread x1"), &mut ctx).is_none());
}

#[test]
fn a_reason_is_asked_of_a_bad_state_or_feeling_the_visitor_told_of() {
    let mut ctx = Context::new(1);
    let q = reason_of(&told("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Sad"), &mut ctx).expect("asked why");
    assert_eq!(q.act, lingua::mcl::Act::AskWh);
    assert!(q.nodes.contains(&lingua::mcl::Node::En(lingua::mcl::Ent::Addressee)), "of the visitor");
    for other in ["n1 En P7 | n2 En D Sad", "n1 En speaker | n2 En D Happy"] {
        let m = told(&format!("n0 Ev Be theme:n1 quality:n2 t:now a:state | {other}"));
        assert!(reason_of(&m, &mut Context::new(1)).is_none(), "{other}");
    }
}

#[test]
fn no_question_follows_a_bare_not_known() {
    let unknown = Say::bare(Act::Assert).certainty(lingua::marks::Certainty::DontKnow).plan();
    assert!(bare_unknown(&Turn::one(unknown, None, 0)));
    let tells = Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Bare(Concept::Bread)).plan();
    assert!(!bare_unknown(&Turn::one(tells, None, 0)));
}
