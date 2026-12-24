//! What stands in the rooms of each kind of place, the most needed first.

use world::built::{FixtureKind as F, RoomUse, Side, Task};

use super::fit::Fitter;
use super::sizes::times;
use crate::rng::Rng;

/// Who a bed is made for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Sleeper {
    One,
    /// Two who share a bed.
    Two,
    Child,
}

/// The rooms of a level that are for a purpose.
fn rooms(fit: &Fitter, purpose: RoomUse) -> Vec<usize> {
    fit.d.level.rooms.iter().enumerate().filter(|(_, r)| r.purpose == purpose).map(|(i, _)| i).collect()
}

/// The seat of a house: stools for the poor, chairs for the rich, either for the rest.
fn seat(fit: &mut Fitter) -> F {
    match fit.wealth {
        0 => F::Stool,
        1 if fit.rng.below(2) == 0 => F::Stool,
        _ => F::Chair,
    }
}

/// The sides to stand a counter or an altar at, the wall across from the door first.
fn backs(rng: &mut Rng, door: Side) -> [Side; 3] {
    let (a, b) = (Side::ALL[(door as usize + 1) % 4], Side::ALL[(door as usize + 3) % 4]);
    if rng.below(2) == 0 { [door.back(), a, b] } else { [door.back(), b, a] }
}

/// Beds for the sleepers in these rooms, by turns; who finds none stays in the list.
pub(crate) fn beds(fit: &mut Fitter, rooms: &[usize], sleepers: &mut Vec<Sleeper>) {
    let mut turn = 0;
    // the broad beds first: they are the hardest to place
    sleepers.sort_by_key(|&s| s != Sleeper::Two);
    sleepers.retain(|&s| {
        let found = (0..rooms.len()).map(|i| rooms[(turn + i) % rooms.len()]).find(|&room| if s == Sleeper::Child { fit.cradle(room) } else { fit.bed(room, s == Sleeper::Two) });
        turn += 1;
        found.is_none()
    });
}

/// A chest for each of `adults`, by the beds first, then in the other rooms.
fn chests(fit: &mut Fitter, first: &[usize], then: &[usize], adults: usize) {
    for i in 0..adults {
        let near = (0..first.len()).map(|k| first[(i + k) % first.len()]);
        if !near.chain(then.iter().copied()).any(|room| fit.against(room, F::Chest, Task::Fetch, 1, |_, _| true)) {
            fit.lack(F::Chest, 0);
        }
    }
}

/// The things of the bedrooms beside the beds: something to sit on, to keep clothes in, a rug.
fn bedroom(fit: &mut Fitter, room: usize) {
    if fit.wealth > 0 {
        fit.stand(room, F::Cupboard, Task::Fetch, 1);
    }
    if fit.wealth > 1 && !fit.rug(room) {
        fit.lack(F::Rug, 0);
    }
}

/// A storey of bedrooms off a hall. In a home the sleepers who find a bed leave the list; a tavern has beds for guests.
pub(crate) fn storey(fit: &mut Fitter, home: bool, sleepers: &mut Vec<Sleeper>, adults: usize) {
    let bedrooms = rooms(fit, RoomUse::Bedroom);
    let halls = rooms(fit, RoomUse::Hall);
    if home {
        beds(fit, &bedrooms, sleepers);
        chests(fit, &bedrooms, &halls, adults);
    } else {
        for (i, &room) in bedrooms.iter().enumerate() {
            let two = fit.rng.percent(35);
            let first = fit.bed(room, two) || fit.bed(room, false);
            if !first {
                fit.lack(F::Bed, if i == 0 { 4 } else { 1 });
            } else if fit.rng.percent(60) && !fit.bed(room, false) {
                fit.lack(F::Bed, 0);
            }
            fit.stand(room, F::Chest, Task::Fetch, 1);
        }
    }
    for &room in &bedrooms {
        bedroom(fit, room);
    }
    for &room in &halls {
        fit.stand(room, F::Shelf, Task::Fetch, 1);
        if fit.wealth > 0 {
            fit.wall_seat(room, F::Bench);
        }
    }
}

