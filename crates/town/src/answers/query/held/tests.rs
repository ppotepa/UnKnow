use super::*;
use crate::project::Projects;
use crate::speech::resident_stands;
use kernel::{GameTime, PlaceId, Unit};
use know::claim::build::deed;
use lingua::acts::Wh;
use lingua::mcl::Modality;
use overmind::{Persona, Society};
use sim::Sim;
use world::things::Stand;
use world::{Params, Pos, Sheet, Skill, Stuff, Temperament};

mod expected_wh_route;

struct Town {
    sim: Sim,
    soc: Society,
    projects: Projects,
    stands: Vec<Stand>,
}

fn town() -> Town {
    town_of(genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() }))
}

fn town_of(world: world::World) -> Town {
    let sim = Sim::new(world);
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let mut soc = Society::from_world(sim.world(), persona, sim.now());
    soc.minds.cap_held(0);
    let mut stands = resident_stands(&sim);
    stands.push(Stand::outdoors(PersonId(sim.world().people.len() as u32), Pos::new(0, 0)));
    Town { sim, soc, projects: Projects::new(), stands }
}

fn p(n: u32) -> PersonId {
    PersonId(n)
}

fn asker(t: &Town) -> PersonId {
    PersonId(t.sim.world().people.len() as u32)
}

fn name(t: &Town, who: PersonId) -> String {
    t.sim.world().people[who.index()].name.clone()
}

/// What `me` holds, as its own sight with this much confidence.
fn hold(t: &mut Town, me: PersonId, claim: Claim, percent: u8) {
    t.soc.minds.learn_held(me, Held::own(claim, Evidence::Witnessed, Unit::from_percent(percent), GameTime(0)));
}

/// What `me` was told by `teller`.
fn hold_told(t: &mut Town, me: PersonId, teller: PersonId, claim: Claim) {
    let held = Held { claim, confidence: Unit::from_percent(70), evidence: Evidence::Told, teller: Some(teller), via: None, hops: 1, acquired: GameTime(0), worn: 0 };
    t.soc.minds.learn_held(me, held);
}

/// The resident trusts the asker; `by` below zero makes it a stranger it will not speak to.
fn trust(t: &mut Town, me: PersonId, by: i16) {
    let a = asker(t);
    t.soc.minds.adjust(me, a, 0, 0, by);
}

fn answers(t: &Town, me: PersonId, question: &Message) -> Vec<Found> {
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let tr = Trade { basis: true, ..Trade::OLD };
    ask(&Query { me, asker: asker(t), now: t.sim.now(), g: &g, tr: &tr }, question)
}

fn who_attacked(t: &Town, victim: PersonId) -> Message {
    Say::new(Act::AskWh(Wh::Who), Concept::Attack).agent(Np::Asked).patient(Np::Name(name(t, victim)))
        .verb_group(Some(Tense::Past), None, Modality::None).message()
}

fn did_attack(t: &Town, by: PersonId, victim: PersonId) -> Message {
    Say::new(Act::AskIf, Concept::Attack).agent(Np::Name(name(t, by))).patient(Np::Name(name(t, victim)))
        .verb_group(Some(Tense::Past), None, Modality::None).message()
}

fn attack(by: u32, victim: u32, day: u32) -> Claim {
    deed("Attack", p(by), world::Who::Person(p(victim)), Stuff::None, PlaceId(1), day)
}

#[test]
fn a_held_attack_answers_who_attacked() {
    let mut t = town();
    let me = p(1);
    hold(&mut t, me, attack(3, 4, 56), 94);
    trust(&mut t, me, 60);
    let f = answers(&t, me, &who_attacked(&t, p(4)));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(matches!(f[0].basis, Basis::Held(_)));
    assert_eq!(f[0].certainty, Certainty::Sure);
    assert!(agent_is(&f[0].message, p(3)));
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let tr = Trade { basis: true, ..Trade::OLD };
    let plan = said_plan(&Query { me, asker: asker(&t), now: t.sim.now(), g: &g, tr: &tr }, &f[0], Register::Plain);
    assert!(plan.is_some(), "{}", f[0].message.spell());
    // the same belief answers the question that gives the agent: yes or no
    let yes = answers(&t, me, &did_attack(&t, p(3), p(4)));
    assert_eq!(yes.len(), 1, "{yes:?}");
    assert!(agent_is(&yes[0].message, p(3)));
}

#[test]
fn a_question_whose_role_disagrees_finds_nothing() {
    let mut t = town();
    let me = p(1);
    hold(&mut t, me, attack(3, 4, 56), 94);
    trust(&mut t, me, 60);
    // another victim: nothing is held of it
    assert!(answers(&t, me, &who_attacked(&t, p(5))).is_empty());
    assert!(answers(&t, me, &did_attack(&t, p(3), p(5))).is_empty());
}

#[test]
fn a_yes_or_no_question_is_answered_by_the_other_agent_held() {
    let mut t = town();
    let me = p(1);
    hold(&mut t, me, attack(3, 4, 56), 94);
    trust(&mut t, me, 60);
    // "Did <6> attack <4>?": no record agrees, and the one held names another agent
    let f = answers(&t, me, &did_attack(&t, p(6), p(4)));
    assert_eq!(f.len(), 1, "{f:?}");
    assert!(agent_is(&f[0].message, p(3)));
}

