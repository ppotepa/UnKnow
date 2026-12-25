//! The people of a frame as solids: who the picture can show, how each stands in this frame, and where.
//!
//! What is remembered of a person from frame to frame is kept by the drawing alone; the game does not know of it. The
//! ground they passed moves the legs, so that a foot stays where it stands; they turn by eighths; and from one thing they
//! do to another they pass over instead of jumping.

use super::{action_of, carrying_of, seed_of};
use crate::game::Game;
use art::people::{Action, Person};
use faces::folk::{Anchors, Crowd, Known, On, Shown, Watch};
use faces::{After, Moment, Pace, Stance};
use kernel::PersonId;
use setting::{Rest, Setting, Spot};
use std::collections::BTreeMap;
use std::sync::Arc;
use world::built::{units, FixtureKind, Station, Task, UNIT};

/// Steps of the game that an eighth of a turn takes.
const TURN: u64 = 3;
/// Who was out of sight for more steps than this begins anew.
const GAP: u64 = 30;
/// Who is farther than this from the player, in tiles, is made of a coarser mesh.
const FAR: f64 = 8.0;
/// How far the top of a head, with what is worn on it, is over its middle, in metres.
const CROWN: f64 = 0.2;
/// Who is nearer than this to the eye of a room, in metres, is not drawn: the back of a head would fill the picture.
const TOO_NEAR: f64 = 1.5;
/// The steps of the game in a second.
const STEPS: f64 = 60.0;

/// The top of a table, over the floor, in metres.
const TABLE: f64 = 0.77;
/// How far before the front of a bench or an anvil a worker stands, to the middle of their feet, and how far at most
/// they are moved there from the middle of their cell.
const AT_WORK: f64 = 0.25;
const MOVED: f64 = 0.6;

/// The station a person has come to and does not leave this frame.
#[derive(Clone, Copy)]
struct Use {
    station: Station,
    fixture: FixtureKind,
    /// A table stands before who sits there.
    table: bool,
}

fn use_of(g: &Game, who: PersonId) -> Option<Use> {
    let (place, level, nr) = g.sim.station_of(who)?;
    let body = &g.sim.bodies()[who.index()];
    let built = g.sim.world().built.iter().find(|b| b.place == place)?.level(level)?;
    let station = *built.stations.get(nr)?;
    if body.moving || (body.x, body.y) != station.rest || body.floor.place() != Some(place) || body.floor.level() != level {
        return None;
    }
    let (dx, dy) = station.facing.step();
    let ahead = units(45, i32::from(g.sim.world().params.tile_cm));
    let (x, y) = (station.rest.0 + dx * ahead, station.rest.1 + dy * ahead);
    let table = built.fixtures.iter().any(|f| f.kind == FixtureKind::Table && f.floor.holds(x, y));
    Some(Use { station, fixture: built.fixtures.get(usize::from(station.fixture))?.kind, table })
}

fn sits(used: &Use) -> bool {
    matches!(used.station.task, Task::Sit | Task::Pray) && matches!(used.fixture, FixtureKind::Bench | FixtureKind::Chair | FixtureKind::Stool)
}

/// What one does at a station in place of what they would do anywhere.
fn action_at(used: &Use, action: Action) -> Action {
    let free = !matches!(action, Action::Sleep | Action::Talk | Action::Listen | Action::Death | Action::Stunned | Action::Hit);
    match used.station.task {
        _ if !free => action,
        _ if sits(used) => Action::Idle,
        Task::Work | Task::Cook => match used.fixture {
            FixtureKind::Anvil | FixtureKind::Forge => Action::Hammer,
            FixtureKind::Loom | FixtureKind::SpinningWheel => Action::Sew,
            FixtureKind::Oven | FixtureKind::Hearth | FixtureKind::Table => Action::Tend,
            // a counter is too high for hands at a board
            FixtureKind::Counter => Action::Idle,
            // nobody digs in a house
            _ if action == Action::Dig => Action::Tend,
            _ => action,
        },
        Task::Serve | Task::Buy | Task::Fetch => Action::Idle,
        _ => action,
    }
}