/// The ground floor of a home: fire, beds for who has none above, a table with seats, the pieces of a trade worked at
/// home, and what the house can afford.
pub(crate) fn home(fit: &mut Fitter, sleepers: &mut Vec<Sleeper>, people: usize, adults: usize, chests_above: bool, trades: &[&str]) {
    if !fit.fire(0, F::Hearth, Task::Cook, 1) {
        fit.lack(F::Hearth, 3);
    }
    let bedrooms = rooms(fit, RoomUse::Bedroom);
    let mut to_sleep = bedrooms.clone();
    to_sleep.push(0);
    // each with a bed in the bedroom as long as it has room, then by the fire
    beds(fit, &bedrooms, sleepers);
    beds(fit, &to_sleep, sleepers);
    for _ in 0..sleepers.len() {
        fit.lack(F::Bed, 4);
    }
    let kind = seat(fit);
    let wanted = people.clamp(2, 6);
    let benches = people > 2 && fit.rng.percent(40);
    let free = fit.wealth > 0 && fit.rng.percent(50);
    let seated = fit.table(0, wanted, 1, (kind, benches), free);
    if seated == 0 {
        fit.lack(F::Table, 3);
    }
    for _ in seated..people {
        fit.lack(kind, 0);
    }
    for trade in trades {
        craft(fit, 0, trade, 1);
    }
    if !chests_above {
        chests(fit, &bedrooms, &[0], adults);
    }
    fit.stand(0, F::Shelf, Task::Fetch, 1);
    if fit.wealth > 0 {
        fit.stand(0, F::Cupboard, Task::Fetch, 1);
    }
    let more = if fit.rng.below(2) == 0 { F::Barrel } else { F::Sack };
    fit.stand(0, more, Task::Fetch, 1);
    if fit.wealth > 1 {
        fit.wall_seat(0, F::Bench);
    }
    if fit.wealth > 0 && !fit.rug(0) {
        fit.lack(F::Rug, 0);
    }
    for room in bedrooms {
        bedroom(fit, room);
    }
}

/// The ground floor of a tavern: the counter, the fire, tables; behind it the kitchen.
pub(crate) fn tavern(fit: &mut Fitter, door: Side) {
    let sides = backs(fit.rng, door);
    if !sides.into_iter().any(|s| fit.counter(0, s)) {
        fit.lack(F::Counter, 5);
    }
    if !fit.fire(0, F::Hearth, Task::Cook, 2) {
        fit.lack(F::Hearth, 2);
    }
    let floor = fit.d.level.rooms[0].cells;
    let tables = times(floor.width(), floor.height(), 81_000, fit.d.tile).clamp(1, 5);
    let mut seated = 0;
    for i in 0..tables {
        let benches = fit.rng.percent(60);
        let free = fit.rng.percent(50);
        let n = fit.table(0, 4, 2, (F::Stool, benches), free);
        if n == 0 {
            fit.lack(F::Table, if i == 0 { 3 } else { 0 });
        }
        seated += n;
    }
    if seated < 8 {
        fit.wall_seat(0, F::Bench);
    }
    let kitchen = rooms(fit, RoomUse::Store).first().copied();
    if let Some(room) = kitchen {
        if !fit.fire(room, F::Oven, Task::Cook, 1) {
            fit.lack(F::Oven, 0);
        }
        if !fit.free(room, F::Table, Task::Work, 2, None) && !fit.against(room, F::Table, Task::Work, 1, |_, _| true) {
            fit.lack(F::Table, 0);
        }
    }
    let room = kitchen.unwrap_or(0);
    fit.stand(room, F::Shelf, Task::Fetch, 1);
    fit.stand(room, F::Barrel, Task::Fetch, 1);
    fit.stand(0, F::Barrel, Task::Fetch, 1);
}

/// The ground floor of a store: the counter with shelves behind it, goods before it, the back room.
pub(crate) fn store(fit: &mut Fitter, door: Side) {
    let sides = backs(fit.rng, door);
    if !sides.into_iter().any(|s| fit.counter(0, s)) {
        fit.lack(F::Counter, 5);
    }
    for kind in [F::Crate, F::Sack, F::Barrel, F::Shelf, F::Crate, F::Sack] {
        fit.stand(0, kind, Task::Fetch, 1);
    }
    for room in rooms(fit, RoomUse::Store) {
        // who keeps the books sits at a table
        if fit.table(room, 1, 1, (F::Stool, false), false) == 0 {
            fit.lack(F::Table, 0);
        }
        stock(fit, room, F::Crate);
    }
}

