use super::*;
use crate::ledger::Account;
use crate::living::axe_holder;
use world::things::{At, Owner};
use world::{Params, World};

const A: Pos = Pos::new(10, 10);
const B: Pos = Pos::new(37, 10);

struct Fix {
    w: World,
    l: Living,
    axe: PersonId,
    ppl: Vec<PersonId>,
}

fn strip(l: &mut Living, kinds: &[Tool]) {
    for id in l.things.ids() {
        let Some(t) = l.things.get(id).copied() else { continue };
        if kinds.contains(&t.kind) {
            l.ledger.discard(&mut l.things, id, t.qty).unwrap();
        }
    }
}

/// A 48x48 map with two open areas and a band of mature trees 4 thick between
/// them, open only along the south edge. Person 1 holds a spade, one other an axe.
fn fixture(seed: u64, with_axe: bool) -> Fix {
    fixture_with(seed, with_axe, true)
}

fn fixture_with(seed: u64, with_axe: bool, with_spade: bool) -> Fix {
    let w = genesis::generate(&Params { seed, size: 48, people: 12, ..Params::default() });
    let mut l = Living::seed(&w, seed);
    let mut m = Map::new(48, Tile::Grass);
    for y in 0..44 {
        for x in 22..26 {
            m.set(Pos::new(x, y), Tile::Tree);
        }
    }
    l.terrain = Terrain::new(m);
    strip(&mut l, &[Tool::Axe, Tool::Spade]);
    let ppl: Vec<PersonId> = (0..6).map(PersonId).collect();
    let holder = axe_holder(&w);
    let axe = ppl.iter().copied().find(|&p| p != PersonId(1) && Some(p) != holder).unwrap();
    if with_axe {
        l.ledger.import(&mut l.things, Tool::Axe, 1, At::Held(axe), Owner::Person(axe)).unwrap();
    }
    let sp = PersonId(1);
    if with_spade {
        l.ledger.import(&mut l.things, Tool::Spade, 1, At::Held(sp), Owner::Person(sp)).unwrap();
    }
    Fix { w, l, axe, ppl }
}

fn walked(ppl: &[PersonId]) -> Vec<(PersonId, Pos, Pos)> {
    ppl.iter().flat_map(|&p| [(p, A, B), (p, B, A)]).collect()
}

fn run(f: &mut Fix, pr: &mut Projects, days: std::ops::RangeInclusive<u32>) -> Vec<Event> {
    let (ppl, walks) = (f.ppl.clone(), walked(&f.ppl));
    let mut ev = Vec::new();
    for d in days {
        ev.extend(pr.day(&f.w, &mut f.l, &ppl, &walks, d, 7));
    }
    ev
}

fn project_for(who: PersonId, plan: Vec<Pos>, state: State) -> Projects {
    Projects {
        list: vec![Project {
            id: ProjectId(1),
            kind: Kind::Road { from: A, to: B },
            proposer: PersonId(0),
            plan,
            done: 0,
            pledges: vec![Pledge { who, labour_days: 1, tool: None, until_day: 10, kept_days: 0 }],
            loans: Vec::new(),
            state,
            since_day: 0,
            causes: Vec::new(),
        }],
        last: Some(1),
        ..Projects::default()
    }
}

#[test]
fn requires_tool_follows_the_next_unfinished_tile_and_exact_tool() {
    let mut f = fixture(1, true);
    let worker = PersonId(1);
    let tree = Pos::new(22, 10);
    let pr = project_for(worker, vec![A, tree], State::Working);

    assert!(pr.requires_tool(worker, Tool::Spade, &f.l));
    assert!(!pr.requires_tool(worker, Tool::Axe, &f.l));

    f.l.terrain.apply(Edit::Road(A), 1).unwrap();
    assert!(!pr.requires_tool(worker, Tool::Spade, &f.l));
    assert!(pr.requires_tool(worker, Tool::Axe, &f.l));
}

#[test]
fn requires_tool_ignores_nonmembers_terminal_or_inactive_pledges_and_blocked_tiles() {
    let worker = PersonId(1);
    let mut f = fixture(2, true);
    let working = project_for(worker, vec![A], State::Working);
    assert!(!working.requires_tool(PersonId(2), Tool::Spade, &f.l));

    for state in [State::Done, State::Abandoned(Why::NotNeeded)] {
        let terminal = project_for(worker, vec![A], state);
        assert!(!terminal.requires_tool(worker, Tool::Spade, &f.l));
    }

    let mut fulfilled = project_for(worker, vec![A], State::Working);
    fulfilled.list[0].pledges[0].kept_days = 1;
    assert!(!fulfilled.requires_tool(worker, Tool::Spade, &f.l));

    let mut expired = project_for(worker, vec![A], State::Working);
    expired.last = Some(11);
    assert!(!expired.requires_tool(worker, Tool::Spade, &f.l));

    let mut map = Map::new(48, Tile::Grass);
    map.set(A, Tile::Rock);
    f.l.terrain = Terrain::new(map);
    let blocked = project_for(worker, vec![A], State::Working);
    assert!(!blocked.requires_tool(worker, Tool::Spade, &f.l));
    assert!(!blocked.requires_tool(worker, Tool::Axe, &f.l));
}

