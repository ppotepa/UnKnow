//! Semantic witnesses of MCL (R5 B02A, rows O01.01 to O01.06): each row is an English line with the message it means,
//! written by hand before any reader was asked, an equivalent spelling of it, and a counterexample changed in one
//! dimension only. Every expectation is a field read from the canonical form and compared with a value written here:
//! `Message`'s own equality compares spellings, so it is never the judge, only a second witness.

use super::*;

pub(super) fn concept(name: &str) -> Concept {
    legend::concept(name).unwrap_or_else(|| panic!("no concept {name}"))
}

/// The message of a header over nodes; it must parse and be valid, or the witness itself is wrong.
pub(super) fn built(line: &str, act: &str, certainty: &str, source: &str, nodes: &str) -> Message {
    let text = format!("mcl1 {act} sp:speaker ad:addressee c:{certainty} s:{source} | {nodes}");
    let m = Message::parse(&text).unwrap_or_else(|e| panic!("{line}: {e:?}: {text}"));
    if let Err(e) = m.validate() {
        panic!("{line}: {e:?}: {text}");
    }
    m
}

/// The concept, roles and attributes of the event at a node of a canonical message.
pub(super) fn event(c: &Message, at: usize) -> (Concept, &[(Role, NodeId)], Attrs) {
    match &c.nodes[at] {
        Node::Ev { concept, roles, attrs } => (*concept, roles.as_slice(), *attrs),
        other => panic!("node {at} is not an event: {other:?}"),
    }
}

/// The node an event holds in a role.
pub(super) fn held(c: &Message, at: usize, role: Role) -> &Node {
    let (_, roles, _) = event(c, at);
    match roles.iter().find(|(r, _)| *r == role) {
        Some((_, id)) => &c.nodes[id.0 as usize],
        None => panic!("node {at} has no {role:?}: {:?}", c.nodes[at]),
    }
}

/// The number of the node an event holds in a role.
pub(super) fn held_id(c: &Message, at: usize, role: Role) -> NodeId {
    let (_, roles, _) = event(c, at);
    match roles.iter().find(|(r, _)| *r == role) {
        Some((_, id)) => *id,
        None => panic!("node {at} has no {role:?}: {:?}", c.nodes[at]),
    }
}

/// The entity an event holds in a role.
pub(super) fn ent_at(c: &Message, at: usize, role: Role) -> &Ent {
    match held(c, at, role) {
        Node::En(e) => e,
        other => panic!("the {role:?} of node {at} is not an entity: {other:?}"),
    }
}

/// The arguments of the operator at a node, as node numbers.
pub(super) fn args_of(c: &Message, at: usize) -> Vec<usize> {
    match &c.nodes[at] {
        Node::Op { args, .. } => args.iter().map(|a| a.0 as usize).collect(),
        other => panic!("node {at} is not an operator: {other:?}"),
    }
}

/// The events of a concept in a canonical message, with their numbers and attributes.
pub(super) fn deeds(c: &Message, name: &str) -> Vec<(usize, Attrs)> {
    let want = concept(name);
    c.nodes
        .iter()
        .enumerate()
        .filter_map(|(i, n)| match n {
            Node::Ev { concept: k, attrs, .. } if *k == want => Some((i, *attrs)),
            _ => None,
        })
        .collect()
}

/// The one event of a concept; a witness that has none, or two, is not the witness it was written as.
pub(super) fn the_deed(c: &Message, name: &str) -> (usize, Attrs) {
    let found = deeds(c, name);
    assert_eq!(found.len(), 1, "{name} in {}", c.spell());
    found[0]
}

fn path_to(c: &Message, from: usize, to: usize) -> Option<Vec<usize>> {
    if from == to {
        return Some(vec![from]);
    }
    for child in crate::mcl::canon::children(&c.nodes[from]) {
        if let Some(mut rest) = path_to(c, child.0 as usize, to) {
            rest.insert(0, from);
            return Some(rest);
        }
    }
    None
}

