//! Card F146 (R5.1, S4.4): what a resident can say of a wage and of a carried errand, from its own evidence only.
//! `paid` reads the receipts of the chain and the wages still owed; `delivered` reads the tries of the hand. Every status
//! is shown for one hand and shown again for the others (author, outsider, another hand), so that no evidence of one
//! resident answers for another. Written by reading the source; not compiled or run.

use super::*;
use crate::chain::receipt::Receipt;
use crate::chain::delivery::Delivery;
use kernel::{PlaceId, Unit};
use overmind::leader::Character;
use overmind::Persona;
use sim::Sim;
use world::{Params, Sheet, Skill, Temperament};

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

fn chain() -> Chain {
    let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
    let sim = Sim::new(world);
    let soc = overmind::Society::from_world(sim.world(), persona(), sim.now());
    Chain::new(&soc, Character::default()).expect("a town with a leader")
}

fn task(id: u32, author: u32, state: TaskState, known: How) -> Task {
    Task { id, what: Deed::Bring, author: PersonId(author), recipient: None, wage: None, deadline: None, state, known, issuer: None }
}

const HAND: PersonId = PersonId(2);
const OTHER: PersonId = PersonId(3);

fn receipt(task: u32, payee: PersonId, coins: u32, day: u32, entry: usize) -> Receipt {
    Receipt { task, payee, coins, day, entry }
}

fn delivery(task: u32, hand: PersonId, requested: u16, moved: u16, with_goods: bool) -> Delivery {
    let goods = with_goods.then_some((Kind::Grain, PlaceId(0)));
    Delivery { task, day: 3, hand, goods, requested, moved, from: None, lack: None, entries: (0, 0) }
}

#[test]
fn a_wage_is_received_only_by_the_payee_of_a_receipt_for_that_task() {
    let mut c = chain();
    let t = task(1, 1, TaskState::Done, How::TakesPart);
    assert_eq!(paid(HAND, &t, &c), Paid::NoRecord, "no receipt and nothing owed");
    c.receipts.push(receipt(1, HAND, 30, 2, 5));
    assert_eq!(paid(HAND, &t, &c), Paid::Received(30));
    assert_eq!(paid(OTHER, &t, &c), Paid::NoRecord, "another resident was not the payee");
    assert_eq!(paid(PersonId(1), &t, &c), Paid::NoRecord, "the author did not receive the hand's wage");
    assert_eq!(paid(HAND, &task(9, 1, TaskState::Done, How::TakesPart), &c), Paid::NoRecord, "the receipt is for another task");
}

#[test]
fn a_wage_still_owed_to_the_hand_for_the_task_is_not_yet_and_only_for_that_hand() {
    let mut c = chain();
    let t = task(1, 1, TaskState::Taken(HAND), How::TakesPart);
    c.treasury.owed.push((1, HAND, 40));
    assert_eq!(paid(HAND, &t, &c), Paid::NotYet);
    assert_eq!(paid(OTHER, &t, &c), Paid::NoRecord, "the stores owe nothing to another resident for it");
    assert_eq!(paid(HAND, &task(2, 1, TaskState::Taken(HAND), How::TakesPart), &c), Paid::NoRecord, "owed for task 1, not for task 2");
    c.treasury.owed.clear();
    assert_eq!(paid(HAND, &t, &c), Paid::NoRecord, "a wage that is no longer owed (taken back) is no record of being paid");
}

#[test]
fn a_receipt_outranks_a_debt_that_is_still_listed_and_the_latest_receipt_of_a_retry_answers() {
    let mut c = chain();
    let t = task(1, 1, TaskState::Done, How::TakesPart);
    c.treasury.owed.push((1, HAND, 40));
    c.receipts.push(receipt(1, HAND, 30, 2, 5));
    assert_eq!(paid(HAND, &t, &c), Paid::Received(30), "paid, whatever else is listed");
    c.receipts.push(receipt(1, HAND, 35, 4, 9));
    assert_eq!(paid(HAND, &t, &c), Paid::Received(35), "the newest receipt answers");
}

#[test]
fn a_carried_errand_is_told_by_its_own_hand_whole_partial_or_not_at_all() {
    let mut c = chain();
    let t = task(1, 1, TaskState::Taken(HAND), How::TakesPart);
    assert_eq!(delivered(HAND, &t, &c), Delivered::NotYet, "taken and nothing carried");
    c.deliveries.push(delivery(1, HAND, 6, 0, true));
    assert_eq!(delivered(HAND, &t, &c), Delivered::NotYet, "a try that moved nothing has not landed");
    c.deliveries.push(delivery(1, HAND, 6, 2, true));
    assert_eq!(delivered(HAND, &t, &c), Delivered::Carried { day: 3, goods: Some(Kind::Grain), requested: 6, moved: 2 }, "partial");
    assert_eq!(delivered(OTHER, &t, &c), Delivered::NoRecord, "another resident carried nothing");
    assert_eq!(delivered(PersonId(1), &t, &c), Delivered::NoRecord, "the author carried nothing");
}

#[test]
fn a_deed_with_no_goods_lands_with_the_deed_alone() {
    let mut c = chain();
    let t = task(1, 1, TaskState::Done, How::TakesPart);
    c.deliveries.push(delivery(1, HAND, 0, 0, false));
    assert_eq!(delivered(HAND, &t, &c), Delivered::Carried { day: 3, goods: None, requested: 0, moved: 0 });
}

#[test]
fn a_hand_whose_tries_the_chain_no_longer_keeps_has_no_record_of_a_done_task() {
    let c = chain();
    let t = task(1, 1, TaskState::Done, How::TakesPart);
    assert_eq!(delivered(HAND, &t, &c), Delivered::NoRecord, "done, but the tries are gone: not `not yet`");
    assert_eq!(paid(HAND, &t, &c), Paid::NoRecord);
}
