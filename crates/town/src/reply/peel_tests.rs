use super::*;
use kernel::Unit;
use lingua::speech_plan::LanguageContext;
use crate::test_tongue::tongue;
use overmind::{Persona, Society};
use world::things::Stand;
use world::{Params, Pos, Sheet, Skill, Temperament};

/// What resident 0 says, part by part, to a line of the player, with `peel` on.
fn says(line: &str) -> Vec<String> {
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
    tongue().apply(&lingua::bridge::Switches { peel: Some(true), ..Default::default() });
    let analysis = tongue().analyze(line, &LanguageContext::everything());
    let tr = Trade { organic: true, intent: true, peel: true, ..Trade::OLD };
    let mut ctx = know::context::Context::new(1);
    ctx.owner = Some(asker);
    let turn = respond(PersonId(0), &analysis, &mut ctx, &g, sim.now(), 0, &tr);
    tongue().apply(&lingua::bridge::Switches { peel: Some(false), ..Default::default() });
    turn.expect("an answer").parts.iter().map(|p| tongue().realize(&p.said.plan, &LanguageContext::everything()).text).collect()
}

#[test]
fn who_are_you_names_the_trade_first_and_then_the_name_or_why_not() {
    let said = says("Who are you?");
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].starts_with("I am ") || said[0].starts_with("I work at "), "{said:?}");
    assert!(!said[1].is_empty(), "{said:?}");
    // the name asked for as a name is one sentence, as before
    assert_eq!(says("What is your name?").len(), 1);
}

#[test]
fn a_question_about_a_habit_is_answered_and_the_routine_is_not_the_trade() {
    for line in ["Do you work every day?", "What do you usually do?", "Do you go to the mill every day?"] {
        let said = says(line);
        assert!(!said.is_empty() && said.iter().all(|s| s != "What?"), "{line}: {said:?}");
    }
    let said = says("What do you usually do?");
    assert!(!said[0].starts_with("I am a"), "{said:?}");
}
