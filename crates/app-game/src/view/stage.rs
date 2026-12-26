//! The world of a session as it is drawn: the picture of `setting`, told in each frame where the watcher is, what lies
//! where, which doors stand open and which fires burn, with the people of the frame as solids in it. The game does not
//! know of it: nothing here is part of its state, and no rule reads it.

use crate::figures::Folk;
use crate::game::{spot_on, Fix, Game};
use kernel::{PersonId, PlaceId};
use setting::{Lies, Lying, Moment, Part, Passage, Setting, Spot};
use sim::Floor;
use std::collections::BTreeMap;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use world::built::{Building, FixtureKind, OpeningKind, UNIT};
use world::items::Item;
use world::things::{At, Kind, ThingId, Things};
use world::PlaceKind;

/// Picture points a tile takes across, as `setting` draws the street.
pub(crate) const TILE_POINTS: i32 = 64;
/// The budget given to `Setting::work`: none, so that the game's thread only takes what the painter has finished and
/// says what is wanted next. `Setting::work` waits for a picture only with a budget longer than a frame.
const NO_WAIT: f64 = 0.0;
/// How long the dark of a passage lasts at least.
const PASSAGE: Duration = Duration::from_millis(250);
/// Frames between two looks at what lies in the world.
const LAID_EVERY: u64 = 15;
/// The first number of what the player dropped, above every thing of the town.
const DROPPED: u32 = 0x4000_0000;
/// How near a doorway somebody opens its door, in units.
const DOOR_REACH: i32 = UNIT * 3 / 4;
/// Steps a leaf takes to open.
const LEAF: u8 = 12;
/// How near a door the picture behind it is asked for, in units.
const AHEAD: i32 = 3 * UNIT;
/// So many people are not lost from sight at the most.
const MARKED: usize = 5;

/// The dark between two pictures: a door or stairs were passed, or there was never a picture yet.
#[derive(Clone, Copy)]
pub(crate) struct Passing {
    /// The time of the frame it began at, on the stage's clock.
    pub since: Duration,
    /// None at the start.
    pub through: Option<Passage>,
}

/// The world as it is drawn.
pub(crate) struct Stage {
    pub(super) setting: Setting,
    folk: Folk,
    /// The looks it is drawn in.
    worn: crate::looks_on::Worn,
    size: (usize, usize),
    /// Who is not lost from sight in this frame, the player first (`marked`).
    pub(super) marked: Vec<u32>,
    /// What the plan was made of; another map (a tree felled, a gate swung) needs another one.
    map: u64,
    /// How far each leaf and lid stands open, in twelfths, and whether a fire burns.
    parts: BTreeMap<Part, (u8, bool)>,
    /// The frame and the floor what lies about was last read at.
    laid: Option<(u64, Floor, usize)>,
    pub(super) passing: Option<Passing>,
    /// The time of the frame, when the caller hands it in; with none it is the machine's clock.
    clock: Option<Duration>,
    /// What the picture of the last frame is: none before the first; true the world's, which `setting` keeps; false the
    /// dark in `night`.
    lit: Option<bool>,
    /// The dark, 0x00RRGGBB a point.
    night: Vec<u32>,
    doorway: super::dark::Doorway,
    /// The eyes of the talk face to face: with whom, where the two stood, and what was told to the picture.
    met: Option<(PersonId, Spot, Spot, setting::Eye)>,
}

/// A talk face to face (epic #199): nearer than this no picture is made, so much of the other is seen from top to bottom
/// (chest up), the middle of the picture lies so far under the middle of their head, and they stand so far beside the
/// middle of the picture; all in metres. The picture is never wider or narrower than these degrees.
const FACE_NEAREST: f64 = 0.45;
const FACE_SEEN: f64 = 0.87;
const FACE_UNDER: f64 = 0.16;
const FACE_BESIDE: f64 = 0.1;
const FACE_FOV: [f64; 2] = [28.0, 52.0];
/// The eyes and the head of a grown person over the floor, until the figures were drawn once.
const EYES: f64 = 1.58;

/// The machine's time since it was first asked for.
fn wall() -> Duration {
    static FROM: OnceLock<Instant> = OnceLock::new();
    FROM.get_or_init(Instant::now).elapsed()
}

/// A number for the map as it is drawn.
fn mark_of(map: &world::Map) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for y in 0..map.size() {
        for x in 0..map.size() {
            h = (h ^ map.get(world::Pos::new(x, y)) as u64).wrapping_mul(0x0000_0100_0000_01B3);
        }
    }
    h
}