/// Where the furniture puts a person: on it or before it, the place of their feet and the way they face.
fn posed(used: &Use, rest: Rest, action: Action, eats: bool, at: [f64; 3]) -> Option<(On, [f64; 3], f64)> {
    let facing = setting::plan::turn_of(used.station.facing);
    if used.station.task == Task::Sleep {
        let on = On::Bed { top: rest.top, pillow: rest.pillow };
        return (action == Action::Sleep).then_some((on, [rest.head[0], at[1], rest.head[1]], rest.turn));
    }
    if sits(used) {
        let table = used.table.then_some(TABLE);
        return (!action.lying()).then_some((On::Seat { top: rest.top, table, eats }, at, facing));
    }
    let mut feet = at;
    if matches!(used.station.task, Task::Work | Task::Cook) {
        let (s, c) = facing.to_radians().sin_cos();
        let off = (rest.mid[0] - at[0]) * s + (rest.mid[1] - at[2]) * c - rest.deep - AT_WORK;
        if off.abs() < MOVED {
            feet = [at[0] + s * off, at[1], at[2] + c * off];
        }
    }
    (!action.lying()).then_some((On::Work, feet, facing))
}

/// The way a body faces in eighths of a turn.
pub(super) fn turn_of(f: sim::Facing) -> u8 {
    match f {
        sim::Facing::Down => 0,
        sim::Facing::Right => 2,
        sim::Facing::Up => 4,
        sim::Facing::Left => 6,
    }
}

/// What a person does in this frame.
#[derive(Clone, Copy)]
struct Sight {
    at: u64,
    spot: Spot,
    turn: u8,
    action: Action,
}

/// The way over from what a person did before.
#[derive(Clone, Copy)]
struct Over {
    was: Moment,
    began: u64,
    length: u64,
}

impl Over {
    /// How much of it is done, in sixteenths.
    fn share(&self, at: u64) -> u64 {
        (at - self.began) * 16 / self.length.max(1)
    }
}

/// What the drawing remembers of a person.
struct Track {
    look: Person,
    who: Known,
    last: Sight,
    turned: u64,
    since: u64,
    pace: Pace,
    /// The ground passed, in units.
    ground: u64,
    over: Option<Over>,
}

/// The ground between two spots, in units.
fn way(from: Spot, to: Spot) -> u64 {
    let of = |a: i32, b: i32| u64::from(a.abs_diff(b));
    (of(from.x, to.x).pow(2) + of(from.y, to.y).pow(2)).isqrt()
}

impl Track {
    fn new(look: Person, seed: u64, now: Sight) -> Track {
        // The place gives the first step, so that a frame does not depend on when the person came into sight.
        let ground = way(Spot { x: 0, y: 0, ..now.spot }, now.spot) + seed * 97;
        Track { look, who: Known::new(&look, seed), last: now, turned: now.at, since: now.at, pace: faces::pace(&look, seed, now.action), ground, over: None }
    }

    fn moment(&self, seed: u64, at: u64) -> Moment {
        let steps = match self.pace {
            Pace::Clock { after: After::Stay, .. } => at - self.since,
            // people are out of step with each other
            _ => at + seed * 37,
        };
        Moment { action: self.last.action, picture: self.pace.picture(steps, self.ground) }
    }

    /// Goes on to this frame, and tells how the person stands in it.
    fn follow(&mut self, look: Person, seed: u64, now: Sight) -> Stance {
        if look != self.look {
            (self.look, self.who) = (look, Known::new(&look, seed));
        }
        let last = self.last;
        let passed = way(last.spot, now.spot);
        let fresh = now.at < last.at || now.at - last.at > GAP || now.spot.floor != last.spot.floor || passed > UNIT as u64;
        if fresh {
            *self = Track::new(look, seed, now);
        }
        let last = self.last;
        if now.action != last.action {
            let was = self.moment(seed, last.at);
            let length = faces::passing(&look, seed, last.action, now.action);
            let running = self.over.map(|over| (over.was, over.share(last.at))).filter(|(_, share)| *share < 16);
            self.over = Some(match running {
                // back to what they were just leaving: the same way backward
                Some((old, share)) if old.action == now.action => Over { was, began: now.at.saturating_sub((16 - share) * length / 16), length },
                Some((old, share)) if share < 8 => Over { was: old, began: now.at, length },
                _ => Over { was, began: now.at, length },
            });
            self.pace = faces::pace(&look, seed, now.action);
            self.since = now.at;
        }
        let mut turn = last.turn;
        if turn != now.turn && now.at >= self.turned + TURN {
            turn = if (now.turn + 8 - turn) % 8 <= 4 { (turn + 1) % 8 } else { (turn + 7) % 8 };
            self.turned = now.at;
        }
        if !fresh {
            self.ground += passed;
        }
        self.last = Sight { turn, ..now };
        self.over = self.over.filter(|over| over.share(now.at) < 16);
        let from = self.over.map(|over| (over.was, over.share(now.at) as u8));
        Stance { turn, indoors: false, now: self.moment(seed, now.at), from }
    }
}