#[test]
fn what_is_held_of_a_third_person_is_told_as_news_or_as_far_as_the_trust_allows() {
    let mut t = town();
    let me = p(1);
    // a deed held firmly is the news: told to a stranger, and to one the resident will not speak to
    hold(&mut t, me, attack(3, 4, 56), 94);
    assert_eq!(answers(&t, me, &who_attacked(&t, p(4))).len(), 1);
    trust(&mut t, me, -60);
    assert_eq!(answers(&t, me, &who_attacked(&t, p(4))).len(), 1);
    // a deed held weakly is no news: a stranger is told nothing of it, and is refused, not told "I don't know."
    let mut t = town();
    hold(&mut t, me, attack(3, 4, 56), 20);
    let q = who_attacked(&t, p(4));
    assert!(answers(&t, me, &q).is_empty());
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let tr = Trade { basis: true, ..Trade::OLD };
    let qy = Query { me, asker: asker(&t), now: t.sim.now(), g: &g, tr: &tr };
    let turn = answer(&qy, &q, Register::Plain).expect("a refusal");
    assert_eq!(turn.parts[0].said.plan.utt.act, Act::Refuse);
    // one it trusts is told it
    trust(&mut t, me, 60);
    assert_eq!(answers(&t, me, &who_attacked(&t, p(4))).len(), 1);
}

#[test]
fn a_resident_does_not_offer_its_own_wrong() {
    let mut t = town();
    let me = p(1);
    hold(&mut t, me, attack(1, 4, 56), 100);
    trust(&mut t, me, 60);
    assert!(overmind::own_wrong(me, &attack(1, 4, 56)));
    assert!(answers(&t, me, &who_attacked(&t, p(4))).is_empty());
    assert!(answers(&t, me, &did_attack(&t, me, p(4))).is_empty());
}

#[test]
fn a_told_belief_names_its_teller() {
    let mut t = town();
    let me = p(1);
    let a = asker(&t);
    hold_told(&mut t, me, p(7), attack(3, 4, 56));
    trust(&mut t, me, 60);
    let f = answers(&t, me, &who_attacked(&t, p(4)));
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].basis, Basis::Told(p(7)));
    match &f[0].message.source {
        MSource::Told(Ent::Name(k)) => assert_eq!(f[0].message.names[usize::from(*k)], name(&t, p(7))),
        other => panic!("{other:?}"),
    }
    // what the asker told is said as told by the asker
    let mut t = town();
    hold_told(&mut t, me, a, attack(3, 4, 56));
    let f = answers(&t, me, &who_attacked(&t, p(4)));
    assert_eq!(f[0].basis, Basis::Told(a));
    assert_eq!(f[0].message.source, MSource::Told(Ent::Addressee));
}

#[test]
fn a_belief_of_a_sight_answers_what_is_asked_after_the_thing() {
    let mut t = town();
    let me = p(1);
    let a = asker(&t);
    // "I saw a boar near the mill." told by the asker
    let said = Say::new(Act::Assert, Concept::See).agent(Np::Speaker).thing(Np::A(Concept::Boar)).place(Np::A(Concept::Mill))
        .verb_group(Some(Tense::Past), None, Modality::None).message();
    let mut bound = said.clone();
    for n in &mut bound.nodes {
        if *n == Node::En(Ent::Speaker) {
            *n = Node::En(Ent::Person(a.0));
        }
    }
    let claim = Claim::try_from_message_wide(&bound).expect("the sight is a claim");
    hold_told(&mut t, me, a, claim);
    let q = Say::new(Act::AskWh(Wh::Where), Concept::Be).agent(Np::The(Concept::Boar)).place(Np::Asked).message();
    let f = answers(&t, me, &q);
    assert_eq!(f.len(), 1, "{f:?}");
    assert_eq!(f[0].message.source, MSource::Told(Ent::Addressee));
}

#[test]
fn the_deeds_a_belief_holds_are_worded() {
    let said = |verb: &'static str| {
        let c = deed(verb, p(3), world::Who::Person(p(4)), Stuff::None, PlaceId(1), 56);
        let mut m = c.message().clone();
        m.speaker = Ent::Speaker;
        m.addressee = Ent::Addressee;
        if let Some(Node::Ev { attrs, .. }) = m.nodes.first_mut() {
            attrs.tense = Some((Tense::Past, None));
        }
        crate::speech::default_tongue().plan_of(&m, Register::Plain).is_some()
    };
    let missing: Vec<&str> = ["Attack", "Aid", "Steal", "Give", "Kill"].into_iter().filter(|v| !said(v)).collect();
    assert!(missing.is_empty(), "not worded: {missing:?}");
}

#[test]
fn an_entry_of_the_world_is_no_open_slot() {
    let t = town();
    let me = p(1);
    // "What is <entry 7>?": the one asked is a shopkeeper, and that says nothing of the entry
    let q = Say::new(Act::AskWh(Wh::What), Concept::Be).agent(Np::Asked).message();
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let qy = Query { me, asker: asker(&t), now: t.sim.now(), g: &g, tr: &Trade::OLD };
    assert!(!agrees(&qy, &who(&qy, &q, &Ent::Entry(7)), &Who::Person(me.0)));
    assert!(!agrees(&qy, &who(&qy, &q, &Ent::Entry(7)), &Who::Place(1)));
    assert!(agrees(&qy, &Who::Entry(7), &who(&qy, &q, &Ent::Entry(7))));
    assert!(!agrees(&qy, &Who::Entry(7), &Who::Entry(8)));
}

fn attack_q(act: Act, tense: Tense, by: Np, victim: Np) -> Message {
    Say::new(act, Concept::Attack).agent(by).patient(victim).verb_group(Some(tense), None, Modality::None).message()
}

