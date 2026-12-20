//! Collision, doors and the purchase of the audit catalogue (docs/gameplay.md, section 9),
//! each fault on its seed with the catalogue's steps: W1 to W7 and I1.

use crate::game::{Game, Target};
use crate::pointer::Goal;
use kernel::PersonId;
use platform::Key;
use world::{PlaceKind, Pos};

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|a| a.to_string()).collect()
}

/// The default town of a seed, at noon plus `warp` minutes.
fn town(seed: &str, warp: &str) -> Game {
    crate::session(&crate::parse_options(&args(&["--seed", seed, "--warp", warp])), false)
}

/// Holds a walk key for up to `frames` frames, or until `stop` says so.
fn hold(g: &mut Game, key: Key, frames: u32, stop: &dyn Fn(&Game) -> bool) {
    g.key(key, true);
    for _ in 0..frames {
        g.step();
        if stop(g) {
            break;
        }
    }
    g.key(key, false);
    g.step();
}

fn tap(g: &mut Game, key: Key) {
    g.key(key, true);
    g.step();
    g.key(key, false);
    g.step();
}

fn put(g: &mut Game, x: i32, y: i32) {
    g.place_player(&format!("{x},{y}"));
    assert_eq!(g.player_tile(), Pos::new(x, y), "placed on a free tile");
}

fn tavern(g: &Game) -> kernel::PlaceId {
    g.sim.world().places.iter().find(|p| p.kind == PlaceKind::Tavern).unwrap().id
}

/// Walks into the door north of the tile `(x, y)` and stands inside the room.
fn walk_in(g: &mut Game, x: i32, y: i32) {
    put(g, x, y);
    hold(g, Key::WalkUp, 160, &|g| g.room.is_some());
    assert!(g.room.is_some(), "the door at {x},{} let the player in", y - 1);
}

#[test]
fn w1_after_a_bump_from_the_north_the_tile_is_the_free_one_and_the_planner_goes_on() {
    let mut g = town("1", "0");
    put(&mut g, 19, 24);
    assert!(!g.standable(Pos::new(19, 25)), "the tile south is solid on seed 1");
    hold(&mut g, Key::WalkDown, 60, &|_| false);
    assert_eq!(g.player_tile(), Pos::new(19, 24), "the reported tile is the free one");
    assert!(g.standable(g.player_tile()));
    let path = g.plan(Goal::Tile(Pos::new(19, 26)));
    assert!(path.is_some_and(|p| p.last() == Some(&Pos::new(19, 26))), "click-to-move plans from the free tile");
}

#[test]
fn w1_the_player_never_stands_on_a_solid_tile_after_any_bump() {
    for seed in ["1", "2", "3"] {
        let mut g = town(seed, "0");
        let start = g.player_tile();
        for (key, frames) in [(Key::WalkUp, 400), (Key::WalkLeft, 400), (Key::WalkDown, 400), (Key::WalkRight, 400), (Key::WalkUp, 200)] {
            hold(&mut g, key, frames, &|_| false);
            assert!(g.standable(g.player_tile()), "seed {seed} from {start:?}: {:?}", g.player_tile());
        }
    }
}

#[test]
fn w1_indoors_the_player_never_stands_on_a_solid_tile_after_any_bump() {
    let mut g = town("1", "0");
    walk_in(&mut g, 13, 21);
    for (key, frames) in [(Key::WalkUp, 200), (Key::WalkLeft, 200), (Key::WalkDown, 200), (Key::WalkRight, 200), (Key::WalkUp, 100)] {
        hold(&mut g, key, frames, &|_| false);
        assert!(g.room.is_some(), "the walk stayed in the room");
        assert!(g.standable(g.player_tile()), "indoors after {key:?}: {:?}", g.player_tile());
    }
}

