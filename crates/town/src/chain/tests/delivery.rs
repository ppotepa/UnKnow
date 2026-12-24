//! Card S05: the delivery of grain to the inn and the reserve of the source. The reserve belongs to the place, not to
//! a stack: 8 grain in one stack and 4 + 4 in two spare the same, 4 when the place keeps 4. A place that can spare
//! less than asked gives that much, and a hand that carried anything has done the errand (it is not sent twice).
//! Written without a run: none of these has been run yet.

use super::*;

/// A living world with no grain in any home or farm, so that each test puts in exactly the grain it means to.
fn bare(world: &World) -> Living {
    let mut l = Living::seed(world, 2);
    // Through the ledger (a spoil entry), so that `reconcile` still balances.
    for id in l.things.ids() {
        let Some(t) = l.things.get(id).copied() else { continue };
        let kept = lies_at(world, &l.things, id).is_some_and(|p| world.places.get(p.index()).is_some_and(|pl| matches!(pl.kind, PlaceKind::Home | PlaceKind::Farm)));
        if t.kind == Kind::Grain && kept {
            l.ledger.discard(&mut l.things, id, t.qty).unwrap();
        }
    }
    l
}

pub(super) fn put_grain(l: &mut Living, world: &World, p: PlaceId, qty: u16, spot: usize) {
    l.ledger.import(&mut l.things, Kind::Grain, qty, crate::living::loose(world, p, spot), Owner::Place(p)).unwrap();
}

pub(super) fn places(world: &World, kind: PlaceKind) -> Vec<PlaceId> {
    world.places.iter().filter(|p| p.kind == kind).map(|p| p.id).collect()
}

#[test]
fn the_reserve_is_the_places_not_a_stacks() {
    let Run { world, .. } = run(2, 0, false);
    let (homes, tavern) = (places(&world, PlaceKind::Home), places(&world, PlaceKind::Tavern)[0]);
    for stacks in [vec![8u16], vec![4, 4], vec![3, 3, 2]] {
        let mut l = bare(&world);
        for (i, &q) in stacks.iter().enumerate() {
            put_grain(&mut l, &world, homes[0], q, i);
        }
        let (src0, dst0, all0) = (grain_in(&world, &l, homes[0]), grain_in(&world, &l, tavern), l.things.total(Kind::Grain));
        assert_eq!(src0, 8);
        // The home holds 8 and keeps 4: it spares 4 however the 8 are stacked.
        assert_eq!(l.transfer_goods(&world, Kind::Grain, 8, tavern, 4), 4, "stacks {stacks:?}");
        assert_eq!(grain_in(&world, &l, homes[0]), 4, "the reserve stays: stacks {stacks:?}");
        assert_eq!(grain_in(&world, &l, tavern), dst0 + 4, "the inn gains what the source lost");
        assert_eq!(l.things.total(Kind::Grain), all0, "nothing made or lost");
        l.reconcile().unwrap();
    }
}

#[test]
fn a_place_gives_no_more_than_it_can_spare_and_no_more_than_asked() {
    let Run { world, .. } = run(2, 0, false);
    let (homes, tavern) = (places(&world, PlaceKind::Home), places(&world, PlaceKind::Tavern)[0]);
    let mut l = bare(&world);
    put_grain(&mut l, &world, homes[0], 6, 0);
    assert_eq!(l.transfer_goods(&world, Kind::Grain, 8, tavern, 4), 2, "partial: only the two above the reserve");
    assert_eq!(grain_in(&world, &l, homes[0]), 4);
    assert_eq!(l.transfer_goods(&world, Kind::Grain, 8, tavern, 4), 0, "the reserve is not touched on a second ask");
    put_grain(&mut l, &world, homes[1], 20, 0);
    assert_eq!(l.transfer_goods(&world, Kind::Grain, 3, tavern, 4), 3, "no more than asked");
    assert_eq!(grain_in(&world, &l, homes[1]), 17);
    l.reconcile().unwrap();
}