#[test]
fn a_dated_deed_answers_a_past_question_only() {
    let mut t = town();
    let me = p(1);
    hold(&mut t, me, attack(3, 4, 56), 94);
    trust(&mut t, me, 60);
    let victim = Np::Name(name(&t, p(4)));
    let ask_wh = |tense| attack_q(Act::AskWh(Wh::Who), tense, Np::Asked, victim.clone());
    assert_eq!(answers(&t, me, &ask_wh(Tense::Past)).len(), 1);
    assert!(answers(&t, me, &ask_wh(Tense::Now)).is_empty(), "a past deed answers no present question");
    // not even when the agent is the one asked, the two who talk, or another
    for by in [Np::Addressee, Np::Speaker, Np::Name(name(&t, p(3)))] {
        assert!(answers(&t, me, &attack_q(Act::AskIf, Tense::Now, by.clone(), victim.clone())).is_empty());
    }
    let yes = attack_q(Act::AskIf, Tense::Past, Np::Name(name(&t, p(3))), victim);
    assert_eq!(answers(&t, me, &yes).len(), 1);
}

#[test]
fn an_undated_claim_answers_a_present_question_only() {
    let mut t = town();
    let me = p(1);
    let a = asker(&t);
    let said = Say::new(Act::Assert, Concept::Live).agent(Np::Speaker).place(Np::A(Concept::Home)).message();
    let mut bound = said.clone();
    for n in &mut bound.nodes {
        if *n == Node::En(Ent::Speaker) {
            *n = Node::En(Ent::Person(p(3).0));
        }
    }
    let claim = Claim::try_from_message_wide(&bound).expect("a home is a claim");
    assert!(claim.day().is_none());
    hold_told(&mut t, me, a, claim);
    let q = |tense| Say::new(Act::AskWh(Wh::Who), Concept::Live).agent(Np::Asked).place(Np::A(Concept::Home)).verb_group(Some(tense), None, Modality::None).message();
    assert_eq!(answers(&t, me, &q(Tense::Now)).len(), 1);
    assert!(answers(&t, me, &q(Tense::Past)).is_empty());
}

#[test]
fn the_pass_by_subject_never_answers_a_yes_or_no_of_a_quality() {
    let mut t = town();
    let me = p(1);
    hold(&mut t, me, attack(3, 4, 56), 94);
    trust(&mut t, me, 60);
    let is_it = Say::new(Act::AskIf, Concept::Be).agent(Np::Name(name(&t, p(3)))).message();
    assert!(answers(&t, me, &is_it).is_empty());
}

#[test]
fn the_same_deed_elsewhere_differs_in_one_role_only() {
    let mut t = town();
    let me = p(1);
    hold(&mut t, me, attack(3, 4, 56), 94);
    trust(&mut t, me, 60);
    let place = |id: u32| t.sim.world().places.iter().find(|x| x.id.0 == id).map(|x| x.name.clone()).unwrap();
    let at = |by: u32, id: u32| {
        Say::new(Act::AskIf, Concept::Attack).agent(Np::Name(name(&t, p(by)))).patient(Np::Name(name(&t, p(4)))).place(Np::Name(place(id)))
            .verb_group(Some(Tense::Past), None, Modality::None).message()
    };
    // the same agent at another place is answered by the place held
    assert_eq!(answers(&t, me, &at(3, 2)).len(), 1);
    // another agent at another place differs in two roles: nothing
    assert!(answers(&t, me, &at(6, 2)).is_empty());
    // another agent where it happened is answered by the agent held
    assert_eq!(answers(&t, me, &at(6, 1)).len(), 1);
}

#[test]
fn a_first_name_of_two_known_residents_matches_neither() {
    let first = "Zebulon".to_string();
    let attacked = |twin: bool| {
        let mut world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
        world.people[4].name = format!("{first} Harlan");
        if twin {
            world.people[6].name = format!("{first} Quillon");
        }
        let mut t = town_of(world);
        let me = p(1);
        hold(&mut t, me, attack(3, 4, 56), 94);
        trust(&mut t, me, 60);
        let by_first = attack_q(Act::AskWh(Wh::Who), Tense::Past, Np::Asked, Np::Name(first.clone()));
        let full = answers(&t, me, &who_attacked(&t, p(4))).len();
        (answers(&t, me, &by_first).len(), full)
    };
    assert_eq!(attacked(false), (1, 1), "one bearer of the name");
    assert_eq!(attacked(true), (0, 1), "two known bearers of the name: the first name matches neither, the full name does");
}

/// What `me` says to a line of the visitor through the whole reply, as the lab does, the realised text.
fn reply_to(t: &Town, me: PersonId, line: &str) -> String {
    use lingua::speech_plan::LanguageContext;
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let analysis = crate::test_tongue::tongue().analyze(line, &LanguageContext::everything());
    let tr = Trade { organic: true, basis: true, intent: true, canon: true, ladder: true, ..Trade::OLD };
    let mut ctx = know::context::Context::new(1);
    ctx.owner = Some(asker(t));
    let turn = crate::reply::respond(me, &analysis, &mut ctx, &g, t.sim.now(), 0, &tr);
    turn.map_or_else(|| "(none)".to_string(), |turn| crate::test_tongue::tongue().realize(&turn.parts[turn.main].said.plan, &LanguageContext::everything()).text)
}

fn first(t: &Town, who: u32) -> String {
    name(t, p(who)).split_whitespace().next().unwrap().to_string()
}

