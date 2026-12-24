use super::*;
use world::{Map, Tile};

const P1: PersonId = PersonId(1);
const P2: PersonId = PersonId(2);
const HOME: PlaceId = PlaceId(1);
const ROOM: At = At::Floor { place: HOME, level: 0, x: 640, y: 640 };

/// The generated town with the sample house for `HOME`: `ROOM` is a spot in its front room.
fn town() -> World {
    let mut w = genesis::generate(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() });
    w.built.retain(|b| b.place != HOME);
    w.built.push(world::built::Building::sample(HOME, Pos::new(0, 0)));
    w.built.sort_by_key(|b| b.place);
    w
}

fn forest() -> Terrain {
    let mut m = Map::new(40, Tile::Grass);
    for x in 0..20 {
        m.set(Pos::new(x, 5), Tile::Tree);
    }
    Terrain::new(m)
}

fn dig(l: &Ledger, t: &Things) -> u64 {
    let mut h = Hash64::new();
    l.digest(&mut h);
    t.digest(&mut h);
    h.finish()
}

fn starts(t: &Things) -> Vec<(Kind, u32)> {
    KINDS.iter().map(|&k| (k, t.total(k))).collect()
}

#[test]
fn fell_needs_an_axe_and_wears_it() {
    let world = town();
    let mut things = Things::new();
    let mut terrain = forest();
    let mut l = Ledger::new();
    let spade = things.spawn(Kind::Spade, At::Held(P1), 1, Owner::Person(P1)).unwrap();
    let p = Pos::new(3, 5);
    let (t0, th0, l0) = (terrain.clone(), things.clone(), l.clone());
    assert_eq!(l.fell(&world, &mut things, &mut terrain, P1, spade, p, 1), Err(No::NoTool));
    assert_eq!(l.fell(&world, &mut things, &mut terrain, P1, ThingId(99), p, 1), Err(No::NoTool));
    assert!(terrain == t0 && dig(&l, &things) == dig(&l0, &th0));
    let axe = things.spawn(Kind::Axe, At::Held(P1), 1, Owner::Person(P1)).unwrap();
    let y = terrain.yield_of(p);
    assert!(y > 0 && !terrain.map().walkable(p));
    let wood = l.fell(&world, &mut things, &mut terrain, P1, axe, p, 1).unwrap();
    assert!(terrain.map().walkable(p));
    assert_eq!(things.get(wood).unwrap().qty, y);
    assert_eq!(things.get(wood).unwrap().at, At::Held(P1));
    assert!(things.get(axe).unwrap().condition < 100);
    assert_eq!(l.entries(), &[Entry::Felled { by: P1, at: p, wood: y }]);
    // The same tile again: the terrain refuses and nothing changes.
    let (t1, d1) = (terrain.clone(), dig(&l, &things));
    assert_eq!(l.fell(&world, &mut things, &mut terrain, P1, axe, p, 1), Err(No::Terrain(world::terrain::Refuse::NotTree)));
    assert!(terrain == t1 && dig(&l, &things) == d1);
    l.reconcile(&things, &[(Kind::Axe, 1), (Kind::Spade, 1)]).unwrap_or_else(|e| panic!("{e}"));
}