#[test]
fn the_place_with_the_most_to_spare_gives_and_the_lower_id_wins_a_tie() {
    let Run { world, .. } = run(2, 0, false);
    let (homes, tavern) = (places(&world, PlaceKind::Home), places(&world, PlaceKind::Tavern)[0]);
    let (a, b) = if homes[0].0 < homes[1].0 { (homes[0], homes[1]) } else { (homes[1], homes[0]) };
    let mut l = bare(&world);
    put_grain(&mut l, &world, a, 8, 0);
    put_grain(&mut l, &world, b, 8, 0);
    assert_eq!(l.transfer_goods(&world, Kind::Grain, 8, tavern, 4), 4);
    assert_eq!((grain_in(&world, &l, a), grain_in(&world, &l, b)), (4, 8), "a tie: the lower place id gives");
    put_grain(&mut l, &world, b, 4, 1);
    assert_eq!(l.transfer_goods(&world, Kind::Grain, 8, tavern, 4), 8, "b holds 12 in two stacks: it spares 8");
    assert_eq!((grain_in(&world, &l, a), grain_in(&world, &l, b)), (4, 4));
    l.reconcile().unwrap();
}

#[test]
fn a_paid_delivery_is_not_repeated_on_the_next_day() {
    let Run { mut chain, mut life, world, .. } = run(2, 0, false);
    let (homes, tavern) = (places(&world, PlaceKind::Home), places(&world, PlaceKind::Tavern)[0]);
    let hand = world.people.iter().map(|p| p.id).find(|&p| p != chain.lead.leader.who).unwrap();
    let id = food_task_taken(&mut chain, hand);
    {
        let l = life.living_mut().unwrap();
        no_spare_grain(&world, l);
        put_grain(l, &world, homes[0], 4, 0);
        put_grain(l, &world, homes[0], 4, 1);
    }
    let before = grain_in(&world, life.living().unwrap(), tavern);
    chain.run_errands(&world, &mut life, 0);
    chain.run_errands(&world, &mut life, 2);
    let l = life.living().unwrap();
    assert_eq!(chain.carried, 4, "the 4 above the reserve of the two stacks");
    assert_eq!(grain_in(&world, l, tavern), before + 4);
    assert_eq!(grain_in(&world, l, homes[0]), 4);
    assert!(chain.log.iter().any(|e| e.1 == Event::Done { task: id, who: hand }));
    // The next morning `Chain::day` completes the task before it runs the errands; nothing is carried again, and the
    // source keeps its reserve.
    chain.lead.leader.complete(id);
    chain.run_errands(&world, &mut life, 3);
    chain.run_errands(&world, &mut life, 4);
    let l = life.living().unwrap();
    assert_eq!(chain.carried, 4);
    assert_eq!(grain_in(&world, l, tavern), before + 4);
    assert_eq!(grain_in(&world, l, homes[0]), 4);
    assert_eq!(chain.log.iter().filter(|e| e.1 == Event::Done { task: id, who: hand }).count(), 1);
}

#[test]
fn a_food_errand_with_no_inn_to_bring_it_to_is_not_called_done() {
    let Run { mut chain, mut life, mut world, .. } = run(2, 0, false);
    let hand = world.people.iter().map(|p| p.id).find(|&p| p != chain.lead.leader.who).unwrap();
    let id = food_task_taken(&mut chain, hand);
    // No tavern, so the stores notice names no place: there is no default lack.
    for p in world.places.iter_mut().filter(|p| p.kind == PlaceKind::Tavern) {
        p.kind = PlaceKind::Home;
    }
    chain.run_errands(&world, &mut life, 0);
    chain.run_errands(&world, &mut life, 2);
    assert!(chain.errands.is_empty(), "no errand is made for nowhere");
    assert_eq!(chain.carried, 0);
    assert!(chain.short >= 1, "the hand is counted short");
    assert!(!chain.log.iter().any(|e| matches!(e.1, Event::Done { .. })), "no delivery, no Done: {:?}", chain.log);
    assert_eq!(chain.lead.leader.task(id).map(|t| t.state), Some(TaskState::Taken(hand)));
}

/// A paid Food task taken by a hand, through `Chain::take` (which reserves the wage), with the stores filled for it.
pub(super) fn paid_task(chain: &mut Chain, life: &mut Life, hand: PersonId) -> u32 {
    chain.lead.report(Report { measure: Measure::Food, value: 10, evidence: Evidence::Told, day: 0 });
    chain.lead.leader.act(0, 100);
    let id = chain.lead.leader.tasks()[0].id;
    life.living_mut().unwrap().ledger.mint(chain.treasury.account, 400, crate::treasury::WHY_STORE);
    assert!(chain.take(life, id, hand, 0));
    assert!(chain.treasury.owed.iter().any(|o| o.0 == id && o.1 == hand), "the wage is reserved: {:?}", chain.treasury.owed);
    id
}

