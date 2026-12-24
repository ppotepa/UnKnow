use super::*;
use crate::ledger::Entry;
use world::Params;

fn gen(seed: u64, size: u16, people: u16) -> World {
    genesis::generate(&Params { seed, size, people, ..Params::default() })
}

pub(super) fn town(seed: u64) -> World {
    gen(seed, 44, 16)
}

fn total_food(l: &Living) -> u32 {
    l.things.total(Kind::Loaf) + l.things.total(Kind::Stew)
}

/// Removes every thing of the given kinds from the store, with entries.
pub(super) fn strip(l: &mut Living, kinds: &[Kind]) {
    for id in l.things.ids() {
        let Some(t) = l.things.get(id).copied() else { continue };
        if kinds.contains(&t.kind) {
            l.ledger.discard(&mut l.things, id, t.qty).unwrap();
        }
    }
}

pub(super) fn made(l: &Living, r: Recipe) -> usize {
    l.ledger.entries().iter().filter(|e| matches!(e, Entry::Made { recipe, .. } if *recipe == r)).count()
}

#[test]
fn seeding_furnishes_every_tavern_and_reconciles() {
    for seed in 1..=3 {
        let w = town(seed);
        let l = Living::seed(&w, seed);
        l.reconcile().unwrap();
        let taverns: Vec<_> = w.places.iter().filter(|p| p.kind == PlaceKind::Tavern).collect();
        assert!(!taverns.is_empty());
        for t in taverns {
            let table = l.things.ids().into_iter().find(|&i| {
                l.things.get(i).is_some_and(|x| x.kind == Kind::Table) && lies_at(&w, &l.things, i) == Some(t.id)
            });
            let table = table.expect("a table in the tavern");
            assert!(!l.things.contents(table).is_empty());
            let book = l.things.contents(table).into_iter().filter_map(|i| l.things.get(i)).find(|x| x.kind == Kind::Notebook).expect("a notebook on the table");
            match book.owner {
                Owner::Person(p) => assert!(p.index() < w.people.len()),
                o => panic!("notebook owned by {o:?}"),
            }
        }
    }
}

#[test]
fn every_surface_stands_at_a_fixture_of_the_plan_and_holds_its_own_things() {
    for seed in 1..=3 {
        let w = town(seed);
        let l = Living::seed(&w, seed);
        for id in l.things.ids() {
            let t = l.things.get(id).unwrap();
            // The stall on the square and the chest of a farm stand on open ground: no plan has them.
            let At::Floor { place, level, x, y } = t.at else { continue };
            let fixtures = match t.kind {
                Kind::Table => &[FixtureKind::Table][..],
                Kind::Counter => &[FixtureKind::Counter],
                Kind::Shelf => &[FixtureKind::Shelf, FixtureKind::Cupboard],
                Kind::Barrel => &[FixtureKind::Barrel],
                Kind::Chest => &[FixtureKind::Chest],
                _ => continue,
            };
            let plan = w.building(place).and_then(|b| b.level(level)).expect("a level");
            if t.kind == Kind::Chest && w.building(place).unwrap().levels.iter().all(|v| v.fixtures_of(FixtureKind::Chest).next().is_none()) {
                continue; // a chest of a household whose plan has none
            }
            let stands = plan.fixture_at(x, y).map(|f| plan.fixtures[f].kind);
            assert!(stands.is_some_and(|k| fixtures.contains(&k)), "{:?} at {x}, {y} of place {} stands at {stands:?}", t.kind, place.0);
        }
        // What lies on a table lies where that table stands.
        for id in l.things.ids() {
            if let At::On(s) = l.things.get(id).unwrap().at {
                assert!(matches!(l.things.get(s).unwrap().at, At::Floor { .. } | At::Tile(_)), "on a surface that stands nowhere");
            }
        }
    }
}