#[test]
fn place_refuses_a_door_tile() {
    let mut g = town("1", "0");
    put(&mut g, 19, 24);
    let before = g.player_tile();
    // The door walk_in goes through on seed 1 is the tile north of 13,21: a door tile outdoors.
    let door = Pos::new(13, 20);
    assert_eq!(g.sim.world().map.get(door), world::Tile::Door, "a door tile on seed 1");
    g.place_player("13,20");
    assert_ne!(g.player_tile(), door, "the player is not placed on a door tile");
    assert_eq!(g.player_tile(), before, "the place is refused and the player stays");
    assert!(g.standable(g.player_tile()));
}

#[test]
fn w2_walking_south_onto_the_door_tile_offers_the_way_out_at_once() {
    let mut g = town("1", "0");
    walk_in(&mut g, 13, 21);
    hold(&mut g, Key::WalkDown, 80, &|_| false);
    let door = g.room.as_ref().unwrap().door_tile();
    assert_eq!(g.player_tile(), door);
    assert_eq!(g.target(), Some(Target::Exit));
    let card = crate::side::focus::model(&g);
    assert_eq!(card.title, "The way out");
    assert!(card.offers.iter().any(|(k, w)| *k == 'E' && w == "Leave"), "{:?}", card.offers);
    tap(&mut g, Key::Act);
    tap(&mut g, Key::Act);
    assert!(g.room.is_none(), "E leaves");
}

#[test]
fn w3_a_closed_home_door_says_it_is_a_home() {
    let mut g = town("1", "0");
    put(&mut g, 19, 15);
    hold(&mut g, Key::WalkUp, 60, &|_| false);
    let toast = g.toast.clone().expect("a word").0;
    assert!(toast.contains("home") && toast.contains("E knocks") && toast.contains("uninvited"), "{toast}");
}

mod slow {
    use super::*;

    #[test]
    fn w4_every_shut_public_door_says_the_same_on_the_card_and_in_the_toast_with_its_hours() {
        let mut seen = 0;
        for seed in ["1", "2", "3", "7", "42"] {
            // Two in the morning: every public place is shut.
            let g0 = town(seed, "840");
            let doors: Vec<_> = g0.sim.world().places.iter().filter(|p| p.indoor && crate::room::hours(&g0, p.id).is_some()).map(|p| (p.id, p.entry)).collect();
            for (id, entry) in doors {
                let mut g = town(seed, "840");
                assert!(!g.public_open(id));
                put(&mut g, entry.x, entry.y + 1);
                hold(&mut g, Key::WalkUp, 40, &|g| g.room.is_some());
                assert!(g.room.is_none(), "a shut door keeps the player out");
                let words = g.shut_words(id).expect("shut words");
                let (open, close) = crate::room::hours(&g, id).unwrap();
                assert!(words.contains(&format!("Open from {open} to {close}")), "{words}");
                assert_eq!(g.toast.as_ref().map(|t| t.0.as_str()), Some(words.as_str()), "the toast, seed {seed}");
                let card = crate::side::focus::model(&g);
                assert!(card.lines.contains(&words), "the card of {} says {:?}", words, card.lines);
                seen += 1;
            }
        }
        assert!(seen >= 10, "{seen} doors checked");
    }
}

#[test]
fn w6_the_player_at_the_front_of_the_counter_reaches_the_tavern_keeper_anywhere_along_it() {
    for seed in ["1", "2", "3", "7", "42"] {
        // From ten in the morning on, until the keeper is in the tavern.
        let found = (0..12).find_map(|h| {
            let g = town(seed, &format!("{}", (h - 2) * 60));
            let id = tavern(&g);
            let keeper = g.sim.world().people.iter().find(|p| p.work == id)?.id;
            (g.sim.bodies()[keeper.index()].inside == Some(id) && g.public_open(id)).then_some((g, id, keeper))
        });
        let (mut g, id, keeper) = found.unwrap_or_else(|| panic!("seed {seed}: the keeper is never in the tavern"));
        g.enter(id);
        let room = g.room.clone().unwrap();
        let counter: Vec<Pos> = room.things.iter().filter(|t| t.0 == crate::room::Furn::Counter).map(|t| t.1).collect();
        assert!(!counter.is_empty());
        for c in counter {
            let front = Pos::new(c.x, c.y + 1);
            assert!(room.walkable(front), "seed {seed}: the front of the counter at {front:?} can be stood on");
            g.x = front.x * g.tile + g.tile / 2;
            g.y = front.y * g.tile + g.tile * 3 / 4;
            let (kx, ky) = g.feet(keeper);
            assert!((kx - g.x).abs().max((ky - g.y).abs()) <= g.tile * 2, "seed {seed}: the keeper at {:?} is out of reach from {front:?}", g.tile_of(keeper));
            assert!(g.nearest().is_some(), "seed {seed}: somebody is in reach at {front:?}");
        }
    }
}

