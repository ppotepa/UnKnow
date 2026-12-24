//! Where in a building a person goes: the station the activity of the hour calls for, or the free floor of a fitting
//! room when no station is left. A spot is kept from the moment the walk to it is planned until another walk is
//! planned, so no two people have the same spot. Two bodies may still share a cell for a while: who walks passes
//! through others, who is held stops where they are, and the tile before a door is nobody's spot.

use kernel::{draw_below, stream, Hash64, PlaceId};
use world::built::{Building, Cell, FixtureKind, Level, RoomUse, Side, Station, Task};
use world::{Activity, Person, PlaceKind, Pos, World};

use super::contact::dist2;
use super::floors::{Floors, Node, FAR};
use super::path::{hash_pos, spot};
use super::{look_toward, Facing, Sim};

/// What a walk is for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Aim {
    /// To a tile out of doors.
    Tile(Pos),
    /// Into a building, to do something there. The salt tells one occasion of a person from another.
    Do { activity: Activity, salt: u64 },
    /// Into a building, to somebody who stands on a level at a position.
    Beside { level: i8, x: i32, y: i32 },
}

/// The spot in a building a person has or walks to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Spot {
    pub place: PlaceId,
    pub level: i8,
    /// The free cell the walk goes to.
    pub stand: Cell,
    /// The station, as an index into those of the level; none for a place on the free floor.
    pub station: Option<usize>,
    /// Where the body is in the end: on the bed, on the seat, or the middle of `stand`.
    pub rest: (i32, i32),
    /// The way the body looks there; none keeps the way it came.
    pub facing: Option<Facing>,
}

fn facing(side: Side) -> Facing {
    match side {
        Side::North => Facing::Up,
        Side::East => Facing::Right,
        Side::South => Facing::Down,
        Side::West => Facing::Left,
    }
}

/// The rooms an activity fits, the best first.
fn rooms(activity: Activity) -> &'static [RoomUse] {
    use RoomUse::*;
    match activity {
        Activity::Sleep => &[Bedroom, Living, Hall],
        Activity::Home | Activity::Meal | Activity::Social => &[Living, Taproom, Hall],
        Activity::Work => &[Workshop, Shop, Taproom, Shrine, Store, Living],
        Activity::Errand => &[Shop, Taproom, Living, Workshop, Shrine, Hall],
        Activity::Worship => &[Shrine],
    }
}

/// The cells of a building that somebody has a spot in, each with its level.
struct Taken(Vec<(i8, Cell)>);

impl Taken {
    fn has(&self, at: Node) -> bool {
        self.0.contains(&at)
    }
    /// Whether somebody's cell touches this one: two bodies there would touch too.
    fn close_to(&self, at: Node) -> bool {
        self.0.iter().any(|t| t.0 == at.0 && (t.1.x - at.1.x).abs() <= 1 && (t.1.y - at.1.y).abs() <= 1)
    }
}

/// The cells of the rooms of a use (of all rooms for none) where somebody may stay: free, nobody's, and not kept for
/// a station or a link (`Building::kept`).
fn floor_of<'a>(b: &'a Building, floors: &'a Floors, taken: &'a Taken, purpose: Option<RoomUse>) -> impl Iterator<Item = Node> + 'a {
    b.levels.iter().flat_map(move |l| {
        let rooms = l.rooms.iter().filter(move |r| purpose.is_none_or(|p| p == r.purpose));
        let cells = rooms.flat_map(|r| (r.cells.y0..r.cells.y1).flat_map(move |y| (r.cells.x0..r.cells.x1).map(move |x| Cell::new(x, y))));
        cells.map(move |c| (l.nr, c)).filter(move |&at| floors.free(at) && !taken.has(at) && !b.kept(l, at.1))
    })
}

/// The free cell nearest to the middle of the main room, the first of the ground floor.
fn middle(b: &Building, floors: &Floors) -> Option<Node> {
    let r = b.level(0)?.rooms.first()?.cells;
    let (x, y) = ((r.in_units().x0 + r.in_units().x1) / 2, (r.in_units().y0 + r.in_units().y1) / 2);
    let cells = (r.y0..r.y1).flat_map(|cy| (r.x0..r.x1).map(move |cx| Cell::new(cx, cy)));
    let apart = |c: Cell| dist2(c.middle().0, c.middle().1, x, y);
    cells.map(|c| (0, c)).filter(|&at| floors.free(at)).min_by_key(|at| (apart(at.1), at.1))
}

/// A place to sleep of a building: the level and the index into its `stations`.
type Bed = (i8, usize);

/// The kind of the fixture a station is at.
fn fixture_kind(b: &Building, l: &Level, s: &Station) -> FixtureKind {
    let f = l.fixtures.get(usize::from(s.fixture));
    f.unwrap_or_else(|| panic!("place {}, level {}: a station names fixture {}, which is not there", b.place.0, l.nr, s.fixture)).kind
}

