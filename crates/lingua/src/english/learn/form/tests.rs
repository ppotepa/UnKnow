use super::*;
use crate::english::learn::hypotheses;
use crate::english::{set_worldgraph, Daypart};
use crate::mcl::{Aspect, NodeId, Tense};

fn cx() -> LanguageContext {
    set_worldgraph(true);
    LanguageContext::everything()
}

/// The form taught by "Fancy a drink?" and "yes", bound to the line it was made of.
fn taught(cx: &LanguageContext) -> (Hypothesis, Bound) {
    let guess = hypotheses("Fancy a drink?", cx).into_iter().next().expect("a guess at the new form");
    let bound = guess.bind(cx).expect("the guess binds to a plain question");
    (guess, bound)
}

/// The message of a line the reader reads (a stand-in for the message a fresh plan holds).
fn plan(line: &str, cx: &LanguageContext) -> Message {
    message_of(line, cx).unwrap_or_else(|e| panic!("{line}: {e:?}"))
}

/// The roles, the attributes and the nodes of the root of a message, for a test that mends one part of it.
fn parts(m: &mut Message) -> (&mut Vec<(Role, NodeId)>, &mut Attrs) {
    match m.nodes.first_mut() {
        Some(Node::Ev { roles, attrs, .. }) => (roles, attrs),
        _ => panic!("an event at the root"),
    }
}

#[test]
fn a_form_taught_with_one_filler_says_a_new_question_with_another_compatible_filler_in_a_new_context() {
    let cx = cx();
    let (guess, bound) = taught(&cx);
    assert_eq!((bound.act, bound.kind), (Act::AskIf, Kind::Goods));
    assert_eq!(guess.group, "a drink");
    // the taught filler may be an entry of the graph of the world ("drink" has no legend name), which names no concept to hand on
    let taught_with = match bound.check(&plan("Do you want a drink?", &cx)) {
        Ok(concept) => Some(concept),
        Err(why) => {
            assert_eq!(why, Reject::Slot, "the taught line is of its own shape");
            None
        }
    };
    // a new context: another place and hour, with the rule held as learnt
    let fresh = LanguageContext { here: Some(7), daypart: Some(Daypart::Night), learned: vec![(guess.pattern.clone(), guess.canonical.clone())], ..cx.clone() };
    let mut said = Vec::new();
    for line in ["Do you want a loaf?", "Do you want an axe?"] {
        let message = plan(line, &fresh);
        let concept = bound.check(&message).expect("a compatible filler");
        assert_ne!(Some(concept), taught_with, "{line}: the filler is a new one");
        let text = bound.say(&message, &fresh).unwrap_or_else(|e| panic!("{line}: {e:?}"));
        assert!(text.starts_with("Fancy ") && text.ends_with('?'), "{text}");
        // the learned form, read by the listener who holds the rule, is the message again
        let back = plan(&text, &fresh);
        assert_eq!(bound.check(&back), Ok(concept), "{text}");
        said.push(text);
    }
    assert_eq!(said.len(), 2, "both compatible fillers were said");
    assert_ne!(said[0], said[1]);
}

#[test]
fn a_filler_of_another_kind_than_the_one_taught_is_refused_by_its_kind() {
    let cx = cx();
    let (_, bound) = taught(&cx);
    let mut refused = 0;
    for (line, found) in [("Do you want the baker?", Kind::Person), ("Do you want the inn?", Kind::Place)] {
        let message = plan(line, &cx);
        let want = Err(Reject::Filler { wanted: Kind::Goods, found: Some(found) });
        assert_eq!(bound.check(&message), Err(Reject::Filler { wanted: Kind::Goods, found: Some(found) }), "{line}");
        assert_eq!(bound.say(&message, &cx), want, "{line}");
        refused += 1;
    }
    assert_eq!(refused, 2);
}

