//! The people of a frame as solids: who the picture can show, how each stands in this frame, and where.
//!
//! What is remembered of a person from frame to frame is kept by the drawing alone; the game does not know of it. The
//! ground they passed moves the legs, so that a foot stays where it stands; they go after their place and turn by degrees
//! (`glide`), to the way they walk; and from one thing they do to another they pass over instead of jumping. Two who talk
//! turn to each other in the picture and stay where they are (`pairs`).

mod glide;
mod pairs;
mod station;

use super::{action_of, carrying_of, seed_of};
use crate::game::Game;
use art::people::{Action, Person};
use faces::folk::{Anchors, Crowd, Known, Shown, Watch};
use faces::{After, Moment, Pace, Stance};
use glide::Glide;
use kernel::PersonId;
use pairs::{free, pairs, Company, ALL};
use setting::{Rest, Setting, Spot};
use std::collections::BTreeMap;
use std::sync::Arc;
use station::{action_at, at_work, posed, use_of, Use};
use world::built::UNIT;

/// The most one who moves turns in a step of the game, in degrees.
const WALK_TURN: f64 = 6.0;
/// The most one who stands turns in a step of the game, in degrees.
const STAND_TURN: f64 = 4.0;
/// The farthest the player is shown from where they are, in metres.
const PLAYER_LAG: f64 = 0.10;
/// The farthest anybody else is shown from where they are, in metres.
const LAG: f64 = 0.25;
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

/// The way a body faces in eighths of a turn.
pub(super) fn turn_of(f: sim::Facing) -> u8 {
    match f {
        sim::Facing::Down => 0,
        sim::Facing::Right => 2,
        sim::Facing::Up => 4,
        sim::Facing::Left => 6,
    }
}

/// A facing in eighths of a turn, in degrees.
fn degrees(eighths: u8) -> f64 {
    f64::from(eighths) * 45.0
}

/// The facing after turning from `from` toward `aim` the short way round, by `most` degrees at the most.
fn turned(from: f64, aim: f64, most: f64) -> f64 {
    let left = (aim - from + 180.0).rem_euclid(360.0) - 180.0;
    (from + left.clamp(-most, most)).rem_euclid(360.0)
}

/// The place of a spot on its floor, in units.
fn place(spot: Spot) -> [f64; 2] {
    [f64::from(spot.x), f64::from(spot.y)]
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
    /// The build they are shown in: a place in `faces::builds`, or the game's own.
    build: Option<usize>,
    last: Sight,
    /// Where they are shown.
    glide: Glide,
    /// The way they are shown to face, in degrees: 0 south, 90 east.
    turn: f64,
    since: u64,
    pace: Pace,
    /// The ground passed as shown, in units.
    ground: f64,
    over: Option<Over>,
    /// The one they are turned to, or turning to or from.
    pair: Option<Company>,
}

/// The ground between two spots, in units.
fn way(from: Spot, to: Spot) -> u64 {
    let of = |a: i32, b: i32| u64::from(a.abs_diff(b));
    (of(from.x, to.x).pow(2) + of(from.y, to.y).pow(2)).isqrt()
}

impl Track {
    fn new(look: Person, seed: u64, build: Option<usize>, now: Sight) -> Track {
        // The place gives the first step, so that a frame does not depend on when the person came into sight.
        let ground = way(Spot { x: 0, y: 0, ..now.spot }, now.spot) + seed * 97;
        let who = Known::built(&look, seed, build);
        Track {
            look,
            pace: who.pace(now.action),
            who,
            build,
            last: now,
            glide: Glide::new(place(now.spot)),
            turn: degrees(now.turn),
            since: now.at,
            ground: ground as f64,
            over: None,
            pair: None,
        }
    }

    fn moment(&self, seed: u64, at: u64) -> Moment {
        let steps = match self.pace {
            Pace::Clock { after: After::Stay, .. } => at - self.since,
            // people are out of step with each other
            _ => at + seed * 37,
        };
        Moment { action: self.last.action, picture: self.pace.picture(steps, self.ground as u64) }
    }