/// Everybody's own bed at home, by person; none for who has none. A married couple has a bed for two, the youngest
/// the cradle, and the others take what is left in the order of their ids.
pub(super) fn beds(world: &World, floors: &mut [Floors]) -> Vec<Option<Bed>> {
    let mut own = vec![None; world.people.len()];
    for (b, floors) in world.built.iter().zip(floors) {
        let door = (0, b.door);
        floors.field(b, door);
        let all = b.levels.iter().flat_map(|l| l.stations_of(Task::Sleep).map(move |(i, s)| ((l.nr, i), s.stand, s.fixture, fixture_kind(b, l, s))));
        let mut left: Vec<_> = all.filter(|&((nr, _), stand, _, _)| floors.steps(door, (nr, stand)) != FAR).collect();
        let mut residents: Vec<&Person> = world.people.iter().filter(|p| p.home == b.place).collect();

        for (p, q) in world.couples(b.place) {
            let Some(k) = left.windows(2).position(|w| w[0].0.0 == w[1].0.0 && w[0].2 == w[1].2) else { break };
            own[q.index()] = Some(left.remove(k + 1).0);
            own[p.index()] = Some(left.remove(k).0);
            residents.retain(|r| r.id != p && r.id != q);
        }
        while let Some(k) = left.iter().position(|bed| bed.3 == FixtureKind::Cradle) {
            let Some(i) = (0..residents.len()).min_by_key(|&i| (residents[i].age, residents[i].id)) else { break };
            own[residents.remove(i).id.index()] = Some(left.remove(k).0);
        }
        for (p, bed) in residents.iter().zip(left) {
            own[p.id.index()] = Some(bed.0);
        }
    }
    own
}

impl Sim {
    /// The index of the building on a place, in the world's list and in `floors`.
    /// Every indoor place of a world has one.
    pub(super) fn building_at(&self, place: PlaceId) -> usize {
        self.world.built.binary_search_by_key(&place, |b| b.place).unwrap_or_else(|_| panic!("no building stands on the indoor place {}", place.0))
    }

    /// What a walk to a place is for when an activity leads there: a spot of the building, or a tile of an open place.
    pub(crate) fn aim(&self, who: usize, place: PlaceId, activity: Activity, salt: u64) -> Aim {
        let p = self.world.place(place);
        if p.indoor { Aim::Do { activity, salt } } else { Aim::Tile(spot(&self.world, p, who as u32, salt)) }
    }