#[test]
fn w7_acting_facing_bare_floor_says_nothing_of_the_counter_and_an_unkept_counter_says_so_once() {
    let (mut ran_unkept, mut ran_kept) = (0, 0);
    for seed in ["2", "3"] {
        // One hour at a time from noon: the first time the tavern is open and nobody works in it, and
        // the first time somebody does.
        let mut unkept = None;
        let mut kept = None;
        for h in 0..10 {
            let g = town(seed, &format!("{}", h * 60 - 60));
            let id = tavern(&g);
            if !g.public_open(id) {
                continue;
            }
            let present = g.inside(id).iter().any(|&p| g.sim.world().person(p).work == id);
            let slot = if present { &mut kept } else { &mut unkept };
            if slot.is_none() {
                *slot = Some(g);
            }
        }
        for (mut g, is_kept) in [(unkept, false), (kept, true)].into_iter().filter_map(|(g, k)| g.map(|g| (g, k))) {
            let id = tavern(&g);
            if is_kept { ran_kept += 1 } else { ran_unkept += 1 }
            g.enter(id);
            let room = g.room.clone().unwrap();
            let c = room.things.iter().find(|t| t.0 == crate::room::Furn::Counter).unwrap().1;
            let front = Pos::new(c.x, c.y + 1);
            g.x = front.x * g.tile + g.tile / 2;
            g.y = front.y * g.tile + g.tile * 3 / 4;
            let saw = |g: &Game| g.lines.in_thread(crate::lines::Thread::Here).filter(|l| l.source == crate::lines::Source::Saw).count();
            // Facing the bare floor south of the front tile: nothing of the counter.
            hold(&mut g, Key::WalkDown, 1, &|_| false);
            g.toast = None;
            let before = saw(&g);
            assert!(room.thing(Pos::new(front.x, front.y + 1)).is_none());
            tap(&mut g, Key::Act);
            let said = g.toast.as_ref().map_or(String::new(), |t| t.0.clone());
            assert!(!said.contains("counter"), "seed {seed}: {said}");
            assert_eq!(saw(&g), before, "seed {seed}: facing bare floor says nothing at all");
            // Facing the counter.
            hold(&mut g, Key::WalkUp, 4, &|_| false);
            g.toast = None;
            tap(&mut g, Key::Act);
            let said = g.toast.as_ref().map_or(String::new(), |t| t.0.clone());
            if is_kept {
                assert!(!said.contains("Nobody"), "seed {seed}: {said}");
            } else {
                assert_eq!(said, "Nobody is at the counter.", "seed {seed}");
                let after_one = saw(&g);
                tap(&mut g, Key::Act);
                assert_eq!(saw(&g), after_one, "seed {seed}: a toast gives one line, said once");
            }
        }
    }
    assert!(ran_unkept > 0 && ran_kept > 0, "unkept {ran_unkept}, kept {ran_kept}: both cases ran");
}

/// Everything in the purses and the packs of the town, the player and the keeper: coins, items.
fn totals(g: &Game) -> (u32, u32) {
    let n = g.player.0 + 1;
    (0..n).map(|i| &g.soc.goods[PersonId(i).index()]).fold((0, 0), |(c, i), h| (c + h.coins, i + h.items().iter().map(|&(_, n)| u32::from(n)).sum::<u32>()))
}

