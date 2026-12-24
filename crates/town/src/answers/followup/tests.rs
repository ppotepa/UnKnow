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
    Ask { asker: PersonId(9), reg: Register::Plain, name_of: &names, again: Some(again), news: None }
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

/// "How do you know?" as the reader's contract gives it: the source of the line is asked.
fn asking_source() -> Message {
    let mut q = asking(Role::Agent);
    q.nodes[0] = Node::Ev { concept: legend::concept("Tell").unwrap(), roles: vec![(Role::Agent, NodeId(1)), (Role::Recipient, NodeId(2))], attrs: lingua::mcl::Attrs::NONE };
    q.nodes.push(Node::En(Ent::Addressee));
    q
}

/// The own deed of the resident, said with the given source of the line.
fn own_line(source: Source) -> SpeechPlan {
    let mut plan = Say::new(Act::Assert, Concept::HelpV).agent(Np::Speaker).patient(Np::Name("Fana Haskley".into()))
        .verb_group(Some(Tense::Past), None, Modality::None).plan();
    let frame = plan.utt.content.as_mut().and_then(|c| c.frame.as_mut()).expect("the plan carries its message");
    frame.message.as_mut().expect("a message").source = source;
    plan
}

#[test]
fn a_line_seen_is_known_by_sight_and_a_deed_of_ones_own_is_not() {
    let seen = own_line(Source::Saw);
    assert_eq!(text(&answer(&ask(&seen), None, None, Some(&asking_source())).expect("an answer")), "I saw it.");
    let done = own_line(Source::Did);
    assert_eq!(answer(&ask(&done), None, None, Some(&asking_source())), None, "the older arms answer how one knows what one did");
}

#[test]
fn a_report_stays_a_report_when_the_event_is_said_again_and_a_line_of_ones_own_does_not() {
    let words = text(&answer(&ask(&news()), None, None, Some(&asking(Role::Place))).expect("an answer"));
    assert!(words.starts_with("Fana Haskley said that") && words.contains("Venn Joinery"), "{words}");
    let own = Say::new(Act::Assert, Concept::HelpV).agent(Np::Name("Vad Venner".into())).patient(Np::Name("Fana Haskley".into()))
        .place(Np::Name("Venn Joinery".into())).verb_group(Some(Tense::Past), None, Modality::None).plan();
    let words = text(&answer(&ask(&own), None, None, Some(&asking(Role::Place))).expect("an answer"));
    assert!(!words.contains("said that") && words.contains("Venn Joinery"), "{words}");
}

#[test]
fn a_line_with_no_event_told_leaves_the_question_to_the_older_arms() {
    let state = Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::Smith)).thing(Np::Name("Alta Garr".into())).plan();
    assert_eq!(answer(&ask(&state), None, None, Some(&asking(Role::Place))), None);
    assert_eq!(answer(&Ask { again: None, ..ask(&state) }, None, None, Some(&asking(Role::Place))), None);
}

// A person (or a place) the visitor just heard named stays the subject of "she", "he", "there" and "it": the resident's
// answer to the line with the pronoun is the answer to the same line with the name, and is never about the resident.
mod subject {
    use super::*;
    use crate::reply::{respond, Trade};
    use crate::speech::Ground;
    use kernel::Unit;
    use lingua::speech_plan::Referent;
    use overmind::{Persona, Society};
    use world::things::Stand;
    use world::{Params, Pos, Sheet, Skill, Temperament};

    /// What resident 0 says to `line`, the visitor having just heard `referents` named. Also the reading's agent.
    fn said(line: &str, referents: Vec<Referent>) -> (String, lingua::say::Arg) {
        said_with(line, referents, Vec::new())
    }

