//! What is wrong with a building: a list of faults in words, empty for a sound one. For tests, here and in other
//! crates.

use world::built::{Building, Cell, FixtureKind, Lattice, Level, Link, OpeningKind, Rect, RoomUse, Side, Task, FINE};
use kernel::PlaceId;
use world::{Place, World};

fn within(a: Rect, b: Rect) -> bool {
    a.x0 >= b.x0 && a.y0 >= b.y0 && a.x1 <= b.x1 && a.y1 <= b.y1
}

/// The cells of the footprint a place takes on the map.
fn footprint(place: &Place) -> Rect {
    let c = place.corner;
    Rect::new(c.x * FINE, c.y * FINE, (c.x + place.width) * FINE, (c.y + place.height) * FINE)
}

/// Every fault of a building that stands on a place, for a tile of `tile_cm` centimetres.
pub fn check(b: &Building, place: &Place, tile_cm: i32) -> Vec<String> {
    let mut out = Vec::new();
    if b.place != place.id {
        out.push(format!("it is the building of place {}", b.place.0));
    }
    if !b.levels.windows(2).all(|w| w[0].nr < w[1].nr) {
        out.push("its levels are not in order".into());
    }
    match b.level(0) {
        None => out.push("it has no ground floor".into()),
        Some(ground) => {
            if ground.cells != footprint(place) {
                out.push(format!("the ground floor takes {:?}, not its place", ground.cells));
            }
            outer_door(b, ground, place, &mut out);
        }
    }
    for level in &b.levels {
        if !within(level.cells, footprint(place)) {
            out.push(format!("level {} stands out over its place", level.nr));
        }
        rooms(level, &mut out);
        openings(level, &mut out);
        fixtures(level, tile_cm, &mut out);
        counters(level, &mut out);
    }
    for l in &b.links {
        // every other level is reached from the ground floor
        let (nr, c) = if l.low.0 == 0 { l.low } else { l.high };
        let (x, y) = c.middle();
        if b.room_at(nr, x, y).is_some_and(|(level, r)| level.rooms[r].purpose == RoomUse::Bedroom) {
            out.push(format!("the way from level {} to {} starts in a bedroom", l.low.0, l.high.0));
        }
        if !stairs(b, l, tile_cm) {
            out.push(format!("the link from level {} to {} has neither the same stairs on both nor a hatch over it", l.low.0, l.high.0));
        }
    }
    for level in &b.levels {
        let ways = |kind| level.fixtures_of(kind).count();
        let links = b.links_of(level.nr).count();
        if ways(FixtureKind::Stairs) + ways(FixtureKind::Hatch) > links {
            out.push(format!("level {} has stairs or a hatch that lead nowhere", level.nr));
        }
    }
    walk(b, tile_cm, &mut out);
    out
}

/// Whether a link is walked over something: one flight of stairs that takes the same floor on both levels, so that
/// nothing else can stand in the stairwell, or a hatch on the upper level right over the foot of the ladder.
fn stairs(b: &Building, l: &Link, tile_cm: i32) -> bool {
    let near = i64::from(super::draft::near(tile_cm));
    let by = |(nr, c): (i8, Cell), kind: FixtureKind| {
        let (x, y) = c.middle();
        let level = b.level(nr);
        level.into_iter().flat_map(move |l| l.fixtures_of(kind)).map(|(_, f)| f.floor).filter(move |f| f.apart2(x, y) <= near * near)
    };
    let flight = by(l.low, FixtureKind::Stairs).any(|low| by(l.high, FixtureKind::Stairs).any(|high| low == high));
    flight || (l.low.1 == l.high.1 && by(l.high, FixtureKind::Hatch).next().is_some())
}

/// A home with fewer places to sleep than people.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Short {
    pub home: PlaceId,
    pub people: usize,
    pub beds: usize,
}

/// The homes of a world that have not a place to sleep for everybody who lives there.
pub fn short_of_beds(world: &World) -> Vec<Short> {
    let homes = world.built.iter().map(|b| {
        let beds = b.levels.iter().map(|l| l.stations_of(Task::Sleep).count()).sum();
        Short { home: b.place, people: world.people.iter().filter(|p| p.home == b.place).count(), beds }
    });
    homes.filter(|s| s.beds < s.people).collect()
}

/// Every fault of the buildings of a world: of each building, and whether each indoor place has one, no other place
/// has, and everybody has a bed at home.
pub fn check_world(world: &World) -> Vec<String> {
    let mut out = Vec::new();
    if !world.built.windows(2).all(|w| w[0].place < w[1].place) {
        out.push("the buildings are not in the order of their places".into());
    }
    for place in &world.places {
        let name = |what: String| format!("{} (place {}): {what}", place.name, place.id.0);
        match (world.building(place.id), place.indoor) {
            (None, true) => out.push(name("no building".into())),
            (Some(_), false) => out.push(name("a building in the open".into())),
            (None, false) => {}
            (Some(b), true) => {
                out.extend(check(b, place, i32::from(world.params.tile_cm)).into_iter().map(name));
                if !world.map.walkable(b.step) {
                    out.push(name(format!("nobody can walk on the step {:?}", b.step)));
                }
            }
        }
    }
    out.extend(short_of_beds(world).iter().map(|s| format!("{} (place {}): {} people and {} places to sleep", world.place(s.home).name, s.home.0, s.people, s.beds)));
    out
}