/// A workshop: the pieces of its trade, and a store beside it.
pub(crate) fn workshop(fit: &mut Fitter, trades: &[&str]) {
    let mut done = false;
    for (i, trade) in trades.iter().enumerate() {
        done |= craft(fit, 0, trade, if i == 0 { 2 } else { 1 });
    }
    if trades.is_empty() {
        done = craft(fit, 0, "", 2);
    }
    if !done {
        fit.lack(F::Table, 5);
    }
    fit.wall_seat(0, F::Stool);
    fit.stand(0, F::Crate, Task::Fetch, 1);
    for room in rooms(fit, RoomUse::Store) {
        stock(fit, room, F::Sack);
    }
}

/// A shrine: the altar and the pews before it.
pub(crate) fn shrine(fit: &mut Fitter, door: Side) {
    let sides = backs(fit.rng, door);
    if !sides.into_iter().any(|s| fit.altar_and_pews(0, s)) {
        fit.lack(F::Altar, 5);
    }
    fit.stand(0, F::Chest, Task::Fetch, 1);
    fit.stand(0, F::Shelf, Task::Fetch, 1);
}

/// The pieces of one trade in a room, with `n` places at the first; true when its first piece found room.
fn craft(fit: &mut Fitter, room: usize, trade: &str, n: i32) -> bool {
    let work = Task::Work;
    let bench = |fit: &mut Fitter, n: i32| fit.free(room, F::Table, work, n, None) || fit.against(room, F::Table, work, n.min(1), |_, _| true) || fit.lack(F::Table, 0);
    match trade {
        "smith" => {
            let forge = fit.fire(room, F::Forge, work, n) || fit.lack(F::Forge, 3);
            let by = fit.d.level.fixtures_of(F::Forge).next().map(|(_, f)| super::draft::edge(f.floor, f.facing));
            if !fit.free(room, F::Anvil, work, n, by) {
                fit.lack(F::Anvil, 3);
            }
            bench(fit, 1);
            fit.stand(room, F::Rack, Task::Fetch, 1);
            fit.stand(room, F::Barrel, Task::Fetch, 1);
            forge
        }
        "baker" => {
            let oven = fit.fire(room, F::Oven, Task::Cook, 1) || fit.lack(F::Oven, 3);
            bench(fit, n);
            fit.stand(room, F::Sack, Task::Fetch, 1);
            fit.stand(room, F::Rack, Task::Fetch, 1);
            oven
        }
        "weaver" | "tailor" => {
            // the large loom is the weaver's; a tailor has a table to cut on
            let first = if trade == "weaver" { fit.against(room, F::Loom, work, 1, |_, _| true) || fit.lack(F::Loom, 0) } else { bench(fit, n) };
            fit.stand(room, F::SpinningWheel, work, 1) || first
        }
        "carpenter" | "cooper" => {
            let first = bench(fit, n);
            if n > 1 {
                bench(fit, 1);
            }
            fit.stand(room, F::Rack, Task::Fetch, 1);
            fit.stand(room, F::Barrel, Task::Fetch, 1);
            first
        }
        "potter" => {
            let first = bench(fit, n);
            fit.stand(room, F::Shelf, Task::Fetch, 1);
            fit.stand(room, F::Barrel, Task::Fetch, 1);
            first
        }
        _ => {
            let first = bench(fit, n);
            fit.stand(room, F::Shelf, Task::Fetch, 1);
            first
        }
    }
}

/// Stock in a store room or a cellar: racks along the walls, barrels, crates and sacks, as many as the floor allows.
pub(crate) fn stock(fit: &mut Fitter, room: usize, most: F) {
    let floor = fit.d.level.rooms[room].cells;
    let n = times(floor.width(), floor.height(), 40_500, fit.d.tile) + 1;
    fit.stand(room, F::Rack, Task::Fetch, 2);
    for _ in 1..n {
        let kind = match fit.rng.below(6) {
            0 => F::Rack,
            1 => F::Barrel,
            2 => F::Crate,
            3 => F::Sack,
            _ => most,
        };
        fit.stand(room, kind, Task::Fetch, 1);
    }
}
