//! Card F253 (R5.1, S4.4): the retry of a wage the stores could not pay. A wage is asked again only for a task the
//! morning's `done` list names and only while it is owed; a payment that was made leaves the debt, so the same task named
//! again pays nothing, and two debts to one hand for the same sum are two payments, each once. Whether a debt is still
//! valid (its task still taken) is the chain's check (`Chain::day`, with `chain::tests::delivery`); the treasury pays what it
//! is asked about and owes. Written by reading the source; not compiled or run.

use super::*;
use crate::ledger::Entry;
use kernel::Unit;
use overmind::leader::Character;
use overmind::Persona;
use sim::Sim;
use world::{Params, Sheet, Skill, Temperament};

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

fn town() -> (Treasury, Leadership, Life, Society, Board) {
    let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
    let board = Board::on_square(&world);
    let sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona(), sim.now());
    let mut life = Life::new(&sim, &mut soc);
    life.set_living(&sim);
    life.one_purse(&mut soc);
    let lead = Leadership::new(&soc, Character::default()).unwrap();
    (Treasury::new(), lead, life, soc, board)
}

fn wages(life: &Life, hand: PersonId) -> Vec<u32> {
    life.living().unwrap().ledger.entries().iter()
        .filter_map(|e| match e { Entry::Pay { to, why, coins, .. } if *why == WHY_WAGE && *to == Account::Person(hand) => Some(*coins), _ => None })
        .collect()
}

#[test]
fn a_debt_waits_for_its_task_to_be_reported_done_however_well_the_stores_are_filled() {
    let (mut tr, mut lead, mut life, mut soc, mut board) = town();
    let hand = PersonId(3);
    tr.owed.push((1, hand, 50));
    life.living_mut().unwrap().ledger.mint(tr.account, 500, WHY_STORE);
    for day in 0..3 {
        tr.day(&mut lead, &mut life, &mut soc, &mut board, day, &[]);
    }
    assert!(wages(&life, hand).is_empty(), "nothing reported done, nothing paid");
    assert_eq!(tr.owed, vec![(1, hand, 50)]);
    tr.day(&mut lead, &mut life, &mut soc, &mut board, 3, &[7]);
    assert!(wages(&life, hand).is_empty(), "a task nobody owes a wage for pays nothing");
    tr.day(&mut lead, &mut life, &mut soc, &mut board, 4, &[1]);
    assert_eq!(wages(&life, hand), vec![50]);
    assert!(tr.owed.is_empty());
}

#[test]
fn two_debts_to_one_hand_for_the_same_sum_are_two_payments_and_a_closed_one_is_not_paid_again() {
    let (mut tr, mut lead, mut life, mut soc, mut board) = town();
    let hand = PersonId(3);
    tr.owed.push((1, hand, 50));
    tr.owed.push((2, hand, 50));
    life.living_mut().unwrap().ledger.mint(tr.account, 50, WHY_STORE);
    tr.day(&mut lead, &mut life, &mut soc, &mut board, 0, &[1, 2]);
    assert_eq!(wages(&life, hand), vec![50], "the stores held for one wage: one is paid, the other stays owed");
    assert_eq!(tr.owed.len(), 1, "{:?}", tr.owed);
    let open = tr.owed[0].0;
    life.living_mut().unwrap().ledger.mint(tr.account, 200, WHY_STORE);
    tr.day(&mut lead, &mut life, &mut soc, &mut board, 1, &[1, 2, 1, 2]);
    assert_eq!(wages(&life, hand), vec![50, 50], "each debt paid once, the closed one not replayed (task {open} was the open one)");
    assert!(tr.owed.is_empty());
    tr.day(&mut lead, &mut life, &mut soc, &mut board, 2, &[1, 2]);
    assert_eq!(wages(&life, hand).len(), 2, "both closed: naming them again pays nothing");
    life.living().unwrap().reconcile().unwrap();
}
