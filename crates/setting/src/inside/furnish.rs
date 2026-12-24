//! What stands on a level: which solid shows each fixture of the plan, and the walls between the rooms with their
//! doorways.

use crate::plan::{turn_of, House, Span, Town};
use crate::solids::Freedom;
use scenery::kinds::kind_of;
use solid::math::fixed;
use solid::Val;
use world::built::{Building, Cell, Fixture, FixtureKind, Level, OpeningKind, Rect, RoomUse, Side};
use world::PlaceKind;

/// A map of settings.
fn said(kind: &str, seed: f64) -> Val {
    let mut d = Val::map();
    d.set("kind", kind).set("seed", seed);
    d
}
/// A number held within the range a kind has for it, on its steps where they are whole.
fn held(kind: &str, key: &str, x: f64) -> f64 {
    kind_of(kind).and_then(|k| k.range.iter().find(|r| r.key == key)).map_or(x, |r| fixed(x.clamp(r.least, r.most), 3))
}

/// The floor of a fixture in its own frame: along its front, then from its front to its back.
pub(crate) fn sizes(town: &Town, f: &Fixture) -> [f64; 2] {
    let s = town.span(f.floor);
    if matches!(f.facing, Side::North | Side::South) {
        [s.wide(), s.deep()]
    } else {
        [s.deep(), s.wide()]
    }
}

/// What a kind of place keeps on its shelves, its racks and its tables.
struct Taste {
    shelf: &'static str,
    rack: &'static str,
    table: &'static str,
    counter: &'static str,
}
fn taste(town: &Town, b: &Building, room: Option<RoomUse>) -> Taste {
    let kind = town.place(b.place).map(|p| p.kind);
    let trade = town.trade(b.place).unwrap_or("");
    let plain = Taste { shelf: "crockery", rack: "mixed", table: "supper", counter: "goods" };
    match (kind, room) {
        (Some(PlaceKind::Shrine), _) => Taste { shelf: "books", table: "bare", ..plain },
        (Some(PlaceKind::Tavern), Some(RoomUse::Taproom)) => Taste { counter: "tavern", ..plain },
        (Some(PlaceKind::Tavern), _) => Taste { shelf: "stores", rack: "casks", table: "bread", counter: "tavern" },
        (Some(PlaceKind::Store), Some(RoomUse::Shop)) => Taste { shelf: "stores", ..plain },
        (Some(PlaceKind::Store), _) => Taste { shelf: "stores", table: "work", ..plain },
        (Some(PlaceKind::Workshop), Some(RoomUse::Store)) => Taste { shelf: "stores", table: "bare", ..plain },
        (Some(PlaceKind::Workshop), _) => match trade {
            "baker" => Taste { shelf: "bread", rack: "sacks", table: "bread", counter: "food" },
            "tailor" | "weaver" => Taste { shelf: "cloth", table: "cloth", counter: "cloth", ..plain },
            "potter" => Taste { rack: "pots", table: "work", ..plain },
            _ => Taste { shelf: "tools", rack: "crates", table: "work", ..plain },
        },
        _ => plain,
    }
}