#[test]
fn saw_bake_and_missing() {
    let world = town();
    let mut things = Things::new();
    let mut l = Ledger::new();
    let table = things.spawn(Kind::Table, ROOM, 1, Owner::Place(HOME)).unwrap();
    let wood = things.spawn(Kind::Wood, At::On(table), 1, Owner::Place(HOME)).unwrap();
    let saw = things.spawn(Kind::Saw, At::Held(P1), 1, Owner::Person(P1)).unwrap();
    let before = dig(&l, &things);
    assert_eq!(l.make(&world, &mut things, Recipe::Saw, P1, ROOM, false), Err(No::Missing(Kind::Wood)));
    assert_eq!(dig(&l, &things), before);
    things.spawn(Kind::Wood, At::Held(P1), 1, Owner::Person(P1)).unwrap();
    let start = starts(&things);
    let out = l.make(&world, &mut things, Recipe::Saw, P1, ROOM, false).unwrap();
    assert_eq!(out.len(), 1);
    assert_eq!(things.get(out[0]).unwrap().qty, 3);
    assert_eq!(things.get(out[0]).unwrap().kind, Kind::Plank);
    assert_eq!(things.total(Kind::Wood), 0);
    assert!(things.get(wood).is_none());
    assert!(things.get(saw).unwrap().condition < 100);
    l.reconcile(&things, &start).unwrap();
    // No saw: refused.
    things.spawn(Kind::Wood, At::Held(P2), 2, Owner::Person(P2)).unwrap();
    assert_eq!(l.make(&world, &mut things, Recipe::Saw, P2, ROOM, false), Err(No::NoTool));
    // Bake without an oven.
    things.spawn(Kind::Flour, At::Held(P2), 1, Owner::Person(P2)).unwrap();
    let d = dig(&l, &things);
    assert_eq!(l.make(&world, &mut things, Recipe::Bake, P2, ROOM, false), Err(No::NoTool));
    assert_eq!(dig(&l, &things), d);
    assert_eq!(l.make(&world, &mut things, Recipe::Bake, P2, ROOM, true).map(|v| things.get(v[0]).unwrap().qty), Ok(3));
}

#[test]
fn the_core_recipes_keep_the_numbers_they_had_in_code() {
    // Written out by hand from the code before the recipes came from the pack (wave 3, X6).
    let saw = Recipe::Saw.info();
    assert_eq!(saw.activity, "saw_planks");
    assert_eq!(saw.inputs, &[(Kind::Wood, 2)]);
    assert_eq!(saw.tool, Some(Kind::Saw));
    assert_eq!(saw.outputs, &[(Kind::Plank, 3)]);
    assert_eq!((saw.minutes, saw.wear, saw.oven), (60, 2, false));
    let mill = Recipe::Mill.info();
    assert_eq!(mill.activity, "mill_grain");
    assert_eq!(mill.inputs, &[(Kind::Grain, 2)]);
    assert_eq!(mill.tool, None);
    assert_eq!(mill.outputs, &[(Kind::Flour, 1)]);
    assert_eq!((mill.minutes, mill.wear, mill.oven), (30, 0, false));
    let bake = Recipe::Bake.info();
    assert_eq!(bake.activity, "bake");
    assert_eq!(bake.inputs, &[(Kind::Flour, 1), (Kind::Wood, 1)]);
    assert_eq!(bake.tool, None);
    assert_eq!(bake.outputs, &[(Kind::Loaf, 3)]);
    assert_eq!((bake.minutes, bake.wear, bake.oven), (45, 0, true));
    let stew = Recipe::Stew.info();
    assert_eq!(stew.activity, "craft_act.cook");
    assert_eq!(stew.inputs, &[(Kind::Grain, 1), (Kind::Wood, 1)]);
    assert_eq!(stew.tool, None);
    assert_eq!(stew.outputs, &[(Kind::Stew, 2)]);
    assert_eq!((stew.minutes, stew.wear, stew.oven), (30, 0, false));
    // The indexes of the saved entries and the pack's rows agree.
    assert_eq!(Recipe::all().count(), worldgraph::RECIPES.len());
    assert_eq!(Recipe::all().nth(2), Some(Recipe::Bake));
    assert_eq!(Recipe::of_activity("bake"), Some(Recipe::Bake));
    assert_eq!(Recipe::from_u8(255), None);
    assert_eq!(Recipe::from_u8(3), Some(Recipe::Stew));
}

