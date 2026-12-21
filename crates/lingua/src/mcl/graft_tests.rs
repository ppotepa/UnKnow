//! Invariants of the one graph join: the canonical form does not depend on how often it is made, shared things stay
//! shared, and a join that would overflow a bound is refused whole.

use super::{graft, one_speaker, rebase, Graft, Header, Refused};
use crate::mcl::{Ent, Message, Node, NodeId, Op, MAX_NAMES};

fn m(nodes: &str) -> Message {
    Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {nodes}")).expect("the text reads")
}

const WANT_BREAD: &str = "n0 Ev Have agent:n1 theme:n2 | n1 En speaker | n2 En D Bread";
const WANT_SALT: &str = "n0 Ev Buy agent:n1 theme:n2 | n1 En speaker | n2 En D Bread";

fn join(parts: &[&Message], intern: bool, share: bool) -> Result<Message, Refused> {
    graft(&Graft { op: Op::And, holder: None, holder_names: Vec::new(), parts, header: Header::Shared, intern, one_speaker: share })
}

#[test]
fn joining_twice_gives_the_same_canonical_form() {
    let (a, b) = (m(WANT_BREAD), m(WANT_SALT));
    let once = join(&[&a, &b], true, true).expect("two wants join");
    let again = join(&[&a, &b], true, true).expect("the same join");
    assert_eq!(once.spell(), again.spell());
    assert_eq!(once.canonical().spell(), once.spell(), "the result is already canonical");
    assert_eq!(one_speaker(once.clone()).spell(), once.spell(), "sharing the speaker is idempotent");
}

#[test]
fn the_speaker_stays_one_node_when_both_parts_name_it() {
    let (a, b) = (m(WANT_BREAD), m(WANT_SALT));
    let joined = join(&[&a, &b], true, true).expect("join");
    let speakers = joined.nodes.iter().filter(|n| matches!(n, Node::En(Ent::Speaker))).count();
    assert_eq!(speakers, 1, "{}", joined.spell());
    let apart = join(&[&a, &b], true, false).expect("join without sharing");
    assert_eq!(apart.nodes.iter().filter(|n| matches!(n, Node::En(Ent::Speaker))).count(), 2);
}

#[test]
fn a_name_held_twice_is_one_name_when_interned_and_two_when_appended() {
    let a = m("n0 Ev Have agent:n1 theme:n2 | n1 En speaker | n2 En name:0 | names Anna");
    let b = a.clone();
    assert_eq!(join(&[&a, &b], true, true).expect("interned").names, vec!["Anna".to_string()]);
    assert_eq!(join(&[&a, &b], false, true).expect("appended").names.len(), 2);
}

#[test]
fn a_join_over_the_node_limit_is_refused_and_leaves_the_parts_as_they_were() {
    let big = Message { nodes: vec![Node::En(Ent::Unknown); 20], ..m(WANT_BREAD) };
    let (before_a, before_b) = (big.clone(), big.clone());
    assert_eq!(join(&[&big, &big], true, true), Err(Refused::Nodes));
    assert_eq!(big.nodes, before_a.nodes);
    assert_eq!(big.nodes, before_b.nodes);
}

#[test]
fn a_join_over_the_name_limit_is_refused() {
    let given = ["Anna", "Bora", "Cato", "Dara", "Eino"];
    assert_eq!(given.len(), MAX_NAMES + 1);
    let parts: Vec<Message> = given.iter().map(|n| m(&format!("n0 Ev Have agent:n1 theme:n2 | n1 En speaker | n2 En name:0 | names {n}"))).collect();
    let refs: Vec<&Message> = parts.iter().collect();
    assert_eq!(join(&refs, true, true), Err(Refused::Names));
}

#[test]
fn parts_with_another_header_are_refused_under_a_shared_header() {
    let (a, mut b) = (m(WANT_BREAD), m(WANT_SALT));
    b.act = crate::mcl::Act::Promise;
    assert_eq!(join(&[&a, &b], true, true), Err(Refused::Header));
}

#[test]
fn nothing_to_join_is_refused() {
    assert_eq!(join(&[], true, true), Err(Refused::NoParts));
}

#[test]
fn rebase_moves_ids_and_keeps_the_shape() {
    let a = m(WANT_BREAD);
    let moved = rebase(&a, 3, 0);
    let Node::Ev { roles, .. } = &moved[0] else { panic!("an event first") };
    assert!(roles.iter().all(|(_, id)| id.0 >= 3 + 1), "{roles:?}");
    assert_eq!(moved.len(), a.nodes.len());
    assert!(matches!(moved[1], Node::En(Ent::Speaker)));
    let _ = NodeId(0);
}

#[test]
fn a_join_that_would_be_too_deep_is_refused() {
    let deep = m("n0 Op Not n1 | n1 Op Not n2 | n2 Op Not n3 | n3 Op Not n4 | n4 Ev Have agent:n5 theme:n6 | n5 En speaker | n6 En D Bread");
    let a = m(WANT_BREAD);
    assert_eq!(join(&[&deep, &a], true, true), Err(Refused::Depth));
}

#[test]
fn parts_of_two_acts_join_actless_as_the_old_conjoin_did_and_are_refused_by_the_shared_header() {
    let a = m(WANT_BREAD);
    let report = Message::parse(&format!("mcl1 Report sp:speaker ad:addressee c:Sure s:None | {WANT_SALT}")).expect("the text reads");
    let with = |header| graft(&Graft { op: Op::And, holder: None, holder_names: Vec::new(), parts: &[&a, &report], header, intern: true, one_speaker: true });
    assert!(matches!(with(Header::Shared), Err(Refused::Header)));
    let joined = with(Header::SharedActless).expect("the acts are not compared");
    assert_eq!(joined.act, a.act, "the first part's act is kept");
}
