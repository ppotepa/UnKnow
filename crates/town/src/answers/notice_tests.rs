//! The notice board as anyone may be pointed to it. Written by reading the source; not compiled or run.

use super::*;
use crate::answers::news::{tell as tell_news, Want};
use crate::project::Projects;
use crate::request::Request;
use crate::speech::resident_stands;
use kernel::{GameTime, PersonId, Unit};
use lingua::marks::Register;
use lingua::speech_plan::LanguageContext;
use overmind::{Persona, Society};
use sim::Sim;
use world::{Params, Sheet, Skill, Temperament};

fn up() -> (Sim, Society, Life) {
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let sim = Sim::new(genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() }));
    let mut soc = Society::from_world(sim.world(), persona, sim.now());
    let life = Life::new(&sim, &mut soc);
    (sim, soc, life)
}

fn boar_request(author: PersonId, backer: PersonId) -> Request {
    let want = know::claim::Claim::from_gist(&world::Gist::new("Kill").patient(world::Who::Beast(world::beast::BOAR)));
    Request { id: 1, want, author, backers: vec![(author, 8), (backer, 5)], day: 70, mark: 0, terms: Vec::new(), done: None, by: None, lapsed: false, false_claim: false, gone: None }
}

fn tell(sim: &Sim, soc: &Society, life: &Life, me: PersonId, asker: PersonId, w: Want) -> String {
    let projects = Projects::new();
    let g = Ground { sim, soc, living: None, projects: &projects, stands: resident_stands(sim), quote: None, requests: life.requests() };
    let a = Ask { me, asker, now: GameTime(70 * 86_400 + 40_000), reg: Register::Plain, g: &g, mentioned: &[] };
    crate::answer::old_composer();
    let mut every = lingua::concepts::Concept::every();
    every.sort();
    every.dedup();
    let cx = LanguageContext { knows: every.clone(), says: every, ..LanguageContext::everything() };
    crate::test_tongue::tongue().realize(&tell_plan(&a, w), &cx).text
}

fn tell_plan(a: &Ask, w: Want) -> lingua::speech_plan::SpeechPlan {
    tell_news(a, w)
}

#[test]
fn a_resident_who_backs_nothing_still_says_what_is_on_the_board() {
    let (sim, soc, mut life) = up();
    assert!(sim.trouble().is_some(), "the boar is up");
    let (author, backer, third, asker) = (PersonId(0), PersonId(1), PersonId(2), PersonId(sim.world().people.len() as u32));
    assert_eq!(tell(&sim, &soc, &life, third, asker, Want::Board), "I don't know.", "an empty board");
    life.requests.push(boar_request(author, backer));
    // before: "I don't know." from everyone who did not back it
    assert_eq!(tell(&sim, &soc, &life, third, asker, Want::Board), "Someone should kill the boar.");
}

#[test]
fn a_done_request_is_not_on_the_board() {
    let (sim, soc, mut life) = up();
    let asker = PersonId(sim.world().people.len() as u32);
    let mut r = boar_request(PersonId(0), PersonId(1));
    r.done = Some(1);
    life.requests.push(r);
    assert_eq!(tell(&sim, &soc, &life, PersonId(2), asker, Want::Board), "I don't know.");
    assert_eq!(life.notice_hint(&sim), None);
}

#[test]
fn the_hint_is_the_id_of_the_first_open_request() {
    let (sim, _soc, mut life) = up();
    assert_eq!(life.notice_hint(&sim), None);
    life.requests.push(boar_request(PersonId(0), PersonId(1)));
    assert_eq!(life.notice_hint(&sim), Some(1));
}

#[test]
fn work_is_sought_and_the_posted_request_is_named_though_nobody_here_backs_it() {
    let (sim, soc, mut life) = up();
    let asker = PersonId(sim.world().people.len() as u32);
    life.requests.push(boar_request(PersonId(0), PersonId(1)));
    let projects = Projects::new();
    let g = Ground { sim: &sim, soc: &soc, living: None, projects: &projects, stands: resident_stands(&sim), quote: None, requests: life.requests() };
    let tr = crate::reply::Trade { intent: true, ..crate::reply::Trade::OLD };
    // a resident who backs nothing and knows no backer (one who is a hand short elsewhere speaks of that first)
    let said = (2..14).map(PersonId).filter_map(|me| crate::reply::work_step(me, asker, &g, &tr, Register::Plain)).filter_map(|p| p.utt.content).collect::<Vec<_>>();
    assert!(said.iter().any(|c| c.pred == lingua::concepts::Concept::Kill), "a posted deed is named to a seeker: {said:?}");
    assert!(said.iter().all(|c| !(c.pred == lingua::concepts::Concept::Have && c.neg)), "none says only that there is no work while one is posted");
}

#[test]
fn the_board_is_not_pointed_at_to_the_one_who_wrote_it_and_says_its_reward_to_another() {
    let (sim, soc, mut life) = up();
    life.requests.push(boar_request(PersonId(0), PersonId(1)));
    let projects = Projects::new();
    let g = Ground { sim: &sim, soc: &soc, living: None, projects: &projects, stands: resident_stands(&sim), quote: None, requests: life.requests() };
    assert!(posted_for(&g, PersonId(0)).is_none(), "the author is not told of their own notice");
    let stranger = PersonId(sim.world().people.len() as u32);
    let a = Ask { me: PersonId(2), asker: stranger, now: GameTime(70 * 86_400 + 40_000), reg: Register::Plain, g: &g, mentioned: &[] };
    let line = board_line(&a).expect("a posted deed");
    assert_eq!(board_pay(&a, &line).and_then(|p| p.utt.content).and_then(|c| c.coins), Some(13));
}

#[test]
fn a_resident_who_knows_the_square_says_where_the_board_stands_after_the_deed() {
    let (sim, soc, mut life) = up();
    life.requests.push(boar_request(PersonId(0), PersonId(1)));
    let projects = Projects::new();
    let g = Ground { sim: &sim, soc: &soc, living: None, projects: &projects, stands: resident_stands(&sim), quote: None, requests: life.requests() };
    let stranger = PersonId(sim.world().people.len() as u32);
    let a = Ask { me: PersonId(2), asker: stranger, now: GameTime(70 * 86_400 + 40_000), reg: Register::Plain, g: &g, mentioned: &[] };
    let line = board_line(&a).expect("a posted deed");
    let at = board_where(&a, &line).and_then(|p| p.utt.content).expect("where it stands");
    assert_eq!(at.pred, Concept::Be);
    assert!(board_where(&a, &board_pay(&a, &line).expect("pay")).is_none(), "only after the deed line itself");
}
