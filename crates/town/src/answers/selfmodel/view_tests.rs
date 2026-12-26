//! Tests of what the one asked thinks of a person (`view.rs`, packet NT11).
use kernel::{PersonId, Unit};
use lingua::mcl::Message;
use lingua::response::Response;
use lingua::speech_plan::LanguageContext;
use overmind::{Persona, Society};
use sim::Sim;
use world::things::Stand;
use world::{Params, Pos, Sheet, Skill, Temperament};

use crate::answers::own::Ask;
use crate::project::Projects;
use crate::speech::{resident_stands, Ground};

/// A town where the first resident trusts the asker, and likes and trusts the second.
struct Town {
    sim: Sim,
    soc: Society,
    projects: Projects,
    stands: Vec<Stand>,
    me: PersonId,
    asker: PersonId,
    whom: PersonId,
}

fn town() -> Town {
    let sim = Sim::new(genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() }));
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let mut soc = Society::from_world(sim.world(), persona, sim.now());
    let mut stands = resident_stands(&sim);
    let asker = PersonId(sim.world().people.len() as u32);
    stands.push(Stand::outdoors(asker, Pos::new(0, 0)));
    let me = sim.world().people[0].id;
    // one who is no kin of theirs: the tie of kin is told before that of friends
    let ground = Ground { sim: &sim, soc: &soc, needs: None, living: None, projects: &Projects::new(), stands: stands.clone(), quote: None, requests: &[] };
    let whom = sim.world().people.iter().map(|p| p.id)
        .find(|&p| p != me && crate::answers::opinion::of(me, p, asker, &ground).kin.is_none())
        .expect("one who is not kin");
    for (to, liking, trust) in [(asker, 30, 60), (whom, 40, 40)] {
        let r = soc.minds.relation(me, to);
        soc.minds.adjust(me, to, 70 - i16::from(r.familiarity), liking - i16::from(r.liking), trust - i16::from(r.trust));
    }
    Town { sim, soc, projects: Projects::new(), stands, me, asker, whom }
}

impl Town {
    fn name(&self) -> String {
        self.sim.world().people[self.whom.index()].name.clone()
    }

    fn with<R>(&self, f: impl FnOnce(&Ask) -> R) -> R {
        let g = Ground { sim: &self.sim, soc: &self.soc, needs: None, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] };
        f(&Ask { me: self.me, asker: self.asker, now: self.sim.now(), reg: lingua::marks::Register::Plain, g: &g })
    }

    /// The question, with the person asked about for its name.
    fn asked(&self, nodes: &str) -> Message {
        let mut m = Message::parse(&format!("mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | {nodes} | names X")).expect("a message");
        m.names[0] = self.name();
        m
    }

    fn said(&self, m: &Message, focus: Option<PersonId>) -> String {
        let p = self.with(|a| super::view::answer(a, m, focus)).expect("an answer");
        crate::test_tongue::tongue().realize(&p, &LanguageContext::everything()).text
    }
}

#[test]
fn do_you_trust_him_is_answered_from_the_trust() {
    let t = town();
    let m = t.asked("n0 Ev Trust agent:n1 patient:n2 t:now | n1 En addressee | n2 En name:0");
    assert_eq!(t.with(|a| super::view::words(a, &m, None)), Some(Response::Trusts { name: t.name(), yes: true }));
}

#[test]
fn are_you_two_friends_is_about_the_two() {
    let t = town();
    let m = t.asked("n0 Ev Be theme:n1 quality:n2 side:n3 t:now a:state | n1 En addressee | n2 En D Friend | n3 En name:0");
    let said = t.said(&m, None);
    assert!(said.contains("friend") && said.contains(&t.name()), "{said}");
}

#[test]
fn friends_with_nobody_named_is_about_the_one_spoken_of() {
    let t = town();
    let m = t.asked("n0 Ev Be theme:n1 quality:n2 side:n3 t:now a:state | n1 En addressee | n2 En D Friend | n3 En unknown");
    let said = t.said(&m, Some(t.whom));
    assert!(said.contains("friend") && said.contains(&t.name()), "{said}");
    assert!(t.with(|a| super::view::answer(a, &m, None)).is_none(), "nobody in focus");
}

#[test]
fn a_quality_of_a_known_person_is_an_opinion_not_a_fact() {
    let t = town();
    let m = t.asked("n0 Ev Be theme:n1 quality:n2 t:now | n1 En name:0 | n2 En D Good");
    let said = t.said(&m, None);
    assert!(said.starts_with("I think") && said.contains(&t.name()) && said.contains("good"), "{said}");
}
