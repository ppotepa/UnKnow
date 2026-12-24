//! Navigation: `walk`, which holds a walk key, and `goto`, which takes the way a click would take and goes through doors.

use super::control::{blocked, hold, prepare, Job, WALK};
use super::protocol::{value, Dest, Dir, Row};
use super::state::here_name;
use crate::game::Game;
use crate::pointer::Goal as Spot;
use kernel::PlaceId;
use world::built::{units_of_tile, UNIT};
use world::{PlaceKind, Pos};

/// The most frames a `goto` may take.
const GOTO_FRAMES: u32 = 4000;
/// Frames a door is pushed before the walk is given up.
const PUSH: u32 = 80;

/// `walk`: holds a walk key until the player has gone `tiles` tiles or cannot go on.
pub(super) struct Walk {
    dir: Dir,
    tiles: u32,
    from: (i32, i32),
    room: Option<PlaceId>,
    down: [bool; 4],
    last: (i32, i32),
    still: u32,
    frames: u32,
    begun: bool,
    /// The most units covered while still in the space the walk began in.
    seen: i32,
}

impl Walk {
    pub(super) fn new(dir: Dir, tiles: u32) -> Walk {
        Walk { dir, tiles, from: (0, 0), room: None, down: [false; 4], last: (0, 0), still: 0, frames: 0, begun: false, seen: 0 }
    }

    fn covered(&self, g: &Game) -> i32 {
        match self.dir {
            Dir::N => self.from.1 - g.y,
            Dir::S => g.y - self.from.1,
            Dir::W => self.from.0 - g.x,
            Dir::E => g.x - self.from.0,
        }
        .max(0)
    }

    /// The tiles the walk has moved from its start tile to the tile of `at`, in its direction.
    fn tiles_to(&self, at: (i32, i32)) -> u32 {
        let tile = |(x, y): (i32, i32)| Pos::new(x.div_euclid(UNIT), y.div_euclid(UNIT));
        let (from, to) = (tile(self.from), tile(at));
        match self.dir {
            Dir::N => from.y - to.y,
            Dir::S => to.y - from.y,
            Dir::W => from.x - to.x,
            Dir::E => to.x - from.x,
        }
        .max(0) as u32
    }

    fn stop(&mut self, g: &mut Game) {
        hold(g, &mut self.down, [false; 4]);
    }
}

impl Job for Walk {
    fn drive(&mut self, g: &mut Game) -> Option<Vec<String>> {
        if !self.begun {
            self.begun = true;
            if let Err(e) = prepare(g) {
                return Some(vec![format!("err {e}")]);
            }
            (self.from, self.last, self.room) = ((g.x, g.y), (g.x, g.y), g.room_place());
            let mut want = [false; 4];
            want[WALK.iter().position(|&k| k == self.dir.key()).unwrap_or(0)] = true;
            hold(g, &mut self.down, want);
            return None;
        }
        let at = g.player_tile();
        if g.room_place() != self.room {
            self.stop(g);
            // A door is a step of its own: the tiles walked are those from the start to the last tile seen, and
            // the door's.
            let tiles = (self.tiles_to(self.last) + 1).min(self.tiles);
            let place = Row::new("moved").kv("tiles", tiles).kv("x", at.x).kv("y", at.y).kv("place", here_name(g)).done();
            return Some(vec![place]);
        }
        self.seen = self.covered(g);
        let tiles = (self.seen / UNIT) as u32;
        if self.seen >= self.tiles as i32 * UNIT {
            self.stop(g);
            return Some(vec![format!("moved tiles={} x={} y={}", self.tiles, at.x, at.y)]);
        }
        self.still = if (g.x, g.y) == self.last { self.still + 1 } else { 0 };
        self.last = (g.x, g.y);
        self.frames += 1;
        if self.still >= 6 || self.frames > self.tiles * 40 + 120 {
            self.stop(g);
            let mut out = blocked(g);
            if tiles > 0 {
                out[0].push_str(&format!(" moved={tiles}"));
            }
            return Some(out);
        }
        None
    }
}

