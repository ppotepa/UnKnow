mod bounds;
mod causes;
mod delivery;
mod hearsay;
mod located;
mod participants;
mod path;
mod settlement;
mod told;

use super::*;
use hearsay::{leader_and_a_speaker, told_line};
use crate::ledger::Entry;
use crate::living::Without;
use kernel::Unit;
use overmind::Persona;
use sim::Sim;
use world::things::{At, Owner};
use world::{Params, Sheet, Skill, Temperament};

fn persona() -> Persona {
    let h = Unit::HALF;
    Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
}

struct Run {
    chain: Chain,
    life: Life,
    world: World,
    board: Board,
    soc: Society,
    reps: Vec<LivingReport>,
}

/// The woodcutter of the brief is removed: his axe is gone and he leaves the town.
fn run(seed: u64, days: u32, remove_cutter: bool) -> Run {
    let world = genesis::generate(&Params { seed, size: 64, people: 30, ..Params::default() });
    let mut board = Board::on_square(&world);
    let sim = Sim::new(world);
    let mut soc = Society::from_world(sim.world(), persona(), sim.now());
    let mut life = Life::new(&sim, &mut soc);
    life.set_living(&sim);
    life.one_purse(&mut soc);
    let world = sim.world().clone();
    let mut chain = Chain::new(&soc, Character::from_neuroticism(60)).unwrap();
    if remove_cutter {
        let cutter = crate::living::axe_holder(&world).expect("a woodcutter");
        life.living_mut().unwrap().without(Without::Axe);
        chain.remove(cutter);
    }
    let mut reps = Vec::new();
    let mut rep = LivingReport::default();
    for day in 1..=days {
        chain.day(&world, &mut life, &mut soc, &mut board, day, &rep);
        rep = life.living_mut().unwrap().day(&world, day, seed);
        reps.push(rep.clone());
    }
    Run { chain, life, world, board, soc, reps }
}

#[test]
fn food_reports_follow_residency_at_the_twenty_percent_threshold() {
    let Run { mut chain, mut life, world, .. } = run(2, 0, false);
    let leader = chain.lead.leader.who;
    let others: Vec<_> = world.people.iter().map(|p| p.id).filter(|&who| who != leader).collect();
    let living = life.living_mut().unwrap();
    for &who in &others[6..] {
        living.remove_person(who);
    }
    let rep = LivingReport { hungry: vec![others[0], others[0], others[6], leader], ..LivingReport::default() };

    chain.reports(&world, Some(living), &rep, 1, None);
    assert!(chain.log.is_empty());

    living.remove_person(others[5]);
    chain.reports(&world, Some(living), &rep, 2, None);
    assert_eq!(chain.log, vec![(2, Event::Reported(Measure::Food, 60))]);

    living.return_person(others[5]);
    chain.reports(&world, Some(living), &rep, 3, None);
    assert_eq!(chain.log.last(), Some(&(3, Event::Reported(Measure::Food, 85))));

    for person in &world.people {
        living.remove_person(person.id);
    }
    assert_eq!(living.hunger_count(&world), (0, 0));
    chain.reports(&world, Some(living), &rep, 4, None);
    assert_eq!(chain.log.len(), 2);
}

#[test]
fn the_woodcutters_chain_happens_from_a_removed_person_with_a_real_delivery() {
    let r = run(2, 30, true);
    let log = &r.chain.log;
    let first = |f: &dyn Fn(&Event) -> bool| log.iter().find(|e| f(&e.1)).map(|e| e.0);
    let reported = first(&|e| matches!(e, Event::Reported(Measure::Economy, v) if *v < 40)).expect("the carpenter reports the lack");
    let task = r.chain.lead.leader.tasks().iter().find(|t| t.cause.measure == Measure::Economy).expect("a task from the report");
    assert!(task.made_on >= reported, "the task follows the report");
    // A villager took a task. With the delivery real and shops, workshops and tools spared, no home
    // or farm has wood to spare in this town: the hand finds nothing to carry and the task fails.
    let taken = r.chain.lead.leader.tasks().iter().any(|t| matches!(t.state, TaskState::Taken(_) | TaskState::Done | TaskState::Failed) && t.cause.measure == Measure::Economy);
    assert!(taken, "a villager took a task: {:?}", r.chain.lead.leader.tasks());
    assert!(r.chain.short + u32::from(r.chain.carried > 0) > 0, "a hand tried to carry: found nothing to spare or carried");
    let l = r.life.living().unwrap();
    assert!(r.chain.treasury.owed.iter().all(|o| matches!(r.chain.lead.leader.task(o.0).map(|t| t.state), Some(TaskState::Taken(_)))), "a wage is owed only for a task still under way: {:?}", r.chain.treasury.owed);
    assert!(!r.chain.lead.leader.tasks().iter().any(|t| t.state == TaskState::Done && r.chain.treasury.owed.iter().any(|o| o.0 == t.id)), "nothing is owed for a done task");
    l.reconcile().unwrap();
    let b = l.ledger.balance(&l.things);
    assert_eq!(b.coins_total, b.coins_declared);
    // The cutter did nothing in the chain.
    let cutter = r.chain.removed[0];
    assert!(!r.chain.log.iter().any(|e| matches!(e.1, Event::Done { who, .. } | Event::Volunteered { who, .. } if who == cutter)));
    let _ = (&r.board, &r.soc, &r.world, &r.reps);
}