/// The stores' coins moved out to someone (a refusal of the wage), or back in.
fn empty_stores(chain: &Chain, life: &mut Life, to: PersonId) {
    let l = life.living_mut().unwrap();
    let all = l.ledger.coins(chain.treasury.account);
    if all > 0 {
        l.ledger.pay(chain.treasury.account, crate::ledger::Account::Person(to), all, crate::treasury::WHY_STORE).unwrap();
    }
}

pub(super) fn wages_to(life: &Life, hand: PersonId) -> usize {
    life.living().unwrap().ledger.entries().iter()
        .filter(|e| matches!(e, Entry::Pay { to, why, .. } if *why == crate::treasury::WHY_WAGE && *to == crate::ledger::Account::Person(hand)))
        .count()
}

/// The coins of every wage paid to `hand`, from its own ledger entries (taxes and decrees of the same mornings move coins too).
pub(super) fn wage_coins_to(life: &Life, hand: PersonId) -> u32 {
    life.living().unwrap().ledger.entries().iter()
        .map(|e| match e { Entry::Pay { to, coins, why, .. } if *why == crate::treasury::WHY_WAGE && *to == crate::ledger::Account::Person(hand) => *coins, _ => 0 })
        .sum()
}

/// The tax entries of the ledger so far.
fn taxes_paid(life: &Life) -> usize {
    life.living().unwrap().ledger.entries().iter().filter(|e| matches!(e, Entry::Pay { why, .. } if *why == crate::treasury::WHY_TAX)).count()
}

/// Sets up the grain for two trips and runs the real mornings until the delivery has landed and its wage was refused.
pub(super) fn refused_wage(chain: &mut Chain, life: &mut Life, soc: &mut Society, board: &mut Board, world: &World, hand: PersonId, id: u32) {
    let (homes, other) = (places(world, PlaceKind::Home), world.people.iter().map(|p| p.id).find(|&p| p != hand && p != chain.lead.leader.who).unwrap());
    {
        let l = life.living_mut().unwrap();
        no_spare_grain(world, l);
        for (i, h) in homes.iter().take(3).enumerate() {
            put_grain(l, world, *h, 8, i);
            put_grain(l, world, *h, 8, i + 1);
        }
    }
    let rep = LivingReport::default();
    // A delivery is logged done at the end of a morning and its wage is paid on the next morning (`Chain::day`), so the
    // stores are emptied right after the morning that logged it.
    let landed = |chain: &Chain| chain.log.iter().any(|e| e.1 == Event::Done { task: id, who: hand });
    let mut day = 0;
    while !landed(chain) && day <= 2 {
        chain.day(world, life, soc, board, day, &rep);
        day += 1;
    }
    assert!(landed(chain), "the delivery landed: {:?}", chain.log);
    // The wage is owed, the stores are empty on the morning that would pay it. The leader's tax, raised on the mornings the
    // Food report stood low, is collected first thing on a morning and would refill the stores before the wage is asked, so it
    // is lifted for this one morning.
    empty_stores(chain, life, other);
    chain.lead.leader.tax = 0;
    let taxed_before = taxes_paid(life);
    chain.day(world, life, soc, board, day, &rep);
    assert!(chain.treasury.owed.iter().any(|o| o.0 == id), "the wage was refused (precondition): {:?}", chain.treasury.owed);
    // What the tests that follow prove is the payment retried alone and the delivery made once, not the tax: the refusing morning
    // collected none (the lifted tax is the only change made to the town), so nothing but the stores' own coins pays the wage later.
    assert_eq!(taxes_paid(life), taxed_before, "the refusing morning collected a tax, which would have refilled the stores");
    assert_eq!(chain.lead.leader.task(id).map(|t| t.state), Some(TaskState::Taken(hand)), "the task stays taken");
}