#[test]
fn a_message_that_differs_in_more_than_the_filler_is_refused_with_the_one_reason() {
    let cx = cx();
    let (_, bound) = taught(&cx);
    let good = plan("Do you want a loaf?", &cx);
    assert!(bound.check(&good).is_ok());
    let mut cases: Vec<(&str, Message, Reject)> = Vec::new();
    let mut m = good.clone();
    parts(&mut m).1.negative = true;
    cases.push(("polarity", m, Reject::Polarity));
    let mut m = good.clone();
    parts(&mut m).1.modality = Modality::Can;
    cases.push(("modality", m, Reject::Modality));
    let mut m = good.clone();
    parts(&mut m).1.modality = Modality::May;
    cases.push(("permission", m, Reject::Modality));
    let mut m = good.clone();
    parts(&mut m).1.tense = Some((Tense::Future, None));
    cases.push(("tense", m, Reject::Time));
    let mut m = good.clone();
    parts(&mut m).1.aspect = Some(Aspect::Habit);
    cases.push(("aspect", m, Reject::Time));
    let mut m = good.clone();
    parts(&mut m).0.reverse();
    cases.push(("role order", m, Reject::RoleOrder));
    let mut m = good.clone();
    parts(&mut m).0.pop();
    cases.push(("a dropped role", m, Reject::Roles));
    let mut m = good.clone();
    let at = m.nodes.len() as u8;
    m.nodes.push(Node::Nu { n: 2, coins: true });
    parts(&mut m).0.push((Role::Amount, NodeId(at)));
    cases.push(("an added amount", m, Reject::Quantity));
    let mut m = good.clone();
    m.act = Act::Request;
    cases.push(("act", m, Reject::Act(Act::Request)));
    let mut m = good.clone();
    let agent = parts(&mut m).0.iter().find(|(r, _)| *r == Role::Agent).map(|(_, id)| usize::from(id.0)).expect("an agent");
    m.nodes[agent] = Node::En(Ent::Speaker);
    cases.push(("another party", m, Reject::Role(Role::Agent)));
    assert!(cases.len() >= 10);
    for (what, message, reason) in cases {
        assert_eq!(bound.check(&message), Err(reason), "{what}");
        assert_eq!(bound.say(&message, &cx), Err(reason), "{what}");
    }
}

#[test]
fn a_filler_in_the_plural_or_counted_is_a_change_of_quantity() {
    let cx = cx();
    let (_, bound) = taught(&cx);
    let mut counted = plan("Do you want a loaf?", &cx);
    let slot = {
        let (roles, _) = parts(&mut counted);
        roles.iter().find(|(r, _)| *r == bound.role).map(|(_, id)| usize::from(id.0)).expect("the slot")
    };
    let Node::En(Ent::Desc { count, .. }) = &mut counted.nodes[slot] else { panic!("a described thing") };
    *count = Some(2);
    assert_eq!(bound.check(&counted), Err(Reject::Quantity));
}

#[test]
fn a_rule_is_bound_only_to_a_plain_question_without_negation_or_modality() {
    let cx = cx();
    let rule = |canonical: &str| bind("fancy {x}", canonical, "a drink", &cx);
    assert!(rule("Do you want {x}?").is_ok());
    assert_eq!(rule("Don't you want {x}?").map(|b| b.event), Err(Reject::Polarity));
    assert!(matches!(rule("Give me {x}.").map(|b| b.event), Err(Reject::Act(_))), "an order is not a plain question");
    // a rule with no slot or two slots, and a group that is no thing, bind nothing
    assert_eq!(rule("Do you want a drink?").map(|b| b.event), Err(Reject::Slot));
    assert_eq!(rule("Do you want {x} and {x}?").map(|b| b.event), Err(Reject::Slot));
    assert_eq!(bind("fancy {x}", "Do you want {x}?", "", &cx).map(|b| b.event), Err(Reject::Slot));
}

#[test]
fn the_guesses_that_bind_come_with_their_binding_and_the_rule_is_only_text_with_one_slot() {
    let cx = cx();
    let safe = safe_hypotheses("Fancy a drink?", &cx);
    assert!(!safe.is_empty(), "the question example binds");
    for (guess, bound) in &safe {
        assert_eq!((&bound.pattern, &bound.canonical), (&guess.pattern, &guess.canonical));
        assert_eq!(bound.pattern.matches("{x}").count(), 1);
    }
    // a form already learnt is never guessed at again, so none binds
    let mut learnt = cx.clone();
    learnt.learned = vec![(safe[0].0.pattern.clone(), safe[0].0.canonical.clone())];
    assert!(safe_hypotheses("Fancy an ale?", &learnt).is_empty());
    set_worldgraph(false);
}