/// The solid of a fixture: its description, and how it may be brought onto its floor. `light`: a candle stands on it
/// if it can carry one.
pub(crate) fn shown(town: &Town, house: &House, b: &Building, level: &Level, f: &Fixture, light: bool) -> (Val, Freedom) {
    let [a, deep] = sizes(town, f);
    let rich = fixed(house.plan.rich * 100.0, 0);
    let room = level.room_at((f.floor.x0 + f.floor.x1) / 2, (f.floor.y0 + f.floor.y1) / 2).map(|r| level.rooms[r].purpose);
    let taste = taste(town, b, room);
    let seed = f64::from(f.seed) + 1.0;
    let candle = if light { "candle" } else { "none" };
    let high = house.high(level.nr);
    let odd = f.seed % 3;
    let wall = Freedom { quarter: false, back: true, grow: 1.12 };
    let open = Freedom { quarter: false, back: false, grow: 1.12 };
    let any = Freedom { quarter: true, back: false, grow: 1.12 };
    let of = |kind: &str| said(kind, seed);
    // the settings a kind has under the name of its measure
    let with = |kind: &str, all: &[(&str, f64)], words: &[(&str, &str)]| {
        let mut d = said(kind, seed);
        all.iter().for_each(|(k, x)| {
            d.set(k, held(kind, k, *x));
        });
        words.iter().for_each(|(k, w)| {
            d.set(k, *w);
        });
        d
    };
    match f.kind {
        FixtureKind::Bed => (with("bed", &[("wealth", rich)], &[("wide", if a > 1.05 { "double" } else { "single" })]), wall),
        FixtureKind::Cradle => (with("cradle", &[("rock", 0.0)], &[]), any),
        FixtureKind::Table => (with("table", &[("long", a), ("wide", deep), ("wealth", rich)], &[("legs", if odd == 0 { "trestle" } else { "legs" }), ("laid", taste.table), ("light", candle)]), open),
        FixtureKind::Bench => (with("benchIn", &[("long", a)], &[]), open),
        FixtureKind::Chair => (with("chair", &[("wealth", rich)], &[("back", ["slats", "board", "cross"][usize::from(odd)])]), open),
        FixtureKind::Stool => (with("stool", &[], &[("seat", if odd == 0 { "square" } else { "round" })]), any),
        FixtureKind::Chest => (with("chest", &[("long", a), ("wealth", rich)], &[("lid", if odd == 0 { "flat" } else { "domed" })]), wall),
        FixtureKind::Shelf => (with("shelf", &[("long", a), ("rows", if rich < 35.0 { 2.0 } else { 3.0 })], &[("load", taste.shelf)]), wall),
        FixtureKind::Cupboard => (with("cupboard", &[("long", a), ("tall", 1.6 + 0.4 * house.plan.rich), ("wealth", rich)], &[]), wall),
        FixtureKind::Counter => (with("counter", &[("long", a)], &[("wares", taste.counter), ("light", candle)]), open),
        FixtureKind::Hearth => (with("hearth", &[("wide", a - 0.1), ("high", high), ("wealth", rich)], &[("hood", if house.d.is("walls", "stone") { "stone" } else { "plaster" })]), wall),
        FixtureKind::Oven => (with("oven", &[("wide", a), ("high", high)], &[("clay", if rich > 45.0 { "brick" } else { "clay" })]), wall),
        FixtureKind::Forge => (with("forge", &[("wide", a), ("high", high)], &[("bellows", if odd == 0 { "right" } else { "left" })]), wall),
        FixtureKind::Anvil => (with("anvil", &[("big", a / 0.6)], &[]), any),
        FixtureKind::Loom => (with("loom", &[("wide", a)], &[("colour", ["red", "blue", "ochre"][usize::from(odd)])]), wall),
        FixtureKind::SpinningWheel => (of("spinning"), any),
        FixtureKind::Altar => (with("altar", &[("long", a)], &[]), open),
        FixtureKind::Barrel => (with("barrel", &[("tall", 0.9)], &[("pose", "upright")]), any),
        FixtureKind::Crate => (with("crate", &[("long", a), ("deep", deep)], &[]), any),
        FixtureKind::Sack => (with("sack", &[("count", 1.0)], &[("what", if taste.rack == "sacks" { "flour" } else { "grain" })]), any),
        FixtureKind::Rack => (with("rack", &[("long", a), ("deep", deep), ("high", 1.9)], &[("load", taste.rack)]), wall),
        FixtureKind::Rug => (with("rug", &[("long", a), ("wide", deep)], &[("weave", ["striped", "bordered", "hide"][usize::from(odd)])]), Freedom { grow: 1.4, ..any }),
        // the ways between levels are built where both levels are known
        FixtureKind::Stairs | FixtureKind::Hatch => (of(""), open),
    }
}