#[test]
fn the_early_call_leaves_to_the_older_arms_what_is_not_held_of_the_present() {
    let me = p(1);
    let without = town();
    let mut held = town();
    hold(&mut held, me, attack(3, 4, 56), 94);
    let home = Say::new(Act::Assert, Concept::Live).agent(Np::Speaker).place(Np::A(Concept::Home)).message();
    let mut bound = home.clone();
    for n in &mut bound.nodes {
        if *n == Node::En(Ent::Speaker) {
            *n = Node::En(Ent::Person(p(3).0));
        }
    }
    hold_told(&mut held, me, p(7), Claim::try_from_message_wide(&bound).expect("a home"));
    hold(&mut held, me, deed("Sell", me, world::Who::Unknown, Stuff::Item(1), PlaceId(1), 55), 94);
    let a = first(&held, 3);
    // The record of a sale is not what is sold now, and nothing is held of the work.
    for line in [format!("Where does {a} work?"), "What do you sell?".to_string()] {
        assert_eq!(reply_to(&held, me, &line), reply_to(&without, me, &line), "{line}");
    }
    // The home that was told stands before the older arm's "I don't know where ... lives." (#214)
    let home = reply_to(&held, me, &format!("Where does {a} live?"));
    assert!(home.contains("told me") && home.contains("lives"), "{home}");
    assert_ne!(home, reply_to(&without, me, &format!("Where does {a} live?")));
}

/// The early call and the last resort of the query, on the lab's town.
fn early_and_late(t: &Town, me: PersonId, question: &Message) -> (bool, bool) {
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let tr = Trade { basis: true, ..Trade::OLD };
    let q = Query { me, asker: asker(t), now: t.sim.now(), g: &g, tr: &tr };
    (answer_early(&q, question, Register::Plain).is_some(), answer(&q, question, Register::Plain).is_some())
}

#[test]
fn a_belief_is_told_early_only_of_what_was_done_and_a_refusal_comes_last() {
    let me = p(1);
    let mut t = town();
    hold(&mut t, me, attack(3, 4, 56), 94);
    let victim = Np::Name(name(&t, p(4)));
    let past = attack_q(Act::AskWh(Wh::Who), Tense::Past, Np::Asked, victim.clone());
    assert_eq!(early_and_late(&t, me, &past), (true, true), "what was done is told early");
    // a present question of the same event is for the arms of the present state, and for the last resort
    let now = attack_q(Act::AskWh(Wh::Who), Tense::Now, Np::Asked, victim.clone());
    assert_eq!(early_and_late(&t, me, &now), (false, false));
    // a belief kept back gives nothing early and is refused at the last resort
    let mut t = town();
    hold(&mut t, me, attack(3, 4, 56), 20);
    let past = attack_q(Act::AskWh(Wh::Who), Tense::Past, Np::Asked, Np::Name(name(&t, p(4))));
    assert_eq!(early_and_late(&t, me, &past), (false, true), "refused only late");
    trust(&mut t, me, 60);
    assert_eq!(early_and_late(&t, me, &past), (true, true));
}

/// A resident who tells of itself to this asker, with the facts it lists.
fn open_resident(t: &Town) -> PersonId {
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    t.sim.world().people.iter().map(|x| x.id).find(|&id| !crate::answers::selfmodel::private(id, asker(t), t.sim.now(), &g)).expect("an open resident")
}

#[test]
fn a_yes_or_no_about_a_feeling_is_answered_with_the_record_s_own_sign() {
    let t = town();
    let me = open_resident(&t);
    let q = Say::new(Act::AskIf, Concept::Be).thing(Np::Addressee).quality(lingua::marks::Quality::Afraid).message();
    let f = answers(&t, me, &q);
    assert!(!f.is_empty(), "the fact of the feeling answers");
    // the same fact whatever name the subject has in the question: agent or theme
    let q = Say::new(Act::AskIf, Concept::Be).agent(Np::Addressee).quality(lingua::marks::Quality::Afraid).message();
    assert_eq!(answers(&t, me, &q).len(), f.len());
}

#[test]
fn a_complete_family_denies_what_it_does_not_hold_and_an_incomplete_one_says_nothing() {
    let t = town();
    let me = open_resident(&t);
    let facts = |m: &Message| answers(&t, me, m);
    // a thing nobody needs in the lab: denied with the question's own content
    let need = Say::new(Act::AskIf, Concept::Need).agent(Np::Addressee).thing(Np::Bare(Concept::Bread)).message();
    let got = facts(&need);
    assert!(got.iter().all(|f| event(&f.message).is_some()), "{got:?}");
    assert!(got.is_empty() || got.iter().any(|f| event(&f.message).is_some_and(|(_, _, a)| a.negative) || f.basis == Basis::SelfModel));
    // likings are listed only where strong: nothing is said of a liking that is not held
    let other = first(&t, if me == p(3) { 4 } else { 3 });
    let like = Say::new(Act::AskIf, Concept::Like).agent(Np::Addressee).patient(Np::Name(other)).message();
    assert!(facts(&like).is_empty(), "no denial for an incomplete family");
}

#[test]
fn a_question_is_answered_the_same_twice_and_kinds_follow_the_files() {
    let t = town();
    let me = open_resident(&t);
    let q = Say::new(Act::AskIf, Concept::Be).thing(Np::Addressee).quality(lingua::marks::Quality::Afraid).message();
    let spell = |t: &Town| answers(t, me, &q).iter().map(|f| f.message.spell()).collect::<Vec<_>>();
    assert_eq!(spell(&t), spell(&t));
    assert!(super::semantic::kind_under(Concept::Boar.mcl(), Concept::Animal.mcl()), "a boar is an animal by the files");
    assert!(!super::semantic::kind_under(Concept::Bread.mcl(), Concept::Animal.mcl()));
}

#[test]
fn a_name_bound_to_nothing_is_not_left_out() {
    let t = town();
    let me = open_resident(&t);
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let tr = Trade { basis: true, ..Trade::OLD };
    let qy = Query { me, asker: asker(&t), now: t.sim.now(), g: &g, tr: &tr };
    let capital = |name: String| Say::new(Act::AskWh(Wh::Where), Concept::Be).agent(Np::Name(name)).place(Np::Asked).message();
    assert!(unknown_name(&qy, &capital("France".into()), Register::Plain).is_some());
    assert!(unknown_name(&qy, &capital(first(&t, 3)), Register::Plain).is_none(), "a person of the town is placed");
}