#[test]
fn gift_records_the_split_without_a_payment() {
    let world = town();
    let mut things = Things::new();
    let mut l = Ledger::new();
    let lot = things.spawn(Kind::Grain, At::Held(P1), 3, Owner::Person(P1)).unwrap();
    let before = dig(&l, &things);
    assert_eq!(l.gift(&world, &mut things, lot, 1, P2, P1), Err(No::NotYours));
    assert_eq!(dig(&l, &things), before);
    let moved = l.gift(&world, &mut things, lot, 1, P1, P2).unwrap();
    assert_ne!(lot, moved);
    assert_eq!(things.get(lot).unwrap().qty, 2);
    assert_eq!(things.get(moved).unwrap().owner, Owner::Person(P2));
    assert!(matches!(l.entries(), [Entry::Moved { id, qty: 1, .. }] if *id == moved));
    l.sell(&world, &mut things, lot, 1, P1, P2, 0, 7).unwrap();
    assert!(matches!(&l.entries()[1..], [Entry::Pay { coins: 0, .. }, Entry::Moved { .. }]));
}

#[test]
fn sell_is_atomic() {
    let world = town();
    let mut things = Things::new();
    let mut l = Ledger::new();
    l.open(Account::Person(P1), 5);
    l.open(Account::Person(P2), 3);
    let grain = things.spawn(Kind::Grain, At::Held(P1), 10, Owner::Person(P1)).unwrap();
    let d = dig(&l, &things);
    assert_eq!(l.sell(&world, &mut things, grain, 4, P1, P2, 4, 7), Err(No::Funds));
    assert_eq!(dig(&l, &things), d);
    assert_eq!(l.sell(&world, &mut things, grain, 4, P2, P1, 1, 7), Err(No::NotYours));
    assert_eq!(l.sell(&world, &mut things, grain, 11, P1, P2, 1, 7), Err(No::Store(Refuse::TooFew)));
    assert_eq!(dig(&l, &things), d);
    l.sell(&world, &mut things, grain, 4, P1, P2, 3, 7).unwrap();
    assert_eq!(l.coins(Account::Person(P1)), 8);
    assert_eq!(l.coins(Account::Person(P2)), 0);
    assert_eq!(things.get(grain).unwrap().qty, 6);
    assert_eq!(things.held_by(P2).len(), 1);
    assert_eq!(things.total(Kind::Grain), 10);
    l.reconcile(&things, &[(Kind::Grain, 10)]).unwrap();
}

#[test]
fn random_operations_reconcile() {
    let world = town();
    let mut things = Things::new();
    let mut terrain = forest();
    let mut l = Ledger::new();
    let accts = [Account::Person(P1), Account::Person(P2), Account::Person(PersonId(3)), Account::Place(HOME), Account::Outside];
    for a in accts {
        l.open(a, 50);
    }
    let table = things.spawn(Kind::Table, ROOM, 1, Owner::Place(HOME)).unwrap();
    things.spawn(Kind::Wood, At::On(table), 5, Owner::Place(HOME)).unwrap();
    things.spawn(Kind::Grain, At::On(table), 5, Owner::Place(HOME)).unwrap();
    things.spawn(Kind::Saw, At::On(table), 1, Owner::Place(HOME)).unwrap();
    for p in 1..=3 {
        things.spawn(Kind::Axe, At::Held(PersonId(p)), 1, Owner::Person(PersonId(p))).unwrap();
        things.spawn(Kind::Grain, At::Held(PersonId(p)), 6, Owner::Person(PersonId(p))).unwrap();
    }
    let start = starts(&things);
    let (mut ok, mut refused, mut minted) = (0, 0, 0u64);
    let imports = [Kind::Grain, Kind::Wood, Kind::Flour, Kind::Loaf, Kind::Axe];
    for step in 0..2000u64 {
        let r = |k: u64, n: u32| kernel::draw_below(7, 3, step, k, 0, n);
        let person = PersonId(1 + r(1, 3));
        let ids = things.ids();
        let pick = ids[r(2, ids.len() as u32) as usize];
        let acct = accts[r(3, 5) as usize];
        let other = accts[r(4, 5) as usize];
        let before = (dig(&l, &things), terrain.clone());
        let res: Result<(), No> = match r(0, 10) {
            0 => l.pay(acct, other, r(5, 40), step as u32),
            1 => {
                let c = r(5, 20);
                l.mint(acct, c, 1);
                minted += c as u64;
                Ok(())
            }
            2 => l.sink(acct, r(5, 40), 2),
            3 | 4 => l.make(&world, &mut things, Recipe::ALL[r(5, 4) as usize], person, ROOM, r(6, 2) == 0).map(|_| ()),
            5 => l.eat(&world, &mut things, person, pick),
            6 => l.spoil(&mut things, pick, 1 + r(5, 3) as u16),
            7 => {
                let at = if r(6, 2) == 0 { At::Held(person) } else { ROOM };
                l.import(&mut things, imports[r(5, 5) as usize], 1 + r(7, 4) as u16, at, Owner::Person(person)).map(|_| ())
            }
            8 => l.sell(&world, &mut things, pick, 1 + r(5, 4) as u16, person, PersonId(1 + r(6, 3)), r(7, 30), 3),
            _ => l.fell(&world, &mut things, &mut terrain, person, pick, Pos::new(r(5, 20) as i32, 5), step as u32).map(|_| ()),
        };
        match res {
            Ok(()) => ok += 1,
            Err(_) => {
                refused += 1;
                assert_eq!(before.0, dig(&l, &things), "refused op changed state at {step}");
                assert!(before.1 == terrain);
            }
        }
        if step % 100 == 0 {
            l.reconcile(&things, &start).unwrap_or_else(|e| panic!("step {step}: {e}"));
            things.check().unwrap();
        }
    }
    l.reconcile(&things, &start).unwrap();
    assert!(ok > 200 && refused > 200, "{ok} {refused}");
    let b = l.balance(&things);
    assert_eq!(b.coins_total, b.coins_declared);
    assert!(minted > 0);
    assert!(l.entries().iter().any(|e| matches!(e, Entry::Made { .. })));
    assert!(l.entries().iter().any(|e| matches!(e, Entry::Felled { .. })));
    assert!(l.entries().iter().any(|e| matches!(e, Entry::Sink { .. })));
}

