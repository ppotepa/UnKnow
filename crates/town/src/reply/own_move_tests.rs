use know::context::Context;
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::mcl::Message;
use lingua::say::{Np, Say};

use super::{about_the_resident, moves, not_known, subject, of_work, open_for_more, open_role, own_event, reason_of, threshold, Move};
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
fn a_question_about_the_residents_self_is_turned_and_no_question_of_wares() {
    assert!(about_the_resident(&asked("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En addressee | n2 En D Sad")));
    assert!(about_the_resident(&asked("n0 Ev Like agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Fish")));
    assert!(!about_the_resident(&asked("n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Bread x1")));
    assert!(!about_the_resident(&asked("n0 Ev Like agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En speaker")));
}

#[test]
fn the_talk_picks_the_move() {
    use Move::{Need, Offer, Open, Related, Tie, Turned};
    let first = |m: Message, lack: bool| moves(&m, lack).first().copied();
    let table = [
        (told("n0 Ev Lose agent:n1 theme:n2 t:past | n1 En speaker | n2 En D Purse of:n1"), false, Some(Open)),
        (told("n0 Ev Go agent:n1 goal:n2 t:now | n1 En speaker | n2 En D Shrine given"), false, Some(Open)),
        (told("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Sad"), false, Some(Open)),
        (told("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En speaker | n2 En D Happy"), false, Some(Tie)),
        (asked("n0 Ev Like agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Fish"), false, Some(Turned)),
        (asked("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En addressee | n2 En D Sad"), false, Some(Turned)),
        (asked("n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Bread x1"), true, Some(Offer)),
        (asked("n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Bread x1"), false, Some(Related)),
        (asked("n0 Ev Be theme:n1 place:n2 t:now | n1 En D Forge given | n2 En asked"), false, Some(Related)),
        (asked("n0 Ev Be theme:n1 quality:n2 t:now | n1 En name:0 | n2 En D Kind | names Mara"), false, Some(Related)),
        (told("n0 Ev Need agent:n1 theme:n2 t:now | n1 En speaker | n2 En D Work"), false, Some(Related)),
        (asked("n0 Ev Be theme:n1 quality:n2 t:now | n1 En D Road given | n2 En D Safe"), false, Some(Related)),
    ];
    for (at, (m, lack, want)) in table.into_iter().enumerate() {
        assert_eq!(first(m, lack), want, "row {at}");
    }
    assert!(moves(&told("n0 Ev Need agent:n1 theme:n2 t:now | n1 En speaker | n2 En D Work"), false).contains(&Need));
}

#[test]
fn the_sociable_and_the_curious_move_more() {
    assert!(threshold(100, 100, 40) < threshold(50, 50, 0));
    assert!(threshold(50, 50, 0) <= Move::Need.worth(), "a middling person makes every move");
    assert!(threshold(0, 0, -20) > Move::Turned.worth(), "a shy one asks only of what was told");
}

#[test]
fn what_the_visitor_did_is_asked_where_and_what_they_are_about_why() {
    use lingua::mcl::Role;
    let asks = |line: &str| own_event(&told(line), &mut Context::new(1)).map(|q| match q.nodes.first() {
        Some(lingua::mcl::Node::Ev { roles, .. }) => roles.iter().any(|(r, _)| *r == Role::Cause),
        _ => false,
    });
    assert_eq!(asks("n0 Ev Lose agent:n1 theme:n2 t:past | n1 En speaker | n2 En D Purse of:n1"), Some(false));
    assert_eq!(asks("n0 Ev Go agent:n1 goal:n2 t:now | n1 En speaker | n2 En D Shrine given"), Some(true));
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
fn no_move_follows_an_answer_that_is_not_known() {
    let unknown = Say::bare(Act::Assert).certainty(lingua::marks::Certainty::DontKnow).plan();
    assert!(not_known(&Turn::one(unknown.clone(), None, 0)));
    let tells = Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Bare(Concept::Bread)).plan();
    assert!(not_known(&Turn::of(vec![tells.clone(), unknown], 0, None, 0)), "also as a second part");
    assert!(!not_known(&Turn::one(tells, None, 0)));
}

#[test]
fn work_after_a_relative_clause_and_the_days_deed_are_the_residents_self_and_certainty_is_not() {
    let wh = |nodes: &str| Message::parse(&format!("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | {nodes}")).unwrap_or_else(|e| panic!("{nodes}: {e:?}"));
    assert!(about_the_resident(&wh("n0 Op Rel n1 n4 | n1 Ev Be theme:n2 quality:n3 t:now a:state | n2 En D Work | n3 En asked | n4 Ev Do agent:n5 theme:n2 place:n6 t:now | n5 En addressee | n6 En unknown")));
    assert!(about_the_resident(&wh("n0 Ev Do agent:n1 theme:n2 time:n3 t:past | n1 En addressee | n2 En asked | n3 En D Morning x1 given")));
    assert!(!about_the_resident(&asked("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En addressee | n2 En D Sure")));
    assert!(subject(&asked("n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En addressee | n2 En D Sad")).is_none());
}