#[test]
fn what_the_asker_told_of_a_deed_answers_the_role_asked_not_only_yes_or_no() {
    let mut t = town();
    let me = p(1);
    let a = asker(&t);
    let told = deed("Kill", a, world::Who::Beast(world::beast::BOAR), Stuff::None, PlaceId(1), 60);
    hold_told(&mut t, me, a, told);
    trust(&mut t, me, 60);
    let kill = |agent: Np, patient: Np, act| Say::new(act, Concept::Kill).agent(agent).patient(patient).verb_group(Some(Tense::Past), None, Modality::None).message();
    let yes_no = answers(&t, me, &kill(Np::Speaker, Np::A(Concept::Boar), Act::AskIf));
    let what = answers(&t, me, &kill(Np::Speaker, Np::Asked, Act::AskWh(Wh::What)));
    assert!(!yes_no.is_empty() && !what.is_empty(), "the yes-or-no and the role asked find the told deed: {yes_no:?} {what:?}");
    assert_eq!(what[0].basis, yes_no[0].basis);
}

#[test]
fn a_yes_or_no_of_a_neighbours_trade_is_answered_from_what_is_known_of_their_trade() {
    let mut t = town();
    let me = p(1);
    let other = t.sim.world().people.iter().find(|x| x.id != me && crate::concepts::mcl_of_trade(&x.trade).and_then(lingua::concepts::from_mcl).is_some()).expect("a neighbour with a trade").clone();
    // What it knows of the neighbour's trade is what it was seeded with on meeting them.
    let familiarity = t.soc.minds.relation(me, other.id).familiarity;
    t.soc.minds.adjust(me, other.id, 40 - i16::from(familiarity), 0, 0);
    crate::lore_seed::seed_residents(&mut t.soc.minds, t.sim.world(), GameTime(0));
    let trade = crate::concepts::mcl_of_trade(&other.trade).and_then(lingua::concepts::from_mcl).unwrap();
    let wrong = [Concept::Baker, Concept::Smith, Concept::Farmer].into_iter().find(|c| *c != trade).unwrap();
    let is = |c: Concept| Say::new(Act::AskIf, Concept::Be).agent(Np::Name(other.name.clone())).thing(Np::A(c)).message();
    let yes = answers(&t, me, &is(trade));
    let no = answers(&t, me, &is(wrong));
    assert!(yes.first().is_some_and(|f| f.message.names.contains(&other.name)), "{:?}", yes.iter().map(|f| f.message.spell()).collect::<Vec<_>>());
    assert!(no.first().is_some_and(|f| f.message.names.contains(&other.name)), "the trade the person has is said: {:?}", no.iter().map(|f| f.message.spell()).collect::<Vec<_>>());
}

#[test]
fn an_unasked_day_is_not_said() {
    let mut m = Say::new(Act::Assert, Concept::Attack).agent(Np::Name("Osla".to_string())).patient(Np::Name("Wila".to_string()))
        .verb_group(Some(Tense::Past), None, Modality::None).message();
    crate::answers::day::set_time(&mut m, &lingua::marks::Time::Day(0)).expect("a day");
    undate(&mut m, 5);
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { panic!("an event") };
    assert!(roles.iter().all(|(r, _)| *r != Role::Time), "{}", m.spell());
}


#[test]
fn a_record_of_another_agent_stands_against_the_name_asked() {
    let mut t = town();
    let me = p(1);
    hold_told(&mut t, me, p(7), attack(3, 4, 56));
    trust(&mut t, me, 60);
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let tr = Trade { basis: true, ..Trade::OLD };
    let qy = Query { me, asker: asker(&t), now: t.sim.now(), g: &g, tr: &tr };
    let turn = answer(&qy, &did_attack(&t, p(6), p(4)), Register::Plain).expect("an answer");
    assert_eq!(turn.parts.len(), 2);
    assert_eq!(turn.parts[1].link, lingua::plan::Link::Contrast);
    let agreed = answer(&qy, &did_attack(&t, p(3), p(4)), Register::Plain).expect("an answer");
    assert_eq!(agreed.parts.len(), 1);
}

#[test]
fn the_history_and_the_house_are_among_what_one_holds_of_oneself() {
    let t = town();
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let world = t.sim.world();
    let (mut made, mut housed) = (false, false);
    for person in &world.people {
        let facts = crate::answers::selfmodel::facts(person.id, asker(&t), t.sim.now(), &g);
        for (i, m) in facts.iter().enumerate() {
            assert!(!facts[i + 1..].contains(m), "said twice: {}", m.spell());
        }
        let spelled: Vec<String> = facts.iter().map(Message::spell).collect();
        let here = world.bio(person.id).expect("a bio").years_here;
        assert!(spelled.iter().any(|s| s.contains("Ev Live") && s.contains(&format!("Nu {here}"))), "{spelled:?}");
        made |= spelled.iter().any(|s| s.contains("Ev Make") && s.contains("source:"));
        housed |= spelled.iter().any(|s| s.contains("Ev Live") && s.contains("name:0"));
    }
    assert!(made && housed, "made:{made} housed:{housed}");
}

#[test]
fn a_feeling_told_in_the_present_still_holds_the_days_after() {
    let mut t = town();
    let me = p(1);
    let a = asker(&t);
    let say = |act: Act| Say::new(act, Concept::Like).agent(Np::Name("Yora".to_string())).thing(Np::Bare(Concept::Apple)).message();
    // as a hearer keeps it: dated with the day it was told
    let mut told = say(Act::Assert);
    let day = Node::Nu { n: 0, coins: false };
    told.nodes.push(day);
    let at = lingua::mcl::NodeId(u8::try_from(told.nodes.len() - 1).expect("few nodes"));
    if let Some(Node::Ev { roles, attrs, .. }) = told.nodes.first_mut() {
        roles.push((Role::Time, at));
        attrs.tense = None;
    }
    let claim = Claim::try_from_message_wide(&told.canonical()).expect("a claim");
    assert_eq!(claim.day(), Some(0));
    hold_told(&mut t, me, a, claim);
    assert_eq!(answers(&t, me, &say(Act::AskIf)).len(), 1);
}