/// S45: a wage the stores refuse leaves the delivery made and the payment pending. Only the payment is asked again; the
/// goods are not carried a second time. Through real `Chain::day`, nothing completed by hand. On the old code the task stayed
/// taken with no errand, so the next morning made a new errand and carried the goods again (a second `Event::Done`).
#[test]
fn a_refused_wage_is_asked_again_and_the_delivery_is_made_once() {
    let Run { mut chain, mut life, mut soc, mut board, world, .. } = run(2, 0, false);
    let hand = world.people.iter().map(|p| p.id).find(|&p| p != chain.lead.leader.who).unwrap();
    let id = paid_task(&mut chain, &mut life, hand);
    refused_wage(&mut chain, &mut life, &mut soc, &mut board, &world, hand, id);
    let (carried, shorts) = (chain.carried, chain.short);
    assert_eq!(wages_to(&life, hand), 0, "nothing was paid yet");
    let wage = chain.treasury.owed.iter().find(|o| o.0 == id).map(|o| o.2).expect("the wage is owed");
    // The stores can pay again; the mornings that follow pay once and carry nothing more for this task.
    life.living_mut().unwrap().ledger.mint(chain.treasury.account, 400, crate::treasury::WHY_STORE);
    let rep = LivingReport::default();
    for day in 4..=9 {
        chain.day(&world, &mut life, &mut soc, &mut board, day, &rep);
    }
    assert_eq!(chain.log.iter().filter(|e| e.1 == Event::Done { task: id, who: hand }).count(), 1, "one Done");
    assert_eq!(wages_to(&life, hand), 1, "one wage");
    assert_eq!(wage_coins_to(&life, hand), wage, "the one wage is the owed amount: the payment was retried alone, not the delivery");
    assert!(!chain.errands.iter().any(|e| e.task == id), "no errand is left for it");
    assert!(!matches!(chain.lead.leader.task(id).map(|t| t.state), Some(TaskState::Taken(_))), "nothing in progress for it after the payment");
    assert!(chain.treasury.owed.iter().all(|o| o.0 != id));
    assert!(chain.awaiting.is_empty());
    // The shortage still stands after the wage, so the leader makes a new task of its own on a later morning and its hand carries
    // goods too: what must not grow is what was carried for THIS task.
    let for_it: Vec<_> = chain.deliveries.iter().filter(|d| d.task == id).collect();
    assert_eq!(for_it.len(), 1, "one delivery for the task");
    assert_eq!(u32::from(for_it[0].moved), carried, "nothing carried for it after the first delivery");
    assert_eq!(chain.short, shorts, "no hand counted short for it");
}

/// A task that lapses before its wage is paid is paid nothing and asked about no more.
#[test]
fn a_task_that_lapses_before_its_wage_is_paid_is_dropped_from_the_pending_payments() {
    let Run { mut chain, mut life, mut soc, mut board, world, .. } = run(2, 0, false);
    let hand = world.people.iter().map(|p| p.id).find(|&p| p != chain.lead.leader.who).unwrap();
    let id = paid_task(&mut chain, &mut life, hand);
    refused_wage(&mut chain, &mut life, &mut soc, &mut board, &world, hand, id);
    assert!(chain.awaiting.contains(&id));
    chain.lead.leader.reopen(id);
    life.living_mut().unwrap().ledger.mint(chain.treasury.account, 400, crate::treasury::WHY_STORE);
    chain.day(&world, &mut life, &mut soc, &mut board, 4, &LivingReport::default());
    assert!(!chain.awaiting.contains(&id), "no payment is pending for a task that is not taken");
    assert_eq!(wages_to(&life, hand), 0, "no wage for a lapsed task");
    // The leader may hire the reopened task out afresh the same morning; what is owed is never owed to the hand that delivered.
    assert!(chain.treasury.owed.iter().all(|o| o.0 != id || o.1 != hand), "{:?}", chain.treasury.owed);
}

// ---- Card B01D: what was asked, what moved, and what the books say ----

use crate::chain::delivery::{Delivery, LackFrom};

/// Everything the people of the town hold of `kind` (stacks owned by a person, wherever they lie).
fn held_by_people(l: &Living, kind: Kind) -> u32 {
    l.things.ids().into_iter().filter_map(|id| l.things.get(id)).filter(|t| t.kind == kind && matches!(t.owner, Owner::Person(_))).map(|t| u32::from(t.qty)).sum()
}

/// A hand who holds a Food task made from the leader's own picture (no lack named by any worker), with the grain of the homes
/// laid out as `stacks` (one stack each, round the homes) and every other home and farm bare.
pub(super) fn waiting_errand(stacks: &[u16]) -> (Chain, Life, World, PersonId, u32) {
    let Run { mut chain, mut life, world, .. } = run(2, 0, false);
    let homes = places(&world, PlaceKind::Home);
    let hand = world.people.iter().map(|p| p.id).find(|&p| p != chain.lead.leader.who).unwrap();
    let id = food_task_taken(&mut chain, hand);
    {
        let l = life.living_mut().unwrap();
        // Through the ledger (a spoil entry), so that `reconcile` still balances.
        for id in l.things.ids() {
            let Some(t) = l.things.get(id).copied() else { continue };
            let kept = lies_at(&world, &l.things, id).is_some_and(|p| world.places.get(p.index()).is_some_and(|pl| matches!(pl.kind, PlaceKind::Home | PlaceKind::Farm)));
            if t.kind == Kind::Grain && kept {
                l.ledger.discard(&mut l.things, id, t.qty).unwrap();
            }
        }
        for (i, &q) in stacks.iter().enumerate() {
            put_grain(l, &world, homes[i % homes.len()], q, i);
        }
    }
    (chain, life, world, hand, id)
}