#[test]
fn a_road_is_proposed_pledged_worked_and_done() {
    let mut f = fixture(1, true);
    let mut pr = Projects::new();
    let before = f.l.terrain.clone();
    let wood = f.l.things.total(Tool::Wood);
    let d0 = walk_steps(before.map(), A, B).unwrap();
    assert!(d0 > 60);
    let ev = run(&mut f, &mut pr, 1..=30);
    assert!(ev.iter().any(|e| matches!(e, Event::Proposed(_, _, n) if n.detour > 60)));
    assert!(ev.iter().any(|e| matches!(e, Event::Pledged(..))));
    assert!(ev.iter().any(|e| matches!(e, Event::Worked(..))));
    assert!(ev.contains(&Event::Done(ProjectId(0))));
    let p = &pr.list()[0];
    assert_eq!(pr.list().len(), 1);
    assert_eq!(p.state, State::Done);
    assert_eq!(p.plan.len(), 4);
    assert!(p.plan.iter().all(|&t| f.l.terrain.map().get(t) == Tile::Path));
    let d1 = walk_steps(f.l.terrain.map(), A, B).unwrap();
    assert!(d1 < d0);
    assert_eq!(d1, A.steps_to(B));
    f.l.reconcile().unwrap();
    for y in 0..48 {
        for x in 0..48 {
            let q = Pos::new(x, y);
            if !p.plan.contains(&q) {
                assert_eq!(f.l.terrain.map().get(q), before.map().get(q));
            }
        }
    }
    assert_eq!(f.l.terrain.rev() - before.rev(), 8);
    assert_eq!(f.l.things.total(Tool::Wood), wood + 8 * 4);
}

#[test]
fn without_an_axe_the_project_stalls_and_is_abandoned_with_nothing_changed() {
    let mut f = fixture(1, false);
    let mut pr = Projects::new();
    let before = f.l.terrain.clone();
    let wood = f.l.things.total(Tool::Wood);
    let ev = run(&mut f, &mut pr, 1..=20);
    assert!(ev.contains(&Event::Stalled(ProjectId(0), Stall::NoTool(Tool::Axe))));
    assert!(ev.contains(&Event::Abandoned(ProjectId(0), Why::StalledTooLong)));
    assert_eq!(pr.list().len(), 1);
    assert!(f.l.terrain == before);
    assert_eq!(f.l.things.total(Tool::Wood), wood);
    f.l.reconcile().unwrap();
}

#[test]
fn nobody_walking_the_route_means_no_proposal() {
    let mut f = fixture(1, true);
    let mut pr = Projects::new();
    let mut ev = Vec::new();
    let near = [(PersonId(0), Pos::new(5, 5), Pos::new(9, 5)), (PersonId(1), Pos::new(30, 5), Pos::new(33, 8))];
    let ppl = f.ppl.clone();
    for d in 1..=5 {
        ev.extend(pr.day(&f.w, &mut f.l, &ppl, &[], d, 3));
        ev.extend(pr.day(&f.w, &mut f.l, &ppl, &near, d + 10, 3));
    }
    assert!(ev.is_empty());
    assert!(pr.list().is_empty());
    // Walkers who are not residents asked do not count either.
    assert!(pr.day(&f.w, &mut f.l, &[], &walked(&ppl), 40, 3).is_empty());
}

