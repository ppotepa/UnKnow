//! Tests of the selectors, on nested graphs read from the text form.

use super::{event_concept, role, root_event, wants_over};
use crate::mcl::{legend, Ent, Message, Node, NodeId, Op, Role};

fn m(nodes: &str) -> Message {
    Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {nodes}")).expect("the text reads")
}

const WANTS_BUY: &str = "n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n1 theme:n3 | n3 En D Bread";
const NOT_HAVE: &str = "n0 Op Not n1 | n1 Ev Have agent:n2 theme:n3 | n2 En speaker | n3 En D Bread";
const SAYS_SELL: &str = "n0 Op Says n1 n2 | n1 En D Baker given | n2 Ev Sell agent:n3 theme:n4 | n3 En addressee | n4 En D Bread";
const PLAIN: &str = "n0 Ev Have agent:n1 theme:n2 | n1 En speaker | n2 En D Bread";

#[test]
fn wants_over_gives_holder_and_event() {
    let g = m(WANTS_BUY);
    assert_eq!(wants_over(&g), Some((NodeId(1), NodeId(2))));
    assert_eq!(root_event(&g), Some((NodeId(2), Some(Op::Wants))));
    assert_eq!(event_concept(&g, NodeId(2)), legend::concept("Buy"));
    assert_eq!(role(&g, NodeId(2), Role::Agent), Some(&Node::En(Ent::Addressee)));
}

#[test]
fn root_event_goes_through_not() {
    let g = m(NOT_HAVE);
    assert_eq!(root_event(&g), Some((NodeId(1), Some(Op::Not))));
    assert_eq!(wants_over(&g), None);
    assert_eq!(event_concept(&g, NodeId(1)), legend::concept("Have"));
}

#[test]
fn root_event_goes_through_says_past_the_holder() {
    let g = m(SAYS_SELL);
    assert_eq!(root_event(&g), Some((NodeId(2), Some(Op::Says))));
    assert_eq!(wants_over(&g), None);
    assert_eq!(role(&g, NodeId(2), Role::Theme).map(|n| matches!(n, Node::En(Ent::Desc { .. }))), Some(true));
}

#[test]
fn a_plain_event_has_no_wrapping_operator() {
    let g = m(PLAIN);
    assert_eq!(root_event(&g), Some((NodeId(0), None)));
    assert_eq!(wants_over(&g), None);
    assert_eq!(role(&g, NodeId(0), Role::Place), None);
}

#[test]
fn a_malformed_index_gives_none() {
    let mut g = m(WANTS_BUY);
    g.nodes[0] = Node::Op { op: Op::Wants, args: vec![NodeId(1), NodeId(9)] };
    assert_eq!(wants_over(&g), None);
    assert_eq!(root_event(&g), None, "the holder is no event and the second argument is missing");
    g.nodes[0] = Node::Op { op: Op::Says, args: vec![NodeId(9), NodeId(2)] };
    assert_eq!(root_event(&g), Some((NodeId(2), Some(Op::Says))), "a missing argument is skipped");
    g.nodes[0] = Node::Op { op: Op::Not, args: vec![NodeId(0)] };
    assert_eq!(root_event(&g), None, "a cycle ends at the walk limit");
    assert_eq!(event_concept(&g, NodeId(77)), None);
    assert_eq!(role(&g, NodeId(77), Role::Agent), None);
    assert_eq!(event_concept(&g, NodeId(1)), None, "an entity is no event");
    g.nodes.clear();
    assert_eq!(root_event(&g), None);
}
