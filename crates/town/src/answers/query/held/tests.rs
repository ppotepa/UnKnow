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

struct Town {
    sim: Sim,
    soc: Society,
    projects: Projects,
    stands: Vec<Stand>,
}

fn town() -> Town {
    let sim = Sim::new(genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() }));
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let mut soc = Society::from_world(sim.world(), persona, sim.now());
    soc.minds.cap_held(0);
    let mut stands = resident_stands(&sim);
    stands.push(Stand { who: PersonId(sim.world().people.len() as u32), place: None, tile: Pos::new(0, 0) });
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
    let g = Ground { sim: &t.sim, soc: &t.soc, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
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
    let g = Ground { sim: &t.sim, soc: &t.soc, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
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
fn what_is_held_of_a_third_person_follows_the_trust() {
    let mut t = town();
    let me = p(1);
    hold(&mut t, me, attack(3, 4, 56), 94);
    // a stranger is told what is held, one the resident will not speak to is told nothing
    assert_eq!(answers(&t, me, &who_attacked(&t, p(4))).len(), 1);
    trust(&mut t, me, -60);
    assert!(answers(&t, me, &who_attacked(&t, p(4))).is_empty());
}

#[test]
fn a_resident_does_not_offer_its_own_wrong() {
    let mut t = town();
    let me = p(1);
    hold(&mut t, me, attack(1, 4, 56), 100);
    trust(&mut t, me, 60);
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
    let g = Ground { sim: &t.sim, soc: &t.soc, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let qy = Query { me, asker: asker(&t), now: t.sim.now(), g: &g, tr: &Trade::OLD };
    assert!(!agrees(&qy, &who(&qy, &q, &Ent::Entry(7)), &Who::Person(me.0)));
    assert!(!agrees(&qy, &who(&qy, &q, &Ent::Entry(7)), &Who::Place(1)));
    assert!(agrees(&qy, &Who::Entry(7), &who(&qy, &q, &Ent::Entry(7))));
    assert!(!agrees(&qy, &Who::Entry(7), &Who::Entry(8)));
}