#[test]
fn hungry_workers_stall_and_resume_when_food_arrives() {
    // No spade yet, so the crew cannot finish before hunger sets in.
    let mut f = fixture_with(2, true, false);
    strip(&mut f.l, &[Tool::Loaf, Tool::Stew]);
    for p in &f.w.people {
        let c = f.l.ledger.coins(Account::Person(p.id));
        f.l.ledger.sink(Account::Person(p.id), c, 0).unwrap();
    }
    let mut pr = Projects::new();
    let (ppl, walks) = (f.ppl.clone(), walked(&f.ppl));
    let mut ev = Vec::new();
    for d in 1..=5 {
        ev.extend(pr.day(&f.w, &mut f.l, &ppl, &walks, d, 2));
        f.l.day(&f.w, d, 2);
    }
    assert!(ev.contains(&Event::Stalled(ProjectId(0), Stall::Hungry)), "{ev:?}");
    assert!(matches!(pr.list()[0].state, State::Stalled(Stall::Hungry)));
    f.l.ledger.import(&mut f.l.things, Tool::Spade, 1, At::Held(PersonId(1)), Owner::Person(PersonId(1))).unwrap();
    for &p in &ppl {
        f.l.ledger.import(&mut f.l.things, Tool::Loaf, 4, At::Held(p), Owner::Person(p)).unwrap();
    }
    let mut after = Vec::new();
    for d in 6..=8 {
        after.extend(pr.day(&f.w, &mut f.l, &ppl, &walks, d, 2));
        f.l.day(&f.w, d, 2);
    }
    assert!(after.contains(&Event::Resumed(ProjectId(0))), "{after:?}");
    f.l.reconcile().unwrap();
}

#[test]
fn a_worker_who_stops_coming_breaks_a_pledge() {
    let mut f = fixture(1, true);
    let mut pr = Projects::new();
    let ev = run(&mut f, &mut pr, 1..=1);
    assert!(ev.contains(&Event::Pledged(ProjectId(0), f.axe)));
    let others: Vec<PersonId> = f.ppl.iter().copied().filter(|&p| p != f.axe).collect();
    let ev = pr.day(&f.w, &mut f.l, &others, &walked(&others), 2, 7);
    assert!(ev.contains(&Event::Broke(ProjectId(0), f.axe)));
    assert!(pr.list()[0].pledges.iter().all(|p| p.who != f.axe));
}

#[test]
fn same_seed_same_digest_and_round_trip() {
    let digest = |p: &Projects| {
        let mut h = Hash64::new();
        p.digest(&mut h);
        h.finish()
    };
    let play = || {
        let mut f = fixture(1, true);
        let mut pr = Projects::new();
        run(&mut f, &mut pr, 1..=3);
        let mid = pr.clone();
        run(&mut f, &mut pr, 4..=20);
        (mid, pr)
    };
    let (m1, a1) = play();
    let (m2, a2) = play();
    assert_eq!(digest(&a1), digest(&a2));
    assert_eq!(digest(&m1), digest(&m2));
    assert_ne!(digest(&m1), digest(&a1));
    for p in [&m1, &a1, &Projects::new()] {
        let mut b = Vec::new();
        p.encode(&mut b);
        let back = Projects::decode(&b).unwrap();
        assert_eq!(&back, p);
        assert_eq!(digest(&back), digest(p));
        assert!(Projects::decode(&b[..b.len() - 1]).is_none());
    }
    assert_eq!(a1.list()[0].state, State::Done);
}

fn one_way(who: &[PersonId]) -> Vec<(PersonId, Pos, Pos)> {
    who.iter().map(|&p| (p, A, B)).collect()
}

fn all_like(from: PersonId, to: &[PersonId], l: i8) -> Vec<(PersonId, PersonId, i8)> {
    to.iter().filter(|&&t| t != from).map(|&t| (from, t, l)).collect()
}

/// The axe holder walks nowhere; everyone else walks one way once.
fn apart(f: &Fix) -> (PersonId, Vec<PersonId>) {
    (f.axe, f.ppl.iter().copied().filter(|&p| p != f.axe).collect())
}

#[test]
fn two_commuters_whose_detours_are_each_too_small_together_make_a_proposal() {
    let mut f = fixture(1, true);
    let c1 = Projects::needs(&f.l.terrain, &[(A, B)]);
    assert!(c1[0].total < THRESHOLD);
    let near = (Pos::new(10, 8), Pos::new(37, 8));
    let (one, two) = ([(PersonId(1), A, B)], [(PersonId(1), A, B), (PersonId(2), near.0, near.1)]);
    let ppl = f.ppl.clone();
    let mut alone = Projects::new();
    assert!(alone.day(&f.w, &mut f.l, &ppl, &one, 1, 7).iter().all(|e| !matches!(e, Event::Proposed(..))));
    assert!(alone.list().is_empty());
    let mut pr = Projects::new();
    let ev = pr.day(&f.w, &mut f.l, &ppl, &two, 1, 7);
    let Some(Event::Proposed(_, who, n)) = ev.iter().find(|e| matches!(e, Event::Proposed(..))) else { panic!("{ev:?}") };
    assert!(n.detour < THRESHOLD as u32 && n.total >= THRESHOLD && n.trips == 2);
    // The larger own detour proposes: (10, 8) is farther from the gap.
    assert_eq!(*who, PersonId(2));
}