/// B01D: a generic Food alert, a telling that the speaker's own bread is gone, names no place and no person to bring bread to.
/// The errand is the town's default (grain for the tavern, eight), recorded as such with what moved, from where and to which
/// place: the good is grain, not the loaf the line spoke of, and the gain is the tavern's stock, not the teller's or anyone's pocket.
#[test]
fn a_generic_food_alert_keeps_the_real_good_amount_site_and_beneficiary() {
    let Run { mut chain, mut life, world, mut soc, mut board, .. } = run(2, 0, false);
    let (leader, speaker) = leader_and_a_speaker(&chain, &world);
    let (homes, tavern) = (places(&world, PlaceKind::Home), places(&world, PlaceKind::Tavern)[0]);
    soc.minds.learn_held(leader, told_line(leader, speaker, "I have no bread.", GameTime(GameTime::DAY)));
    chain.day(&world, &mut life, &mut soc, &mut board, 1, &LivingReport::default());
    let id = chain.lead.leader.tasks().iter().find(|t| t.cause.measure == Measure::Food).expect("the telling made a Food task").id;
    if chain.lead.leader.task(id).map(|t| t.state) == Some(TaskState::Open) {
        let hand = world.people.iter().map(|p| p.id).find(|&p| p != leader && p != speaker).unwrap();
        assert!(chain.take(&life, id, hand, 1));
    }
    let Some(TaskState::Taken(hand)) = chain.lead.leader.task(id).map(|t| t.state) else { panic!("the task is taken") };
    {
        let l = life.living_mut().unwrap();
        no_spare_grain(&world, l);
        put_grain(l, &world, homes[0], 8, 0);
        put_grain(l, &world, homes[0], 8, 1);
    }
    let (people_before, tavern_before, loaves_before) = {
        let l = life.living().unwrap();
        (held_by_people(l, Kind::Grain), grain_in(&world, l, tavern), l.things.total(Kind::Loaf))
    };
    chain.run_errands(&world, &mut life, 1);
    let e = chain.errands.iter().find(|e| e.task == id).copied().expect("the hand has an errand");
    assert_eq!(e.goods, Some((Kind::Grain, tavern, 8)), "the default lack: eight grain for the tavern");
    assert_eq!(e.lack, Some(LackFrom::Generic), "nobody named it");
    chain.run_errands(&world, &mut life, e.due);
    let tries: Vec<Delivery> = chain.deliveries_of(id).copied().collect();
    assert_eq!(tries.len(), 1, "{tries:?}");
    let d = tries[0];
    assert_eq!((d.goods, d.requested, d.moved, d.hand, d.lack), (Some((Kind::Grain, tavern)), 8, 8, hand, Some(LackFrom::Generic)));
    assert_eq!(d.from, Some(homes[0]), "the place that gave");
    let l = life.living().unwrap();
    assert_eq!(grain_in(&world, l, tavern), tavern_before + 8, "the tavern gained what moved");
    assert_eq!(held_by_people(l, Kind::Grain), people_before, "no person's grain changed: the teller got nothing");
    assert_eq!(l.things.total(Kind::Loaf), loaves_before, "no loaf was made or carried for a line about bread");
    assert!(chain.log.iter().any(|e| e.1 == Event::Done { task: id, who: hand }));
}