/// The description of a flight of stairs that goes up `rise` metres; the rail is on the side away from the wall.
pub(crate) fn stairs(town: &Town, house: &House, level: &Level, f: &Fixture, rise: f64) -> Val {
    let [a, deep] = sizes(town, f);
    let mut d = said("stairs", f64::from(f.seed) + 1.0);
    d.set("rise", fixed(rise, 3)).set("wide", fixed(a, 3)).set("long", fixed(deep, 3)).set("age", house.d.n("age"));
    // to the left of who goes up lies the side west of a flight that climbs north
    let left = Side::ALL[(f.facing as usize + 1) % 4];
    let room = level.room_at((f.floor.x0 + f.floor.x1) / 2, (f.floor.y0 + f.floor.y1) / 2).map(|r| level.rooms[r].cells.in_units());
    let gap = |side: Side| {
        room.map_or(0, |r| match side {
            Side::North => f.floor.y0 - r.y0,
            Side::South => r.y1 - f.floor.y1,
            Side::West => f.floor.x0 - r.x0,
            Side::East => r.x1 - f.floor.x1,
        })
    };
    d.set("rail", if gap(left) < gap(left.back()) { "right" } else { "left" });
    d.set("wood", if house.plan.rich > 0.5 { "dark" } else { "oak" });
    d
}

/// A straight inner wall: its cells, and the doorways in it as indexes into the openings of the level.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Wall {
    pub cells: Rect,
    pub ways: Vec<usize>,
}
/// The walls between the rooms of a level. Where two meet, the longer one goes through.
pub(crate) fn walls(level: &Level) -> Vec<Wall> {
    let inner = Rect::new(level.cells.x0 + 1, level.cells.y0 + 1, level.cells.x1 - 1, level.cells.y1 - 1);
    let mut left: Vec<Cell> = Vec::new();
    for y in inner.y0..inner.y1 {
        left.extend((inner.x0..inner.x1).map(|x| Cell::new(x, y)).filter(|c| !level.rooms.iter().any(|r| r.cells.holds(c.x, c.y))));
    }
    let mut out = Vec::new();
    while !left.is_empty() {
        // the longest straight run of what is left
        let run = |c: Cell, dx: i32, dy: i32| (0..).take_while(|n| left.contains(&Cell::new(c.x + dx * n, c.y + dy * n))).count() as i32;
        let best = left.iter().flat_map(|&c| [(run(c, 1, 0), c, true), (run(c, 0, 1), c, false)]).reduce(|a, b| if b.0 > a.0 { b } else { a });
        let Some((n, c, lying)) = best else { break };
        let cells = if lying { Rect::new(c.x, c.y, c.x + n, c.y + 1) } else { Rect::new(c.x, c.y, c.x + 1, c.y + n) };
        left.retain(|c| !cells.holds(c.x, c.y));
        let ways = level.openings.iter().enumerate().filter(|(_, o)| o.doorway() && cells.holds(o.cells.x0, o.cells.y0)).map(|(i, _)| i).collect();
        out.push(Wall { cells, ways });
    }
    out
}

/// An inner wall as a solid.
pub(crate) struct Partition {
    pub d: Val,
    /// The middle of its foot, and its turn in degrees.
    pub mid: [f64; 2],
    pub turn: f64,
    /// The openings with a leaf, by the name of the part that is the leaf.
    pub leaves: Vec<(String, usize)>,
}

/// The floor the leaf of a doorway stands over when it is open: `cells` the doorway, `into` the side it opens to,
/// `low` whether it hangs at the end with the smaller number.
pub(crate) fn leaf(town: &Town, cells: Rect, into: Side, low: bool) -> Span {
    let s = town.span(cells.in_units());
    let long = s.wide().max(s.deep());
    let thin = 0.14;
    match into {
        Side::North | Side::South => {
            let x0 = if low { s.x0 } else { s.x1 - thin };
            let (z0, z1) = if into == Side::South { (s.z1, s.z1 + long) } else { (s.z0 - long, s.z0) };
            Span { x0, x1: x0 + thin, z0, z1 }
        }
        Side::East | Side::West => {
            let z0 = if low { s.z0 } else { s.z1 - thin };
            let (x0, x1) = if into == Side::East { (s.x1, s.x1 + long) } else { (s.x0 - long, s.x0) };
            Span { x0, x1, z0, z1: z0 + thin }
        }
    }
}

