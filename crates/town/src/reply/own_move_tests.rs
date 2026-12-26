use know::context::Context;
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::mcl::Message;
use lingua::say::{Np, Say};

use super::{ask_unasked, of_work, open_for_more, open_role};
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

#[test]
fn a_question_of_its_own_is_each_kind_once_and_stops_at_one_let_pass() {
    let mut ctx = Context::new(1);
    let first = ask_unasked(&mut ctx, &[]).expect("the trade is asked first");
    assert_eq!(first.act, lingua::mcl::Act::AskWh);
    // the trade was let pass: nothing more about the visitor, then the need and the news, once each
    let need = ask_unasked(&mut ctx, &[]).expect("what is needed");
    let news = ask_unasked(&mut ctx, &[]).expect("whether there is news");
    assert_ne!(need, news);
    assert_eq!(news.act, lingua::mcl::Act::AskIf);
    assert!(ask_unasked(&mut ctx, &[]).is_none());
}