/// The light of the game's minute.
pub(crate) fn moment(g: &Game) -> Moment {
    let now = g.sim.now();
    let super::sky::Day { weather, season, .. } = super::sky::day_of(g);
    Moment { hour: f64::from(now.hour()) + f64::from(now.minute()) / 60.0, weather: solid::Weather::named(weather).unwrap_or(solid::Weather::ALL[0]), season, day: now.day() as u32 }
}

/// Whether the fires of a building burn now: where guests come from an hour before the door opens until it shuts, in a
/// workshop while it is open, elsewhere from the first meal of the day until bedtime. The light of a room is its fire's.
pub(crate) fn burns(g: &Game, place: PlaceId) -> bool {
    let hour = g.sim.now().hour();
    let (from, to) = match (g.sim.world().place(place).kind, crate::doors::hours(g, place)) {
        (PlaceKind::Tavern, Some((open, shut))) => (u32::from(open).saturating_sub(1), u32::from(shut)),
        (PlaceKind::Workshop, Some((open, shut))) => (u32::from(open), u32::from(shut)),
        _ => (5, 22),
    };
    if from <= to { (from..to).contains(&hour) } else { hour >= from || hour < to }
}

/// Who shall not be lost from sight (decision 478): the player, the one they talk with, then those whose words are shown,
/// the nearest first and of two as near the one with the lower number, so that the order holds from frame to frame.
fn marked(g: &Game) -> Vec<u32> {
    let far = |p: PersonId| {
        let (x, y) = g.feet(p);
        i64::from(x - g.x).pow(2) + i64::from(y - g.y).pow(2)
    };
    let bubbles = g.hearing.speech.bubbles.iter().filter(|b| b.until > g.age).map(|b| b.who);
    let mut heard: Vec<PersonId> = bubbles.chain(g.visible_talks().map(|(_, t)| t.speaker)).filter(|&p| p != g.player).collect();
    heard.sort_by_key(|&p| (far(p), p));
    let mut out = vec![g.player.0];
    // a typed talk opens no conversation of the menu: the town knows whom it is with
    let partner = g.conv.as_ref().map(|c| c.who).or_else(|| g.life.chat().engaged(g.player));
    for who in partner.into_iter().chain(heard) {
        if out.len() < MARKED && !out.contains(&who.0) && g.with_player(who) {
            out.push(who.0);
        }
    }
    out
}

/// The thing of the town that shows an item the player dropped.
fn shown_as(item: Item) -> Kind {
    match item {
        Item::Knife => Kind::Saw,
        Item::Spear | Item::Bow => Kind::Spade,
        Item::Jerkin | Item::Coat | Item::Hide => Kind::Basket,
        Item::Draught | Item::Tonic => Kind::Cup,
        Item::Bread => Kind::Loaf,
        Item::Meat => Kind::Stew,
        Item::Wood => Kind::Wood,
        Item::Herbs => Kind::Seed,
    }
}

/// Whether a kind is furniture: the plan of the building shows it.
fn furniture(kind: Kind) -> bool {
    matches!(kind, Kind::Table | Kind::Shelf | Kind::Counter | Kind::Barrel | Kind::Chest)
}

/// The fixture a thing at a position stands for.
fn fixture_under(g: &Game, at: At) -> Option<Fix> {
    let At::Floor { place, level, x, y } = at else { return None };
    let nr = g.sim.world().building(place)?.level(level)?.fixture_at(x, y)?;
    Some(Fix { place, level, nr })
}

/// Where a thing of the town lies in the picture; none for what is in a hand, in a closed box, or furniture.
fn lies(g: &Game, things: &Things, id: ThingId) -> Option<Lies> {
    let t = things.get(id)?;
    match t.at {
        At::Tile(p) => Some(Lies::Tile(p)),
        At::Floor { .. } if furniture(t.kind) => None,
        At::Floor { place, level, x, y } => Some(Lies::Floor(spot_on(Floor::In { place, level }, x, y))),
        At::On(under) => {
            let on = things.get(under)?;
            match fixture_under(g, on.at).filter(|_| furniture(on.kind)) {
                Some(f) => Some(Lies::OnFixture { place: f.place, level: f.level, fixture: f.nr }),
                None => Some(Lies::OnThing(under.0)),
            }
        }
        At::In(_) | At::Held(_) => None,
    }
}