/// A person as they are, with what they carry.
pub(super) fn clad(g: &Game, who: PersonId, action: Action) -> Person {
    Person { carrying: carrying_of(g, who) && !action.lying(), ..super::of(g, who) }
}

/// Work at a board brings its board with it. In a room the counter, the table or the oven stands there already, and the
/// board would stand through it.
fn at_work(g: &Game, action: Action) -> Action {
    if g.indoors() && action == Action::Tend { Action::Idle } else { action }
}

/// The people as the drawing keeps them from frame to frame.
#[derive(Default)]
pub(crate) struct Folk {
    crowd: Crowd,
    tracks: BTreeMap<u32, Track>,
    /// Where the heads and hands of the last frame's people were, by the person.
    anchors: BTreeMap<u32, Anchors>,
    rests: Rests,
    /// The next frame waits for every pose.
    complete: bool,
}

/// A place on a fixture: the building's place, the level, the fixture and the spot.
type Perch = (u32, i8, u16, i32, i32);

/// The measures of the fixtures somebody has used, as one setting shows them.
#[derive(Default)]
struct Rests {
    /// The address of the setting they were measured in: the `Folk` outlives it.
    of: usize,
    known: BTreeMap<Perch, Rest>,
}

impl Rests {
    /// The measures at `at` in the setting `of`; what is not found is asked for again the next time.
    fn get(&mut self, of: usize, at: Perch, measure: impl FnOnce() -> Option<Rest>) -> Option<Rest> {
        if self.of != of {
            (self.of, self.known) = (of, BTreeMap::new());
        }
        if let Some(&rest) = self.known.get(&at) {
            return Some(rest);
        }
        let rest = measure()?;
        self.known.insert(at, rest);
        Some(rest)
    }
}

impl Folk {
    /// Makes the next `solids` wait until everybody is as they are now: for a picture that must be the same on every
    /// machine. Otherwise poses are built aside, and who has none yet stands a few frames in a kept one.
    pub(crate) fn complete(&mut self) {
        self.complete = true;
    }