#[test]
fn ten_days_keep_every_book() {
    for seed in 1..=3 {
        let w = town(seed);
        let mut l = Living::seed(&w, seed);
        let coins = l.ledger.balance(&l.things).coins_total;
        for d in 1..=10 {
            l.day(&w, d, seed);
            l.reconcile().unwrap_or_else(|e| panic!("seed {seed} day {d}: {e}"));
            let b = l.ledger.balance(&l.things);
            assert_eq!(b.coins_total, coins);
            assert_eq!(b.coins_total, b.coins_declared);
            l.things.check().unwrap();
            for id in l.things.ids() {
                let t = l.things.get(id).unwrap();
                assert!(t.qty > 0 && t.condition <= 100);
            }
        }
    }
}

#[test]
fn food_is_eaten_and_only_made_food_replaces_it() {
    let w = town(1);
    // Without grain or fuel nothing can be baked, and food only falls.
    let mut l = Living::seed(&w, 1);
    strip(&mut l, &[Kind::Wood, Kind::Grain, Kind::Flour]);
    let mut prev = total_food(&l);
    let mut falling = false;
    for d in 1..=5 {
        let rep = l.day(&w, d, 1);
        let now = total_food(&l);
        assert!(now <= prev);
        falling |= now < prev;
        assert!(rep.eaten > 0 || now == prev);
        assert!(rep.made.iter().all(|&(_, r)| r == Recipe::Saw));
        prev = now;
        l.reconcile().unwrap();
    }
    assert!(falling);
    assert_eq!(made(&l, Recipe::Bake), 0);
    // With grain and fuel the cook mills and bakes; the loaves come from Made entries only.
    let mut l = Living::seed(&w, 1);
    let start = total_food(&l);
    let mut eaten = 0;
    for d in 1..=5 {
        eaten += l.day(&w, d, 1).eaten;
    }
    assert!(made(&l, Recipe::Mill) > 0 && made(&l, Recipe::Bake) > 0);
    assert_eq!(total_food(&l), start + 3 * made(&l, Recipe::Bake) as u32 + 2 * made(&l, Recipe::Stew) as u32 - eaten);
    l.reconcile().unwrap();
}

/// Packet 2S7: the saw used to take every piece of wood, the oven went cold after about a
/// month and grain piled up. Over 100 days bread is baked in every week, on three seeds.
#[test]
fn bread_is_baked_every_week_for_a_hundred_days() {
    for seed in 1..=3u64 {
        let w = town(seed);
        let mut l = Living::seed(&w, seed);
        let mut week = [0u32; 15];
        for d in 1..=100u32 {
            let rep = l.day(&w, d, seed);
            week[((d - 1) / 7) as usize] += rep.made.iter().filter(|&&(_, r)| r == Recipe::Bake).count() as u32;
        }
        l.reconcile().unwrap();
        assert!(week[..14].iter().all(|&n| n > 0), "seed {seed}: bakes by week {week:?}");
    }
}

/// The default town of the headless run: 30 people on a map of 96.
fn default_town(seed: u64) -> World {
    genesis::generate(&Params { seed, ..Params::default() })
}

/// Hungry people (hunger 60 or more) at the end of each of `days` days, and the ledger's state.
fn hungry_by_day(seed: u64, days: u32) -> Vec<usize> {
    let w = default_town(seed);
    let mut l = Living::seed(&w, seed);
    let mut out = Vec::new();
    for d in 1..=days {
        let rep = l.day(&w, d, seed);
        out.push(rep.hungry.len());
        l.reconcile().unwrap_or_else(|e| panic!("seed {seed} day {d}: {e}"));
        let b = l.ledger.balance(&l.things);
        assert_eq!(b.coins_total, b.coins_declared, "seed {seed} day {d}");
    }
    out
}

fn median(mut v: Vec<usize>) -> usize {
    v.sort_unstable();
    v[v.len() / 2]
}