    /// The tasks an activity asks a station for.
    fn tasks(&self, who: usize, place: PlaceId, activity: Activity) -> &'static [Task] {
        let trades = matches!(self.world.place(place).kind, PlaceKind::Tavern | PlaceKind::Store);
        match activity {
            Activity::Sleep => &[Task::Sleep],
            Activity::Home => &[Task::Sit, Task::Cook],
            Activity::Meal | Activity::Social => &[Task::Sit],
            Activity::Work if trades && self.world.people[who].work == place => &[Task::Serve],
            Activity::Work => &[Task::Work],
            Activity::Errand if trades => &[Task::Buy],
            Activity::Errand => &[],
            Activity::Worship => &[Task::Pray],
        }
    }

    /// The spot a walk into a building leads to; `from` is the cell the person is on when they are in it already.
    /// None for a tile out of doors, and for a building without a free cell.
    pub(super) fn choose(&mut self, who: usize, from: Option<Node>, place: PlaceId, aim: Aim) -> Option<Spot> {
        if matches!(aim, Aim::Tile(_)) {
            return None;
        }
        let k = self.building_at(place);
        let others = self.spots.iter().enumerate().filter(|&(i, _)| i != who).filter_map(|(_, s)| s.as_ref());
        let taken = Taken(others.filter(|s| s.place == place).map(|s| (s.level, Cell::of(s.rest.0, s.rest.1))).collect());
        let door = (0, self.world.built[k].door);
        self.floors[k].field(&self.world.built[k], door);
        match aim {
            Aim::Tile(_) => None,
            Aim::Do { activity, salt } => self.choose_for(who, k, from, &taken, activity, salt),
            Aim::Beside { level, x, y } => {
                let beside = self.choose_beside(k, &taken, level, (x, y));
                beside.or_else(|| self.choose_for(who, k, from, &taken, Activity::Errand, 0))
            }
        }
    }

    fn choose_for(&mut self, who: usize, k: usize, from: Option<Node>, taken: &Taken, activity: Activity, salt: u64) -> Option<Spot> {
        let place = self.world.built[k].place;
        let tasks = self.tasks(who, place, activity);
        let b = &self.world.built[k];
        let floors = &mut self.floors[k];
        let door = (0, b.door);
        let all = b.levels.iter().flat_map(|l| l.stations.iter().enumerate().map(|(i, s)| (l.nr, i, *s)));
        let fits: Vec<(i8, usize, Station)> = all.filter(|(nr, _, s)| tasks.contains(&s.task) && floors.steps(door, (*nr, s.stand)) != FAR).collect();
        let open = |&(nr, _, s): &(i8, usize, Station)| !taken.has((nr, Cell::of(s.rest.0, s.rest.1)));
        let seed = self.world.params.seed;
        let draw = |n: usize| draw_below(seed, stream::ROUTINE, who as u64, salt, 8, n as u32) as usize;

        // the beds of a home belong to its residents; a guest has one that is left
        let lives_here = |i: usize| self.world.people[i].home == place;
        let found = if activity == Activity::Sleep && lives_here(who) {
            let own = self.beds[who];
            fits.iter().copied().find(|f| own == Some((f.0, f.1))).filter(open)
        } else {
            let owned = |f: &(i8, usize, Station)| f.2.task == Task::Sleep && (0..self.beds.len()).any(|i| lives_here(i) && self.beds[i] == Some((f.0, f.1)));
            let free: Vec<_> = fits.iter().copied().filter(|f| open(f) && !owned(f)).collect();
            // who has a station that fits keeps it
            let kept = self.spots[who].filter(|s| s.place == place).and_then(|s| free.iter().copied().find(|f| Some(f.1) == s.station && f.0 == s.level));
            kept.or_else(|| (!free.is_empty()).then(|| free[draw(free.len())]))
        };
        if let Some((level, i, s)) = found {
            return Some(Spot { place, level, stand: s.stand, station: Some(i), rest: s.rest, facing: Some(facing(s.facing)) });
        }

        // no station: the free floor near one that would have fitted; else near where the person is in the building, and
        // for who comes in from outside near the middle of its main room, not in the way at the door
        let near = if fits.is_empty() { from.or_else(|| middle(b, floors)).unwrap_or(door) } else { let (nr, _, s) = fits[draw(fits.len())]; (nr, s.stand) };
        floors.field(b, near);
        let floors = &*floors;
        let uses = rooms(activity).iter().map(|&r| Some(r)).chain([None]);
        let nearest = |purpose| floor_of(b, floors, taken, purpose).map(|at| (floors.steps(near, at), at)).filter(|c| c.0 != FAR).min_by_key(|&(steps, at)| (taken.close_to(at), steps, at));
        let (_, (level, stand)) = uses.into_iter().find_map(nearest)?;
        Some(Spot { place, level, stand, station: None, rest: stand.middle(), facing: None })
    }

    /// The free floor nearest to somebody from where the two see each other.
    fn choose_beside(&self, k: usize, taken: &Taken, level: i8, at: (i32, i32)) -> Option<Spot> {
        let (b, floors) = (&self.world.built[k], &self.floors[k]);
        let l = b.level(level)?;
        let door = (0, b.door);
        let apart = |c: Cell| {
            let (x, y) = c.middle();
            dist2(x, y, at.0, at.1)
        };
        let body = Taken(vec![(level, Cell::of(at.0, at.1))]);
        let cells = floor_of(b, floors, taken, None).filter(|&n| n.0 == level && !body.has(n) && floors.steps(door, n) != FAR && l.sees(n.1.middle(), at, |_| false));
        let (_, stand) = cells.min_by_key(|&n| (taken.close_to(n) || body.close_to(n), apart(n.1), n))?;
        let (x, y) = stand.middle();
        Some(Spot { place: b.place, level, stand, station: None, rest: (x, y), facing: Some(look_toward(at.0 - x, at.1 - y, Facing::Down)) })
    }

    /// The station a person holds or walks to: the building's place, the level, the index into its `stations`.
    pub fn station_of(&self, who: kernel::PersonId) -> Option<(PlaceId, i8, usize)> {
        let s = (*self.spots.get(who.index())?)?;
        Some((s.place, s.level, s.station?))
    }
}

impl Spot {
    pub(super) fn hash_into(&self, h: &mut Hash64) {
        h.u32(self.place.0).u8(self.level as u8).i32(self.stand.x).i32(self.stand.y);
        h.u32(self.station.map_or(u32::MAX, |s| s as u32)).i32(self.rest.0).i32(self.rest.1);
        h.u8(self.facing.map_or(0, |f| 1 + f as u8));
    }
}

impl Aim {
    pub(super) fn hash_into(self, h: &mut Hash64) {
        match self {
            Aim::Tile(p) => {
                h.u8(1);
                hash_pos(h, p);
            }
            Aim::Do { activity, salt } => {
                h.u8(2).u8(activity as u8).u64(salt);
            }
            Aim::Beside { level, x, y } => {
                h.u8(3).u8(level as u8).i32(x).i32(y);
            }
        }
    }
}