#[test]
fn eat_refuses_ruined_food() {
    let world = town();
    let mut things = Things::new();
    let mut l = Ledger::new();
    let loaf = things.spawn(Kind::Loaf, At::Held(P1), 2, Owner::Person(P1)).unwrap();
    things.wear(loaf, 100);
    let before = dig(&l, &things);
    assert_eq!(l.eat(&world, &mut things, P1, loaf), Err(No::Store(Refuse::Different)));
    assert_eq!(dig(&l, &things), before);
    assert!(l.entries().is_empty());
    let fresh = things.spawn(Kind::Loaf, At::Held(P1), 1, Owner::Person(P1)).unwrap();
    l.eat(&world, &mut things, P1, fresh).unwrap();
    assert!(matches!(l.entries(), [Entry::Eaten { by: P1, kind: Kind::Loaf, qty: 1 }]));
}

#[test]
fn sell_refuses_an_item_in_a_closed_chest() {
    let world = town();
    let mut things = Things::new();
    let mut l = Ledger::new();
    l.open(Account::Person(P2), 10);
    let barrel = things.spawn(Kind::Barrel, ROOM, 1, Owner::Person(P1)).unwrap();
    let grain = things.spawn(Kind::Grain, At::In(barrel), 2, Owner::Person(P1)).unwrap();
    things.set_open(barrel, false).unwrap();
    let before = dig(&l, &things);
    assert_eq!(l.sell(&world, &mut things, grain, 2, P1, P2, 5, 0), Err(No::Store(Refuse::Closed)));
    assert_eq!(dig(&l, &things), before);
    things.set_open(barrel, true).unwrap();
    l.sell(&world, &mut things, grain, 2, P1, P2, 5, 0).unwrap();
    assert_eq!(things.get(grain).unwrap().owner, Owner::Person(P2));
}

#[test]
fn spoil_refuses_a_tool_and_discard_keeps_the_entry() {
    let mut things = Things::new();
    let mut l = Ledger::new();
    let axe = things.spawn(Kind::Axe, At::Held(P1), 1, Owner::Person(P1)).unwrap();
    let before = dig(&l, &things);
    assert_eq!(l.spoil(&mut things, axe, 1), Err(No::Store(Refuse::Different)));
    assert_eq!(dig(&l, &things), before);
    assert!(l.entries().is_empty());
    l.discard(&mut things, axe, 1).unwrap();
    assert!(matches!(l.entries(), [Entry::Spoiled { kind: Kind::Axe, qty: 1 }]));
    assert!(things.get(axe).is_none());
}

