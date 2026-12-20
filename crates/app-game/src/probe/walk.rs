//! Navigation: `walk` and `goto`. The space the player walks in, the breadth-first search over its
//! tiles, and the two jobs that hold the walk keys.

use super::control::{blocked, hold, prepare, Job, WALK};
use super::protocol::{value, Dest, Dir, Row};
use super::state::here_name;
use crate::game::Game;
use kernel::PlaceId;
use platform::Key;
use std::collections::VecDeque;
use world::{PlaceKind, Pos};

/// The most frames a `goto` may take.
const GOTO_FRAMES: u32 = 4000;
/// Frames without moving after which a walk is given up.
const STUCK: u32 = 40;

/// The tiles of the space the player walks in: the room they are in, else the map.
struct Space<'a> {
    g: &'a Game,
    w: i32,
    h: i32,
}

impl<'a> Space<'a> {
    fn of(g: &'a Game) -> Space<'a> {
        match &g.room {
            Some(r) => Space { g, w: r.w, h: r.h },
            None => Space { g, w: g.sim.world().map.size(), h: g.sim.world().map.size() },
        }
    }

    fn inside(&self, p: Pos) -> bool {
        (0..self.w).contains(&p.x) && (0..self.h).contains(&p.y)
    }

    /// True for a tile the player's feet may stand on, as `Game::blocked` has it.
    fn passable(&self, p: Pos) -> bool {
        if !self.inside(p) {
            return false;
        }
        self.g.standable(p)
    }
}

const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// The shortest path of passable tiles from `from` to the nearest tile `goal` accepts,
/// leaving `from` out. Breadth first, directions in a fixed order: the same map gives the
/// same path.
fn bfs(sp: &Space, from: Pos, goal: &dyn Fn(Pos) -> bool) -> Option<Vec<Pos>> {
    if goal(from) {
        return Some(Vec::new());
    }
    if !sp.inside(from) {
        return None;
    }
    let idx = |p: Pos| (p.y * sp.w + p.x) as usize;
    let mut prev = vec![-2i32; (sp.w * sp.h) as usize];
    prev[idx(from)] = -1;
    let mut queue = VecDeque::from([from]);
    while let Some(cur) = queue.pop_front() {
        for (dx, dy) in DIRS {
            let next = Pos::new(cur.x + dx, cur.y + dy);
            if !sp.passable(next) || prev[idx(next)] != -2 {
                continue;
            }
            prev[idx(next)] = idx(cur) as i32;
            if goal(next) {
                let mut path = vec![next];
                let mut at = idx(next);
                while prev[at] != idx(from) as i32 {
                    at = prev[at] as usize;
                    path.push(Pos::new(at as i32 % sp.w, at as i32 / sp.w));
                }
                path.reverse();
                return Some(path);
            }
            queue.push_back(next);
        }
    }
    None
}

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
    /// The most pixels covered while still in the space the walk began in.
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
    fn tiles_to(&self, g: &Game, at: (i32, i32)) -> u32 {
        let (from, to) = (g.tile_at(self.from.0, self.from.1), g.tile_at(at.0, at.1));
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
            // A door jumps the player to the room's pixels, and the step onto the door is not in the
            // pixels seen: the tiles walked are those from the start to the last tile seen, and the door's.
            let tiles = (self.tiles_to(g, self.last) + 1).min(self.tiles);
            let place = Row::new("moved").kv("tiles", tiles).kv("x", at.x).kv("y", at.y).kv("place", here_name(g)).done();
            return Some(vec![place]);
        }
        self.seen = self.covered(g);
        let tiles = (self.seen / g.tile) as u32;
        if self.seen >= self.tiles as i32 * g.tile {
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
    /// A tile of the space the player was in when asked.
    Tile(Pos, bool),
    /// Any of these places, the nearest by path.
    Places(Vec<PlaceId>),
}

/// The tile in front of a place's door for a building, else its entry.
fn stand_for(g: &Game, id: PlaceId) -> Pos {
    let p = g.sim.world().place(id);
    if p.indoor { Pos::new(p.entry.x, p.entry.y + 1) } else { p.entry }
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

#[derive(PartialEq, Eq)]
enum Steer {
    Arrived,
    Moving,
    NoPath,
}

/// `goto`: plans a path with the walk keys' rules and walks it frame by frame.
pub(super) struct Goto {
    goal: Goal,
    path: Vec<Pos>,
    down: [bool; 4],
    last: (i32, i32),
    still: u32,
    frames: u32,
    tap: u32,
    enter: u32,
    entering: bool,
    begun: bool,
}

impl Goto {
    pub(super) fn new(goal: Goal) -> Goto {
        Goto { goal, path: Vec::new(), down: [false; 4], last: (0, 0), still: 0, frames: 0, tap: 0, enter: 0, entering: false, begun: false }
    }

    fn release(&mut self, g: &mut Game) {
        hold(g, &mut self.down, [false; 4]);
    }

    fn fail(&mut self, g: &mut Game) -> Option<Vec<String>> {
        self.release(g);
        Some(blocked(g))
    }

    fn arrived(&mut self, g: &mut Game, place: Option<PlaceId>) -> Option<Vec<String>> {
        self.release(g);
        let at = g.player_tile();
        let name = place.map_or_else(|| here_name(g), |p| g.sim.world().place(p).name.clone());
        Some(vec![Row::new("arrived").kv("x", at.x).kv("y", at.y).kv("place", name).done()])
    }

    /// One frame of walking toward the nearest tile `goal` accepts, then to the middle of it.
    fn steer(&mut self, g: &mut Game, goal: &dyn Fn(Pos) -> bool) -> Steer {
        let here = g.player_tile();
        let dead = g.walk_speed();
        let sp = Space::of(g);
        let on_goal = goal(here);
        let target = if on_goal {
            here
        } else {
            while self.path.first() == Some(&here) {
                self.path.remove(0);
            }
            if self.path.first().is_none_or(|p| p.steps_to(here) != 1) {
                match bfs(&sp, here, goal) {
                    Some(p) => self.path = p,
                    None => return Steer::NoPath,
                }
            }
            self.path.first().copied().unwrap_or(here)
        };
        let dx = target.x * g.tile + g.tile / 2 - g.x;
        let dy = target.y * g.tile + g.tile * 3 / 4 - g.y;
        let want = if on_goal { [false, false, dx < -dead, dx > dead] } else { [dy < -dead, dy > dead, dx < -dead, dx > dead] };
        hold(g, &mut self.down, want);
        if on_goal && !want.iter().any(|&w| w) { Steer::Arrived } else { Steer::Moving }
    }
}

impl Job for Goto {
    fn drive(&mut self, g: &mut Game) -> Option<Vec<String>> {
        if !self.begun {
            self.begun = true;
            if let Err(e) = prepare(g) {
                return Some(vec![format!("err {e}")]);
            }
            self.last = (g.x, g.y);
        }
        self.frames += 1;
        if self.frames > GOTO_FRAMES {
            return self.fail(g);
        }
        if self.down.iter().any(|&d| d) {
            self.still = if (g.x, g.y) == self.last { self.still + 1 } else { 0 };
            if self.still >= STUCK {
                return self.fail(g);
            }
        }
        self.last = (g.x, g.y);
        let here = g.player_tile();
        match &self.goal {
            Goal::Tile(t, in_room) => {
                let t = *t;
                if *in_room != g.room.is_some() {
                    return self.fail(g);
                }
                match self.steer(g, &|p| p == t) {
                    Steer::Arrived => self.arrived(g, None),
                    Steer::NoPath => self.fail(g),
                    Steer::Moving => None,
                }
            }
            Goal::Places(places) => {
                let places = places.clone();
                if let Some(room) = g.room_place() {
                    if places.contains(&room) {
                        return self.arrived(g, Some(room));
                    }
                    // In another building: out through its door first.
                    let door = g.room.as_ref().map(|r| r.door_tile()).unwrap_or(here);
                    if here != door || self.down.iter().any(|&d| d) {
                        return match self.steer(g, &|p| p == door) {
                            Steer::NoPath => self.fail(g),
                            _ => None,
                        };
                    }
                    // At the door: Act opens the list of offers and Act again takes the first, Leave.
                    match self.tap {
                        0 | 2 => g.key(Key::Act, true),
                        1 | 3 => g.key(Key::Act, false),
                        _ => {}
                    }
                    self.tap += 1;
                    return if self.tap > 12 { self.fail(g) } else { None };
                }
                self.tap = 0;
                if self.entering {
                    return self.go_in(g, &places);
                }
                let spots: Vec<Pos> = places.iter().map(|&p| stand_for(g, p)).collect();
                match self.steer(g, &|p| spots.contains(&p)) {
                    Steer::NoPath => self.fail(g),
                    Steer::Moving => None,
                    Steer::Arrived => {
                        let id = places.iter().copied().find(|&p| stand_for(g, p) == here);
                        let door = id.is_some_and(|p| g.sim.world().place(p).indoor && crate::room::hours(g, p).is_some());
                        if door {
                            self.entering = true;
                            self.go_in(g, &places)
                        } else {
                            self.arrived(g, id)
                        }
                    }
                }
            }
        }
    }
}

impl Goto {
    /// Walks up into the door in front of the player until the room opens, or gives up.
    fn go_in(&mut self, g: &mut Game, places: &[PlaceId]) -> Option<Vec<String>> {
        if let Some(room) = g.room_place() {
            return self.arrived(g, Some(room).filter(|r| places.contains(r)).or(Some(room)));
        }
        self.enter += 1;
        if self.enter > 80 {
            return self.fail(g);
        }
        hold(g, &mut self.down, [true, false, false, false]);
        None
    }
}

pub(super) fn goal_of(g: &Game, dest: &Dest) -> Result<Goal, String> {
    match dest {
        Dest::Tile(x, y) => {
            let t = Pos::new(*x, *y);
            if !Space::of(g).passable(t) {
                return Err(format!("{x},{y} is not walkable"));
            }
            Ok(Goal::Tile(t, g.room.is_some()))
        }
        // The tile below the board, from which the player meets it.
        Dest::Place(q) if q.eq_ignore_ascii_case("board") => Ok(Goal::Tile(Pos::new(g.board.at.x, g.board.at.y + 1), g.room.is_some())),
        Dest::Place(q) => {
            let found = places_named(g, q);
            if found.is_empty() {
                return Err(format!("unknown place {}", value(q)));
            }
            Ok(Goal::Places(found))
        }
    }
}