/// What holds the event at a node: the operators and events between the root and it, in words.
pub(super) fn scope(c: &Message, deed: usize) -> Vec<String> {
    let path = path_to(c, 0, deed).expect("the event is reached from the root");
    path[..path.len() - 1]
        .iter()
        .map(|&i| match &c.nodes[i] {
            Node::Op { op, .. } => format!("{op:?}"),
            Node::Ev { concept, .. } => format!("Ev {}", legend::name_of(*concept)),
            other => format!("{other:?}"),
        })
        .collect()
}

/// What the message itself puts forward, through `Not` and `And` only: the concept, whether it happened (the
/// polarity of the `Not`s met and of the event) and the attributes. What a holder says, believes or is told, and
/// what an `If` or a question leaves open, is not here.
fn put_forward(c: &Message, at: usize, positive: bool, out: &mut Vec<(Concept, bool, Attrs)>) {
    match &c.nodes[at] {
        Node::Ev { concept, attrs, .. } => out.push((*concept, positive != attrs.negative, *attrs)),
        Node::Op { op: Op::Not, args } => put_forward(c, args[0].0 as usize, !positive, out),
        Node::Op { op: Op::And, args } => {
            for a in args {
                put_forward(c, a.0 as usize, positive, out);
            }
        }
        _ => {}
    }
}

/// How many times the message itself says that a deed was done: it states (not asks, not asks for), the deed is
/// not negated, is past and complete, and is held with no modality.
pub(super) fn done_count(m: &Message, deed: &str) -> usize {
    if !matches!(m.act, Act::Assert | Act::Report | Act::Confirm | Act::Announce) {
        return 0;
    }
    let c = m.canonical();
    let mut out = Vec::new();
    put_forward(&c, 0, true, &mut out);
    let want = concept(deed);
    out.iter()
        .filter(|(k, positive, a)| {
            *k == want
                && *positive
                && a.modality == Modality::None
                && a.aspect == Some(Aspect::Done)
                && matches!(a.tense, Some((Tense::Past, _)))
        })
        .count()
}

pub(super) fn loaf(count: u16) -> Ent {
    Ent::Desc { concept: concept("Bread"), count: Some(count), qualities: vec![], of: None, given: false }
}

// ---------------------------------------------------------------- O01.01

pub(super) const GAVE: &str = "n0 Ev Give agent:n1 theme:n2 recipient:n3 t:past a:done | n1 En speaker | n2 En D Bread x1 | n3 En addressee";
const GAVE_AGAIN: &str = "n0 Ev Give recipient:n2 theme:n3 agent:n1 t:past a:done | n1 En speaker | n2 En addressee | n3 En D Bread x1";
pub(super) const GAVE_BACK: &str = "n0 Ev Give agent:n1 theme:n2 recipient:n3 t:past a:done | n1 En addressee | n2 En D Bread x1 | n3 En speaker";

