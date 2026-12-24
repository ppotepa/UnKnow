use super::*;
use crate::Board;
use overmind::{Persona, Society};
use sim::Sim;
use world::{Params, Sheet, Skill, Temperament};

fn town() -> (Sim, Society, Board, Life) {
    let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
    let board = Board::on_square(&world);
    let sim = Sim::new(world);
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let mut soc = Society::from_world(sim.world(), persona, sim.now());
    let mut life = Life::new(&sim, &mut soc);
    life.set_affect(true, &mut soc);
    (sim, soc, board, life)
}

fn housemates(sim: &Sim) -> (PersonId, PersonId) {
    let people = &sim.world().people;
    people.iter().flat_map(|a| people.iter().map(move |b| (a, b))).find(|(a, b)| a.id < b.id && a.home == b.home).map(|(a, b)| (a.id, b.id)).expect("housemates")
}

fn liking(soc: &Society, a: PersonId, b: PersonId) -> i16 {
    i16::from(soc.minds.relation(a, b).liking)
}

#[test]
fn two_calm_talks_in_a_day_count_once() {
    let (mut sim, mut soc, mut board, mut life) = town();
    let (a, b) = housemates(&sim);
    let was = soc.minds.relation(a, b);
    let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
    life.talk_on(a, b, 3, &mut cx);
    let once = cx.soc.minds.relation(a, b);
    life.talk_on(b, a, 3, &mut cx);
    assert_eq!(cx.soc.minds.relation(a, b), once);
    assert!(once.familiarity == was.familiarity + 1 || was.familiarity == 100);
}

#[test]
fn a_calm_meeting_after_a_quarrel_gives_back_half() {
    let (mut sim, mut soc, mut board, mut life) = town();
    let (a, b) = housemates(&sim);
    soc.minds.adjust(a, b, 30, 40, 0);
    soc.minds.adjust(b, a, 30, 40, 0);
    let before = liking(&soc, a, b);
    let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
    life.quarrel_on(a, b, 3, &mut cx);
    let low = liking(cx.soc, a, b);
    assert!(low < before);
    life.quarrel_on(a, b, 3, &mut cx);
    assert_eq!(liking(cx.soc, a, b), low, "one quarrel a day costs liking");
    life.talk_on(a, b, 3, &mut cx);
    assert_eq!(liking(cx.soc, a, b), low, "not on the day of the quarrel");
    life.talk_on(a, b, 6, &mut cx);
    assert!(liking(cx.soc, a, b) >= low + (before - low) / 2);
    assert!(life.take().iter().any(|r| matches!(&r.what, What::Deed { text, .. } if text.starts_with("made up"))));
}

#[test]
fn a_quarrel_a_week_does_not_wear_out_housemates_who_meet_daily() {
    let (mut sim, mut soc, mut board, mut life) = town();
    let (a, b) = housemates(&sim);
    soc.minds.adjust(a, b, 40, 40, 0);
    soc.minds.adjust(b, a, 40, 40, 0);
    let start = liking(&soc, a, b);
    let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
    for day in 0..60 {
        if day % 7 == 0 {
            life.quarrel_on(a, b, day, &mut cx);
        }
        life.talk_on(a, b, day, &mut cx);
    }
    assert!(liking(cx.soc, a, b) >= start - 10 && liking(cx.soc, b, a) >= start - 10);
}