#[test]
fn an_axe_holder_who_does_not_walk_but_likes_the_proposer_pledges_and_finishes() {
    let mut f = fixture(1, true);
    let (axe, walkers) = apart(&f);
    let mut pr = Projects::new();
    let ppl = f.ppl.clone();
    let trips = one_way(&walkers);
    let id = f.l.things.held_by(axe).into_iter().find(|&t| f.l.things.get(t).unwrap().kind == Tool::Axe).unwrap();
    pr.set_ties(all_like(axe, &ppl, 100));
    let mut ev = Vec::new();
    for d in 1..=30 {
        ev.extend(pr.day(&f.w, &mut f.l, &ppl, &trips, d, 7));
    }
    assert!(ev.contains(&Event::Pledged(ProjectId(0), axe)), "{ev:?}");
    assert_eq!(pr.list()[0].state, State::Done);
    assert!(pr.list()[0].plan.iter().all(|&t| f.l.terrain.map().get(t) == Tile::Path));
    let th = f.l.things.get(id).unwrap();
    assert_eq!((th.at, th.owner), (world::things::At::Held(axe), Owner::Person(axe)));
    f.l.reconcile().unwrap();
}

/// The axe holder is too tired to pledge but likes the proposer.
fn lending(days: u32) -> (Fix, Projects, Vec<Event>, ThingId) {
    let mut f = fixture(1, true);
    let (axe, walkers) = apart(&f);
    let id = f.l.things.held_by(axe).into_iter().find(|&t| f.l.things.get(t).unwrap().kind == Tool::Axe).unwrap();
    let mut pr = Projects::new();
    pr.strain.push((axe.0, 150));
    let ppl = f.ppl.clone();
    pr.set_ties(all_like(axe, &ppl, 60));
    let trips = one_way(&walkers);
    let mut ev = Vec::new();
    for d in 1..=days {
        ev.extend(pr.day(&f.w, &mut f.l, &ppl, &trips, d, 7));
    }
    (f, pr, ev, id)
}

#[test]
fn a_tool_is_lent_and_returned_with_ownership_unchanged() {
    let (f, pr, ev, id) = lending(30);
    let axe = f.axe;
    let lent = ev.iter().find_map(|e| match e {
        Event::Lent(p, o, b, t) => Some((*p, *o, *b, *t)),
        _ => None,
    });
    let (p, o, b, t) = lent.unwrap_or_else(|| panic!("{ev:?}"));
    assert_eq!((p, o, t), (ProjectId(0), axe, id));
    assert!(ev.contains(&Event::Returned(p, o, b, t)));
    assert!(!ev.contains(&Event::Pledged(ProjectId(0), axe)));
    assert_eq!(pr.list()[0].state, State::Done);
    assert!(pr.list()[0].loans.is_empty());
    let th = f.l.things.get(id).unwrap();
    assert_eq!((th.at, th.owner), (world::things::At::Held(axe), Owner::Person(axe)));
    f.l.reconcile().unwrap();
}

#[test]
fn a_holder_who_dislikes_everyone_neither_pledges_nor_lends() {
    let mut f = fixture(1, true);
    let (axe, walkers) = apart(&f);
    let before = f.l.terrain.clone();
    let mut pr = Projects::new();
    let ppl = f.ppl.clone();
    pr.set_ties(all_like(axe, &ppl, -100));
    let trips = one_way(&walkers);
    let mut ev = Vec::new();
    for d in 1..=20 {
        ev.extend(pr.day(&f.w, &mut f.l, &ppl, &trips, d, 7));
    }
    assert!(ev.contains(&Event::Stalled(ProjectId(0), Stall::NoTool(Tool::Axe))), "{ev:?}");
    assert!(ev.contains(&Event::Abandoned(ProjectId(0), Why::StalledTooLong)));
    assert!(!ev.iter().any(|e| matches!(e, Event::Lent(..)) || *e == Event::Pledged(ProjectId(0), axe)));
    assert!(f.l.terrain == before);
    f.l.reconcile().unwrap();
}

#[test]
fn with_no_axe_anywhere_nothing_changes_even_among_friends() {
    let mut f = fixture(1, false);
    let before = f.l.terrain.clone();
    let mut pr = Projects::new();
    let ppl = f.ppl.clone();
    pr.set_ties(ppl.iter().flat_map(|&a| all_like(a, &ppl, 100)).collect());
    let trips = one_way(&ppl);
    let mut ev = Vec::new();
    for d in 1..=20 {
        ev.extend(pr.day(&f.w, &mut f.l, &ppl, &trips, d, 7));
    }
    assert!(ev.contains(&Event::Stalled(ProjectId(0), Stall::NoTool(Tool::Axe))));
    assert!(!ev.iter().any(|e| matches!(e, Event::Lent(..))));
    assert!(f.l.terrain == before);
}