#[test]
fn swapping_giver_and_recipient_exchanges_only_those_two_roles() {
    let gave = built("I gave you a loaf.", "Assert", "Sure", "Did", GAVE);
    // the same meaning, the roles written in another order and the nodes numbered another way
    let again = built("I gave you a loaf.", "Assert", "Sure", "Did", GAVE_AGAIN);
    let back = built("You gave me a loaf.", "Assert", "Sure", "Did", GAVE_BACK);
    let done = Attrs { tense: Some((Tense::Past, None)), aspect: Some(Aspect::Done), negative: false, modality: Modality::None };
    for (m, giver, receiver) in [
        (&gave, Ent::Speaker, Ent::Addressee),
        (&again, Ent::Speaker, Ent::Addressee),
        (&back, Ent::Addressee, Ent::Speaker),
    ] {
        let c = m.canonical();
        assert_eq!(c.nodes.len(), 4);
        let (deed, roles, attrs) = event(&c, 0);
        assert_eq!((deed, roles.len(), attrs), (concept("Give"), 3, done));
        assert_eq!(ent_at(&c, 0, Role::Agent), &giver);
        assert_eq!(ent_at(&c, 0, Role::Recipient), &receiver);
        assert_eq!(held(&c, 0, Role::Theme), &Node::En(loaf(1)));
        let header = (c.act, c.certainty, c.source.clone(), c.speaker.clone(), c.addressee.clone());
        assert_eq!(header, (Act::Assert, Certainty::Sure, Source::Did, Ent::Speaker, Ent::Addressee));
    }
    // the equivalent pair is one meaning; the swap is another
    assert_eq!(gave.canonical().nodes, again.canonical().nodes);
    assert_ne!(gave.canonical().nodes, back.canonical().nodes);
    assert_ne!(gave.fingerprint(), back.fingerprint());
    // and the swap moved the two roles and nothing else
    let (g, b) = (gave.canonical(), back.canonical());
    assert_eq!(ent_at(&g, 0, Role::Agent), ent_at(&b, 0, Role::Recipient));
    assert_eq!(ent_at(&g, 0, Role::Recipient), ent_at(&b, 0, Role::Agent));
    assert_eq!(held(&g, 0, Role::Theme), held(&b, 0, Role::Theme));
    assert_eq!(event(&g, 0).2, event(&b, 0).2);
    // the direction survives the byte form
    for m in [&gave, &back] {
        let round = Message::from_bytes(&m.to_bytes()).expect("a valid witness decodes");
        assert_eq!(round.canonical().nodes, m.canonical().nodes);
    }
}

// ---------------------------------------------------------------- O01.02

pub(super) const SAID_NOT_PAID: &str = "n0 Op Says n1 n2 | n1 En P4 | n2 Ev Pay agent:n3 recipient:n1 t:past a:done neg | n3 En speaker";
pub(super) const SAID_PAID: &str = "n0 Op Says n1 n2 | n1 En P4 | n2 Ev Pay agent:n3 recipient:n1 t:past a:done | n3 En speaker";
pub(super) const NOT_SAID_PAID: &str = "n0 Op Not n1 | n1 Op Says n2 n3 | n2 En P4 | n3 Ev Pay agent:n4 recipient:n2 t:past a:done | n4 En speaker";
pub(super) const QUOTED_NOT_PAID: &str = "n0 Ev Say agent:n1 topic:n2 | n1 En P4 | n2 Ev Pay agent:n3 recipient:n1 t:past a:done neg | n3 En speaker";
pub(super) const PAID: &str = "n0 Ev Pay agent:n1 recipient:n2 t:past a:done | n1 En speaker | n2 En addressee";
pub(super) const NOT_PAID: &str = "n0 Ev Pay agent:n1 recipient:n2 t:past a:done neg | n1 En speaker | n2 En addressee";