#[test]
fn befell_respects_day() {
    use crate::answers::{nonanswer, telling};
    use crate::trace::Trace;
    use std::cell::RefCell;

    let mut t = town();
    let me = p(1);
    // Three events on the delivery day would otherwise fill the cap before the one requested.
    for by in 3..=5 {
        hold(&mut t, me, attack(by, 1, 70), 94);
    }
    hold(&mut t, me, attack(6, 1, 69), 94);
    hold(&mut t, me, attack(7, 1, 68), 94);
    let mut undated = *attack(8, 1, 67).gist();
    undated.time = world::Moment::Unknown;
    let unknown = Claim::from_gist(&undated);
    assert_eq!(unknown.day(), None);
    hold(&mut t, me, unknown, 94);

    let midnight = GameTime(70 * GameTime::DAY);
    let before = GameTime(midnight.0 - 1);
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let run = |m: &Message, heard, told: &[u64]| {
        let cell = RefCell::new(Trace::default());
        let tr = Trade { basis: true, heard: Some(heard), trace: Some(&cell), ..Trade::OLD };
        let q = Query { me, asker: asker(&t), now: midnight, g: &g, tr: &tr };
        let answer = telling::befell(&q, m, Register::Plain, told);
        (answer, cell.into_inner().answers.unwrap())
    };
    let ask = |time: &str| Message::parse(&format!("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Happen patient:n1 time:n2 topic:n3 t:past | n1 En addressee | n2 {time} | n3 En asked")).unwrap();
    let selected = |a: &crate::trace::AnswerTrace| a.choices.iter().filter(|c| c.outcome == "selected")
        .map(|c| c.evidence.unwrap().day).collect::<Vec<_>>();
    let today = ask("En D Today");
    let (answer, trace) = run(&today, before, &[]);
    assert_eq!(selected(&trace), [Some(69)]);
    assert!(trace.choices.iter().any(|c| c.outcome == "undated-event"));
    assert_eq!(trace.choices.iter().filter(|c| c.outcome == "outside-day").count(), 4);
    assert!(trace.lab_text().contains("time=checked"));
    let parts = answer.unwrap().parts;
    assert_eq!(parts.len(), 1);
    let key = telling::key_of(&parts[0].said.plan).unwrap();
    assert!(run(&today, before, &[key]).0.is_none(), "no spill into other days on a continuation");
    assert_eq!(selected(&run(&today, midnight, &[]).1), [Some(70); 3]);
    assert_eq!(selected(&run(&ask("En D Yesterday"), midnight, &[]).1), [Some(69)]);
    assert_eq!(selected(&run(&ask("En D Earlier x2 given"), midnight, &[]).1), [Some(68)]);
    assert_eq!(selected(&run(&ask("Nu 68"), midnight, &[]).1), [Some(68)]);
    for time in ["Nu 67", "En D Earlier", "En D Tomorrow"] {
        let (empty, trace) = run(&ask(time), midnight, &[]);
        assert!(selected(&trace).is_empty());
        assert_eq!(empty.unwrap().parts[0].said.plan, nonanswer::not_known(None, Register::Plain));
    }
}

#[test]
fn befell_respects_day_in_held_queries_and_corrections() {
    use crate::answers::day;
    use lingua::marks::Time;

    let mut t = town();
    let me = p(1);
    trust(&mut t, me, 60);
    hold(&mut t, me, attack(3, 4, 69), 94);
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let tr = Trade { basis: true, ..Trade::OLD };
    let q = Query { me, asker: asker(&t), now: GameTime(70 * GameTime::DAY), g: &g, tr: &tr };
    let mut direct = who_attacked(&t, p(4));
    let mut other = did_attack(&t, p(6), p(4));
    for (time, expected) in [(Time::Today, 0), (Time::Yesterday, 1)] {
        day::set_time(&mut direct, &time).unwrap();
        day::set_time(&mut other, &time).unwrap();
        let mut strict_rows = Vec::new();
        strict(&q, &direct, &mut strict_rows, false);
        assert_eq!(strict_rows.len(), expected);
        let mut corrections = Vec::new();
        instead(&q, &other, &mut corrections, false);
        assert_eq!(corrections.len(), expected);
        if expected == 1 {
            let turn = answer(&q, &other, Register::Plain).expect("same-day correction");
            assert_eq!(turn.parts.len(), 2);
            assert_eq!(turn.parts[1].link, lingua::plan::Link::Contrast);
        }
    }
}