/// All loose things of the world.
fn lying(g: &Game) -> Vec<Lying> {
    let mut out = Vec::new();
    if let Some(living) = g.life.living() {
        let things = &living.things;
        for id in things.ids() {
            if let (Some(t), Some(lies)) = (things.get(id), lies(g, things, id)) {
                out.push(Lying { id: id.0, kind: t.kind, count: u32::from(t.qty), lies });
            }
        }
    }
    for (i, d) in g.ground.iter().enumerate() {
        out.push(Lying { id: DROPPED + i as u32, kind: shown_as(d.item), count: 1, lies: Lies::Floor(spot_on(d.floor, d.x, d.y)) });
    }
    out
}

/// The number in `Game::ground` of a thing of the picture the player dropped.
pub(crate) fn dropped(id: u32) -> Option<usize> {
    id.checked_sub(DROPPED).map(|i| i as usize)
}

impl Stage {
    fn new(g: &Game) -> Stage {
        let worn = g.looks_on.worn;
        let world = g.sim.world();
        let mut setting = Setting::new(world, worn.styling());
        setting.board(Some(g.board.at));
        Stage {
            setting,
            folk: Folk::of_build(worn.build),
            worn,
            size: (0, 0),
            marked: Vec::new(),
            map: mark_of(&world.map),
            parts: BTreeMap::new(),
            laid: None,
            passing: None,
            clock: None,
            lit: None,
            night: Vec::new(),
            doorway: super::dark::Doorway::default(),
            met: None,
        }
    }

    /// The stage of a session, made at its first frame. A change of the map (a tree felled, a gate swung) is told to
    /// its picture; only when the picture cannot take it (the houses differ) is the stage made anew.
    pub(super) fn of(g: &mut Game) -> Box<Stage> {
        let map = mark_of(&g.sim.world().map);
        let Some(mut stage) = g.stage.take() else { return Box::new(Stage::new(g)) };
        let worn = g.looks_on.worn;
        if stage.worn != worn {
            if stage.worn.build != worn.build {
                stage.folk = Folk::of_build(worn.build);
            }
            if (stage.worn.ground, stage.worn.points) != (worn.ground, worn.points) {
                return Box::new(Stage { folk: stage.folk, clock: stage.clock, ..Stage::new(g) });
            }
            if stage.worn.people != worn.people {
                stage.setting.dress(worn.styling());
            }
            stage.worn = worn;
        }
        if stage.map != map {
            if !stage.setting.change(g.sim.world()) {
                return Box::new(Stage { folk: stage.folk, clock: stage.clock, ..Stage::new(g) });
            }
            stage.map = map;
        }
        stage
    }

    /// The time of the frame.
    fn now(&self) -> Duration {
        self.clock.unwrap_or_else(wall)
    }

    /// Hands in the time of the frames to come, for a run that must play the same on every machine: its dark lasts by
    /// this time alone, and the picture it waits for is drawn to its end.
    pub(super) fn set_time(&mut self, now: Duration) {
        self.clock = Some(now);
    }

    /// Tells the picture of this frame's world: its size, what lies where, the doors and the fires, who is not lost from
    /// sight, the watcher.
    pub(super) fn tell(&mut self, g: &Game) {
        let v = g.view();
        let size = (v.w.max(1) as usize, v.h.max(1) as usize);
        if self.size != size {
            self.size = size;
            self.setting.size(size.0, size.1, super::threads());
            // The dark is for the first picture only: after a change of size the pieces show as they arrive, and the
            // world goes on.
            if self.lit.is_none() {
                self.passing = Some(Passing { since: self.now(), through: None });
            }
        }
        if self.laid.is_none_or(|(at, floor, n)| g.anim < at || g.anim >= at + LAID_EVERY || floor != g.floor || n != g.ground.len()) {
            self.laid = Some((g.anim, g.floor, g.ground.len()));
            self.setting.lay(&lying(g));
        }
        self.setting.face(g.turned.turn, g.turned.going);
        self.parts(g);
        self.marked = marked(g);
        self.setting.mark(&self.marked);
        let moment = moment(g);
        let eye = g.face_to_face().and_then(|who| self.eye(g, who));
        if eye.is_none() {
            self.met = None;
        }
        self.setting.meet(eye);
        let change = self.setting.watch(g.spot(), &moment);
        if change.passage.is_some() {
            self.passing = Some(Passing { since: self.now(), through: change.passage });
        }
        if let Some(eye) = ahead(g) {
            self.setting.prepare(eye, &moment);
        }
        self.doorway.near(&self.setting, door_near(g));
    }