#[test]
fn he_said_i_did_not_pay_is_not_he_did_not_say_i_paid() {
    let told = |nodes: &str| built("He said I did not pay.", "Report", "Heard", "Told(P4)", nodes);
    let said_not_paid = told(SAID_NOT_PAID);
    let said_paid = told(SAID_PAID);
    let not_said_paid = built("He did not say I paid.", "Assert", "Sure", "None", NOT_SAID_PAID);
    let quoted = told(QUOTED_NOT_PAID);
    let (sn, sp, ns, q) =
        (said_not_paid.canonical(), said_paid.canonical(), not_said_paid.canonical(), quoted.canonical());

    // "He said I did not pay": the holder says it, and the payment is denied inside what he said
    assert!(matches!(&sn.nodes[0], Node::Op { op: Op::Says, .. }));
    let args = args_of(&sn, 0);
    assert_eq!(sn.nodes[args[0]], Node::En(Ent::Person(4)));
    let (pay, attrs) = the_deed(&sn, "Pay");
    assert_eq!(args[1], pay);
    assert!(attrs.negative);
    assert_eq!(scope(&sn, pay), ["Says"]);

    // "He did not say I paid": the denial is outside, the payment inside is not negated
    assert!(matches!(&ns.nodes[0], Node::Op { op: Op::Not, .. }));
    let (pay, attrs) = the_deed(&ns, "Pay");
    assert!(!attrs.negative);
    assert_eq!(scope(&ns, pay), ["Not", "Says"]);
    let says = args_of(&ns, 0)[0];
    assert!(matches!(&ns.nodes[says], Node::Op { op: Op::Says, .. }));
    assert_eq!(ns.nodes[args_of(&ns, says)[0]], Node::En(Ent::Person(4)));

    // "I paid" said by him: the one change from the first is the polarity of the inner event
    let (pay, attrs) = the_deed(&sp, "Pay");
    assert!(!attrs.negative);
    assert_eq!(scope(&sp, pay), ["Says"]);

    // quoted speech: the holder is the agent of Say and the payment is the topic, still denied
    assert_eq!(ent_at(&q, 0, Role::Agent), &Ent::Person(4));
    let (pay, attrs) = the_deed(&q, "Pay");
    assert_eq!(held_id(&q, 0, Role::Topic).0 as usize, pay);
    assert!(attrs.negative);
    assert_eq!(scope(&q, pay), ["Ev Say"]);

    // equal scope trees are refused: no two of these share one
    let trees: Vec<(Vec<String>, bool)> =
        [&sn, &ns, &sp, &q].iter().map(|c| (scope(c, the_deed(c, "Pay").0), the_deed(c, "Pay").1.negative)).collect();
    for (i, a) in trees.iter().enumerate() {
        for b in &trees[i + 1..] {
            assert_ne!(a, b, "a scope and a polarity are shared");
        }
    }
    assert_eq!(trees.len(), 4);
    // the pair that differs by the scope of the negation only: the inner event and the holder are the same
    assert_eq!(event(&ns, the_deed(&ns, "Pay").0).2, event(&sp, the_deed(&sp, "Pay").0).2);
    assert_ne!(ns.nodes, sp.nodes);
    assert_ne!(sn.nodes, sp.nodes);

    // no receipt is made by any of them; the plain witnessed payment makes one, the negated one does not
    for m in [&said_not_paid, &said_paid, &not_said_paid, &quoted] {
        assert_eq!(done_count(m, "Pay"), 0, "{}", m.spell());
    }
    assert_eq!(done_count(&built("I paid.", "Assert", "Sure", "Did", PAID), "Pay"), 1);
    assert_eq!(done_count(&built("I did not pay.", "Assert", "Sure", "Did", NOT_PAID), "Pay"), 0);

    // the holder is kept: another holder is another message
    let other = built("Mara said I did not pay.", "Report", "Heard", "Told(P5)", &SAID_NOT_PAID.replace("P4", "P5"));
    assert_eq!(other.canonical().nodes[args_of(&other.canonical(), 0)[0]], Node::En(Ent::Person(5)));
    assert_ne!(other.canonical().nodes, sn.nodes);
}

// ---------------------------------------------------------------- O01.03

pub(super) const IF_SELL_THEN_PAY: &str = "n0 Op If.open n1 n2 | n1 Ev Sell agent:n3 theme:n4 t:fut | n2 Ev Pay agent:n3 recipient:n5 t:fut | n3 En speaker | n4 En #3 | n5 En addressee";
pub(super) const IF_PAY_THEN_BRING: &str = "n0 Op If.open n1 n2 | n1 Ev Pay agent:n3 recipient:n4 t:fut | n2 Ev Bring agent:n4 theme:n5 recipient:n3 t:fut | n3 En speaker | n4 En addressee | n5 En #3";
pub(super) const IF_SOLD_PAID: &str = "n0 Op If.open n1 n2 | n1 Ev Sell agent:n3 theme:n4 t:past a:done | n2 Ev Pay agent:n3 recipient:n5 t:past a:done | n3 En speaker | n4 En #3 | n5 En addressee";