/// Packet 2S9: with nothing missing about 25 of 30 people stood at hunger 60 or more from day 6.
/// Now the town feeds itself: on the median day fewer than one in ten is hungry.
#[test]
fn the_town_feeds_itself_for_thirty_days() {
    for seed in 1..=5u64 {
        let hungry = hungry_by_day(seed, 30);
        assert!(median(hungry.clone()) < 3, "seed {seed}: hungry by day {hungry:?}");
    }
}

/// The same over 100 days: stores carry over from one harvest to the next.
#[test]
fn the_town_feeds_itself_for_a_hundred_days() {
    for seed in 1..=3u64 {
        let hungry = hungry_by_day(seed, 100);
        assert!(median(hungry.clone()) < 3, "seed {seed}: hungry by day {hungry:?}");
    }
}

#[test]
fn without_an_axe_nothing_is_felled_and_the_saw_runs_dry() {
    let w = gen(2, 64, 30);
    assert!(w.people.iter().any(|p| p.trade == "carpenter"), "needs a carpenter");
    let carpenters: Vec<PersonId> = w.people.iter().filter(|p| p.trade == "carpenter").map(|p| p.id).collect();
    let mut bare = Living::seed(&w, 2);
    strip(&mut bare, &[Kind::Axe]);
    let mut idle = false;
    for d in 1..=10 {
        let r = bare.day(&w, d, 2);
        assert!(r.felled.is_empty());
        idle |= r.idle_for_lack.iter().any(|&(p, k)| k == Kind::Wood && carpenters.contains(&p));
        bare.reconcile().unwrap();
    }
    assert!(idle, "the carpenter never ran short of wood");
    assert_eq!(bare.terrain.rev(), 0);
    assert!(!bare.changed_terrain());

    let mut with = Living::seed(&w, 2);
    let mut felled = 0;
    for d in 1..=10 {
        felled += with.day(&w, d, 2).felled.len();
        with.reconcile().unwrap();
    }
    assert!(felled > 0);
    assert!(with.terrain.rev() > 0);
    assert!(with.changed_terrain());
    assert!(with.take_terrain_change());
    assert!(!with.changed_terrain());
    assert!(made(&with, Recipe::Saw) > made(&bare, Recipe::Saw));
}

#[test]
fn a_person_without_food_or_coins_stays_hungry_and_hunger_falls_only_by_eating() {
    let w = town(3);
    let mut l = Living::seed(&w, 3);
    let who = w.people.iter().find(|p| p.trade != "host" && p.trade != "cook").unwrap().id;
    let home = w.person(who).home;
    // The whole household is penniless, so nobody stocks its chest for this person.
    let penniless = |l: &mut Living| {
        for p in w.people.iter().filter(|p| p.home == home) {
            let coins = l.ledger.coins(Account::Person(p.id));
            l.ledger.sink(Account::Person(p.id), coins, 0).unwrap();
        }
    };
    penniless(&mut l);
    // Strip this person's own food: everything at home and in their hands.
    for id in l.things.ids() {
        let Some(t) = l.things.get(id).copied() else { continue };
        if edible(t.kind) && lies_at(&w, &l.things, id) == Some(home) {
            l.ledger.discard(&mut l.things, id, t.qty).unwrap();
        }
    }
    let mut prev: Vec<u8> = w.people.iter().map(|p| l.hunger(p.id)).collect();
    let mut ate_before: Vec<u32> = w.people.iter().map(|p| eaten_by(&l, p.id)).collect();
    let mut last = l.hunger(who);
    for d in 1..=8 {
        let rep = l.day(&w, d, 3);
        // The day's wages are taken back.
        penniless(&mut l);
        assert!(l.hunger(who) >= last);
        last = l.hunger(who);
        if d >= 3 {
            assert!(rep.hungry.contains(&who));
        }
        for p in &w.people {
            let now = l.hunger(p.id);
            let ate = eaten_by(&l, p.id);
            if now < prev[p.id.index()] {
                assert!(ate > ate_before[p.id.index()], "hunger of {:?} fell without a meal", p.id);
            }
            prev[p.id.index()] = now;
            ate_before[p.id.index()] = ate;
        }
    }
    assert!(l.hunger(who) >= HUNGRY);
}