/// B01D: a lack a worker named keeps its own good, place and amount, and is recorded as named, not generic.
#[test]
fn a_lack_a_worker_named_is_recorded_as_named_with_the_workplace_of_the_worker() {
    let Run { mut chain, mut life, world, .. } = run(2, 0, false);
    let leader = chain.lead.leader.who;
    let worker = world.people.iter().map(|p| p.id).find(|&p| p != leader).unwrap();
    let rep = LivingReport { idle_for_lack: vec![(worker, Kind::Grain)], ..LivingReport::default() };
    chain.reports(&world, life.living(), &rep, 1, None);
    let hand = world.people.iter().map(|p| p.id).find(|&p| p != leader && p != worker).unwrap();
    let id = food_task_taken(&mut chain, hand);
    chain.run_errands(&world, &mut life, 1);
    let e = chain.errands.iter().find(|e| e.task == id).copied().expect("an errand");
    assert_eq!(e.goods, Some((Kind::Grain, world.person(worker).work, 4)), "what the worker named, not the default");
    assert_eq!(e.lack, Some(LackFrom::Named));
}

/// B01D: a partial move closes the errand and the task at the quantity that moved, never asks for the rest under the same task,
/// and says what it did: the record has eight asked, two moved, six short. The moved two are in the ledger once.
#[test]
fn a_partial_move_is_recorded_as_partial_and_the_moved_quantity_is_never_asked_again() {
    let (mut chain, mut life, world, hand, id) = waiting_errand(&[6]);
    let tavern = places(&world, PlaceKind::Tavern)[0];
    let before = grain_in(&world, life.living().unwrap(), tavern);
    chain.run_errands(&world, &mut life, 0);
    chain.run_errands(&world, &mut life, 2);
    let d = *chain.deliveries_of(id).next().expect("one try");
    assert_eq!((d.requested, d.moved, d.short(), d.partial(), d.landed()), (8, 2, 6, true, true));
    assert_eq!(chain.carried, 2);
    assert!(chain.log.iter().any(|e| e.1 == Event::Done { task: id, who: hand }), "the hand did the errand");
    // More grain turns up afterwards: nothing of this task is carried again, on this day or later ones.
    {
        let l = life.living_mut().unwrap();
        let homes = places(&world, PlaceKind::Home);
        put_grain(l, &world, homes[1], 20, 0);
    }
    for day in 2..8 {
        chain.run_errands(&world, &mut life, day);
    }
    assert_eq!(chain.deliveries_of(id).count(), 1, "no second try for a task whose hand has moved");
    assert_eq!(chain.moved_for(id), 2);
    let l = life.living().unwrap();
    assert_eq!(grain_in(&world, l, tavern), before + 2, "only the two that moved");
    assert_eq!(l.ledger.moved_between_places(d.entries.0, d.entries.1), 2, "the ledger holds the same two");
    l.reconcile().unwrap();
}

/// B01D: a move of nothing closes nothing. Each try is its own record with no move and no ledger entry, the errand waits and the
/// hand is counted short; once grain is spared the next try lands the whole of it, once.
#[test]
fn a_try_with_nothing_to_spare_is_a_record_of_no_move_and_the_next_try_lands_once() {
    let (mut chain, mut life, world, hand, id) = waiting_errand(&[]);
    let entries_before = life.living().unwrap().ledger.entries().len();
    chain.run_errands(&world, &mut life, 0);
    chain.run_errands(&world, &mut life, 2);
    chain.run_errands(&world, &mut life, 3);
    let tries: Vec<Delivery> = chain.deliveries_of(id).copied().collect();
    assert_eq!(tries.len(), 2, "on day 0 the hand was not yet due; the next two tried: {tries:?}");
    for d in &tries {
        assert_eq!((d.moved, d.from, d.landed(), d.entries.0 == d.entries.1), (0, None, false, true), "{d:?}");
    }
    assert_eq!(life.living().unwrap().ledger.entries().len(), entries_before, "nothing was written");
    assert_eq!((chain.short, chain.carried), (2, 0));
    assert!(!chain.log.iter().any(|e| matches!(e.1, Event::Done { .. })));
    {
        let l = life.living_mut().unwrap();
        let homes = places(&world, PlaceKind::Home);
        put_grain(l, &world, homes[0], 20, 0);
    }
    chain.run_errands(&world, &mut life, 4);
    chain.run_errands(&world, &mut life, 5);
    let landed: Vec<&Delivery> = chain.deliveries_of(id).filter(|d| d.landed()).collect();
    assert_eq!(landed.len(), 1);
    assert_eq!((landed[0].requested, landed[0].moved), (8, 8));
    assert_eq!(chain.log.iter().filter(|e| e.1 == Event::Done { task: id, who: hand }).count(), 1);
}

