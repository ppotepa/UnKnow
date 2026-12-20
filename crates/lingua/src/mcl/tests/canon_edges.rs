//! Edges of the canonical form (R5.1 F128): a damaged message is not normalised into a valid one, and the order of
//! the arguments of a directed operator is part of its meaning.

use super::*;

#[test]
fn an_unreached_node_with_a_dangling_reference_is_kept_as_it_is_and_refused() {
    let m = Message::parse(&msg("n0 Ev Sleep agent:n1 | n1 En speaker | n2 En D Bread of:n9")).unwrap();
    assert_eq!(m.nodes.len(), 3);
    // nothing is dropped before the damage is judged
    assert_eq!(m.canonical().nodes.len(), 3, "a message that cannot be judged is not pruned");
    assert_eq!(m.validate(), Err(Invalid::Missing(NodeId(9))));
    // the same message without the damage is pruned and then valid
    let ok = Message::parse(&msg("n0 Ev Sleep agent:n1 | n1 En speaker | n2 En unknown")).unwrap();
    assert_eq!(ok.canonical().nodes.len(), 2);
    assert_eq!(ok.canonical().validate(), Ok(()));
}

#[test]
fn a_directed_operator_keeps_the_order_of_its_arguments_when_made_canonical() {
    let because = |first: &str, second: &str| {
        Message::parse(&msg(&format!(
            "n0 Op Because n1 n2 | n1 Ev Sleep agent:{first} | n2 Ev Sleep agent:{second} | n3 En speaker | n4 En unknown"
        )))
        .unwrap()
    };
    let a = because("n3", "n4");
    let b = because("n4", "n3");
    assert_ne!(a.canonical().spell(), b.canonical().spell(), "swapping cause and effect is another meaning");
    // and each keeps the argument it was given first
    for m in [&a, &b] {
        let c = m.canonical();
        let Node::Op { args, .. } = &c.nodes[0] else { panic!("the root is the operator") };
        let Node::Ev { roles, .. } = &c.nodes[args[0].0 as usize] else { panic!("the first argument is an event") };
        let Node::Ev { roles: before, .. } = &m.nodes[1] else { panic!("the first argument is an event") };
        let want = &m.nodes[before[0].1 .0 as usize];
        let got = &c.nodes[roles[0].1 .0 as usize];
        assert_eq!(got, want, "the first argument keeps its agent");
    }
}