#[test]
fn a_condition_makes_a_plan_and_no_completed_deed() {
    // "If I sell it, I will pay."
    let plan = built("If I sell it, I will pay.", "Promise", "Sure", "None", IF_SELL_THEN_PAY);
    let c = plan.canonical();
    assert!(matches!(&c.nodes[0], Node::Op { op: Op::If(IfKind::Open), args } if args.len() == 2));
    let (sell, pay) = (the_deed(&c, "Sell"), the_deed(&c, "Pay"));
    assert_eq!((args_of(&c, 0)[0], args_of(&c, 0)[1]), (sell.0, pay.0), "the condition comes first, the plan second");
    let future = Some((Tense::Future, None));
    assert_eq!((sell.1.tense, pay.1.tense), (future, future));
    assert_eq!(ent_at(&c, sell.0, Role::Agent), &Ent::Speaker);
    assert_eq!(ent_at(&c, sell.0, Role::Theme), &Ent::Record(3));
    assert_eq!(ent_at(&c, pay.0, Role::Recipient), &Ent::Addressee);
    assert_eq!(held_id(&c, sell.0, Role::Agent), held_id(&c, pay.0, Role::Agent), "one speaker, shared");
    assert_eq!((done_count(&plan, "Sell"), done_count(&plan, "Pay")), (0, 0));
    // it is the condition that keeps them from being done, not the act of the line
    let as_assertion = Message { act: Act::Assert, ..plan.clone() };
    assert_eq!((done_count(&as_assertion, "Sell"), done_count(&as_assertion, "Pay")), (0, 0));
    assert_eq!((scope(&c, sell.0), scope(&c, pay.0)), (vec!["If(Open)".to_string()], vec!["If(Open)".to_string()]));

    // "If I pay, will you deliver?": the same shape asked, with the roles turned round in the second event
    let ask = built("If I pay, will you deliver?", "AskIf", "DontKnow", "None", IF_PAY_THEN_BRING);
    let c = ask.canonical();
    let (pay, bring) = (the_deed(&c, "Pay"), the_deed(&c, "Bring"));
    assert_eq!((args_of(&c, 0)[0], args_of(&c, 0)[1]), (pay.0, bring.0));
    assert_eq!(ent_at(&c, pay.0, Role::Agent), &Ent::Speaker);
    assert_eq!(ent_at(&c, pay.0, Role::Recipient), &Ent::Addressee);
    assert_eq!(ent_at(&c, bring.0, Role::Agent), &Ent::Addressee);
    assert_eq!(ent_at(&c, bring.0, Role::Recipient), &Ent::Speaker);
    assert_eq!((done_count(&ask, "Pay"), done_count(&ask, "Bring")), (0, 0));
    let as_assertion = Message { act: Act::Assert, ..ask.clone() };
    assert_eq!((done_count(&as_assertion, "Pay"), done_count(&as_assertion, "Bring")), (0, 0));

    // a witnessed payment is the contrast: the same event, stated, past, complete, outside any condition
    let seen = built("I paid.", "Assert", "Sure", "Saw", PAID);
    assert_eq!(done_count(&seen, "Pay"), 1);
    assert_ne!(seen.canonical().nodes, plan.canonical().nodes);

    // the minimal change: the conditional operator replaced by And over the same two past, complete events
    let conditional = built("If I sold it, I paid.", "Assert", "Sure", "None", IF_SOLD_PAID);
    let joined = built("I sold it and I paid.", "Assert", "Sure", "None", &IF_SOLD_PAID.replace("Op If.open", "Op And"));
    assert_eq!((done_count(&conditional, "Sell"), done_count(&conditional, "Pay")), (0, 0));
    assert_eq!((done_count(&joined, "Sell"), done_count(&joined, "Pay")), (1, 1));
    assert_ne!(conditional.canonical().nodes, joined.canonical().nodes);
    // asking it is not stating it either
    let asked = built("Did I sell it and pay?", "AskIf", "DontKnow", "None", &IF_SOLD_PAID.replace("Op If.open", "Op And"));
    assert_eq!((done_count(&asked, "Sell"), done_count(&asked, "Pay")), (0, 0));
}

// ---------------------------------------------------------------- O01.04