    /// The walk or run of one who has stopped and is still shown short of where they are: the legs take them the rest of
    /// the way, so that a foot that stands does not slide.
    fn arriving(&self, now: Sight) -> Option<Action> {
        let seen = now.at.saturating_sub(self.last.at) <= GAP && now.spot.floor == self.last.spot.floor && way(self.last.spot, now.spot) <= UNIT as u64;
        let gait = if self.last.action.strides() { self.last.action } else { Action::Walk };
        (seen && free(now.action) && !self.glide.rests()).then_some(gait)
    }

    /// Goes on to this frame, `steps` steps after the last one, and tells how the person stands in it. They are shown no
    /// farther than `lag` units from where they are.
    fn follow(&mut self, look: Person, seed: u64, now: Sight, steps: u64, lag: f64) -> Stance {
        // who is turning to somebody, or back, ends that before they go over to other small things
        let turning = self.pair.is_some_and(|pair| pair.share > 0 && pair.share < ALL) && free(now.action) && free(self.last.action);
        let now = if turning { Sight { action: self.last.action, ..now } } else { now };
        if look != self.look {
            (self.look, self.who) = (look, Known::built(&look, seed, self.build));
        }
        let last = self.last;
        let fresh = now.at < last.at || now.at - last.at > GAP || now.spot.floor != last.spot.floor || way(last.spot, now.spot) > UNIT as u64;
        if fresh {
            *self = Track::new(look, seed, self.build, now);
        }
        let last = self.last;
        if now.action != last.action {
            let was = self.moment(seed, last.at);
            let length = self.who.passing(last.action, now.action);
            let running = self.over.map(|over| (over.was, over.share(last.at))).filter(|(_, share)| *share < 16);
            self.over = Some(match running {
                // back to what they were just leaving: the same way backward
                Some((old, share)) if old.action == now.action => Over { was, began: now.at.saturating_sub((16 - share) * length / 16), length },
                Some((old, share)) if share < 8 => Over { was: old, began: now.at, length },
                _ => Over { was, began: now.at, length },
            });
            self.pace = self.who.pace(now.action);
            self.since = now.at;
        }
        // a fresh track is on its spot already, however long they were out of sight
        let steps = if fresh { 0 } else { steps };
        let gone = self.glide.follow(place(now.spot), steps, lag);
        self.ground += gone.ground;
        let (aim, most) = match gone.way {
            Some(way) => (way, WALK_TURN),
            None => (degrees(now.turn), STAND_TURN),
        };
        self.turn = turned(self.turn, aim, most * steps as f64);
        self.last = now;
        self.over = self.over.filter(|over| over.share(now.at) < 16);
        let from = self.over.map(|over| (over.was, over.share(now.at) as u8));
        let turn = (self.turn / 45.0).round() as u8 % 8;
        Stance { turn, indoors: false, now: self.moment(seed, now.at), from }
    }
}

/// A person as they are, with what they carry.
pub(super) fn clad(g: &Game, who: PersonId, action: Action) -> Person {
    Person { carrying: carrying_of(g, who) && !action.lying(), ..super::of(g, who) }
}

/// The people as the drawing keeps them from frame to frame.
#[derive(Default)]
pub(crate) struct Folk {
    crowd: Crowd,
    /// The build of everybody: a place in `faces::builds`, or the game's own.
    build: Option<usize>,
    tracks: BTreeMap<u32, Track>,
    /// Where the heads and hands of the last frame's people were, by the person.
    anchors: BTreeMap<u32, Anchors>,
    rests: Rests,
    /// The one the player talks with face to face, while the stage holds the eyes of that talk.
    met: Option<PersonId>,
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
    /// Nobody yet, to be shown in a build.
    pub(crate) fn of_build(build: Option<usize>) -> Folk {
        Folk { build, ..Folk::default() }
    }

    /// Makes the next `solids` wait until everybody is as they are now: for a picture that must be the same on every
    /// machine. Otherwise poses are built aside, and who has none yet stands a few frames in a kept one.
    pub(crate) fn complete(&mut self) {
        self.complete = true;
    }

    /// The same, and everybody is shown as they are now, not as on the last beat of the figures: for a picture that is
    /// asked for by itself.
    pub(crate) fn whole(&mut self) {
        self.complete = true;
        self.crowd.release();
    }