/// What `goto` is for.
pub(super) enum Goal {
    /// A place to stand in the space the player was in when asked: a tile of the street or a cell of a floor.
    Stand(Spot, Option<PlaceId>),
    /// Any of these places, the nearest by the way there.
    Places(Vec<PlaceId>),
}

/// The tile before a place's door for a building, else its entry.
fn stand_for(g: &Game, id: PlaceId) -> Pos {
    let world = g.sim.world();
    world.building(id).map_or(world.place(id).entry, |b| b.step)
}

/// The places a name or a kind word stands for.
fn places_named(g: &Game, q: &str) -> Vec<PlaceId> {
    let q = q.trim().trim_matches('"').to_ascii_lowercase();
    let world = g.sim.world();
    let named = |exact: bool| -> Vec<PlaceId> {
        world.places.iter().filter(|p| if exact { p.name.to_ascii_lowercase() == q } else { p.name.to_ascii_lowercase().contains(&q) }).map(|p| p.id).collect()
    };
    let kind = match q.as_str() {
        "inn" | "tavern" => Some(PlaceKind::Tavern),
        "workshop" => Some(PlaceKind::Workshop),
        "store" | "shop" => Some(PlaceKind::Store),
        "farm" => Some(PlaceKind::Farm),
        "square" => Some(PlaceKind::Square),
        "well" => Some(PlaceKind::Well),
        "shrine" => Some(PlaceKind::Shrine),
        "home" | "house" => Some(PlaceKind::Home),
        _ => None,
    };
    let exact = named(true);
    if !exact.is_empty() {
        return exact;
    }
    if let Some(k) = kind {
        return world.places.iter().filter(|p| p.kind == k).map(|p| p.id).collect();
    }
    if q.is_empty() { Vec::new() } else { named(false) }
}

/// `goto`: walks as after a click on the goal, frame by frame.
pub(super) struct Goto {
    goal: Goal,
    /// The place whose door is walked to now.
    to: Option<PlaceId>,
    down: [bool; 4],
    frames: u32,
    push: u32,
    begun: bool,
}

/// How a walk of the pointer stands.
enum Walked {
    On,
    There,
    NoWay,
}

/// Goes on with the walk to `goal`, or begins it.
fn on_the_way(g: &mut Game, goal: Spot) -> Walked {
    if g.arrived(goal) {
        g.pointer.route = None;
        return Walked::There;
    }
    if g.pointer.route.as_ref().is_none_or(|r| r.goal != goal) {
        g.go_then(goal, None);
    }
    if g.pointer.route.is_some() { Walked::On } else { Walked::NoWay }
}

impl Goto {
    pub(super) fn new(goal: Goal) -> Goto {
        Goto { goal, to: None, down: [false; 4], frames: 0, push: 0, begun: false }
    }

    fn end(&mut self, g: &mut Game) {
        g.pointer.route = None;
        hold(g, &mut self.down, [false; 4]);
    }

    fn fail(&mut self, g: &mut Game) -> Option<Vec<String>> {
        self.end(g);
        Some(blocked(g))
    }

    fn arrived(&mut self, g: &mut Game, place: Option<PlaceId>) -> Option<Vec<String>> {
        self.end(g);
        let at = g.player_tile();
        let name = place.map_or_else(|| here_name(g), |p| g.sim.world().place(p).name.clone());
        Some(vec![Row::new("arrived").kv("x", at.x).kv("y", at.y).kv("place", name).done()])
    }

