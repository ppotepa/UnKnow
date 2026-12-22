//! Answers to an introduction and to questions about oneself (card H3).

use super::*;
use kernel::Unit;
use lingua::marks::Time;
use lingua::speech_plan::LanguageContext;
use crate::test_tongue::tongue;
use overmind::{Persona, Society};
use world::things::Stand;
use world::{Evidence, Params, Pos, Sheet, Skill, Temperament};

use crate::player_facts::{Fact, Kind, Said};

/// A fact the visitor told of themself, first-hand and held at 70 per cent.
fn told(kind: Kind, text: &str, concept: Option<Concept>, teller: PersonId, now: GameTime) -> Fact {
    Fact {
        said: Said { kind, pred: None, concept, text: text.to_string(), time: Time::None },
        percent: 70,
        evidence: Evidence::Told,
        teller,
        hops: 1,
        acquired: now,
        voiced: false,
    }
}

/// The name of resident 0, as the same seed generates it.
fn resident_name() -> String {
    genesis::generate(&Params { seed: 1, ..Params::default() }).people[0].name.clone()
}

/// What resident 0 says, part by part, to `line` of the visitor, with the facts `held` gives of the visitor.
/// Returns the words of each part and whether the reply is the introduction (`Deed::Named`).
fn answer(line: &str, intent: bool, held: fn(PersonId, GameTime) -> Vec<Fact>) -> (Vec<String>, bool) {
    answer_after(line, intent, held, None)
}

/// As `answer`, with `prev` the name the visitor gave before, as `PlayerFacts::superseded_name` gives it when the line replaced it.
fn answer_after(line: &str, intent: bool, held: fn(PersonId, GameTime) -> Vec<Fact>, prev: Option<&str>) -> (Vec<String>, bool) {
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
    let facts = held(asker, sim.now());
    let tr = Trade { organic: true, intent, peel: true, facts: &facts, prev_name: prev, ..Trade::OLD };
    let mut ctx = know::context::Context::new(1);
    ctx.owner = Some(asker);
    let turn = respond(PersonId(0), &analysis, &mut ctx, &g, sim.now(), 0, &tr);
    tongue().apply(&lingua::bridge::Switches { peel: Some(false), ..Default::default() });
    let turn = turn.expect("an answer");
    let named = matches!(turn.deed(), Some(Deed::Named));
    let words = turn.parts.iter().map(|p| tongue().realize(&p.said.plan, &LanguageContext::everything()).text).collect();
    (words, named)
}

/// The name told by the visitor: the one fact held of the name.
fn name_held(asker: PersonId, now: GameTime) -> Vec<Fact> {
    vec![told(Kind::Name, "Anna", None, asker, now)]
}

/// The visitor's origin held: "Where am I from?" is answered from it.
fn origin_held(asker: PersonId, now: GameTime) -> Vec<Fact> {
    vec![told(Kind::Origin, "Varn", None, asker, now)]
}

#[test]
fn introduction_answer_is_nice_to_meet_you() {
    // Not only with `intent` on: every organic profile answers an introduction.
    let (words, named) = answer("My name is Anna.", false, name_held);
    assert!(named, "{words:?}");
    assert!(words[0].starts_with("Nice to meet you"), "{words:?}");
}

#[test]
fn the_resident_gives_its_name_when_unknown() {
    let (words, named) = answer("My name is Anna.", true, name_held);
    assert!(named, "{words:?}");
    assert_eq!(words.len(), 2, "{words:?}");
    assert!(words[1].contains(&resident_name()), "{words:?}");
}

#[test]
fn a_second_name_is_said_back_and_the_old_one_is_not() {
    // As `PlayerFacts::replace` leaves it: the newer name is the one held, and the older one is `prev_name`.
    let (words, named) = answer_after("My name is Anna.", true, name_held, Some("Tomas"));
    assert!(!named, "{words:?}");
    assert_eq!(words.len(), 1, "{words:?}");
    assert_eq!(words[0], "Your name is Anna.", "{words:?}");
    assert!(!words[0].starts_with("Nice to meet you"), "{words:?}");
}

#[test]
fn you_are_a_baker_has_an_article() {
    let facts = vec![told(Kind::Trade, "", Some(Concept::Baker), PersonId(1), GameTime(0))];
    let said = told_trade(&facts, Register::Plain, |_| plan(Act::Assert, None, Certainty::DontKnow, Register::Plain));
    assert_eq!(tongue().realize(&said, &LanguageContext::everything()).text, "You are a baker.");
}

#[test]
fn where_am_i_from_answers_the_origin() {
    let (words, named) = answer("Where am I from?", true, origin_held);
    assert!(!named, "{words:?}");
    assert!(words.iter().any(|w| w.contains("Varn")), "{words:?}");
}