pub(super) const PAY_THEN_LEAVE: &str = "n0 Op Before n1 n2 | n1 Ev Pay agent:n3 recipient:n4 t:past@-1 a:done | n2 Ev Leave agent:n3 source:n5 t:past@0 a:done | n3 En speaker | n4 En addressee | n5 En #1";
/// The same, the events and entities numbered another way.
const PAY_THEN_LEAVE_RENUMBERED: &str = "n0 Op Before n4 n5 | n1 En speaker | n2 En addressee | n3 En #1 | n4 Ev Pay agent:n1 recipient:n2 t:past@-1 a:done | n5 Ev Leave agent:n1 source:n3 t:past@0 a:done";
/// The arguments of `Before` reversed, the nodes as they were.
pub(super) const LEAVE_THEN_PAY: &str = "n0 Op Before n2 n1 | n1 Ev Pay agent:n3 recipient:n4 t:past@-1 a:done | n2 Ev Leave agent:n3 source:n5 t:past@0 a:done | n3 En speaker | n4 En addressee | n5 En #1";
/// "After" said of the second event first: the same order as `PAY_THEN_LEAVE`, spoken the other way round.
pub(super) const LEFT_AFTER_PAYING: &str = "n0 Op After n2 n1 | n1 Ev Pay agent:n3 recipient:n4 t:past@-1 a:done | n2 Ev Leave agent:n3 source:n5 t:past@0 a:done | n3 En speaker | n4 En addressee | n5 En #1";

/// The concepts of the earlier and the later event of a `Before` or an `After`, whichever way it was said.
fn earlier_and_later(c: &Message) -> (Concept, Concept) {
    let args = args_of(c, 0);
    let (first, second) = (event(c, args[0]).0, event(c, args[1]).0);
    match &c.nodes[0] {
        Node::Op { op: Op::Before, .. } => (first, second),
        Node::Op { op: Op::After, .. } => (second, first),
        other => panic!("not a Before or an After: {other:?}"),
    }
}

#[test]
fn before_keeps_its_direction_and_each_time_field_varies_alone() {
    let line = "I paid yesterday before I left today.";
    let base = built(line, "Assert", "Sure", "Did", PAY_THEN_LEAVE);
    let renumbered = built(line, "Assert", "Sure", "Did", PAY_THEN_LEAVE_RENUMBERED);
    let reversed = built("I left today before I paid yesterday.", "Assert", "Sure", "Did", LEAVE_THEN_PAY);
    let after = built("I left today after I paid yesterday.", "Assert", "Sure", "Did", LEFT_AFTER_PAYING);

    let paid = Attrs { tense: Some((Tense::Past, Some(-1))), aspect: Some(Aspect::Done), negative: false, modality: Modality::None };
    let left = Attrs { tense: Some((Tense::Past, Some(0))), aspect: Some(Aspect::Done), negative: false, modality: Modality::None };
    let (pay, leave) = (concept("Pay"), concept("Leave"));

    // narration order is not meaning order: the first argument of a Before is the earlier event
    let b = base.canonical();
    let args = args_of(&b, 0);
    assert_eq!((event(&b, args[0]).0, event(&b, args[0]).2), (pay, paid));
    assert_eq!((event(&b, args[1]).0, event(&b, args[1]).2), (leave, left));
    assert_eq!(base.canonical().nodes, renumbered.canonical().nodes, "renumbering moves nothing");
    let r = reversed.canonical();
    let args = args_of(&r, 0);
    assert_eq!((event(&r, args[0]).0, event(&r, args[1]).0), (leave, pay), "the reversal keeps its own direction");
    assert_ne!(base.canonical().nodes, r.nodes);
    // each event keeps its own day in both
    assert_eq!(event(&r, args[0]).2, left);
    assert_eq!(event(&r, args[1]).2, paid);

    // "before" and "after" are two operators; what is earlier is the same either way it was said
    assert_eq!(earlier_and_later(&base.canonical()), (pay, leave));
    assert_eq!(earlier_and_later(&after.canonical()), (pay, leave));
    assert_eq!(earlier_and_later(&reversed.canonical()), (leave, pay));
    assert_ne!(base.canonical().nodes, after.canonical().nodes, "the two operators are not folded into one");

    // day, tense and aspect of the first event, each changed alone
    let variants = [
        ("t:past@-2 a:done", Attrs { tense: Some((Tense::Past, Some(-2))), ..paid }),
        ("t:now@-1 a:done", Attrs { tense: Some((Tense::Now, Some(-1))), ..paid }),
        ("t:past@-1 a:ong", Attrs { aspect: Some(Aspect::Ongoing), ..paid }),
    ];
    let mut seen = vec![base.fingerprint(), reversed.fingerprint()];
    for (change, expected) in variants {
        assert!(PAY_THEN_LEAVE.contains("t:past@-1 a:done"));
        let m = built("a time field changed", "Assert", "Sure", "Did", &PAY_THEN_LEAVE.replace("t:past@-1 a:done", change));
        let c = m.canonical();
        let args = args_of(&c, 0);
        assert_eq!((event(&c, args[0]).0, event(&c, args[0]).2), (pay, expected), "{change}");
        assert_eq!((event(&c, args[1]).0, event(&c, args[1]).2), (leave, left), "{change}: the other event is untouched");
        assert!(!seen.contains(&m.fingerprint()), "{change} is a message of its own");
        seen.push(m.fingerprint());
    }
    // the extremes of a day survive both forms
    for day in [i16::MIN, -1, 0, 1, i16::MAX] {
        let m = built("a day", "Assert", "Sure", "Did", &PAY_THEN_LEAVE.replace("t:past@-1", &format!("t:past@{day}")));
        let c = m.canonical();
        let args = args_of(&c, 0);
        assert_eq!(event(&c, args[0]).2.tense, Some((Tense::Past, Some(day))));
        let back = Message::from_bytes(&m.to_bytes()).expect("a valid witness decodes");
        assert_eq!(event(&back, args_of(&back, 0)[0]).2.tense, Some((Tense::Past, Some(day))));
        assert_eq!(Message::parse(&m.spell()).expect("the spelling parses").canonical().nodes, c.nodes);
    }
}

