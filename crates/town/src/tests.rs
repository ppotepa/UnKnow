//! Tests of the town's social life without a window.

use crate::*;
use kernel::{PersonId, Unit};
use overmind::{Persona, Society};
use sim::Sim;
use world::social::deed;
use world::{beast, Params, Ref, Sheet, Skill, Temperament, Thing, Verb};

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

/// A small town with a wild, its people and their life, at 06:00.
fn town(seed: u64) -> (Sim, Society, Board, Life) {
    let world = genesis::generate(&Params { seed, size: 44, people: 16 });
    let board = Board::on_square(&world);
    let sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona(), sim.now());
    let life = Life::new(&sim, &mut soc);
    (sim, soc, board, life)
}

/// Runs whole minutes as the binaries do; gives every report.
fn run(sim: &mut Sim, soc: &mut Society, board: &mut Board, life: &mut Life, minutes: u32) -> Vec<Report> {
    let mut all = Vec::new();
    for _ in 0..minutes {
        sim.advance(60);
        let mut timed = Vec::new();
        sim.drain_timed(&mut timed);
        let mut cx = Ctx { sim, soc, board };
        for t in &timed {
            all.extend(life.happening(t, None, &mut cx).reports);
        }
        all.extend(life.tick(&mut cx));
        if cx.sim.now().day() > cx.board.day && cx.sim.now().hour() >= 6 {
            all.extend(life.morning(&mut cx));
        }
    }
    all
}

fn names(sim: &Sim) -> SpeechNames<'_> {
    SpeechNames { world: sim.world() }
}

#[test]
fn each_person_has_their_own_vector_from_temperament_and_seed() {
    let t = persona().temperament;
    let a = Vector::of(&t, 1, PersonId(0));
    assert_eq!(a, Vector::of(&t, 1, PersonId(0)));
    assert_ne!(a, Vector::of(&t, 1, PersonId(1)));
    assert!(a.weight.iter().all(|&w| w <= 100) && a.bias.iter().all(|&b| (-10..=10).contains(&b)));
}

#[test]
fn an_attack_on_oneself_presses_on_safety_most() {
    let (sim, soc, _, _) = town(1);
    let who = PersonId(2);
    let f = attack_frame(&sim, beast::BOAR, who, sim.world().places[0].entry, sim.now().day() as u32);
    let p = press(who, &f, &sim, &soc);
    assert!(p[Drive::Safety as usize] >= 70, "{p:?}");
    assert!(p[Drive::Safety as usize] > p[Drive::Curiosity as usize]);
    assert_eq!(threat(&f), 100);
}

#[test]
fn intents_are_spelt_in_one_line() {
    let (sim, _, _, _) = town(1);
    let n = names(&sim);
    let f = deed(Verb::Attack, PersonId(1), Ref::Person(PersonId(2)), Thing::None, sim.world().places[0].id, 60);
    let warn = Intent::Warn { claim: f };
    assert!(warn.spell(&n).starts_with("warn kin attack("), "{}", warn.spell(&n));
    let avoid = Intent::Avoid { place: sim.world().places[0].id, until: 64 };
    assert!(avoid.spell(&n).starts_with("avoid ") && avoid.spell(&n).ends_with(" until:d64"), "{}", avoid.spell(&n));
    assert_eq!(Intent::Nothing.spell(&n), "nothing");
}

#[test]
fn rules_choose_nothing_alone_when_nothing_presses() {
    let t = persona().temperament;
    let f = deed(Verb::Attack, PersonId(1), Ref::Person(PersonId(2)), Thing::None, kernel::PlaceId(0), 60);
    let w = Weighing { who: PersonId(0), frame: f, press: [0; 5], pressure: [50; 5], vector: Vector::of(&t, 1, PersonId(0)), options: vec![Intent::Post { claim: f }, Intent::Nothing], own: false, roll: 7 };
    let c = Rules.choose(&w);
    assert_eq!(c.len(), 1);
    assert_eq!(c[0].intent, Intent::Nothing);
}

#[test]
fn the_same_seed_gives_the_same_life() {
    let go = || {
        let (mut sim, mut soc, mut board, mut life) = town(3);
        let reports = run(&mut sim, &mut soc, &mut board, &mut life, 2 * 24 * 60);
        (reports.len(), life.hash(), soc.hash(), sim.hash())
    };
    let a = go();
    assert!(a.0 > 100);
    assert_eq!(a, go());
}

#[test]
fn people_form_intents_and_some_carry_them_out() {
    let (mut sim, mut soc, mut board, mut life) = town(1);
    let reports = run(&mut sim, &mut soc, &mut board, &mut life, 3 * 24 * 60);
    let intents = reports.iter().filter(|r| matches!(r.what, What::Intent { .. })).count();
    let acts = reports.iter().filter(|r| matches!(r.what, What::Act(_))).count();
    assert!(intents > 10 && acts > 5, "{intents} intents, {acts} acts");
    let mut marks: Vec<u32> = reports.iter().map(|r| r.mark).collect();
    let n = marks.len();
    marks.dedup();
    assert_eq!(marks.len(), n, "each report has its own mark");
}