#[test]
fn with_nobody_removed_nothing_is_asked() {
    for seed in 1..=3u64 {
        let r = run(seed, 12, false);
        assert!(r.chain.lead.leader.tasks().iter().all(|t| t.cause.measure != Measure::Economy), "seed {seed}: no lack, no task");
    }
}


#[test]
fn every_order_is_answered_once_and_each_outcome_is_handled() {
    let r = run(2, 30, true);
    let answered = r.chain.log.iter().filter(|e| matches!(e.1, Event::Answered { .. })).count() as u32;
    assert_eq!(r.chain.outcomes.iter().sum::<u32>(), answered);
    assert_eq!(r.chain.refusals.len() as u32, r.chain.outcomes[Reply::Refuse as usize]);
    assert_eq!(r.chain.counters.len() as u32, r.chain.outcomes[Reply::Bargain as usize]);
    assert_eq!(r.chain.failures.len() as u32, r.chain.outcomes[Reply::Impossible as usize]);
    assert_eq!(r.chain.postponed.len() as u32, r.chain.outcomes[Reply::Postpone as usize]);
    // A failed order's task is Failed; the first sample is an MCL order and its answer.
    for f in &r.chain.failures {
        assert_eq!(r.chain.lead.leader.task(f.1).map(|t| t.state), Some(TaskState::Failed));
    }
    let again = run(2, 30, true);
    assert_eq!(r.chain.outcomes, again.chain.outcomes);
    assert_eq!(r.chain.samples, again.chain.samples);
}
#[test]
fn the_chain_is_deterministic() {
    let a = run(2, 20, true);
    let b = run(2, 20, true);
    assert_eq!(a.chain.log, b.chain.log);
    assert_eq!(a.chain.lead.leader.tasks(), b.chain.lead.leader.tasks());
}

#[test]
fn the_five_answers_follow_the_character() {
    let r = run(2, 1, false);
    let l = &r.chain;
    let mut w = r.world.clone();
    let who = w.people.iter().map(|p| p.id).find(|&p| p != l.lead.leader.who).unwrap();
    let set = |w: &mut World, f: &dyn Fn(&mut world::Character)| f(&mut w.people[who.index()].character);
    set(&mut w, &|c| *c = world::Character::MID);
    assert_eq!(l.answer(&w, &r.life, who, Deed::Bring, false, false), Reply::Accept);
    set(&mut w, &|c| { c.loyalty = 0; c.empathy = 0; });
    assert_eq!(l.answer(&w, &r.life, who, Deed::Bring, false, false), Reply::Refuse);
    set(&mut w, &|c| { *c = world::Character::MID; c.independence = 90; });
    assert_eq!(l.answer(&w, &r.life, who, Deed::Guard, false, true), Reply::Refuse);
    set(&mut w, &|c| { *c = world::Character::MID; c.ambition = 90; });
    assert_eq!(l.answer(&w, &r.life, who, Deed::Bring, true, false), Reply::Bargain);
    let mut gone = l.clone();
    gone.remove(who);
    assert_eq!(gone.answer(&w, &r.life, who, Deed::Bring, false, false), Reply::Impossible);
}