// ---------------------------------------------------------------- O01.05

pub(super) const GAVE_HELD: &str = "n0 Ev Give agent:n1 theme:n2 recipient:n3 t:past a:done{m} | n1 En speaker | n2 En D Bread x1 | n3 En addressee";

#[test]
fn may_must_and_intend_change_the_modality_and_nothing_else() {
    let held_as = [
        ("", Modality::None),
        (" m:may", Modality::May),
        (" m:can", Modality::Can),
        (" m:must", Modality::Must),
        (" m:should", Modality::Should),
        (" m:intend", Modality::Intend),
    ];
    let mut fingerprints = Vec::new();
    let mut completed = 0;
    for (text, modality) in held_as {
        let m = built("I gave you a loaf.", "Assert", "Sure", "None", &GAVE_HELD.replace("{m}", text));
        let c = m.canonical();
        let (deed, roles, attrs) = event(&c, 0);
        assert_eq!((deed, roles.len()), (concept("Give"), 3));
        assert_eq!(ent_at(&c, 0, Role::Agent), &Ent::Speaker);
        assert_eq!(ent_at(&c, 0, Role::Recipient), &Ent::Addressee);
        assert_eq!(held(&c, 0, Role::Theme), &Node::En(loaf(1)));
        assert_eq!(attrs, Attrs { tense: Some((Tense::Past, None)), aspect: Some(Aspect::Done), negative: false, modality });
        // only the plain assertion reports the completed act
        let done = done_count(&m, "Give");
        assert_eq!(done, usize::from(modality == Modality::None), "{modality:?}");
        completed += done;
        fingerprints.push(m.fingerprint());
        // the modality survives the byte form
        let back = Message::from_bytes(&m.to_bytes()).expect("a valid witness decodes");
        assert_eq!(event(&back, 0).2.modality, modality);
    }
    assert_eq!(completed, 1, "exactly the plain assertion");
    fingerprints.sort_unstable();
    fingerprints.dedup();
    assert_eq!(fingerprints.len(), held_as.len(), "every modality is a message of its own");

    // the same plain event under another act is no report of a completed act either
    for act in ["Request", "Offer", "Promise", "AskIf", "Doubt"] {
        let m = built("I gave you a loaf.", act, "Sure", "None", &GAVE_HELD.replace("{m}", ""));
        assert_eq!(done_count(&m, "Give"), 0, "{act}");
    }
}