    /// The solids of everybody `within` tiles of the player across and down, or on the player's level of a building.
    pub(crate) fn solids(&mut self, g: &Game, setting: &Setting, within: (i32, i32)) -> Arc<solid::World> {
        let eye = g.spot();
        // a set camera looks past who stands right under it, but not past the player
        let camera = setting.looking().map(|l| l.eye);
        let too_near = |spot: Spot| {
            let [x, y, z] = setting.metres(spot);
            camera.is_some_and(|[a, b, c]| (x - a).hypot(z - c).hypot((y + 1.6 - b).min(0.0)) < TOO_NEAR)
        };
        let mut now: Vec<(PersonId, Sight)> = Vec::new();
        for (i, body) in g.sim.bodies().iter().enumerate() {
            let who = PersonId(i as u32);
            let spot = g.spot_of(who);
            let near = (spot.x - eye.x).abs() <= within.0 * UNIT && (spot.y - eye.y).abs() <= within.1 * UNIT;
            if spot.floor == eye.floor && (g.indoors() || near) && !too_near(spot) {
                now.push((who, Sight { at: g.anim, spot, turn: turn_of(body.facing), action: at_work(g, action_of(g, who, body.moving)) }));
            }
        }
        let mine = Sight { at: g.anim, spot: eye, turn: turn_of(g.facing), action: action_of(g, g.player, g.walked > 0) };
        now.push((g.player, mine));
        let used: Vec<Option<Use>> = now.iter().map(|&(who, _)| if who == g.player { None } else { use_of(g, who) }).collect();
        for ((_, sight), used) in now.iter_mut().zip(&used) {
            if let Some(used) = used {
                sight.action = action_at(used, sight.action);
            }
        }

        let mut stances = Vec::with_capacity(now.len());
        for &(who, sight) in &now {
            let (look, seed) = (clad(g, who, sight.action), seed_of(who));
            let track = self.tracks.entry(who.0).or_insert_with(|| Track::new(look, seed, sight));
            stances.push(track.follow(look, seed, sight));
        }
        let metre = setting.metres(Spot { x: UNIT, y: 0, ..eye })[0] - setting.metres(Spot { x: 0, y: 0, ..eye })[0];
        let clock = g.anim as f64 / STEPS;
        let shown: Vec<Shown> = now
            .iter()
            .zip(&stances)
            .zip(&used)
            .map(|((&(who, sight), &stance), used)| {
                let mut at = setting.metres(sight.spot);
                let mut turn = f64::from(stance.turn) * 45.0;
                let on = used.and_then(|used| {
                    let setting::Floor::In { place, level } = sight.spot.floor else { return None };
                    let fixture = used.station.fixture;
                    let perch = (place.0, level, fixture, sight.spot.x, sight.spot.y);
                    let rest = self.rests.get(std::ptr::from_ref(setting) as usize, perch, || setting.rest_of(place, level, usize::from(fixture), [at[0], at[2]]));
                    let eats = g.sim.bodies()[who.index()].activity == world::Activity::Meal;
                    let (on, feet, facing) = posed(&used, rest?, sight.action, eats, at)?;
                    (at, turn) = (feet, facing);
                    Some(on)
                });
                let track = &self.tracks[&who.0];
                Shown {
                    id: who.0,
                    who: &track.who,
                    stance,
                    at,
                    turn,
                    passed: track.ground as f64 / f64::from(UNIT) * metre,
                    clock,
                    hauls: track.look.carrying && on.is_none(),
                    with: None,
                    on,
                }
            })
            .collect();
        let watch = Watch { player: g.player.0, far: FAR * metre, complete: std::mem::take(&mut self.complete) };
        let folk = self.crowd.folk_for(&shown, &watch);
        self.anchors = folk.anchors.into_iter().map(|a| (a.id, a)).collect();
        folk.world
    }

    /// The top of the head of a person of the last frame, in metres: not a hand raised over it.
    pub(crate) fn crown(&self, who: PersonId) -> Option<[f64; 3]> {
        let a = self.anchors.get(&who.0)?;
        Some([a.head[0], a.top.min(a.head[1] + CROWN), a.head[2]])
    }
}

#[cfg(test)]
mod rests_tests {
    use super::*;

    #[test]
    fn a_measure_is_of_its_fixture_and_setting_and_a_miss_is_asked_again() {
        let rest = |top: f64| Some(Rest { top, pillow: 0.0, head: [0.0; 2], mid: [0.0; 2], turn: 0.0, deep: 0.0 });
        let top = |r: Option<Rest>| r.map(|r| r.top);
        let mut rests = Rests::default();
        assert_eq!(top(rests.get(1, (0, 0, 0, 5, 5), || None)), None);
        assert_eq!(top(rests.get(1, (0, 0, 0, 5, 5), || rest(0.4))), Some(0.4));
        assert_eq!(top(rests.get(1, (0, 0, 0, 5, 5), || rest(0.9))), Some(0.4));
        assert_eq!(top(rests.get(1, (0, 1, 0, 5, 5), || rest(0.5))), Some(0.5), "another level");
        assert_eq!(top(rests.get(1, (0, 0, 2, 5, 5), || rest(0.6))), Some(0.6), "another fixture");
        assert_eq!(top(rests.get(2, (0, 0, 0, 5, 5), || rest(0.7))), Some(0.7), "another setting");
    }
}