    /// The eyes of the player for the one they talk with face to face. They stay as they are while the two stand where
    /// they stood, so that one picture serves the talk.
    fn eye(&mut self, g: &Game, who: PersonId) -> Option<setting::Eye> {
        let (mine, theirs) = (g.spot(), g.spot_of(who));
        if let Some(met) = self.met.filter(|m| (m.0, m.1, m.2) == (who, mine, theirs)) {
            return Some(met.3);
        }
        let (from, feet) = (self.setting.metres(mine), self.setting.metres(theirs));
        let far = (from[0] - feet[0]).hypot(from[2] - feet[2]);
        if far < FACE_NEAREST {
            return None;
        }
        // the heads as they were last drawn
        let head = |p: PersonId, feet: [f64; 3]| self.folk.head(p).map_or(feet[1] + EYES, |h| h[1]);
        let at = [feet[0], head(who, feet) - FACE_UNDER, feet[2]];
        let fov = (2.0 * (FACE_SEEN / 2.0 / far).atan().to_degrees()).clamp(FACE_FOV[0], FACE_FOV[1]);
        let eye = setting::Eye { from: [from[0], head(g.player, from), from[2]], at, fov, beside: FACE_BESIDE };
        self.met = Some((who, mine, theirs, eye));
        Some(eye)
    }

    /// Doors open to who comes to them, lids as the town and the player left them, fires by the hour.
    fn parts(&mut self, g: &Game) {
        let mut want: BTreeMap<Part, (bool, bool)> = BTreeMap::new();
        let world = g.sim.world();
        let near = |floor: Floor, (x, y): (i32, i32), at: (i32, i32)| floor == g.floor && (x - at.0).abs().max((y - at.1).abs()) <= DOOR_REACH;
        let comes = |floor: Floor, at: (i32, i32)| near(g.floor, (g.x, g.y), at) || (floor == g.floor && g.sim.bodies().iter().any(|b| near(b.floor, (b.x, b.y), at)));
        match (g.floor, g.building()) {
            (Floor::In { place, level }, Some(b)) => {
                let Some(l) = b.level(level) else { return };
                for (opening, o) in l.openings.iter().enumerate().filter(|(_, o)| o.kind == OpeningKind::Door) {
                    let r = o.cells.in_units();
                    let at = ((r.x0 + r.x1) / 2, (r.y0 + r.y1) / 2);
                    want.insert(Part::Door { place, level, opening }, (comes(g.floor, at), false));
                }
                let burning = burns(g, place);
                for (fixture, f) in l.fixtures.iter().enumerate() {
                    let open = match f.kind {
                        FixtureKind::Hatch => g.sim.doors.hatches.contains(&place),
                        FixtureKind::Chest => {
                            let thing = crate::objects::thing_of(g, Fix { place, level, nr: fixture });
                            thing.and_then(|id| g.life.living()?.things.get(id)).is_some_and(|t| t.open)
                        }
                        FixtureKind::Hearth | FixtureKind::Oven | FixtureKind::Forge => false,
                        _ => continue,
                    };
                    want.insert(Part::Fixture { place, level, fixture }, (open, burning));
                }
            }
            _ => {
                let here = g.player_tile();
                for b in world.built.iter().filter(|b| b.step.steps_to(here) <= 24) {
                    if let Some(opening) = outer_door(b) {
                        let at = world::built::units_of_tile(b.step);
                        want.insert(Part::Door { place: b.place, level: 0, opening }, (comes(Floor::Out, at), false));
                    }
                }
            }
        }
        for (part, (open, burning)) in want {
            // until something is said a leaf is shut and a fire burns
            let (at, was) = self.parts.get(&part).copied().unwrap_or((0, true));
            let to = if open { (at + 1).min(LEAF) } else { at.saturating_sub(1) };
            if (to, burning) != (at, was) || !self.parts.contains_key(&part) {
                self.parts.insert(part, (to, burning));
                self.setting.part(part, f64::from(to) / f64::from(LEAF), burning);
            }
        }
    }

    /// True while the dark of a passage lasts.
    pub(super) fn dark(&mut self) -> bool {
        if self.clock.is_some() && self.passing.is_some() {
            // how long the painter takes must not say how many turns the dark lasts
            self.whole();
        }
        let now = self.now();
        if self.passing.is_some_and(|p| self.setting.ready() >= 1.0 && (p.through.is_none() || now.saturating_sub(p.since) >= PASSAGE)) {
            self.passing = None;
        }
        self.passing.is_some()
    }