// ---------------------------------------------------------------- O01.06

pub(super) const TOOK: &str = "n0 Ev Take agent:n1 theme:n2 source:n3 t:past a:done | n1 En P7 | n2 En D Axe given | n3 En speaker";

#[test]
fn source_and_certainty_are_two_fields_and_the_reporter_is_a_third() {
    let base = built("The smith took my axe.", "Report", "Sure", "Saw", TOOK);
    let sources = [
        Source::Saw,
        Source::Did,
        Source::Told(Ent::Person(4)),
        Source::Told(Ent::Person(5)),
        Source::Told(Ent::Addressee),
        Source::Inferred,
        Source::Rumour,
        Source::None,
        Source::Legend,
    ];
    let mut fingerprints = Vec::new();
    for source in &sources {
        for certainty in Certainty::ALL {
            let mut m = base.clone();
            m.source = source.clone();
            m.certainty = certainty;
            m.validate().unwrap_or_else(|e| panic!("{source:?} {certainty:?}: {e:?}"));
            // the reporter is the speaker of the message; who it was had from is the source, whatever its certainty
            assert_eq!((&m.speaker, &m.source, m.certainty), (&Ent::Speaker, source, certainty));
            let back = Message::from_bytes(&m.to_bytes()).unwrap_or_else(|e| panic!("{source:?} {certainty:?}: {e:?}"));
            assert_eq!((&back.source, back.certainty, &back.speaker), (source, certainty, &Ent::Speaker));
            let parsed = Message::parse(&m.spell()).unwrap_or_else(|e| panic!("{source:?} {certainty:?}: {e:?}"));
            assert_eq!((&parsed.source, parsed.certainty), (source, certainty));
            assert_eq!(back.canonical().nodes, base.canonical().nodes, "the event is the same in all of them");
            fingerprints.push(m.fingerprint());
        }
    }
    let all = fingerprints.len();
    fingerprints.sort_unstable();
    fingerprints.dedup();
    assert_eq!((all, fingerprints.len()), (sources.len() * 5, sources.len() * 5), "no two pairs collapse");

    // the controlled steps: eyewitness, then a relay of the same certainty, then the same relay less sure
    let relay = built("Mara told me the smith took my axe.", "Report", "Sure", "Told(P4)", TOOK);
    let doubtful = built("Mara told me the smith took my axe, I think.", "Report", "Think", "Told(P4)", TOOK);
    let other_teller = built("Bram told me the smith took my axe.", "Report", "Sure", "Told(P5)", TOOK);
    assert_eq!((base.source.clone(), base.certainty), (Source::Saw, Certainty::Sure));
    assert_eq!((relay.source.clone(), relay.certainty), (Source::Told(Ent::Person(4)), Certainty::Sure));
    assert_eq!((doubtful.source.clone(), doubtful.certainty), (Source::Told(Ent::Person(4)), Certainty::Think));
    assert_eq!(relay.source, doubtful.source, "lowering the certainty leaves the source alone");
    assert_eq!(relay.certainty, other_teller.certainty, "naming another teller leaves the certainty alone");
    assert_ne!(relay.source, other_teller.source);
    for (a, b) in [(&base, &relay), (&relay, &doubtful), (&relay, &other_teller)] {
        assert_eq!(a.canonical().nodes, b.canonical().nodes, "the event does not move");
        assert_eq!((&a.speaker, &a.addressee, a.act), (&b.speaker, &b.addressee, b.act));
        assert_ne!(a.fingerprint(), b.fingerprint());
    }
    // the reporter and the original source are different entities even when one person is both
    let me_told = built("I told myself the smith took my axe.", "Report", "Sure", "Told(speaker)", TOOK);
    assert_eq!((&me_told.speaker, &me_told.source), (&Ent::Speaker, &Source::Told(Ent::Speaker)));
    assert_ne!(me_told.fingerprint(), base.fingerprint());
}
