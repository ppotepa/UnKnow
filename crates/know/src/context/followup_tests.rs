//! Follow-up fragments and a bare "him": two equal candidates are asked about, never chosen by the order of the roles
//! or the order of the mentions, and nothing is chosen by a trade ("the baker") either (card B04C).

use super::*;

fn cn(name: &str) -> MclConcept {
    mcl::legend::concept(name).expect("known legend concept")
}

fn give(agent: &str, recipient: &str) -> Message {
    let m = Message::parse(&format!(
        "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Give agent:n1 theme:n2 recipient:n3 | n1 En {agent} | n2 En D Bread | n3 En {recipient}"
    ))
    .expect("a valid fixture");
    assert_eq!(m.validate(), Ok(()));
    m
}

fn who_gives(m: &Message) -> (Ent, Ent) {
    let (Node::En(agent), Node::En(recipient)) = (&m.nodes[1], &m.nodes[3]) else { panic!("the fixture has entities in n1 and n3") };
    (agent.clone(), recipient.clone())
}

fn desc(name: &str) -> Ent {
    Ent::Desc { concept: cn(name), count: None, qualities: Vec::new(), of: None, given: false }
}

#[test]
fn a_follow_up_with_two_equal_people_is_not_completed_in_either_order_of_the_roles() {
    for base in [give("P1", "P2"), give("P2", "P1")] {
        // "And Ben?" after a question about two other people: nothing says which of them Ben replaces.
        assert!(Context::complete_message(&base, &Ent::Person(3), true).is_none(), "{}", base.spell());
        // A job title is no better: the baker is not "the first" of them.
        assert!(Context::complete_message(&base, &desc("Baker"), true).is_none(), "{}", base.spell());
    }
}

#[test]
fn a_follow_up_with_one_third_person_replaces_that_person_only() {
    // The addressee is a partner of the talk, not a third person: "And Ben?" can only mean the one third person.
    let done = Context::complete_message(&give("addressee", "P2"), &Ent::Person(3), true).expect("one candidate");
    assert_eq!(done.validate(), Ok(()));
    assert_eq!(who_gives(&done), (Ent::Addressee, Ent::Person(3)));
    // The same person in two roles is one candidate.
    let done = Context::complete_message(&give("P2", "P2"), &Ent::Person(3), true).expect("one entity");
    assert_eq!(done.validate(), Ok(()));
    // Replacing a thing with a thing never touches the people.
    let done = Context::complete_message(&give("P1", "P2"), &desc("Fish"), true).expect("the bread is the only thing");
    assert_eq!(who_gives(&done), (Ent::Person(1), Ent::Person(2)));
    assert!(matches!(&done.nodes[2], Node::En(Ent::Desc { concept, .. }) if *concept == cn("Fish")));
}

#[test]
fn a_bare_him_between_two_bakers_waits_for_a_distinguishing_reference_in_any_order_of_mention() {
    let (mara, tom) = (RefKind::Person(PersonId(4)), RefKind::Person(PersonId(5)));
    for (first, second) in [(mara, tom), (tom, mara)] {
        let mut c = Context::new(20);
        c.next_turn(PersonId(1));
        // The trade is in focus too, but it is no person: it cannot settle who "him" is.
        c.mention_weighted(RefKind::Kind(cn("Baker")), role_weight::AGENT_OR_TOPIC, false);
        c.mention_weighted(first, role_weight::AGENT_OR_TOPIC, false);
        c.mention_weighted(second, role_weight::AGENT_OR_TOPIC, false);
        let Resolve::Ambiguous(mut rivals) = c.resolve_scored(RefFilter::Person) else { panic!("two equal bakers are ambiguous") };
        rivals.sort();
        assert_eq!(rivals, vec![mara, tom]);
        // A detour about something else leaves it as it was.
        c.next_turn(PersonId(2));
        c.mention_weighted(RefKind::Thing(9), role_weight::PATIENT_OR_THEME, true);
        assert!(matches!(c.resolve_scored(RefFilter::Person), Resolve::Ambiguous(_)));
        // The distinguishing description names one of them by identity, and "him" then means that one.
        c.next_turn(PersonId(1));
        c.mention_weighted(tom, role_weight::AGENT_OR_TOPIC, false);
        assert_eq!(c.resolve_scored(RefFilter::Person), Resolve::One(tom));
    }
}
