//! Tests of what is asked of the trade of the one asked (packet NT7).

use super::*;
use crate::project::Projects;
use crate::reply::Trade;
use crate::speech::{resident_stands, Ground};
use crate::test_tongue::tongue;
use kernel::{PersonId, Unit};
use lingua::speech_plan::LanguageContext;
use overmind::{Persona, Society};
use sim::Sim;
use world::things::Stand;
use world::{Params, Pos, Sheet, Skill, Temperament};

struct Town {
    sim: Sim,
    soc: Society,
    projects: Projects,
    stands: Vec<Stand>,
}

/// A town whose first resident has the trade given.
fn town(trade: &str) -> Town {
    let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
    world.people[0].trade = trade.into();
    let sim = Sim::new(world);
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let soc = Society::from_world(sim.world(), persona, sim.now());
    let mut stands = resident_stands(&sim);
    stands.push(Stand::outdoors(PersonId(sim.world().people.len() as u32), Pos::new(0, 0)));
    Town { sim, soc, projects: Projects::new(), stands }
}

/// What the first resident says to a question written as its message.
fn said(t: &Town, question: &str) -> Option<String> {
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let tr = Trade::OLD;
    let q = Query { me: t.sim.world().people[0].id, asker: PersonId(t.sim.world().people.len() as u32), now: t.sim.now(), g: &g, tr: &tr };
    let m = Message::parse(question).expect("a message");
    let (first, more, _) = about_own(&q, &m, Register::Plain)?;
    let cx = LanguageContext::everything();
    Some(std::iter::once(first).chain(more).map(|p| tongue().realize(&p, &cx).text).collect::<Vec<_>>().join(" "))
}

const CAN_MAKE_A_BARREL: &str = "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Make agent:n1 theme:n2 t:now m:can | n1 En addressee | n2 En D Barrel";

#[test]
fn the_cooper_makes_barrels_and_says_so() {
    let said = said(&town("cooper"), CAN_MAKE_A_BARREL).expect("an answer");
    assert!(said.contains("can make") && said.contains("barrel") && !said.contains("can't"), "{said}");
}

#[test]
fn a_weaver_names_the_loom_and_the_wool() {
    let t = town("weaver");
    let tools = said(&t, "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Use agent:n1 theme:n2 t:now | n1 En addressee | n2 En asked").expect("the tools");
    assert!(tools.contains("loom"), "{tools}");
    let stuff = said(&t, "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Make agent:n1 source:n2 t:now | n1 En addressee | n2 En asked").expect("the materials");
    assert!(stuff.contains("wool"), "{stuff}");
}

#[test]
fn a_clerk_asked_what_a_clerk_does_speaks_of_itself() {
    let said = said(&town("clerk"), "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Do agent:n1 theme:n2 t:now | n1 En D Clerk | n2 En asked").expect("an answer");
    assert!(said.starts_with("I ") && !said.contains("clerk"), "{said}");
}

#[test]
fn who_buys_is_told_from_memory_or_not_at_all() {
    // no memory is lent, so there is nothing to tell
    let q = "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Buy agent:n1 source:n2 t:now | n1 En asked | n2 En addressee";
    assert_eq!(said(&town("cooper"), q), None);
}

#[test]
fn every_result_of_a_trades_activity_is_a_ware_it_makes() {
    let g = graph();
    for act in g.activities() {
        let (Some(doer), Some(result)) = (g.doer(act), g.fixed(act, "result")) else { continue };
        assert!(made_by_trade(g, doer, result), "{} does not make what {} gives", g.node(doer).id, g.node(act).id);
    }
}