#[test]
fn save_round_trip_and_same_seed_same_digest() {
    let run = |seed: u64| {
        let w = town(seed);
        let mut l = Living::seed(&w, seed);
        for d in 1..=10 {
            l.day(&w, d, seed);
        }
        l
    };
    let (a, b) = (run(4), run(4));
    let dig = |l: &Living| {
        let mut h = Hash64::new();
        l.digest(&mut h);
        h.finish()
    };
    assert_eq!(dig(&a), dig(&b));
    assert_ne!(dig(&a), dig(&run(5)));
    let mut bytes = Vec::new();
    a.encode(&mut bytes);
    let back = Living::decode(&bytes).expect("decodes");
    assert_eq!(dig(&back), dig(&a));
    let mut again = Vec::new();
    back.encode(&mut again);
    assert_eq!(bytes, again);
    bytes.truncate(bytes.len() - 1);
    assert!(Living::decode(&bytes).is_none());
    // A second call for the same day does nothing.
    let mut c = run(4);
    let before = dig(&c);
    let w = town(4);
    let rep = c.day(&w, 10, 4);
    assert_eq!(rep.eaten, 0);
    assert_eq!(dig(&c), before);
}

/// Fills every free place of the surfaces of a tavern with cups.
pub(super) fn fill_surfaces(w: &World, l: &mut Living, tavern: PlaceId) {
    for s in l.surfaces(w, tavern) {
        let cap = l.things.get(s).unwrap().kind.info().capacity as usize;
        while l.things.contents(s).len() < cap {
            l.ledger.import(&mut l.things, Kind::Cup, 1, At::On(s), Owner::Place(tavern)).unwrap();
        }
    }
}

pub(super) fn host_of(w: &World, l: &Living) -> PersonId {
    seller_of(w, &l.job, l.ovens[0]).unwrap()
}

#[test]
fn only_a_resident_can_eat_the_loaf_they_hold() {
    let w = town(1);
    let mut l = Living::seed(&w, 1);
    let who = w.people[0].id;
    strip(&mut l, &[Kind::Loaf, Kind::Stew]);
    let loaf = l.ledger.import(&mut l.things, Kind::Loaf, 1, At::Held(who), Owner::Person(who)).unwrap();
    l.set_hunger(who, WANTS_MEAL);
    for person in &w.people {
        l.remove_person(person.id);
    }

    assert_eq!(l.day(&w, 1, 1).eaten, 0);
    assert_eq!(l.hunger_count(&w), (0, 0));
    assert_eq!(l.hunger(who), WANTS_MEAL);
    assert_eq!(l.things.get(loaf).unwrap().qty, 1);

    l.return_person(who);
    assert_eq!(l.day(&w, 2, 1).eaten, 1);
    assert!(l.things.get(loaf).is_none());
    assert_eq!(l.hunger(who), WANTS_MEAL.saturating_add(RISE).min(100).saturating_sub(MEAL));
    l.reconcile().unwrap();
}

/// Packet W9: the bread bought for a household lay shut in the home chest and nobody ate it.
/// A person opens the closed chest of their own home, takes a loaf and closes it again.
#[test]
fn home_bread_is_eaten() {
    let w = town(1);
    let mut l = Living::seed(&w, 1);
    strip(&mut l, &[Kind::Loaf, Kind::Stew]);
    let p = w.people.iter().find(|p| w.people.iter().filter(|q| q.home == p.home).count() >= 1).unwrap();
    l.hunger.fill(0);
    let coins = l.ledger.coins(Account::Person(p.id));
    l.ledger.sink(Account::Person(p.id), coins, 0).unwrap();
    let chest = l.find_at(&w, Kind::Chest, p.home).expect("a chest at home");
    l.things.set_open(chest, true).unwrap();
    l.ledger.import(&mut l.things, Kind::Loaf, 2, At::In(chest), Owner::Place(p.home)).unwrap();
    l.things.set_open(chest, false).unwrap();
    l.hunger[p.id.index()] = 50;
    let mut rep = LivingReport::default();
    l.meals(&w, 1, &mut rep);
    assert_eq!(rep.eaten, 1);
    assert_eq!(rep.eaten_home, 1, "the household's bread was not eaten");
    assert_eq!(l.total_at(&w, Kind::Loaf, p.home), 1);
    assert!(!l.things.get(chest).unwrap().open, "the chest is closed again");
    assert_eq!(l.hunger(p.id), 0);
    l.reconcile().unwrap();
}

