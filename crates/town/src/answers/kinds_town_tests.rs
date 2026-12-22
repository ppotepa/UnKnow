//! Tests of what the town holds of a kind a reply has told of (`place::holdings`, after `kinds`): a trade, a kind of place,
//! a beast.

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

fn town() -> Town {
    let sim = Sim::new(genesis::generate(&Params { seed: 1, ..Params::default() }));
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let soc = Society::from_world(sim.world(), persona, sim.now());
    let mut stands = resident_stands(&sim);
    stands.push(Stand { who: PersonId(sim.world().people.len() as u32), place: None, tile: Pos::new(0, 0) });
    Town { sim, soc, projects: Projects::new(), stands }
}

/// What the town holds of the kind a line asks about, as resident `me` says it; none when nothing is added.
fn held(t: &Town, me: u32, line: &str) -> Option<String> {
    let g = Ground { sim: &t.sim, soc: &t.soc, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let tr = Trade::OLD;
    let q = crate::answers::query::Query { me: PersonId(me), asker: PersonId(t.sim.world().people.len() as u32), now: t.sim.now(), g: &g, tr: &tr };
    let cx = LanguageContext::everything();
    let m = tongue().heard(tongue().analyze(line, &cx).readings.first()?).0;
    let plan = crate::answers::place::holdings(&q, kind_told(&m)?, lingua::marks::Register::Plain)?;
    Some(tongue().realize(&plan, &cx).text)
}

#[test]
fn a_trade_is_told_with_its_holder_or_the_town_or_none() {
    let t = town();
    let world = t.sim.world();
    let smith = world.people.iter().find(|p| p.trade == "smith").expect("a smith in the town");
    let other = world.people.iter().find(|p| p.id != smith.id && p.trade != "smith").expect("another resident");
    // the smith says so of itself; one who knows no smith says the town has one
    assert_eq!(held(&t, smith.id.0, "What is a smith?").as_deref(), Some("I am the smith."));
    assert_eq!(held(&t, other.id.0, "What does a smith do?").as_deref(), Some("The town has a smith."));
    // a trade held by one the resident knows names them
    let said = held(&t, other.id.0, "What is a farmer?").expect("a farmer is told");
    assert!(world.people.iter().any(|p| p.trade == "farmer" && said.contains(&p.name)), "{said}");
    // a trade nobody of the town has
    let said = held(&t, other.id.0, "What is a baker?").expect("none is told");
    assert!(said.starts_with("The town doesn't have") && said.contains("baker"), "{said}");
}

#[test]
fn a_kind_of_place_is_told_by_its_nearest_place_and_a_beast_adds_nothing() {
    let t = town();
    let inn = t.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Tavern).expect("an inn");
    assert_eq!(held(&t, 0, "What is an inn?"), Some(format!("{} is an inn.", inn.name)));
    assert_eq!(held(&t, 0, "What is a wolf?"), None);
    assert_eq!(held(&t, 0, "What do wolves eat?"), None);
}