/// B01D: a transfer reads everything again when it moves, and a transfer that cannot move leaves no entry, no moved stack and no
/// partial debit: a destination the world does not have, nothing to spare, a kind that is not stacked, the destination itself as
/// the only source, grain a person holds (it is not a place's to give) and nothing asked.
#[test]
fn a_transfer_that_cannot_move_leaves_the_goods_and_the_books_as_they_were() {
    let Run { world, .. } = run(2, 0, false);
    let (homes, tavern) = (places(&world, PlaceKind::Home), places(&world, PlaceKind::Tavern)[0]);
    let owner = world.people[0].id;
    let missing = PlaceId(world.places.len() as u32);
    let mut l = bare(&world);
    put_grain(&mut l, &world, homes[0], 4, 0);
    l.ledger.import(&mut l.things, Kind::Grain, 20, crate::living::loose(&world, homes[1], 0), Owner::Person(owner)).unwrap();
    put_grain(&mut l, &world, tavern, 12, 0);
    let (entries, grain, home, mine) = (l.ledger.entries().len(), l.things.total(Kind::Grain), grain_in(&world, &l, homes[0]), held_by_people(&l, Kind::Grain));
    let cases: [(&str, Kind, u16, PlaceId); 5] = [
        ("a destination the world lacks", Kind::Grain, 8, missing),
        ("a kind that is not stacked", Kind::Axe, 1, tavern),
        ("the tavern is its own only source", Kind::Grain, 8, tavern),
        ("nothing asked", Kind::Grain, 0, tavern),
        ("only the reserve and a person's grain are there", Kind::Grain, 8, tavern),
    ];
    for (why, kind, qty, to) in cases {
        let (n, from) = l.transfer(&world, kind, qty, to, 4);
        assert_eq!((n, from), (0, None), "{why}");
        assert_eq!(l.ledger.entries().len(), entries, "{why}: an entry was written");
        assert_eq!((l.things.total(Kind::Grain), grain_in(&world, &l, homes[0]), held_by_people(&l, Kind::Grain)), (grain, home, mine), "{why}: goods moved");
    }
    l.reconcile().unwrap();
}

/// B01D: a move conserves the goods across owners. What the sources lose is what the destination gains, the total is the same,
/// every moved stack is in the ledger as a move between places and the books reconcile.
#[test]
fn a_move_conserves_the_goods_across_owners_and_the_ledger_entries_match_the_record() {
    let (mut chain, mut life, world, _, id) = waiting_errand(&[8, 8, 8]);
    let (homes, tavern) = (places(&world, PlaceKind::Home), places(&world, PlaceKind::Tavern)[0]);
    let before: Vec<u32> = homes.iter().map(|&h| grain_in(&world, life.living().unwrap(), h)).collect();
    let (all, gain) = (life.living().unwrap().things.total(Kind::Grain), grain_in(&world, life.living().unwrap(), tavern));
    chain.run_errands(&world, &mut life, 0);
    chain.run_errands(&world, &mut life, 2);
    let d = *chain.deliveries_of(id).next().unwrap();
    let l = life.living().unwrap();
    let lost: u32 = homes.iter().zip(&before).map(|(&h, &b)| b - grain_in(&world, l, h)).sum();
    assert!(d.moved > 0, "something moved: {d:?}");
    assert_eq!(u32::from(d.moved), lost, "the homes lost what the record says moved");
    assert_eq!(grain_in(&world, l, tavern) - gain, lost, "and the tavern gained exactly that");
    assert_eq!(l.things.total(Kind::Grain), all, "nothing made or lost");
    assert_eq!(l.ledger.moved_between_places(d.entries.0, d.entries.1), lost);
    assert!(d.entries.1 > d.entries.0, "a try that moved wrote entries");
    l.reconcile().unwrap();
}

/// B01D: the same inputs run twice make the same tries (a resumed run is a replay of its inputs), and running the errands again on
/// the same day moves nothing more.
#[test]
fn the_same_inputs_make_the_same_tries_and_a_repeat_on_the_same_day_adds_none() {
    let run_once = || {
        let (mut chain, mut life, world, _, id) = waiting_errand(&[8, 8]);
        chain.run_errands(&world, &mut life, 0);
        chain.run_errands(&world, &mut life, 2);
        let first = chain.deliveries.clone();
        for _ in 0..5 {
            chain.run_errands(&world, &mut life, 2);
        }
        assert_eq!(chain.deliveries, first, "a repeat added a try");
        assert_eq!(chain.deliveries_of(id).count(), 1);
        (first, chain.carried, life.living().unwrap().ledger.entries().len())
    };
    assert_eq!(run_once(), run_once());
}