#[test]
fn a_failed_or_lapsed_task_leaves_no_wage_reserved() {
    let r = run(2, 30, true);
    let tasks = r.chain.lead.leader.tasks();
    assert!(tasks.iter().any(|t| matches!(t.state, TaskState::Failed | TaskState::Lapsed(_))), "the run forces a failure or a lapse");
    for o in &r.chain.treasury.owed {
        assert!(matches!(r.chain.lead.leader.task(o.0).map(|t| t.state), Some(TaskState::Taken(_))), "owed {o:?} for a task not under way");
    }
    let owed: u32 = r.chain.treasury.owed.iter().map(|o| o.2).sum();
    assert_eq!(r.chain.treasury.free(&r.life) + owed, r.chain.treasury.coins(&r.life), "no coins reserved beyond live wages");
}

#[test]
fn a_transfer_moves_goods_between_places_and_spares_shops_and_tools() {
    use world::things::{At, Kind, Owner};
    let world = genesis::generate(&Params { seed: 2, size: 64, people: 30, ..Params::default() });
    let mut l = crate::living::Living::seed(&world, 2);
    let of = |k: PlaceKind| world.places.iter().filter(|p| p.kind == k).map(|p| p.id).collect::<Vec<_>>();
    let (homes, farms, stores) = (of(PlaceKind::Home), of(PlaceKind::Farm), of(PlaceKind::Store));
    let to = of(PlaceKind::Tavern)[0];
    let put = |l: &mut crate::living::Living, kind, qty, p: PlaceId| {
        let spots = world::rooms::lay(&world, p).spots;
        l.ledger.import(&mut l.things, kind, qty, At::Room(p, spots[0]), Owner::Place(p)).unwrap();
    };
    put(&mut l, Kind::Grain, 20, homes[0]);
    put(&mut l, Kind::Axe, 1, homes[0]);
    let shop = stores.first().copied().expect("a store");
    put(&mut l, Kind::Grain, 30, shop);
    let at = |l: &crate::living::Living, kind: Kind, ps: &[PlaceId]| -> u32 {
        l.things.ids().into_iter().filter_map(|id| l.things.get(id)).filter(|t| t.kind == kind && matches!(l.things.root(t.id), At::Room(p, _) if ps.contains(&p))).map(|t| u32::from(t.qty)).sum()
    };
    let spare: Vec<PlaceId> = homes.iter().chain(&farms).copied().collect();
    let (src0, dst0, shop0, axe0, tot0) = (at(&l, Kind::Grain, &spare), at(&l, Kind::Grain, &[to]), at(&l, Kind::Grain, &[shop]), at(&l, Kind::Axe, &[homes[0]]), l.things.total(Kind::Grain));
    let n = l.transfer_goods(&world, Kind::Grain, 8, to, 4);
    assert_eq!(n, 8, "a home or farm had grain to spare");
    assert_eq!(at(&l, Kind::Grain, &spare), src0 - 8, "the source lost what moved");
    assert_eq!(at(&l, Kind::Grain, &[to]), dst0 + 8, "the destination gained it");
    assert_eq!(at(&l, Kind::Grain, &[shop]), shop0, "a shop's stock is untouched");
    assert_eq!(l.things.total(Kind::Grain), tot0, "nothing made or lost");
    assert_eq!(l.transfer_goods(&world, Kind::Axe, 1, to, 0), 0, "a tool is never carried off");
    assert_eq!(at(&l, Kind::Axe, &[homes[0]]), axe0);
    l.reconcile().unwrap();
}

/// A Food task made from the stores notice alone (a told report, as `picture::board_reports`
/// gives it; no lack named by a villager), taken by `hand`.
fn food_task_taken(chain: &mut Chain, hand: PersonId) -> u32 {
    chain.lead.report(Report { measure: Measure::Food, value: 10, evidence: Evidence::Told, day: 0 });
    chain.lead.leader.act(0, 100);
    let id = chain.lead.leader.tasks()[0].id;
    assert!(chain.lead.leader.take(id, hand));
    id
}

/// The grain in stacks whose room is `p`.
fn grain_in(l: &Living, p: PlaceId) -> u32 {
    l.things.ids().into_iter().filter_map(|id| l.things.get(id)).filter(|t| t.kind == Kind::Grain && matches!(l.things.root(t.id), At::Room(q, _) if q == p)).map(|t| u32::from(t.qty)).sum()
}