    /// As `said`, the talk holding also the places and things it has `mentioned` (the game keeps both records).
    fn said_with(line: &str, referents: Vec<Referent>, mentioned: Vec<lingua::mentions::Mention>) -> (String, lingua::say::Arg) {
        let _ = crate::answer::old_composer();
        let world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let asker = PersonId(world.people.len() as u32);
        let sim = sim::Sim::new(world);
        let h = Unit::HALF;
        let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
        let soc = Society::from_world(sim.world(), persona, sim.now());
        let mut stands = crate::speech::resident_stands(&sim);
        stands.push(Stand { who: asker, place: None, tile: Pos::new(0, 0) });
        let projects = crate::project::Projects::new();
        let g = Ground { sim: &sim, soc: &soc, living: None, projects: &projects, stands, quote: None, requests: &[] };
        let cx = LanguageContext { referents, mentions: mentioned, ..LanguageContext::everything() };
        let analysis = crate::speech::default_tongue().analyze(line, &cx);
        let agent = analysis.readings.first().and_then(|r| r.utt.content.as_ref()).map_or(lingua::say::Arg::None, |c| c.agent.clone());
        let tr = Trade { organic: true, intent: true, ladder: true, repair: true, wide_memory: true, focus_on: true, basis: true, canon: true, peel: true, ..Trade::OLD };
        let mut ctx = know::context::Context::new(1);
        ctx.owner = Some(asker);
        let turn = respond(PersonId(0), &analysis, &mut ctx, &g, sim.now(), 0, &tr);
        let words = turn.map(|t| t.parts.iter().map(|p| tongue().realize(&p.said.plan, &LanguageContext::everything()).text).collect::<Vec<_>>().join(" ")).unwrap_or_default();
        (words, agent)
    }

    /// What resident 0 says to a reading given as content (the reader's lexicon is not needed).
    fn said_content(act: Act, c: Content) -> String {
        let _ = crate::answer::old_composer();
        let world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let asker = PersonId(world.people.len() as u32);
        let sim = sim::Sim::new(world);
        let h = Unit::HALF;
        let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
        let soc = Society::from_world(sim.world(), persona, sim.now());
        let mut stands = crate::speech::resident_stands(&sim);
        stands.push(Stand { who: asker, place: None, tile: Pos::new(0, 0) });
        let projects = crate::project::Projects::new();
        let g = Ground { sim: &sim, soc: &soc, living: None, projects: &projects, stands, quote: None, requests: &[] };
        let reading = lingua::speech_plan::Reading { utt: lingua::speech_plan::Utterance { act, content: Some(c), cue: None }, confidence: 92, certainty: lingua::marks::Certainty::Sure };
        let analysis = lingua::speech_plan::Analysis { readings: vec![reading], ..Default::default() };
        let tr = Trade { organic: true, intent: true, ladder: true, basis: true, ..Trade::OLD };
        let mut ctx = know::context::Context::new(1);
        ctx.owner = Some(asker);
        let turn = respond(PersonId(0), &analysis, &mut ctx, &g, sim.now(), 0, &tr);
        turn.map(|t| t.parts.iter().map(|p| tongue().realize(&p.said.plan, &LanguageContext::everything()).text).collect::<Vec<_>>().join(" ")).unwrap_or_default()
    }

    /// "Does she have family?" once she is bound to a person: the goods arm (what the resident has in stock) is for the
    /// one asked, so a question of another person's household is not answered with "I don't have a family."
    #[test]
    fn the_goods_arm_is_for_the_one_asked_only() {
        let (_, name) = other_person();
        let have = |agent: lingua::say::Arg| {
            let mut c = Content::new(Concept::Have);
            c.agent = agent;
            c.thing = lingua::say::Arg::Thing { concept: Concept::Family, det: lingua::marks::Det::Bare, referent: None };
            said_content(Act::AskIf, c)
        };
        let own = have(lingua::say::Arg::Addressee);
        assert!(own.starts_with("I "), "asked of the resident itself, it answers for itself: {own}");
        let about_her = have(lingua::say::Arg::Name(name));
        assert!(!about_her.contains("I don't have") && !about_her.contains("I have"), "answered about the resident: {about_her}");
    }

    fn other_person() -> (u32, String) {
        let world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let p = &world.people[3];
        (p.id.0, p.name.clone())
    }

    fn person_pairs() -> Vec<(&'static str, &'static str)> {
        vec![
            ("Does she have bread?", "Does {} have bread?"),
            ("Is he married?", "Is {} married?"),
            ("How old is she?", "How old is {}?"),
            ("Where does she live?", "Where does {} live?"),
            ("Where does he work?", "Where does {} work?"),
            ("What does he sell?", "What does {} sell?"),
            ("Do you like her?", "Do you like {}?"),
        ]
    }