/// Packet W9: everyone eats daily, so the till is a meal's price for each person.
#[test]
fn the_till_holds_a_day_of_meals() {
    let w = default_town(1);
    let mut l = Living::seed(&w, 1);
    let host = host_of(&w, &l);
    let till = PRICE * w.people.len() as u32;
    assert_eq!(till, 2 * 30);
    let buyer = w.people.iter().find(|p| p.id != host).unwrap().id;
    l.ledger.mint(Account::Person(buyer), 300, 1);
    l.ledger.pay(Account::Person(buyer), Account::Person(host), 300, 1).unwrap();
    l.pay_wages(&w, 1);
    let kept = l.ledger.coins(Account::Person(host));
    assert!(kept >= till && kept < till + 29, "the host keeps {kept}, the till is {till}");
    l.reconcile().unwrap();
}

/// Packet W9: the host paid out the whole balance above the till, the coins they began with
/// included. Only the day's takings are shared.
#[test]
fn wages_are_the_days_takings() {
    let w = default_town(1);
    let mut l = Living::seed(&w, 1);
    let host = host_of(&w, &l);
    let others = w.people.len() as u32 - 1;
    let total = l.ledger.balance(&l.things).coins_total;
    // Rich in coins on day 1 but nothing taken: nothing is paid out.
    l.ledger.mint(Account::Person(host), 500, 0);
    let before: Vec<u32> = w.people.iter().map(|p| l.ledger.coins(Account::Person(p.id))).collect();
    l.pay_wages(&w, 1);
    let after: Vec<u32> = w.people.iter().map(|p| l.ledger.coins(Account::Person(p.id))).collect();
    assert_eq!(before, after, "wages were paid out of coins that were not takings");
    // Then 100 coins are taken: a share of them, and not more, is paid out.
    let buyer = w.people.iter().find(|p| p.id != host).unwrap().id;
    l.ledger.mint(Account::Person(buyer), 100, 2);
    l.ledger.pay(Account::Person(buyer), Account::Person(host), 100, 2).unwrap();
    let host_before = l.ledger.coins(Account::Person(host));
    l.pay_wages(&w, 2);
    let paid = host_before - l.ledger.coins(Account::Person(host));
    assert_eq!(paid, 100, "every coin taken is paid out, none is lost to the division");
    assert!(paid % others != 0, "the test must cover coins left over by the division");
    assert_eq!(l.ledger.balance(&l.things).coins_total, total + 600);
    l.reconcile().unwrap();
}

/// Packet S: a day's takings under one coin for each resident used to pay nothing and stay with
/// the host, who by day 60 held nearly all the town's coins. Now every coin is paid out.
#[test]
fn small_takings_are_paid_out_too() {
    let w = default_town(1);
    let mut l = Living::seed(&w, 1);
    let host = host_of(&w, &l);
    l.ledger.mint(Account::Person(host), 500, 0);
    l.pay_wages(&w, 1);
    let buyer = w.people.iter().find(|p| p.id != host).unwrap().id;
    l.ledger.mint(Account::Person(buyer), 10, 2);
    l.ledger.pay(Account::Person(buyer), Account::Person(host), 10, 2).unwrap();
    let host_before = l.ledger.coins(Account::Person(host));
    l.pay_wages(&w, 2);
    assert_eq!(host_before - l.ledger.coins(Account::Person(host)), 10);
    l.reconcile().unwrap();
}