#[test]
fn befell_respects_day_at_the_start_of_the_world_and_rejects_ambiguous_time() {
    let now = GameTime(0);
    let mut m = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Happen patient:n1 time:n2 topic:n3 t:past | n1 En addressee | n2 En D Today | n3 En asked").unwrap();
    let today = RequestedDay::of(&m, now);
    assert_eq!(today.rejection(Some(0)), None);
    assert_eq!(today.rejection(None), Some("undated-event"));
    crate::answers::day::set_time(&mut m, &lingua::marks::Time::Yesterday).unwrap();
    assert_eq!(RequestedDay::of(&m, now), RequestedDay::Unsupported);
    m.nodes[2] = Node::Nu { n: 1, coins: false };
    assert_eq!(RequestedDay::of(&m, now), RequestedDay::Unsupported, "future");
    m.nodes[2] = Node::Nu { n: 0, coins: true };
    assert_eq!(RequestedDay::of(&m, now), RequestedDay::Unsupported, "money");
    m.nodes[2] = Node::En(Ent::Asked);
    assert_eq!(RequestedDay::of(&m, now), RequestedDay::AskedWhen);
    assert_eq!(RequestedDay::of(&m, now).rejection(None), Some("undated-event"));
    m.nodes[2] = Node::Nu { n: 0, coins: false };
    assert_eq!(RequestedDay::of(&m, now), today);
    let Node::Ev { roles, .. } = &mut m.nodes[0] else { panic!("event") };
    roles.push((Role::Time, lingua::mcl::NodeId(2)));
    assert_eq!(RequestedDay::of(&m, now), RequestedDay::Unsupported);
}
#[test]
fn befell_respects_day_on_more_after_midnight() {
    use crate::answers::{telling, when::RequestedDay};
    let now = GameTime(70 * GameTime::DAY);
    let heard = GameTime(now.0 - 1);
    let today = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Happen patient:n1 time:n2 topic:n3 t:past | n1 En addressee | n2 En D Today | n3 En asked").unwrap();
    let saved = telling::anchor_topic(today.clone(), heard);
    assert_eq!(RequestedDay::of(&saved, now), RequestedDay::of(&today, heard));
    assert_ne!(RequestedDay::of(&today, now), RequestedDay::of(&saved, now));
}

#[test]
fn answer_source_trace() {
    use crate::answers::telling;
    use crate::trace::Trace;
    use std::cell::RefCell;

    let mut t = town();
    let me = p(1);
    let q = Say::new(Act::AskWh(Wh::Who), Concept::Attack).agent(Np::Asked).patient(Np::Addressee)
        .verb_group(Some(Tense::Past), None, Modality::None).message();
    let run = |t: &Town, trace: Option<&RefCell<Trace>>, told: &[u64]| {
        let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
        let tr = Trade { basis: true, trace, ..Trade::OLD };
        let question = Query { me, asker: asker(t), now: GameTime(70 * GameTime::DAY), g: &g, tr: &tr };
        telling::befell(&question, &q, Register::Plain, told)
    };
    let empty = RefCell::new(Trace::default());
    assert!(run(&t, Some(&empty), &[]).is_none());
    assert_eq!(empty.into_inner().answers.unwrap().choices[0].outcome, "no-admissible-evidence");

    let id = |c: &Claim| {
        let mut h = kernel::Hash64::new();
        c.hash_into(&mut h);
        h.finish()
    };
    for day in 66..=69 {
        hold(&mut t, me, attack(day - 63, 1, day), 94);
    }
    let hidden = attack(10, 1, 70);
    hold(&mut t, me, hidden.clone(), 94);
    let _quiet = crate::answers::hush::quiet(me, Some(asker(&t)), std::slice::from_ref(&hidden));
    let before = run(&t, None, &[]).unwrap();
    let cell = RefCell::new(Trace::default());
    let after = run(&t, Some(&cell), &[]).unwrap();
    assert_eq!(before.parts.len(), crate::reply::PARTS);
    assert_eq!(before.parts.len(), after.parts.len());
    for (x, y) in before.parts.iter().zip(&after.parts) {
        assert_eq!(x.basis, y.basis);
        assert_eq!(x.said.plan, y.said.plan);
    }
    let mut observed = cell.into_inner().answers.unwrap();
    assert_eq!(observed.choices.len(), 4);
    for (i, c) in observed.choices.iter().enumerate() {
        let day = 69 - i as u32;
        assert_eq!(c.asked, Some(lingua::mcl::Role::Agent));
        assert!(c.supplied);
        let e = c.evidence.unwrap();
        assert_eq!(e.id, id(&attack(day - 63, 1, day)));
        assert_eq!((e.day, e.age_days, e.learned), (Some(day), Some(70 - u64::from(day)), 0));
        assert_eq!(c.outcome, if i < 3 { "selected" } else { "beyond-cap" });
    }
    // A worded extra cannot substitute for an unworded main answer.
    let arrival = crate::reply::arrival(&after.parts, [(1, true)]);
    observed.delivered(&after.parts, after.main, &arrival, &[(1, q.clone())]);
    assert!(observed.parts[0].primary);
    assert_eq!(observed.parts[0].evidence, Some(id(&attack(6, 1, 69))));
    assert_eq!(observed.parts[0].wording, "unsaid");
    assert!(!observed.parts[0].delivered);
    assert!(observed.parts[1].delivered && !observed.parts[1].primary);
    assert!(!observed.lab_text().contains(&id(&hidden).to_string()));
    assert!(!observed.lab_text().contains("mcl1"));
    let key = telling::key_of(&after.parts[0].said.plan).unwrap();
    let next = RefCell::new(Trace::default());
    let _ = run(&t, Some(&next), &[key]);
    assert_eq!(next.into_inner().answers.unwrap().choices[0].outcome, "already-told");
}

