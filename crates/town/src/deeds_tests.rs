use super::*;
use crate::{Board, What};
use overmind::{Persona, Society};
use sim::Sim;
use world::{About, Params, Sheet, Skill, Temperament};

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

fn holds_of(soc: &Society, who: PersonId, verb: &str) -> Vec<Option<PersonId>> {
    soc.minds.held_of(who).iter().filter(|h| h.claim.gist().verb == verb).map(|h| h.claim.gist().doer()).collect()
}

#[test]
fn an_owner_without_a_witness_does_not_know_who() {
    let (mut sim, mut soc, mut board, mut life) = town();
    let (thief, owner) = (PersonId(0), PersonId(1));
    let place = sim.world().person(owner).home;
    let at = sim.world().place(place).entry;
    let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
    let claim = tell::theft(Who::Person(thief), owner, world::things::Kind::Loaf, place, 0).unwrap();
    let deed = Deeded { claim, at, place, event: None, text: "theft".into() };
    assert!(life.tell_deed(&deed, Parties { doer: Some(thief), wronged: None, onlookers: Vec::new(), goods: None }, &mut cx).is_empty());
    assert_eq!(holds_of(cx.soc, thief, "Steal"), [Some(thief)]);
    assert!(holds_of(cx.soc, owner, "Steal").is_empty());
    let blind = tell::theft(Who::Someone, owner, world::things::Kind::Loaf, place, 0).unwrap();
    life.own_belief(owner, &blind, &mut cx);
    assert_eq!(holds_of(cx.soc, owner, "Steal"), [None]);
}

#[test]
fn an_insult_is_held_by_both_and_the_same_seed_gives_the_same_deed() {
    let run = || {
        let (mut sim, mut soc, mut board, mut life) = town();
        let at = sim.world().places[0].entry;
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        life.befall(ShockKind::Insult, at, None, &mut cx);
        life.befall(ShockKind::Fright, at, None, &mut cx);
        life.take();
        (cx.soc.minds.hash(), life.hash())
    };
    assert_eq!(run(), run());
}

#[test]
fn a_debt_is_paid_at_a_meeting_and_held_no_longer() {
    let (mut sim, mut soc, mut board, mut life) = town();
    let (debtor, creditor) = (PersonId(0), PersonId(1));
    let gist = world::Gist::new("Owe").agent(Who::Person(debtor)).patient(Who::Person(creditor)).thing(world::Stuff::Coins(3));
    let claim = know::claim::Claim::from_gist(&gist);
    life.set_living(&sim);
    life.living.as_mut().unwrap().ledger.mint(crate::ledger::Account::Person(debtor), 100, 0);
    let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
    life.own_belief(creditor, &claim, &mut cx);
    for minute in 0..400 {
        cx.sim.advance(60);
        life.good_turn(debtor, creditor, &mut cx);
        if cx.soc.minds.held(creditor, &claim).is_none() {
            return;
        }
        assert!(minute < 399, "never paid");
    }
}

#[test]
fn a_good_turn_comes_at_most_once_a_day() {
    let (mut sim, mut soc, mut board, mut life) = town();
    let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
    for a in 0..16 {
        for b in (a + 1)..16 {
            life.good_turn(PersonId(a), PersonId(b), &mut cx);
        }
    }
    let turns = life.take().iter().filter(|r| matches!(&r.what, What::Deed { text, .. } if text == "aid" || text == "gift")).count();
    assert!(turns <= 1, "{turns}");
}

#[test]
fn a_broken_tool_has_its_claim() {
    let claim = tell::broke(PersonId(0), world::things::Kind::Axe, 1).expect("the legend names it");
    assert_eq!(claim.gist().verb, "Break");
    assert_eq!(claim.gist().doer(), Some(PersonId(0)));
}