fn outer_door(b: &Building, ground: &Level, place: &Place, out: &mut Vec<String>) {
    let doors: Vec<_> = ground.openings.iter().filter(|o| o.doorway() && o.out.is_some()).collect();
    let [door] = doors[..] else {
        out.push(format!("{} outer doors", doors.len()));
        return;
    };
    if !door.cells.holds(b.door.x, b.door.y) {
        out.push(format!("the door cell {:?} is not in the outer door", b.door));
    }
    if b.door.tile() != place.entry {
        out.push(format!("the door is at {:?}, the entry at {:?}", b.door.tile(), place.entry));
    }
    if b.step.steps_to(place.entry) != 1 || footprint(place).holds(b.step.x * FINE, b.step.y * FINE) {
        out.push(format!("the step {:?} is not before the entry {:?}", b.step, place.entry));
    }
}

/// Rooms lie inside the walls, do not overlap and leave nothing between them but walls one cell thick.
fn rooms(level: &Level, out: &mut Vec<String>) {
    let c = level.cells;
    let inner = Rect::new(c.x0 + 1, c.y0 + 1, c.x1 - 1, c.y1 - 1);
    let mut say = |what: String| out.push(format!("level {}: {what}", level.nr));
    for (i, r) in level.rooms.iter().enumerate() {
        if !within(r.cells, inner) || r.cells.width() <= 0 || r.cells.height() <= 0 {
            say(format!("room {i} is not inside the walls"));
        }
        if level.rooms[..i].iter().any(|q| q.cells.meets(r.cells)) {
            say(format!("room {i} overlaps another"));
        }
    }
    let wall = |x: i32, y: i32| inner.holds(x, y) && !level.rooms.iter().any(|r| r.cells.holds(x, y));
    for y in inner.y0..inner.y1 {
        for x in inner.x0..inner.x1 {
            if !wall(x, y) {
                continue;
            }
            // a wall has a room on both sides, or it is where another wall meets it
            let room = |dx: i32, dy: i32| inner.holds(x + dx, y + dy) && !wall(x + dx, y + dy);
            let between = (room(-1, 0) && room(1, 0)) || (room(0, -1) && room(0, 1));
            let joint = Side::ALL.iter().filter(|s| wall(x + s.step().0, y + s.step().1)).count() >= 3;
            if !between && !joint {
                say(format!("cell {x},{y} is neither room nor wall"));
            }
        }
    }
}

/// Openings lie in walls; a doorway between rooms keeps off their corners; no two openings meet.
fn openings(level: &Level, out: &mut Vec<String>) {
    let c = level.cells;
    let inner = Rect::new(c.x0 + 1, c.y0 + 1, c.x1 - 1, c.y1 - 1);
    for (i, o) in level.openings.iter().enumerate() {
        let mut say = |what: &str| out.push(format!("level {}: opening {i} ({:?}) {what}", level.nr, o.kind));
        if level.openings[..i].iter().any(|q| q.cells.meets(o.cells)) {
            say("meets another");
        }
        if level.rooms.iter().any(|r| r.cells.meets(o.cells)) {
            say("lies in a room");
        }
        let beside: Vec<Rect> = level.rooms.iter().filter(|r| o.beside(r)).map(|r| r.cells).collect();
        if o.out.is_some() {
            if !within(o.cells, c) || o.cells.meets(inner) || beside.len() != 1 {
                say("is not in the outer wall of one room");
            }
        } else {
            let lying = o.cells.width() > o.cells.height();
            let off = |r: &Rect| if lying { o.cells.x0 > r.x0 && o.cells.x1 < r.x1 } else { o.cells.y0 > r.y0 && o.cells.y1 < r.y1 };
            if !within(o.cells, inner) || beside.len() != 2 || o.kind == OpeningKind::Window {
                say("does not join two rooms");
            } else if !beside.iter().all(off) {
                say("is in a corner");
            }
        }
    }
}