    /// Pushes against the door of a building from the step before it, or out of it from the doorway.
    fn push(&mut self, g: &mut Game, place: PlaceId, out: bool) -> Option<Vec<String>> {
        self.push += 1;
        let Some(b) = g.sim.world().building(place).filter(|_| self.push <= PUSH) else { return self.fail(g) };
        let (door, step) = (b.door.tile(), b.step);
        let (dx, dy) = if out { (step.x - door.x, step.y - door.y) } else { (door.x - step.x, door.y - step.y) };
        hold(g, &mut self.down, [dy < 0, dy > 0, dx < 0, dx > 0]);
        None
    }

    /// One frame of the way to one of the places.
    fn to_places(&mut self, g: &mut Game, places: &[PlaceId]) -> Option<Vec<String>> {
        if let Some(room) = g.room_place() {
            if places.contains(&room) {
                return self.arrived(g, Some(room));
            }
            // In another building: out through its door first.
            let Some(door) = g.building().map(|b| b.door) else { return self.fail(g) };
            self.to = None;
            return match on_the_way(g, Spot::Cell(0, door)) {
                Walked::On => {
                    self.push = 0;
                    hold(g, &mut self.down, [false; 4]);
                    None
                }
                Walked::There => self.push(g, room, true),
                Walked::NoWay => self.fail(g),
            };
        }
        let to = match self.to {
            Some(to) => to,
            None => {
                self.push = 0;
                hold(g, &mut self.down, [false; 4]);
                let ways: Vec<(usize, PlaceId)> = places.iter().filter_map(|&p| Some((g.plan(Spot::Tile(stand_for(g, p)))?.len(), p))).collect();
                let Some(&(_, near)) = ways.iter().min_by_key(|w| w.0) else { return self.fail(g) };
                self.to = Some(near);
                near
            }
        };
        match on_the_way(g, Spot::Tile(stand_for(g, to))) {
            Walked::On => None,
            Walked::NoWay => self.fail(g),
            Walked::There if g.sim.world().building(to).is_some() && crate::doors::hours(g, to).is_some() => self.push(g, to, false),
            Walked::There => self.arrived(g, Some(to)),
        }
    }
}

impl Job for Goto {
    fn drive(&mut self, g: &mut Game) -> Option<Vec<String>> {
        if !self.begun {
            self.begun = true;
            if let Err(e) = prepare(g) {
                return Some(vec![format!("err {e}")]);
            }
        }
        self.frames += 1;
        if self.frames > GOTO_FRAMES {
            return self.fail(g);
        }
        match &self.goal {
            Goal::Stand(spot, place) => {
                let (spot, place) = (*spot, *place);
                if place != g.room_place() {
                    return self.fail(g);
                }
                match on_the_way(g, spot) {
                    Walked::On => None,
                    Walked::There => self.arrived(g, None),
                    Walked::NoWay => self.fail(g),
                }
            }
            Goal::Places(places) => {
                let places = places.clone();
                self.to_places(g, &places)
            }
        }
    }

    fn cancel(&mut self, g: &mut Game) {
        self.end(g);
    }
}

pub(super) fn goal_of(g: &Game, dest: &Dest) -> Result<Goal, String> {
    match dest {
        Dest::Tile(x, y) => {
            let t = Pos::new(*x, *y);
            let level = g.floor.level();
            let spot = if g.indoors() { g.cell_near(level, units_of_tile(t), i64::from(UNIT) * 3 / 4).map(|c| Spot::Cell(level, c)) } else { Some(Spot::Tile(t)).filter(|_| g.standable(t)) };
            Ok(Goal::Stand(spot.ok_or_else(|| format!("{x},{y} is not walkable"))?, g.room_place()))
        }
        // The tile below the board, from which the player meets it.
        Dest::Place(q) if q.eq_ignore_ascii_case("board") => Ok(Goal::Stand(Spot::Tile(Pos::new(g.board.at.x, g.board.at.y + 1)), None)),
        Dest::Place(q) => {
            let found = places_named(g, q);
            if found.is_empty() {
                return Err(format!("unknown place {}", value(q)));
            }
            Ok(Goal::Places(found))
        }
    }
}
