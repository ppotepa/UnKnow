//! Card S4.3 (F148, F156, F158, investigation 3): a delivered task whose wage was refused is settled after the office has changed
//! hands. The exact coin and goods deltas are read from the ledger and the chain's records, and the hand, the issuer of the task,
//! the successor and an outsider are each asked on their own. Written without a run: none of these has been run yet.

use super::delivery::{paid_task, refused_wage, wage_coins_to, wages_to};
use super::*;
use crate::answers::tasks::{self, Paid};
use crate::ledger::Account;
use crate::treasury::{WHY_STORE, WHY_WAGE};
use overmind::leader::Character;

const DAY0: GameTime = GameTime(0);

/// Every wage entry of the ledger, from the stores to whoever: how many wages the town has paid in all.
fn all_wages(life: &Life) -> usize {
    life.living().unwrap().ledger.entries().iter().filter(|e| matches!(e, Entry::Pay { why, .. } if *why == WHY_WAGE)).count()
}

/// Coins that left the stores in the ledger entries from `from` on, and coins that came in.
fn stores_flow(chain: &Chain, life: &Life, from: usize) -> (u32, u32) {
    let acct = chain.treasury.account;
    life.living().unwrap().ledger.entries()[from..].iter().fold((0, 0), |(out, inn), e| match e {
        Entry::Pay { from, to, coins, .. } if *from == acct && *to != acct => (out + coins, inn),
        Entry::Pay { from, to, coins, .. } if *to == acct && *from != acct => (out, inn + coins),
        _ => (out, inn),
    })
}

/// A wage refused by the empty stores, the delivery made once, and then the office changes hands before the wage is paid.
/// The wage is paid by the next morning, once, from the stores to the hand and to nobody else, and no goods move again.
#[test]
fn a_wage_settled_after_the_office_changes_hands_moves_the_wage_once_and_no_goods() {
    let Run { mut chain, mut life, mut soc, mut board, world, .. } = run(2, 0, false);
    let first = chain.lead.leader.who;
    let next = chain.clone().change_leader(&soc, Character::from_neuroticism(10)).expect("another person can hold the office");
    let hand = world.people.iter().map(|p| p.id).find(|&p| p != first && p != next).unwrap();
    let outsider = world.people.iter().map(|p| p.id).find(|&p| ![first, next, hand].contains(&p)).expect("an outsider");
    let id = paid_task(&mut chain, &mut life, hand);
    let wage = chain.treasury.owed.iter().find(|o| o.0 == id).expect("a wage is reserved").2;
    refused_wage(&mut chain, &mut life, &mut soc, &mut board, &world, hand, id);

    // Standing before the office changes: delivered once, nothing paid, the payment pending.
    let done_of = |c: &Chain| c.log.iter().filter(|e| e.1 == Event::Done { task: id, who: hand }).count();
    let (moved, tries, dones, wages) = (chain.moved_for(id), chain.deliveries_of(id).count(), done_of(&chain), all_wages(&life));
    assert!(moved > 0 && tries >= 1 && dones == 1, "the delivery was made once: moved {moved}, tries {tries}, done {dones}");
    assert_eq!((wages_to(&life, hand), chain.awaiting_wage().contains(&id)), (0, true));
    assert!(chain.receipts.iter().all(|r| r.task != id), "no receipt for a wage that was refused");

    let second = chain.change_leader(&soc, Character::from_neuroticism(10)).expect("another leader");
    assert_eq!(second, next, "the probe and the change agree");
    let coins = |life: &Life, p: PersonId| life.living().unwrap().ledger.coins(Account::Person(p));
    let people: Vec<(PersonId, u32)> = world.people.iter().map(|p| (p.id, coins(&life, p.id))).collect();
    life.living_mut().unwrap().ledger.mint(chain.treasury.account, 400, WHY_STORE);
    chain.lead.leader.tax = 0;
    let (from, stores) = (life.living().unwrap().ledger.entries().len(), chain.treasury.coins(&life));
    chain.day(&world, &mut life, &mut soc, &mut board, 4, &LivingReport::default());

    // Exact deltas by owner: one wage entry, the hand gains it, the stores pay out exactly it, and nobody else is paid.
    assert_eq!(all_wages(&life), wages + 1, "one wage in all");
    assert_eq!((wages_to(&life, hand), wage_coins_to(&life, hand)), (1, wage));
    let (out, inn) = stores_flow(&chain, &life, from);
    assert_eq!(out, wage, "the stores paid out the wage and nothing else");
    assert_eq!(chain.treasury.coins(&life), stores + inn - out);
    for (p, before) in people.iter().filter(|(p, _)| ![first, second].contains(p)) {
        let gain = if *p == hand { wage } else { 0 };
        assert_eq!(coins(&life, *p), before + gain, "coins of {p:?}: only the hand gained, and by the wage");
    }
    // The goods did not move again, and the ledger holds one receipt for the one payment.
    assert_eq!((chain.moved_for(id), chain.deliveries_of(id).count(), done_of(&chain)), (moved, tries, dones));
    let mine: Vec<_> = chain.receipts.iter().filter(|r| r.task == id).copied().collect();
    assert_eq!(mine.len(), 1, "{mine:?}");
    assert_eq!((mine[0].payee, mine[0].coins), (hand, wage));
    assert!(mine[0].backed_by(&life.living().unwrap().ledger));
    // Later mornings pay and carry nothing more for it.
    for day in 5..=8 {
        chain.day(&world, &mut life, &mut soc, &mut board, day, &LivingReport::default());
    }
    assert_eq!((chain.moved_for(id), chain.deliveries_of(id).count(), done_of(&chain)), (moved, tries, dones));
    assert_eq!(chain.receipts.iter().filter(|r| r.task == id).count(), 1, "still one receipt");

    // Each participant is asked on their own: the hand was paid and carried it, the issuer made the task and was not paid,
    // the successor and an outsider have no record of it.
    let task = tasks::known(hand, &chain, DAY0).into_iter().find(|t| t.id == id).expect("the hand holds the task");
    assert_eq!(tasks::paid(hand, &task, &chain), Paid::Received(wage));
    assert!(matches!(tasks::delivered(hand, &task, &chain), tasks::Delivered::Carried { moved: m, .. } if u32::from(m) == moved));
    // `tasks::known` lists a task for its author from the office's record (the leader changes, the record stays), so anchor
    // that record first: a failure here names the cause, not a missing listing.
    let record = chain.lead.leader.task(id).expect("the office still records the task after the change of hands");
    assert_eq!(record.author, first, "the task was made by the first leader, whoever holds the office now");
    let made = tasks::known(first, &chain, DAY0).into_iter().find(|t| t.id == id).expect("the author is told of the task they made");
    assert_eq!(tasks::paid(first, &made, &chain), Paid::NoRecord, "the one who made it was not its payee");
    assert_eq!(tasks::delivered(first, &made, &chain), tasks::Delivered::NoRecord, "the one who made it carried nothing");
    for (who, name) in [(second, "the successor"), (outsider, "an outsider")] {
        assert!(tasks::known(who, &chain, DAY0).iter().all(|t| t.id != id), "{name} has no record of the task");
        assert_eq!(tasks::paid(who, &task, &chain), Paid::NoRecord, "{name} was not paid");
        assert_eq!(tasks::delivered(who, &task, &chain), tasks::Delivered::NoRecord, "{name} carried nothing");
    }
}