    /// Draws on at the pictures of this place and the next.
    pub(super) fn work(&mut self) {
        self.setting.work(NO_WAIT);
    }

    /// Waits for the painter: at least once, for after a change of the map the picture counts as whole while the old
    /// pieces still stand in it; and until the leaves over the player are open.
    fn whole(&mut self) {
        while self.setting.work(1000.0) < 1.0 || !self.setting.opened() {}
    }

    /// Draws until the picture of the present camera is whole.
    pub(super) fn finish(&mut self) {
        self.whole();
        // a picture asked for whole has everybody in their own pose, as they are now
        self.folk.whole();
        self.passing = None;
    }

    /// The picture of this frame with the people in it.
    pub(super) fn paint(&mut self, g: &Game) {
        let (w, h) = self.size;
        self.lit = Some(true);
        // a run by turns is the same every time: it waits for the poses that are built aside
        if self.clock.is_some() {
            self.folk.complete();
        }
        let across = |n: usize, points: i32| n as i32 / points / 2 + 3;
        let mut within = (across(w, TILE_POINTS), across(h, TILE_POINTS * 7 / 10));
        if g.turned.turn != 0.0 {
            // the corners of the picture may lie any way on the map
            let far = f64::from(within.0).hypot(f64::from(within.1)).ceil() as i32;
            within = (far, far);
        }
        // the player is in the picture of the set camera until the one through their eyes is drawn
        let own_eyes = self.met.is_some() && self.setting.through_eyes();
        self.folk.meet(self.met.map(|met| met.0));
        let people = super::span("folk.solids", || self.folk.solids(g, &self.setting, within, own_eyes));
        super::span("setting.draw", || {
            self.setting.draw_words(Some(people), g.anim as f64 / 60.0);
        });
    }

    /// Paints the dark instead.
    pub(super) fn night(&mut self) {
        self.lit = Some(false);
        self.night.resize(self.size.0 * self.size.1, 0);
        if let Some(passing) = self.passing {
            let lasted = self.now().saturating_sub(passing.since);
            self.doorway.paint(&mut self.night, self.size.0, &self.setting, passing.through, lasted);
        }
    }

    /// The picture as it was last painted.
    pub(super) fn picture(&self) -> super::compose::Picture<'_> {
        let rgb = if self.lit == Some(true) { self.setting.words() } else { &self.night };
        super::compose::Picture { rgb, wide: self.size.0 }
    }

    /// The top of a person's head, in metres, as they were last drawn.
    pub(super) fn crown(&self, who: PersonId) -> Option<[f64; 3]> {
        self.folk.crown(who)
    }
}

/// The outer door of a building: its number among the openings of the ground floor.
pub(crate) fn outer_door(b: &Building) -> Option<usize> {
    let (x, y) = b.door.middle();
    b.level(0)?.doorway_at(x, y)
}

/// The front door the player is near to, out of doors or behind it: its building and its number among the openings.
fn door_near(g: &Game) -> Option<(PlaceId, usize)> {
    let place = match (g.floor, ahead(g)?.floor) {
        (Floor::In { place, level: 0 }, setting::Floor::Out) | (Floor::Out, setting::Floor::In { place, .. }) => place,
        _ => return None,
    };
    Some((place, outer_door(g.sim.world().building(place)?)?))
}

/// The spot beyond the door or the stairs the player comes near to: its picture is drawn ahead.
fn ahead(g: &Game) -> Option<Spot> {
    let far = |(x, y): (i32, i32)| (x - g.x).abs().max((y - g.y).abs());
    let Floor::In { place, level } = g.floor else {
        let world = g.sim.world();
        let b = world.built.iter().filter(|b| far(world::built::units_of_tile(b.step)) <= AHEAD && g.public_open(b.place)).min_by_key(|b| far(world::built::units_of_tile(b.step)))?;
        let (x, y) = b.door.middle();
        return Some(spot_on(Floor::In { place: b.place, level: 0 }, x, y));
    };
    let b = g.building()?;
    let link = b.links_of(level).filter(|l| far(l.0.middle()) <= AHEAD).min_by_key(|l| far(l.0.middle()));
    if let Some((_, (to, c), _)) = link {
        let (x, y) = c.middle();
        return Some(spot_on(Floor::In { place, level: to }, x, y));
    }
    (level == 0 && far(b.door.middle()) <= AHEAD).then(|| crate::game::spot_of_tile(b.step))
}

#[cfg(test)]
mod tests;