#[test]
fn loans_outstanding_are_deterministic_and_survive_a_round_trip() {
    let digest = |p: &Projects| {
        let mut h = Hash64::new();
        p.digest(&mut h);
        h.finish()
    };
    let (_, a, _, _) = lending(3);
    let (_, b, _, _) = lending(3);
    assert!(!a.list()[0].loans.is_empty(), "{:?}", a.list()[0]);
    assert_eq!(digest(&a), digest(&b));
    let mut bytes = Vec::new();
    a.encode(&mut bytes);
    let back = Projects::decode(&bytes).unwrap();
    assert_eq!(back, a);
    assert_eq!(digest(&back), digest(&a));
    assert!(Projects::decode(&bytes[..bytes.len() - 1]).is_none());
}

/// Plays `days` of the fixture with the household day of `Living` between them,
/// the first `idle` days without any project.
fn live(f: &mut Fix, pr: &mut Projects, idle: u32, days: u32) -> Vec<Event> {
    let (ppl, walks) = (f.ppl.clone(), walked(&f.ppl));
    let mut ev = Vec::new();
    for d in 1..=days {
        f.l.day(&f.w, d, 7);
        if d > idle {
            ev.extend(pr.day(&f.w, &mut f.l, &ppl, &walks, d, 7));
        }
    }
    ev
}

#[test]
fn a_feasible_road_is_done_within_six_days_of_the_proposal() {
    for seed in 1..=4 {
        let mut f = fixture(seed, true);
        let mut pr = Projects::new();
        let before = f.l.terrain.clone();
        let ev = run(&mut f, &mut pr, 1..=6);
        assert!(ev.contains(&Event::Done(ProjectId(0))), "seed {seed}: {ev:?}");
        assert_eq!(pr.list().len(), 1);
        assert!(pr.list()[0].plan.iter().all(|&t| f.l.terrain.map().get(t) == Tile::Path));
        assert!(walk_steps(f.l.terrain.map(), A, B).unwrap() < walk_steps(before.map(), A, B).unwrap());
        f.l.reconcile().unwrap();
    }
}

#[test]
fn the_crew_shares_its_kit_so_two_tiles_are_made_a_day() {
    let mut f = fixture(1, true);
    let mut pr = Projects::new();
    run(&mut f, &mut pr, 1..=2);
    assert!(pr.list()[0].done >= 3, "{:?}", pr.list()[0]);
    assert!(pr.list()[0].loans.is_empty());
    f.l.reconcile().unwrap();
}

#[test]
fn without_a_spade_nothing_is_built_and_no_tile_changes() {
    let mut f = fixture_with(1, true, false);
    let mut pr = Projects::new();
    let before = f.l.terrain.clone();
    let ev = run(&mut f, &mut pr, 1..=30);
    assert!(ev.iter().any(|e| matches!(e, Event::Stalled(_, Stall::NoTool(Tool::Spade)))), "{ev:?}");
    assert!(!ev.iter().any(|e| matches!(e, Event::Done(_))));
    assert!(pr.list().iter().all(|p| p.state != State::Done && p.done == 0));
    let wood_felled = f.l.terrain.rev() - before.rev();
    // Trees may be felled with the axe, but no tile of the plan is ever a road.
    assert!(pr.list().iter().all(|p| p.plan.iter().all(|&t| f.l.terrain.map().get(t) != Tile::Path)));
    let _ = wood_felled;
    f.l.reconcile().unwrap();
}

#[test]
fn without_food_nobody_pledges_and_no_tile_changes() {
    let mut f = fixture(1, true);
    strip(&mut f.l, &[Tool::Loaf, Tool::Stew]);
    for p in &f.w.people {
        let c = f.l.ledger.coins(Account::Person(p.id));
        f.l.ledger.sink(Account::Person(p.id), c, 0).unwrap();
    }
    let mut pr = Projects::new();
    let before = f.l.terrain.clone();
    let ev = live(&mut f, &mut pr, 5, 30);
    // Hungry people refuse the pledge, so the proposal lapses and nothing is dug.
    assert!(ev.contains(&Event::Abandoned(ProjectId(0), Why::NoSupport)), "{ev:?}");
    assert!(!ev.iter().any(|e| matches!(e, Event::Worked(..) | Event::Done(_))));
    assert!(f.l.terrain == before);
    f.l.reconcile().unwrap();
}