/// B01D: an absent hand delivers nothing; a hand who comes back delivers once. A task that goes back to open before its hand is
/// due has no try at all.
#[test]
fn an_absent_hand_and_a_lapsed_task_make_no_try_and_a_returning_hand_makes_one() {
    let (mut chain, mut life, world, hand, id) = waiting_errand(&[8, 8]);
    chain.run_errands(&world, &mut life, 0);
    chain.remove(hand);
    chain.run_errands(&world, &mut life, 2);
    chain.run_errands(&world, &mut life, 3);
    assert_eq!(chain.deliveries_of(id).count(), 0, "an absent hand carries nothing");
    assert_eq!(chain.errands.len(), 1, "the errand waits for the hand");
    chain.return_person(hand);
    chain.run_errands(&world, &mut life, 4);
    assert_eq!(chain.deliveries_of(id).count(), 1);
    assert_eq!(chain.deliveries_of(id).filter(|d| d.landed()).count(), 1);

    let (mut chain, mut life, world, _, id) = waiting_errand(&[8, 8]);
    chain.run_errands(&world, &mut life, 0);
    assert!(chain.lead.leader.reopen(id), "the task goes back to open before its hand is due");
    chain.run_errands(&world, &mut life, 2);
    assert_eq!(chain.deliveries_of(id).count(), 0, "a task no longer taken is not carried out");
    assert!(chain.errands.is_empty());
}

/// B01D: a hand who put the task off (a postponement) tries on the day promised, not before.
#[test]
fn a_postponed_errand_is_tried_on_the_day_promised() {
    let (mut chain, mut life, world, _, id) = waiting_errand(&[8, 8]);
    chain.postponed.push((id, 6));
    for day in 0..6 {
        chain.run_errands(&world, &mut life, day);
        assert_eq!(chain.deliveries_of(id).count(), 0, "day {day}");
    }
    chain.run_errands(&world, &mut life, 6);
    assert_eq!(chain.deliveries_of(id).filter(|d| d.landed()).count(), 1);
}

/// B01D: a wage the stores refuse retries only the payment. The delivery's record stays the one it was, the task is on the list of
/// those awaiting a wage while it is owed and off it after, the hand is paid once, and the coins of the stores and the hand
/// move by exactly the wage.
#[test]
fn a_failed_wage_retries_only_the_payment_and_the_coins_move_by_the_wage() {
    let Run { mut chain, mut life, mut soc, mut board, world, .. } = run(2, 0, false);
    let hand = world.people.iter().map(|p| p.id).find(|&p| p != chain.lead.leader.who).unwrap();
    let id = paid_task(&mut chain, &mut life, hand);
    refused_wage(&mut chain, &mut life, &mut soc, &mut board, &world, hand, id);
    assert_eq!(chain.awaiting_wage(), &[id], "delivered, owed");
    let tries: Vec<Delivery> = chain.deliveries_of(id).copied().collect();
    assert_eq!(tries.iter().filter(|d| d.landed()).count(), 1);
    let wage = chain.treasury.owed.iter().find(|o| o.0 == id).map(|o| o.2).expect("owed");
    let account = chain.treasury.account;
    let hand_account = crate::ledger::Account::Person(hand);
    life.living_mut().unwrap().ledger.mint(account, 400, crate::treasury::WHY_STORE);
    for day in 4..=9 {
        chain.day(&world, &mut life, &mut soc, &mut board, day, &LivingReport::default());
    }
    let l = life.living().unwrap();
    // Taxes and decrees of the same mornings also move coins, so the wage is read from its own entries: one, of the owed amount,
    // from the stores to the hand.
    let paid: Vec<(crate::ledger::Account, u32)> = l.ledger.entries().iter()
        .filter_map(|e| match e { Entry::Pay { from, to, coins, why } if *why == crate::treasury::WHY_WAGE && *to == hand_account => Some((*from, *coins)), _ => None })
        .collect();
    assert_eq!(paid, vec![(account, wage)], "the hand was paid the owed wage, once, by the stores");
    assert!(chain.awaiting_wage().is_empty());
    assert_eq!(chain.deliveries_of(id).copied().collect::<Vec<_>>(), tries, "no new try: only the payment was retried");
    let b = l.ledger.balance(&l.things);
    assert_eq!(b.coins_total, b.coins_declared, "coins are conserved");
    l.reconcile().unwrap();
}