#[test]
fn a_small_chain_is_explained() {
    let world = town();
    let mut things = Things::new();
    let mut terrain = forest();
    let mut l = Ledger::new();
    l.open(Account::Person(P1), 10);
    let axe = things.spawn(Kind::Axe, At::Held(P1), 1, Owner::Person(P1)).unwrap();
    things.spawn(Kind::Saw, At::Held(P1), 1, Owner::Person(P1)).unwrap();
    let start = starts(&things);
    l.fell(&world, &mut things, &mut terrain, P1, axe, Pos::new(1, 5), 1).unwrap(); // 8 wood
    l.make(&world, &mut things, Recipe::Saw, P1, ROOM, false).unwrap(); // -2 wood, +3 plank
    l.import(&mut things, Kind::Grain, 4, At::Held(P1), Owner::Person(P1)).unwrap();
    l.make(&world, &mut things, Recipe::Mill, P1, ROOM, false).unwrap(); // -2 grain +1 flour
    let loaves = l.make(&world, &mut things, Recipe::Bake, P1, ROOM, true).unwrap(); // -1 flour -1 wood +3 loaf
    l.eat(&world, &mut things, P1, loaves[0]).unwrap();
    l.reconcile(&things, &start).unwrap();
    let b = l.balance(&things);
    let row = |k: Kind| b.kinds.iter().find(|r| r.0 == k).copied().unwrap();
    assert_eq!(row(Kind::Wood), (Kind::Wood, 8, 3, 5));
    assert_eq!(row(Kind::Plank), (Kind::Plank, 3, 0, 3));
    assert_eq!(row(Kind::Grain), (Kind::Grain, 4, 2, 2));
    assert_eq!(row(Kind::Flour), (Kind::Flour, 1, 1, 0));
    assert_eq!(row(Kind::Loaf), (Kind::Loaf, 3, 1, 2));
    assert_eq!((b.coins_total, b.coins_declared), (10, 10));
}

#[test]
fn round_trip_and_digest() {
    let world = town();
    let mut things = Things::new();
    let mut terrain = forest();
    let mut l = Ledger::new();
    l.open(Account::Person(P1), 10);
    l.open(Account::Outside, 0);
    l.mint(Account::Place(HOME), 5, 9);
    l.pay(Account::Person(P1), Account::Outside, 4, 1).unwrap();
    l.sink(Account::Place(HOME), 2, 2).unwrap();
    let axe = things.spawn(Kind::Axe, At::Held(P1), 1, Owner::Person(P1)).unwrap();
    things.spawn(Kind::Saw, At::Held(P1), 1, Owner::Person(P1)).unwrap();
    l.fell(&world, &mut things, &mut terrain, P1, axe, Pos::new(0, 5), 1).unwrap();
    l.make(&world, &mut things, Recipe::Saw, P1, ROOM, false).unwrap();
    let g = l.import(&mut things, Kind::Grain, 3, At::Held(P1), Owner::Nobody).unwrap();
    l.spoil(&mut things, g, 1).unwrap();
    l.sell(&world, &mut things, g, 1, P1, P2, 0, 0).unwrap_or(());
    let mut bytes = Vec::new();
    l.encode(&mut bytes);
    let back = Ledger::decode(&bytes).unwrap();
    assert!(back == l);
    let (mut a, mut b) = (Hash64::new(), Hash64::new());
    l.digest(&mut a);
    back.digest(&mut b);
    assert_eq!(a.finish(), b.finish());
    let mut again = Vec::new();
    back.encode(&mut again);
    assert_eq!(bytes, again);
    assert!(Ledger::decode(&bytes[..bytes.len() - 1]).is_none());
    let mut c = Hash64::new();
    Ledger::new().digest(&mut c);
    assert_ne!(a.finish(), c.finish());
}
