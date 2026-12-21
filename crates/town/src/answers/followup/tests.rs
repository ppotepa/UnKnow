//! Tests of `followup`: the told line as a plan with its message, the question as a message, the answer's message and text.
use super::*;
use crate::test_tongue::tongue;
use lingua::speech_plan::LanguageContext;

fn text(p: &SpeechPlan) -> String {
    let _ = crate::answer::old_composer();
    tongue().realize(p, &LanguageContext::everything()).text
}

fn names(_: u32) -> Option<String> {
    Some("Tom Reed".to_string())
}

fn ask(again: &SpeechPlan) -> Ask<'_> {
    Ask { asker: PersonId(9), reg: Register::Plain, name_of: &names, again: Some(again) }
}

/// "Fana Haskley said that Vad Venner helped Fana Haskley at Venn Joinery earlier."
fn news() -> SpeechPlan {
    Say::new(Act::Assert, Concept::HelpV).agent(Np::Name("Vad Venner".into())).patient(Np::Name("Fana Haskley".into()))
        .place(Np::Name("Venn Joinery".into())).time(Time::Earlier).said_by(Np::Name("Fana Haskley".into()))
        .verb_group(Some(Tense::Past), None, Modality::None).plan()
}

/// The elliptical question of one asked role, as the reader's contract gives it.
fn asking(role: Role) -> Message {
    let nodes = vec![
        Node::Ev { concept: legend::concept("Happen").unwrap(), roles: vec![(role, NodeId(1))], attrs: lingua::mcl::Attrs::NONE },
        Node::En(Ent::Asked),
    ];
    Message { act: MAct::AskWh, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty: lingua::mcl::Certainty::DontKnow, source: Source::None, nodes, names: Vec::new() }
}

#[test]
fn the_contract_shapes_are_follow_ups_and_a_clause_with_content_is_not() {
    assert_eq!(want_message(&asking(Role::Place)), Some(Follow::Role(Role::Place)));
    assert_eq!(want_message(&asking(Role::Time)), Some(Follow::Role(Role::Time)));
    assert_eq!(want_message(&asking(Role::Theme)), None, "a thing asked for is not a role of the line said");
    let mut with_content = asking(Role::Place);
    if let Node::Ev { roles, .. } = &mut with_content.nodes[0] {
        roles.push((Role::Agent, NodeId(2)));
    }
    with_content.nodes.push(Node::En(Ent::Speaker));
    assert_eq!(want_message(&with_content), None, "a question with content of its own is no follow-up");
}

#[test]
fn where_is_answered_with_the_place_of_the_event_told() {
    let told = news();
    let said = answer(&ask(&told), None, None, Some(&asking(Role::Place))).expect("an answer");
    let words = text(&said);
    assert!(words.contains("Venn Joinery") && words.contains("Vad Venner"), "{words}");
    assert!(!words.contains("earlier"), "only the asked role is added to who did what: {words}");
}

#[test]
fn when_is_answered_with_the_time_of_the_event_told() {
    let told = news();
    let said = answer(&ask(&told), None, None, Some(&asking(Role::Time))).expect("an answer");
    let words = text(&said);
    assert!(words.contains("earlier") && !words.contains("Venn Joinery"), "{words}");
}

#[test]
fn a_role_the_event_lacks_is_a_named_dont_know() {
    let told = Say::new(Act::Assert, Concept::HelpV).agent(Np::Name("Vad Venner".into())).patient(Np::Name("Fana Haskley".into()))
        .verb_group(Some(Tense::Past), None, Modality::None).plan();
    let said = answer(&ask(&told), None, None, Some(&asking(Role::Time))).expect("an answer");
    assert_eq!(text(&said), "I don't know when Vad Venner helped Fana Haskley.");
}

#[test]
fn who_told_you_names_the_teller_of_the_line() {
    let told = news();
    let mut q = asking(Role::Agent);
    q.nodes[0] = Node::Ev { concept: legend::concept("Tell").unwrap(), roles: vec![(Role::Agent, NodeId(1)), (Role::Recipient, NodeId(2))], attrs: lingua::mcl::Attrs::NONE };
    q.nodes.push(Node::En(Ent::Addressee));
    assert_eq!(want_message(&q), Some(Follow::Source));
    let said = answer(&ask(&told), None, None, Some(&q)).expect("an answer");
    assert_eq!(text(&said), "Fana Haskley told me.");
}

#[test]
fn a_line_with_no_event_told_leaves_the_question_to_the_older_arms() {
    let state = Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::Smith)).thing(Np::Name("Alta Garr".into())).plan();
    assert_eq!(answer(&ask(&state), None, None, Some(&asking(Role::Place))), None);
    assert_eq!(answer(&Ask { again: None, ..ask(&state) }, None, None, Some(&asking(Role::Place))), None);
}