#[test]
fn recall_trace_reasons_statement() {
    use crate::answers::recall::{answer, answer_observed, Ask};
    use crate::memory::{self, Memory, Profile, When};
    use crate::trace::Trace;
    use std::cell::RefCell;

    let t = town();
    let (me, who) = (p(1), asker(&t));
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let statement = Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En D Bread").unwrap();
    let question = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Tell agent:n1 recipient:n2 topic:n3 t:past | n1 En speaker | n2 En addressee | n3 En asked").unwrap();
    let mut memory = Memory::new();
    let profile = Profile::plain();
    let old = memory::heard(me, who, &statement, 100, When { day: 1, minute: 470 }, &profile).unwrap();
    let newer = memory::heard(me, p(2), &statement, 100, When { day: 1, minute: 570 }, &profile).unwrap();
    let (allowed, foreign) = (old.fp, newer.fp);
    memory.note(me, old);
    memory.note(me, newer);
    let now = GameTime(GameTime::DAY + 600 * GameTime::MINUTE);
    let a = Ask { me, asker: who, now, heard: now, reg: Register::Plain, g: &g, memory: &memory, since: None, basis: true,
        last_question: None, last_heard: None, last_told: None, said: false };
    let (plan, before) = answer(&a, &question).unwrap();
    let cell = RefCell::new(Trace::default());
    let (observed, after) = answer_observed(&a, &question, Some(&cell)).unwrap();
    assert_eq!((plan, before.text, before.basis), (observed, after.text, after.basis));
    assert_eq!(after.basis, Basis::Mem(allowed));
    let lab = cell.into_inner().answers.unwrap().lab_text();
    assert!(lab.contains(&format!("ranked={allowed}")) && lab.contains(&format!("selected={allowed} route=lines-back")));
    assert!(lab.contains("rejected=other") && lab.contains("learned=None"));
    assert!(!lab.contains(&foreign.to_string()) && !lab.contains("Bread"));

    // The broad person cue also admits the asker's name in a third party's line.
    // Do not attribute this record to the asker or expose its identity in diagnostics.
    let mut mention = statement.clone();
    mention.nodes[1] = lingua::mcl::Node::En(lingua::mcl::Ent::Person(who.0));
    let mut other = Memory::new();
    let r = memory::heard(me, p(2), &mention, 100, When { day: 1, minute: 580 }, &profile).unwrap();
    let fp = r.fp;
    other.note(me, r);
    let cell = RefCell::new(Trace::default());
    let _ = answer_observed(&Ask { memory: &other, ..a }, &question, Some(&cell));
    let lab = cell.into_inner().answers.unwrap().lab_text();
    assert!(lab.contains("speaker-mismatch-admitted"));
    assert!(!lab.contains(&fp.to_string()) && !lab.contains("Bread"));
}

#[test]
fn recall_trace_reasons_story() {
    use crate::memory::{Memory, Profile};
    use crate::reply::{respond_to, Dialogue};
    use crate::trace::Trace;
    use lingua::speech_plan::LanguageContext;
    use std::cell::RefCell;
    let t = town();
    let me = p(1);
    let at = GameTime(70 * GameTime::DAY + 3600);
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let tongue = crate::test_tongue::tongue();
    let cx = LanguageContext::everything();
    let heard = tongue.analyze("Where was that?", &cx);
    let places = &t.sim.world().places;
    for private in [false, true] {
        let place = places.iter().find(|l| matches!(l.kind, world::PlaceKind::Home | world::PlaceKind::Farm) == private).unwrap();
        let mut memory = Memory::new();
        memory.note_arrival(me, place.id, at, &Profile::plain());
        let source = memory.of(me)[0].fp;
        let run = |trace: Option<&RefCell<Trace>>| {
            let mut ctx = know::context::Context::new(1);
            ctx.owner = Some(asker(&t));
            let tr = Trade { basis: true, memory: Some(&memory), trace, recent: &[source], ..Trade::OLD };
            let turn = respond_to(Dialogue::Story(lingua::asked::Story::Where), me, &heard, &mut ctx, &g, at, 0, &tr).unwrap();
            let part = &turn.parts[turn.main];
            (part.basis, tongue.realize(&part.said.plan, &cx).text)
        };
        let before = run(None);
        let cell = RefCell::new(Trace::default());
        let after = run(Some(&cell));
        assert_eq!(before, after);
        let answers = cell.into_inner().answers.unwrap();
        let lab = answers.lab_text();
        if private {
            assert!(lab.contains("story-private"));
            assert!(!lab.contains(&source.to_string()) && !lab.contains(&place.name));
            assert_ne!(after.0, Basis::Mem(source));
            assert!(!after.1.contains(&place.name));
        } else {
            assert!(lab.contains(&format!("selected={source} route=story")));
            assert_eq!(after.0, Basis::Mem(source));
        }
    }
}

#[test]
fn expected_kind_survives_ranking() {
    let mut t = town();
    let me = p(1);
    let known = p(3);
    let site = PlaceId(1);
    let claim = |value: &str| {
        let wire = format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev See agent:n1 theme:n2 t:past | n1 En P{} | n2 En {value}", me.0);
        let m = Message::parse(&wire).unwrap();
        Claim::try_from_message_wide(&m).expect("a held sight")
    };
    let choices = |t: &Town, wh| {
        let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
        let tr = Trade { basis: true, expected_wh: Some(wh), ..Trade::OLD };
        let query = Query { me, asker: asker(t), now: t.sim.now(), g: &g, tr: &tr };
        let question = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev See agent:n1 theme:n2 t:past | n1 En addressee | n2 En asked").unwrap();
        ask(&query, &question)
    };
    hold(&mut t, me, claim(&format!("L{}", site.0)), 100);
    assert!(choices(&t, Wh::Who).is_empty());
    assert_eq!(choices(&t, Wh::Where).len(), 1);
    hold(&mut t, me, claim(&format!("P{}", known.0)), 65);
    let people = choices(&t, Wh::Who);
    let places = choices(&t, Wh::Where);
    assert_eq!(people.len(), 1, "{people:?}");
    assert_eq!(places.len(), 1, "{places:?}");
    assert!(people[0].message.nodes.contains(&Node::En(Ent::Person(known.0))));
    assert!(places[0].message.nodes.contains(&Node::En(Ent::Place(site.0))));
    assert_eq!(choices(&t, Wh::What).len(), 2);
}