/// Fixtures lie in one room, do not overlap and do not touch a doorway; what they are used for is in order.
fn fixtures(level: &Level, tile_cm: i32, out: &mut Vec<String>) {
    let mut say = |what: String| out.push(format!("level {}: {what}", level.nr));
    for (i, f) in level.fixtures.iter().enumerate() {
        let r = f.floor;
        if !level.rooms.iter().any(|q| within(r, q.cells.in_units())) {
            say(format!("fixture {i} ({:?}) is not inside a room", f.kind));
        }
        if let Some(j) = level.fixtures[..i].iter().position(|q| q.floor.meets(r)) {
            say(format!("fixtures {j} ({:?}) and {i} ({:?}) overlap", level.fixtures[j].kind, f.kind));
        }
        // a corner may meet the corner of a doorway, an edge may not lie along it
        let grown = [Rect::new(r.x0 - 1, r.y0, r.x1 + 1, r.y1), Rect::new(r.x0, r.y0 - 1, r.x1, r.y1 + 1)];
        if level.openings.iter().any(|o| o.doorway() && grown.iter().any(|&g| o.cells.in_units().meets(g))) {
            say(format!("fixture {i} ({:?}) touches a doorway", f.kind));
        }
    }
    if !level.stations.windows(2).all(|w| (w[0].fixture, w[0].task as u8) <= (w[1].fixture, w[1].task as u8)) {
        say("its stations are not in order".into());
    }
    let near = i64::from(super::draft::near(tile_cm));
    for s in &level.stations {
        let Some(f) = level.fixtures.get(usize::from(s.fixture)) else {
            say(format!("{:?} at fixture {}, which is not there", s.task, s.fixture));
            continue;
        };
        let (x, y) = s.stand.middle();
        if f.floor.apart2(x, y) > near * near {
            say(format!("{:?} is far from its {:?}", s.task, f.kind));
        }
        let on = matches!(f.kind, FixtureKind::Bed | FixtureKind::Cradle | FixtureKind::Bench | FixtureKind::Chair | FixtureKind::Stool);
        if on != f.floor.holds(s.rest.0, s.rest.1) || (!on && s.rest != (x, y)) {
            say(format!("{:?} at a {:?} rests at {:?}", s.task, f.kind, s.rest));
        }
        let feet = |t: &&world::built::Station| t.stand == s.stand && t.rest == t.stand.middle() && s.rest == s.stand.middle();
        if level.stations.iter().filter(feet).count() > 1 {
            say(format!("two stand in cell {:?}", s.stand));
        }
    }
}

/// Every counter has somebody to serve behind it and somebody to buy before it.
fn counters(level: &Level, out: &mut Vec<String>) {
    for (i, f) in level.fixtures_of(FixtureKind::Counter) {
        let out_of = |c: Cell| {
            let (x, y) = c.middle();
            match f.facing {
                Side::North => f.floor.y0 - y,
                Side::South => y - f.floor.y1,
                Side::West => f.floor.x0 - x,
                Side::East => x - f.floor.x1,
            }
        };
        let of = |task: Task| level.stations_of(task).filter(move |(_, s)| usize::from(s.fixture) == i).map(|(_, s)| out_of(s.stand)).collect::<Vec<_>>();
        let (serve, buy) = (of(Task::Serve), of(Task::Buy));
        if serve.is_empty() || buy.is_empty() || !serve.iter().all(|&d| d < 0) || !buy.iter().all(|&d| d > 0) {
            out.push(format!("level {}: counter {i} has not both its sides", level.nr));
        }
    }
}

/// From the door every room, every station and both ends of every link are reached, over free cells and links.
fn walk(b: &Building, tile_cm: i32, out: &mut Vec<String>) {
    let lattices: Vec<Lattice> = b.levels.iter().map(|l| l.lattice(tile_cm)).collect();
    let level = |nr: i8| b.levels.iter().position(|l| l.nr == nr);
    let mut seen: Vec<Vec<bool>> = b.levels.iter().map(|l| vec![false; (l.cells.width() * l.cells.height()) as usize]).collect();
    let at = |i: usize, c: Cell| ((c.y - b.levels[i].cells.y0) * b.levels[i].cells.width() + c.x - b.levels[i].cells.x0) as usize;
    let mut todo: Vec<(usize, Cell)> = level(0).map(|i| (i, b.door)).into_iter().collect();
    while let Some((i, c)) = todo.pop() {
        if !lattices[i].free(c) || std::mem::replace(&mut seen[i][at(i, c)], true) {
            continue;
        }
        todo.extend(lattices[i].around(c).map(|n| (i, n)));
        todo.extend(b.links_of(b.levels[i].nr).filter(|l| l.0 == c).filter_map(|(_, (nr, there), _)| Some((level(nr)?, there))));
    }
    let reached = |i: usize, c: Cell| lattices[i].free(c) && seen[i][at(i, c)];
    for (i, l) in b.levels.iter().enumerate() {
        for (k, r) in l.rooms.iter().enumerate() {
            let q = r.cells;
            if !(q.y0..q.y1).any(|y| (q.x0..q.x1).any(|x| reached(i, Cell::new(x, y)))) {
                out.push(format!("level {}: room {k} ({:?}) is not reached", l.nr, r.purpose));
            }
        }
        for s in &l.stations {
            if !reached(i, s.stand) {
                out.push(format!("level {}: {:?} at fixture {} is not reached", l.nr, s.task, s.fixture));
            }
        }
    }
    for l in &b.links {
        for (nr, c) in [l.low, l.high] {
            if !level(nr).is_some_and(|i| reached(i, c)) {
                out.push(format!("the link's end {c:?} on level {nr} is not reached"));
            }
        }
    }
}