/// A wall of a level as a solid: of the make of its house, each leaf hung where it meets the least when it is open.
pub(crate) fn partition(town: &Town, house: &House, level: &Level, wall: &Wall) -> Partition {
    let s = town.span(wall.cells.in_units());
    let lying = wall.cells.width() >= wall.cells.height();
    let taken: Vec<Span> = level.fixtures.iter().map(|f| town.span(f.floor)).collect();
    let costs = |way: usize, into: Side, low: bool| taken.iter().map(|t| t.shared(&leaf(town, level.openings[way].cells, into, low))).sum::<f64>();
    let has_leaf = |way: usize| level.openings[way].kind == OpeningKind::Door;
    // the leaves open toward the back, so the side they open to turns the whole wall
    let backs = if lying { [Side::North, Side::South] } else { [Side::West, Side::East] };
    let best = |into: Side| wall.ways.iter().filter(|w| has_leaf(**w)).map(|w| costs(*w, into, true).min(costs(*w, into, false))).sum::<f64>();
    let into = if best(backs[1]) < best(backs[0]) { backs[1] } else { backs[0] };
    let turn = turn_of(into.back());
    // whether the wall's own x runs the way the map counts
    let up = matches!(into, Side::North | Side::East);
    let mid = s.mid();
    let mut doors = Vec::new();
    let mut leaves = Vec::new();
    for (n, &way) in wall.ways.iter().enumerate() {
        let o = town.span(level.openings[way].cells.in_units());
        let along = if lying { o.mid()[0] - mid[0] } else { o.mid()[1] - mid[1] };
        let low = costs(way, into, true) <= costs(way, into, false);
        let mut door = Val::map();
        door.set("at", fixed(if up { along } else { -along }, 4)).set("wide", fixed(o.wide().max(o.deep()), 3));
        door.set("hinge", if low == up { "left" } else { "right" });
        doors.push(door);
        if has_leaf(way) {
            leaves.push((format!("door {}", n + 1), way));
        }
    }
    let walls = house.d.s("walls");
    // nothing on its faces stands out over the cells of the wall
    let proud = match walls {
        "timber" => 0.053,
        "log" => 0.0,
        _ => 0.03,
    } + 0.012;
    let mut d = said("partition", 1.0 + f64::from((wall.cells.x0 * 31 + wall.cells.y0 * 17 + i32::from(level.nr) * 7).rem_euclid(9000)));
    d.set("house", house.d.n("seed")).set("walls", walls).set("wealth", house.d.n("wealth")).set("age", house.d.n("age"));
    // its ends go a little into what they meet
    d.set("long", fixed(s.wide().max(s.deep()) + 0.03, 4)).set("high", fixed(house.high(level.nr), 3)).set("thick", fixed(s.wide().min(s.deep()) - 2.0 * proud, 3));
    d.set("doors", Val::List(doors)).set("open", 0.0);
    Partition { d, mid, turn, leaves }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walls_are_straight_runs_and_the_longer_one_goes_through() {
        let b = Building::sample(kernel::PlaceId(0), world::Pos::new(0, 0));
        let one = walls(b.level(0).unwrap());
        assert_eq!(one, [Wall { cells: Rect::new(14, 1, 15, 15), ways: vec![1] }]);
        let mut level = b.level(0).unwrap().clone();
        // a second wall that ends at the first
        level.rooms = vec![world::built::Room { cells: Rect::new(1, 1, 14, 7), ..level.rooms[0] }, world::built::Room { cells: Rect::new(1, 8, 14, 15), ..level.rooms[0] }, level.rooms[1]];
        assert_eq!(walls(&level).iter().map(|w| w.cells).collect::<Vec<_>>(), [Rect::new(14, 1, 15, 15), Rect::new(1, 7, 14, 8)]);
    }
}