    /// Says whom the player looks at through their own eyes in a talk: that one turns to the player.
    pub(crate) fn meet(&mut self, who: Option<PersonId>) {
        self.met = who;
    }

    /// The solids of everybody `within` tiles of the player across and down, or on the player's level of a building.
    /// `own_eyes`: the picture is what the player sees, so nothing of the player is in it.
    pub(crate) fn solids(&mut self, g: &Game, setting: &Setting, within: (i32, i32), own_eyes: bool) -> Arc<solid::World> {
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
        // who talks with the player face to face has left their work for it
        let used: Vec<Option<Use>> = now.iter().map(|&(who, _)| if who == g.player || g.say.face == Some(who) { None } else { use_of(g, who) }).collect();
        for ((who, sight), used) in now.iter_mut().zip(&used) {
            match used {
                Some(used) => sight.action = action_at(used, sight.action),
                None => {
                    if let Some(gait) = self.tracks.get(&who.0).and_then(|track| track.arriving(*sight)) {
                        sight.action = gait;
                    }
                }
            }
        }

        let metre = setting.metres(Spot { x: UNIT, y: 0, ..eye })[0] - setting.metres(Spot { x: 0, y: 0, ..eye })[0];
        // who stands free to talk: not at a station, not on their way, with nothing before them
        let mut stands: Vec<bool> = now
            .iter()
            .zip(&used)
            .map(|(&(who, sight), used)| {
                let still = self.tracks.get(&who.0).is_none_or(|track| track.last.spot == sight.spot && track.glide.rests());
                used.is_none() && still && free(sight.action) && !clad(g, who, sight.action).carrying
            })
            .collect();
        let met = pairs(g, metre, &now, &stands);
        // who goes back to work turns back first
        for (i, (who, sight)) in now.iter_mut().enumerate() {
            let held = self.tracks.get(&who.0).filter(|_| used[i].is_none()).and_then(|track| track.held(*sight));
            if let Some(action) = held {
                sight.action = action;
                stands[i] = !clad(g, *who, action).carrying;
            }
        }
        let mut stances = Vec::with_capacity(now.len());
        for &(who, sight) in &now {
            let (look, seed) = (clad(g, who, sight.action), seed_of(who));
            let track = self.tracks.entry(who.0).or_insert_with(|| Track::new(look, seed, self.build, sight));
            let steps = g.anim.saturating_sub(track.last.at);
            let lag = if who == g.player { PLAYER_LAG } else { LAG } / metre * f64::from(UNIT);
            let stance = track.follow(look, seed, sight, steps, lag);
            stances.push((stance, steps));
        }
        let with = self.keep_company(g, &now, &stands, &met, &stances);
        let clock = g.anim as f64 / STEPS;
        let shown: Vec<Shown> = now
            .iter()
            .zip(&stances)
            .zip(used.iter().zip(with))
            .map(|((&(who, sight), &(stance, _)), (used, with))| {
                let track = &self.tracks[&who.0];
                let [x, y] = track.glide.at();
                let mut at = setting.metres(Spot { x: x.round() as i32, y: y.round() as i32, ..sight.spot });
                let mut turn = track.turn;
                let on = used.and_then(|used| {
                    let setting::Floor::In { place, level } = sight.spot.floor else { return None };
                    let fixture = used.station.fixture;
                    let perch = (place.0, level, fixture, sight.spot.x, sight.spot.y);
                    // what is on a fixture is measured from where they are, not from where they are shown
                    let own = setting.metres(sight.spot);
                    let rest = self.rests.get(std::ptr::from_ref(setting) as usize, perch, || setting.rest_of(place, level, usize::from(fixture), [own[0], own[2]]));
                    let eats = g.sim.bodies()[who.index()].activity == world::Activity::Meal;
                    let (on, feet, facing) = posed(&used, rest?, sight.action, eats, own)?;
                    (at, turn) = (feet, facing);
                    Some(on)
                });
                Shown {
                    id: who.0,
                    who: &track.who,
                    stance,
                    at,
                    turn,
                    passed: track.ground / f64::from(UNIT) * metre,
                    clock,
                    hauls: track.look.carrying && on.is_none(),
                    with,
                    on,
                }
            })
            .collect();
        let watch = Watch { player: g.player.0, far: FAR * metre, complete: std::mem::take(&mut self.complete), own_eyes };
        let folk = self.crowd.folk_for(&shown, &watch);
        self.anchors = folk.anchors.into_iter().map(|a| (a.id, a)).collect();
        folk.world
    }