/// Packet W9: stews stack, so the counter does not fill with them and the oven keeps working
/// while there is demand.
#[test]
fn the_counter_does_not_fill_with_stews() {
    for seed in 1..=3u64 {
        let w = default_town(seed);
        let mut l = Living::seed(&w, seed);
        let tavern = l.ovens[0];
        let wanted = meals_wanted(&w);
        let mut blocked = 0;
        for d in 1..=30u32 {
            blocked += l.day(&w, d, seed).blocked;
            let stacks = l.surfaces(&w, tavern).into_iter().flat_map(|s| l.things.contents(s)).filter(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Stew)).count();
            assert!(stacks <= 2, "seed {seed} day {d}: {stacks} stacks of stew");
            l.reconcile().unwrap();
        }
        assert_eq!(blocked, 0, "seed {seed}: the cook skipped a firing for want of a place");
        let _ = wanted;
    }
}

/// Packet W9: a sale made in talk (its `why` is not the day) is in the day's takings, and what
/// one host pays another as wages is not.
#[test]
fn a_talk_sale_is_in_the_days_takings() {
    let w = default_town(1);
    let mut l = Living::seed(&w, 1);
    let host = host_of(&w, &l);
    let tavern = l.ovens[0];
    let buyer = w.people.iter().find(|p| p.id != host).unwrap().id;
    l.ledger.mint(Account::Person(buyer), 50, 0);
    let loaf = l.surfaces(&w, tavern).into_iter().flat_map(|s| l.things.contents(s)).find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf)).unwrap();
    let owner = l.things.get(loaf).unwrap().owner;
    l.things.set_owner(loaf, Owner::Person(host)).unwrap();
    let _ = owner;
    l.ledger.sell(&w, &mut l.things, loaf, 1, host, buyer, 50, 3).unwrap();
    assert_eq!(l.takings(host, &w), 50);
    l.reconcile().unwrap();
}

/// The wage mark is saved: a sale made before a save is in the takings after a load.
#[test]
fn takings_survive_a_save() {
    let w = default_town(1);
    let mut l = Living::seed(&w, 1);
    let host = host_of(&w, &l);
    let tavern = l.ovens[0];
    let buyer = w.people.iter().find(|p| p.id != host).unwrap().id;
    l.ledger.mint(Account::Person(buyer), 50, 0);
    let loaf = l.surfaces(&w, tavern).into_iter().flat_map(|s| l.things.contents(s)).find(|&i| l.things.get(i).is_some_and(|t| t.kind == Kind::Loaf)).unwrap();
    l.things.set_owner(loaf, Owner::Person(host)).unwrap();
    l.ledger.sell(&w, &mut l.things, loaf, 1, host, buyer, 50, 3).unwrap();
    let mut bytes = Vec::new();
    l.encode(&mut bytes);
    let back = Living::decode(&bytes).expect("decodes");
    assert_eq!(back.takings(host, &w), l.takings(host, &w));
    assert_eq!(back.takings(host, &w), 50);
}

/// Packet W9: what one host pays another as wages is not takings.
#[test]
fn wages_between_hosts_are_not_takings() {
    // The towns have one tavern: a second oven is made of the workshop, staffed by its worker.
    let w = default_town(1);
    let mut l = Living::seed(&w, 1);
    let second = w.places.iter().find(|p| p.kind == PlaceKind::Workshop).unwrap().id;
    let worker = w.people.iter().find(|p| l.job[p.id.index()] == second).expect("a worker at the workshop").id;
    l.ovens.push(second);
    let hosts: Vec<PersonId> = l.ovens.iter().filter_map(|&t| seller_of(&w, &l.job, t)).collect();
    assert_eq!(hosts.len(), 2);
    assert!(hosts.contains(&worker));
    assert_ne!(hosts[0], hosts[1]);
    l.ledger.pay(Account::Person(hosts[1]), Account::Person(hosts[0]), 10, 5).unwrap();
    assert_eq!(l.takings(hosts[0], &w), 0, "{hosts:?}");
    l.reconcile().unwrap();
}