    /// The defect: "Does she have bread?" was answered with the resident's own goods ("I have bread.").
    #[test]
    fn a_question_about_she_is_not_answered_about_the_resident() {
        let (id, name) = other_person();
        let refs = vec![Referent { id, concept: Concept::Man, person: true, name: Some(name.clone()) }];
        let (words, agent) = said("Does she have bread?", refs.clone());
        println!("agent={agent:?} reply={words:?}");
        assert_eq!(agent, lingua::say::Arg::Name(name.clone()), "the reader binds she to the person named");
        assert!(!words.contains("I don't have") && !words.contains("I have"), "answered about itself: {words}");
        let (named, _) = said(&format!("Does {name} have bread?"), refs);
        assert_eq!(words, named, "the pronoun and the name reach the same answer");
    }

    #[test]
    fn a_pronoun_bound_to_a_person_answers_as_the_name_does() {
        let (id, name) = other_person();
        let refs = vec![Referent { id, concept: Concept::Man, person: true, name: Some(name.clone()) }];
        let mut differ = Vec::new();
        for (pronoun, named) in person_pairs() {
            let (a, _) = said(pronoun, refs.clone());
            let (b, _) = said(&named.replace("{}", &name), refs.clone());
            println!("{pronoun:?} -> {a:?} | {named:?} -> {b:?}");
            if a != b {
                differ.push(pronoun);
            }
        }
        assert!(differ.is_empty(), "pronoun and name answered differently: {differ:?}");
    }

    /// The inn of the world, as the talk has just named it: a referent and a mention, as the game keeps them.
    fn inn_named() -> (String, Vec<Referent>, Vec<lingua::mentions::Mention>) {
        let world = genesis::generate(&Params { seed: 1, ..Params::default() });
        let place = world.places.iter().find(|p| matches!(p.kind, world::PlaceKind::Tavern)).expect("a tavern");
        let (id, name) = (place.id.0, place.name.clone());
        let refs = vec![Referent { id, concept: Concept::Inn, person: false, name: Some(name.clone()) }];
        let mention = lingua::mentions::Mention { kind: lingua::mentions::Kind::Place, concept: Concept::Inn, name: Some(name.clone()), id: Some(id),
            coins: None, plural: false, said: None, quality: None, ago: 0 };
        (name, refs, vec![mention])
    }

    /// Whether a reply is an answer: not a question back, not a bare "I don't know".
    fn answered(reply: &str) -> bool {
        !reply.is_empty() && !reply.contains('?') && !reply.starts_with("I don't know") && !reply.starts_with("Sorry") && !reply.starts_with("Which")
            && !reply.starts_with("What do you mean")
    }

    #[test]
    fn there_and_it_bound_to_a_place_answer_as_the_name_does() {
        let (name, refs, mentioned) = inn_named();
        let pairs = [
            ("Who works there?", "Who works at {}?"),
            ("Who runs it?", "Who runs {}?"),
            ("Is it open now?", "Is {} open now?"),
            ("Is it far?", "Is {} far?"),
            ("How do I get there?", "How do I get to {}?"),
            ("What can I do there?", "What can I do at {}?"),
        ];
        let mut differ = Vec::new();
        let mut unanswered = Vec::new();
        for (pronoun, named) in pairs {
            let (a, _) = said_with(pronoun, refs.clone(), mentioned.clone());
            let (b, _) = said_with(&named.replace("{}", &name), refs.clone(), mentioned.clone());
            println!("{pronoun:?} -> {a:?} | {named:?} -> {b:?}");
            if a != b {
                differ.push(pronoun);
            }
            // the hours of a place are answered by the chat's own form, above this step
            if !answered(&a) && !pronoun.contains("open") {
                unanswered.push(pronoun);
            }
        }
        assert!(differ.is_empty(), "pronoun and name answered differently: {differ:?}");
        assert!(unanswered.is_empty(), "no answer to: {unanswered:?}");
    }
}