    /// The middle of the head of a person of the last frame, in metres.
    pub(crate) fn head(&self, who: PersonId) -> Option<[f64; 3]> {
        self.anchors.get(&who.0).map(|a| a.head)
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
        let rest = |top: f64| Some(Rest { top, upper: 0.0, pillow: 0.0, head: [0.0; 2], mid: [0.0; 2], turn: 0.0, deep: 0.0 });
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

#[cfg(test)]
mod turn_tests {
    use super::*;

    /// A track of somebody who has stood at the origin facing south, and their look.
    fn standing() -> (Track, Person, Sight) {
        let g = Game::new(&world::Params { seed: 1, size: 44, people: 16, ..world::Params::default() });
        let sight = Sight { at: 0, spot: Spot { floor: setting::Floor::Out, x: 0, y: 0 }, turn: 0, action: Action::Walk };
        let look = clad(&g, g.player, sight.action);
        (Track::new(look, 1, None, sight), look, sight)
    }

    /// The degrees between two facings, the short way round.
    fn between(a: f64, b: f64) -> f64 {
        ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs()
    }

    #[test]
    fn who_walks_on_a_slant_faces_the_way_they_go_and_turns_by_degrees() {
        let (mut track, look, mut sight) = standing();
        // south-east, and then back north-west, while the game says they face along an axis
        for (step, by, aim) in (1..=30).map(|n| (n, 2, 45.0)).chain((31..=90).map(|n| (n, -2, 225.0))) {
            sight.at = step;
            (sight.spot.x, sight.spot.y) = (sight.spot.x + by, sight.spot.y + by);
            let before = track.turn;
            let stance = track.follow(look, 1, sight, 1, 50.0);
            assert!(between(track.turn, before) <= WALK_TURN + 1e-9, "step {step}: {before} to {}", track.turn);
            if step == 30 || step == 90 {
                assert!(between(track.turn, aim) < 1e-6, "step {step}: {}", track.turn);
                assert_eq!(stance.turn, (aim / 45.0) as u8);
            }
        }
    }

    #[test]
    fn who_stands_turns_to_the_way_the_game_has_them_face() {
        let (mut track, look, mut sight) = standing();
        sight.turn = 2;
        for step in 1..=25 {
            sight.at = step;
            let before = track.turn;
            track.follow(look, 1, sight, 1, 50.0);
            assert!(between(track.turn, before) <= STAND_TURN + 1e-9, "step {step}: {before} to {}", track.turn);
        }
        assert_eq!(track.turn, 90.0);
    }

    #[test]
    fn who_has_stopped_walks_on_until_they_are_shown_where_they_are() {
        let (mut track, look, mut sight) = standing();
        for step in 1..=20 {
            sight.at = step;
            sight.spot.x += 5;
            track.follow(look, 1, sight, 1, 50.0);
        }
        // the game stops them: they stand, but are shown short of their place
        let stopped = Sight { action: Action::Idle, ..sight };
        let mut steps = 0;
        while let Some(gait) = track.arriving(Sight { at: sight.at + 1, ..stopped }) {
            assert_eq!(gait, Action::Walk);
            sight.at += 1;
            track.follow(look, 1, Sight { at: sight.at, action: gait, ..stopped }, 1, 50.0);
            steps += 1;
            assert!(steps < 40, "still on the way after {steps} steps");
        }
        assert!(steps > 3, "they were there after {steps} steps");
        assert_eq!(track.glide.at(), place(stopped.spot));
    }

    #[test]
    fn a_turn_goes_the_short_way_round_and_stays_within_a_round() {
        assert_eq!(turned(0.0, 270.0, 6.0), 354.0);
        assert_eq!(turned(354.0, 12.0, 6.0), 0.0);
        assert_eq!(turned(10.0, 12.0, 6.0), 12.0);
        assert_eq!(turned(90.0, 270.0, 0.0), 90.0);
    }
}