/// Packet W9: with the surfaces full the loaves fell into the barrel and were never sold. They
/// now join the stack on the counter, and nothing is baked when there is no place for it.
#[test]
fn baked_bread_reaches_the_counter() {
    let w = town(1);
    let mut l = Living::seed(&w, 1);
    let tavern = l.ovens[0];
    fill_surfaces(&w, &mut l, tavern);
    assert_eq!(l.room_for_food(&w, tavern), 0);
    let before = l.for_sale(&w, tavern);
    let mut rep = LivingReport::default();
    l.cook(&w, &mut rep);
    assert!(made(&l, Recipe::Bake) > 0, "nothing was baked");
    assert!(l.for_sale(&w, tavern) > before);
    for id in l.things.ids() {
        let t = l.things.get(id).unwrap();
        if edible(t.kind) && lies_at(&w, &l.things, id) == Some(tavern) {
            assert!(matches!(t.at, At::On(_)), "{:?} of the tavern lies off the counter: {:?}", t.kind, t.at);
        }
    }
    l.reconcile().unwrap();
    // With no loaf on the counter to join and no free place, the oven is left cold.
    let mut l = Living::seed(&w, 1);
    strip(&mut l, &[Kind::Loaf, Kind::Stew]);
    fill_surfaces(&w, &mut l, tavern);
    let mut rep = LivingReport::default();
    l.cook(&w, &mut rep);
    assert_eq!(made(&l, Recipe::Bake) + made(&l, Recipe::Stew), 0);
    assert_eq!(l.things.total(Kind::Loaf) + l.things.total(Kind::Stew), 0);
    l.reconcile().unwrap();
}

/// Prints the figures of packet W9 (run with `--ignored --nocapture`).
#[test]
#[ignore]
fn measure_the_food_chain() {
    for seed in 1..=5u64 {
        let w = default_town(seed);
        let mut l = Living::seed(&w, seed);
        let (mut hungry, mut eaten, mut home) = (Vec::new(), 0, 0);
        for d in 1..=30u32 {
            let r = l.day(&w, d, seed);
            hungry.push(r.hungry.len());
            eaten += r.eaten;
            home += r.eaten_home;
            l.reconcile().unwrap();
        }
        let e = |k: Kind| l.ledger.entries().iter().map(|x| match x { crate::ledger::Entry::Eaten { kind, qty, .. } if *kind == k => *qty as u32, _ => 0 }).sum::<u32>();
        let host = host_of(&w, &l);
        let b = l.ledger.balance(&l.things);
        println!("MEASURE seed {seed}: hungry median {} max {} eaten {eaten} loaves {} stews {} home {home} host coins {} coins {}/{}", median(hungry.clone()), hungry.iter().max().unwrap(), e(Kind::Loaf), e(Kind::Stew), l.ledger.coins(Account::Person(host)), b.coins_total, b.coins_declared);
    }
}

#[test]
fn without_removes_every_thing_of_the_kind_and_reconcile_holds() {
    for (w, kinds) in [(Without::Axe, vec![Kind::Axe]), (Without::Spade, vec![Kind::Spade]), (Without::Food, vec![Kind::Loaf, Kind::Stew, Kind::Grain]), (Without::Wood, vec![Kind::Wood])] {
        let world = genesis::generate(&world::Params { seed: 1, size: 48, people: 12, ..world::Params::default() });
        let mut l = Living::seed(&world, 1);
        assert!(kinds.iter().any(|&k| l.things.total(k) > 0), "{}: something to remove", w.name());
        l.without(w);
        for k in kinds {
            assert_eq!(l.things.total(k), 0, "{}", w.name());
        }
        assert_eq!(l.reconcile(), Ok(()), "{}", w.name());
    }
}