/// Uses up the grain of every home and farm, so that no place can spare any.
fn no_spare_grain(world: &World, l: &mut Living) {
    for id in l.things.ids() {
        let Some(t) = l.things.get(id).copied() else { continue };
        let in_home_or_farm = match l.things.root(id) {
            At::Room(p, _) => world.places.get(p.index()).is_some_and(|pl| matches!(pl.kind, PlaceKind::Home | PlaceKind::Farm)),
            _ => false,
        };
        if t.kind == Kind::Grain && in_home_or_farm {
            // Through the ledger, so that the books still balance with the grain gone.
            let _ = l.ledger.discard(&mut l.things, id, t.qty);
        }
    }
}

#[test]
fn a_task_from_the_stores_notice_carries_grain() {
    let Run { mut chain, mut life, world, .. } = run(2, 0, false);
    let hand = world.people.iter().map(|p| p.id).find(|&p| p != chain.lead.leader.who).unwrap();
    let tavern = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).unwrap().id;
    let id = food_task_taken(&mut chain, hand);
    assert!(chain.lacks[Measure::Food as usize].is_none(), "nobody named a want");
    chain.run_errands(&world, &mut life, 0);
    assert_eq!(chain.errands.len(), 1);
    assert_eq!(chain.errands[0].task, id);
    assert_eq!(chain.errands[0].goods, Some((Kind::Grain, tavern, 8)));
}

#[test]
fn the_grain_lands_when_a_home_can_spare_it() {
    let Run { mut chain, mut life, world, .. } = run(2, 0, false);
    let hand = world.people.iter().map(|p| p.id).find(|&p| p != chain.lead.leader.who).unwrap();
    let tavern = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).unwrap().id;
    let home = world.places.iter().find(|p| p.kind == PlaceKind::Home).unwrap().id;
    let id = food_task_taken(&mut chain, hand);
    {
        let l = life.living_mut().unwrap();
        let spots = world::rooms::lay(&world, home).spots;
        l.ledger.import(&mut l.things, Kind::Grain, 20, At::Room(home, spots[0]), Owner::Place(home)).unwrap();
    }
    let before = grain_in(life.living().unwrap(), tavern);
    chain.run_errands(&world, &mut life, 0);
    chain.run_errands(&world, &mut life, 2);
    assert!(chain.carried > 0, "a home had grain to spare");
    assert!(grain_in(life.living().unwrap(), tavern) > before, "the tavern gained the grain");
    assert!(chain.errands.is_empty(), "the errand is done");
    assert!(chain.log.iter().any(|e| e.1 == Event::Done { task: id, who: hand }));
}

#[test]
fn no_spare_grain_keeps_the_errand_waiting() {
    let Run { mut chain, mut life, world, .. } = run(2, 0, false);
    let hand = world.people.iter().map(|p| p.id).find(|&p| p != chain.lead.leader.who).unwrap();
    let id = food_task_taken(&mut chain, hand);
    no_spare_grain(&world, life.living_mut().unwrap());
    chain.run_errands(&world, &mut life, 0);
    chain.run_errands(&world, &mut life, 2);
    assert_eq!(chain.short, 1, "the hand found nothing to carry");
    assert_eq!(chain.carried, 0);
    assert_eq!(chain.errands.len(), 1, "the errand waits");
    assert_eq!(chain.errands[0].task, id);
    assert_eq!(chain.lead.leader.task(id).map(|t| t.state), Some(TaskState::Taken(hand)));
}

#[test]
fn a_safety_task_carries_nothing() {
    let Run { mut chain, mut life, world, .. } = run(2, 0, false);
    let hand = world.people.iter().map(|p| p.id).find(|&p| p != chain.lead.leader.who).unwrap();
    chain.lead.report(Report { measure: Measure::Safety, value: 10, evidence: Evidence::Own, day: 0 });
    chain.lead.leader.act(0, 100);
    let id = chain.lead.leader.tasks()[0].id;
    assert_eq!(chain.lead.leader.task(id).map(|t| t.deed), Some(Deed::Guard));
    assert!(chain.lead.leader.take(id, hand));
    chain.run_errands(&world, &mut life, 0);
    assert_eq!(chain.errands.len(), 1);
    assert_eq!(chain.errands[0].goods, None);
}