#[test]
fn i1_a_purchase_takes_its_price_from_the_purse_the_state_shows_and_nothing_is_made_or_lost() {
    for seed in ["1", "7", "42"] {
        let mut g = town(seed, "0");
        let id = tavern(&g);
        let keeper = g.sim.world().people.iter().find(|p| p.work == id).unwrap().id;
        g.begin_trade(keeper);
        let (item, _) = g.soc.goods[keeper.index()].items()[0];
        let deal = g.deal_for(keeper, item, false);
        let (mine, theirs, before) = (g.soc.goods[g.player.index()].coins, g.soc.goods[keeper.index()].coins, totals(&g));
        assert!(g.make_offer(deal, talk::Tone::Plain), "seed {seed}: the keeper sells");
        let price = deal.coins;
        assert!(price > 0);
        assert_eq!(g.soc.goods[g.player.index()].coins, mine - price, "seed {seed}");
        assert_eq!(g.soc.goods[keeper.index()].coins, theirs + price, "seed {seed}");
        assert_eq!(totals(&g), before, "seed {seed}: nothing created or lost");
        // The state and the inventory the probe shows say the same purse.
        assert_eq!(g.soc.goods[g.player.index()].coins, mine - price);
    }
}

#[cfg(feature = "probe")]
mod probe {
    use super::*;
    use crate::probe::Machine;

    fn run(g: &mut Game, m: &mut Machine, cmd: &str) -> Vec<String> {
        m.run(g, cmd)
    }

    #[test]
    fn w1_goto_after_a_bump_succeeds() {
        let mut g = town("1", "0");
        let mut m = Machine::new(0, None).unwrap();
        assert!(run(&mut g, &mut m, "goto 19,24")[0].starts_with("arrived"));
        run(&mut g, &mut m, "walk s tiles=1");
        let r = run(&mut g, &mut m, "goto 19,26");
        assert!(r[0].starts_with("arrived x=19 y=26"), "{r:?}");
    }

    #[test]
    fn w5_walk_through_a_door_reports_the_tiles_walked() {
        let mut g = town("1", "0");
        let mut m = Machine::new(0, None).unwrap();
        run(&mut g, &mut m, "goto 13,21");
        let r = run(&mut g, &mut m, "walk n tiles=1");
        assert!(r[0].starts_with("moved tiles=1 "), "{r:?}");
    }

    /// A walk that enters a door counts the door's tile as one of the tiles walked.
    #[test]
    fn w5_a_walk_through_a_door_counts_the_door_tile() {
        for (from, tiles, want) in [("13,21", 2, 1), ("13,22", 3, 2)] {
            let mut g = town("1", "0");
            let mut m = Machine::new(0, None).unwrap();
            run(&mut g, &mut m, &format!("goto {from}"));
            let r = run(&mut g, &mut m, &format!("walk n tiles={tiles}"));
            assert!(r[0].starts_with(&format!("moved tiles={want} ")), "from {from}: {r:?}");
            assert!(g.room.is_some(), "from {from}: the door let the player in");
        }
    }

    /// The catalogue's steps of I1, through the trade window.
    #[test]
    fn i1_the_catalogue_steps_move_the_coins_in_state_and_inventory() {
        for seed in ["1", "7", "42"] {
            let mut g = town(seed, "0");
            let mut m = Machine::new(0, None).unwrap();
            let coins = |g: &mut Game, m: &mut Machine| -> u32 {
                let inv = run(g, m, "inv");
                let row = inv.iter().find(|l| l.starts_with("coins ")).unwrap().clone();
                let state = run(g, m, "state");
                let player = state.iter().find(|l| l.starts_with("player ")).unwrap().clone();
                let get = |s: &str| s.split("coins=").nth(1).unwrap().split(' ').next().unwrap().parse::<u32>().unwrap();
                assert_eq!(get(&row), get(&player), "seed {seed}: inv and state show one purse");
                get(&row)
            };
            for step in ["goto inn", "goto 2,3", "walk n tiles=1", "act"] {
                run(&mut g, &mut m, step);
            }
            let before = coins(&mut g, &mut m);
            for step in ["key Z", "key E", "key E"] {
                run(&mut g, &mut m, step);
            }
            let after = coins(&mut g, &mut m);
            assert!(after < before, "seed {seed}: {before} then {after}");
        }
    }
}
