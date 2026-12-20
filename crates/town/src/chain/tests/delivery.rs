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
        let kept = match l.things.root(id) {
            At::Room(p, _) => world.places.get(p.index()).is_some_and(|pl| matches!(pl.kind, PlaceKind::Home | PlaceKind::Farm)),
            _ => false,
        };
        if t.kind == Kind::Grain && kept {
            l.ledger.discard(&mut l.things, id, t.qty).unwrap();
        }
    }
    l
}

fn put_grain(l: &mut Living, world: &World, p: PlaceId, qty: u16, spot: usize) {
    let spots = world::rooms::lay(world, p).spots;
    l.ledger.import(&mut l.things, Kind::Grain, qty, At::Room(p, spots[spot % spots.len()]), Owner::Place(p)).unwrap();
}

fn places(world: &World, kind: PlaceKind) -> Vec<PlaceId> {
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
        let (src0, dst0, all0) = (grain_in(&l, homes[0]), grain_in(&l, tavern), l.things.total(Kind::Grain));
        assert_eq!(src0, 8);
        // The home holds 8 and keeps 4: it spares 4 however the 8 are stacked.
        assert_eq!(l.transfer_goods(&world, Kind::Grain, 8, tavern, 4), 4, "stacks {stacks:?}");
        assert_eq!(grain_in(&l, homes[0]), 4, "the reserve stays: stacks {stacks:?}");
        assert_eq!(grain_in(&l, tavern), dst0 + 4, "the inn gains what the source lost");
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
    assert_eq!(grain_in(&l, homes[0]), 4);
    assert_eq!(l.transfer_goods(&world, Kind::Grain, 8, tavern, 4), 0, "the reserve is not touched on a second ask");
    put_grain(&mut l, &world, homes[1], 20, 0);
    assert_eq!(l.transfer_goods(&world, Kind::Grain, 3, tavern, 4), 3, "no more than asked");
    assert_eq!(grain_in(&l, homes[1]), 17);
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
    assert_eq!((grain_in(&l, a), grain_in(&l, b)), (4, 8), "a tie: the lower place id gives");
    put_grain(&mut l, &world, b, 4, 1);
    assert_eq!(l.transfer_goods(&world, Kind::Grain, 8, tavern, 4), 8, "b holds 12 in two stacks: it spares 8");
    assert_eq!((grain_in(&l, a), grain_in(&l, b)), (4, 4));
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
    let before = grain_in(life.living().unwrap(), tavern);
    chain.run_errands(&world, &mut life, 0);
    chain.run_errands(&world, &mut life, 2);
    let l = life.living().unwrap();
    assert_eq!(chain.carried, 4, "the 4 above the reserve of the two stacks");
    assert_eq!(grain_in(l, tavern), before + 4);
    assert_eq!(grain_in(l, homes[0]), 4);
    assert!(chain.log.iter().any(|e| e.1 == Event::Done { task: id, who: hand }));
    // The next morning `Chain::day` completes the task before it runs the errands; nothing is carried again, and the
    // source keeps its reserve.
    chain.lead.leader.complete(id);
    chain.run_errands(&world, &mut life, 3);
    chain.run_errands(&world, &mut life, 4);
    let l = life.living().unwrap();
    assert_eq!(chain.carried, 4);
    assert_eq!(grain_in(l, tavern), before + 4);
    assert_eq!(grain_in(l, homes[0]), 4);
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
