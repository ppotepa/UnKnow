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

/// The style of the drawing, as the workshop of the pictures wrote it.
const STYLE: &str = include_str!("../world-style.json");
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
}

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
        let styling = solid::Val::parse(STYLE).ok().and_then(|v| solid::Styling::read(&v).ok()).unwrap_or_else(solid::looks::start);
        let world = g.sim.world();
        let mut setting = Setting::new(world, styling);
        setting.board(Some(g.board.at));
        Stage {
            setting,
            folk: Folk::default(),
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
        }
    }

    /// The stage of a session, made at its first frame. A change of the map (a tree felled, a gate swung) is told to
    /// its picture; only when the picture cannot take it (the houses differ) is the stage made anew.
    pub(super) fn of(g: &mut Game) -> Box<Stage> {
        let map = mark_of(&g.sim.world().map);
        let Some(mut stage) = g.stage.take() else { return Box::new(Stage::new(g)) };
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
        self.parts(g);
        self.marked = marked(g);
        self.setting.mark(&self.marked);
        let moment = moment(g);
        let change = self.setting.watch(g.spot(), &moment);
        if change.passage.is_some() {
            self.passing = Some(Passing { since: self.now(), through: change.passage });
        }
        if let Some(eye) = ahead(g) {
            self.setting.prepare(eye, &moment);
        }
        self.doorway.near(&self.setting, door_near(g));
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
        let people = super::span("folk.solids", || self.folk.solids(g, &self.setting, (across(w, TILE_POINTS), across(h, TILE_POINTS * 7 / 10))));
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
mod tests {
    use super::*;
    use world::terrain::Edit;

    fn town() -> Game {
        let mut g = noon();
        g.sim.advance(6 * 3600);
        g
    }

    /// The same at noon, when many are out of doors.
    fn noon() -> Game {
        let mut g = crate::session(&crate::parse_options(&["--seed".to_string(), "1".to_string()]), false);
        g.screen = crate::screen::Screen::from_table_at(crate::screen::TABLE, 960, 540).unwrap();
        g
    }

    /// Draws frames, as the loop does, until the picture of the world has stayed the same for a second.
    fn rest(g: &mut Game) -> Vec<u32> {
        crate::view::settle(g);
        let mut frame = platform::Frame::new(960, 540);
        let from = Instant::now();
        let (mut last, mut since) = (Vec::new(), Instant::now());
        while since.elapsed() < Duration::from_secs(1) && from.elapsed() < Duration::from_secs(60) {
            std::thread::sleep(Duration::from_millis(5));
            crate::view::frame(&mut frame, g);
            let now = g.stage.as_ref().unwrap().picture().rgb;
            if now != last {
                (last, since) = (now.to_vec(), Instant::now());
            }
        }
        last
    }

    /// The mature tree nearest to the player with a place to stand beside it, and that place; the player is put there.
    fn by_a_tree(g: &mut Game) -> world::Pos {
        let here = g.player_tile();
        let terrain = g.life.living().expect("a living town").terrain.clone();
        let size = terrain.map().size();
        let mut tiles: Vec<world::Pos> = (0..size * size).map(|i| world::Pos::new(i % size, i / size)).collect();
        tiles.sort_by_key(|p| (p.x - here.x).abs() + (p.y - here.y).abs());
        let beside = |p: world::Pos| [(0, 1), (-1, 0), (1, 0), (0, -1)].map(|(x, y)| world::Pos::new(p.x + x, p.y + y));
        let (tree, place) = tiles
            .into_iter()
            .filter(|&p| terrain.clone().apply(Edit::Fell(p), 0).is_ok())
            .find_map(|p| beside(p).into_iter().find(|&q| g.standable(q)).map(|q| (p, q)))
            .expect("a tree to fell");
        g.stand_on(place);
        tree
    }

    /// Fells a tree and tells the simulation.
    fn fell(g: &mut Game, tree: world::Pos) {
        let mut terrain = g.life.living().expect("a living town").terrain.clone();
        terrain.apply(Edit::Fell(tree), 0).expect("a mature tree");
        g.sim.set_terrain(&terrain);
    }

    #[test]
    fn a_felled_tree_keeps_the_stage_and_shows_as_a_new_stage_would() {
        let mut g = town();
        let tree = by_a_tree(&mut g);
        let before = rest(&mut g);
        let stage: *const Stage = &**g.stage.as_ref().unwrap();
        let map = mark_of(&g.sim.world().map);
        fell(&mut g, tree);
        assert_ne!(map, mark_of(&g.sim.world().map));
        let mut frame = platform::Frame::new(960, 540);
        crate::view::frame(&mut frame, &mut g);
        assert!(!crate::view::waiting(&g), "a felled tree brings no dark");
        assert!(std::ptr::eq(stage, &**g.stage.as_ref().unwrap()), "the stage is the same one");
        let kept = rest(&mut g);
        assert!(before != kept, "the felling is seen");
        g.stage = None;
        let fresh = rest(&mut g);
        // what lies under the leaves opened over the player is drawn in a window of its own: at the edge of a leaf a point
        // or two may fall to the other side, there and nowhere else
        let wide = g.stage.as_ref().unwrap().picture().wide;
        let by_player = |i: usize| (i % wide).abs_diff(wide / 2).max((i / wide).abs_diff(kept.len() / wide / 2)) < 64;
        let differ: Vec<usize> = (0..kept.len()).filter(|&i| kept[i] != fresh[i]).collect();
        assert!(differ.len() <= 4 && differ.iter().all(|&i| by_player(i)), "points differ from a new stage, in rows of {wide}: {differ:?}");
    }

    #[test]
    fn a_change_of_size_brings_no_dark() {
        let mut g = town();
        let mut frame = platform::Frame::new(960, 540);
        crate::view::frame(&mut frame, &mut g);
        assert!(crate::view::waiting(&g), "the first picture is made in the dark");
        crate::view::settle(&mut g);
        g.zoom_by(1);
        crate::view::frame(&mut frame, &mut g);
        assert!(!crate::view::waiting(&g), "a zoom step keeps the picture and the world going");
    }

    /// The first tile the player can stand on that `wanted` takes.
    fn place(g: &Game, wanted: impl Fn(world::Pos) -> bool) -> world::Pos {
        let n = g.sim.world().map.size();
        (1..n - 1).flat_map(|y| (1..n - 1).map(move |x| world::Pos::new(x, y))).find(|&p| g.standable(p) && wanted(p)).expect("such a place")
    }

    /// How many points of the picture the marks change where the player stands.
    fn changed_by_marks(g: &mut Game) -> usize {
        let with = rest(g);
        let mut stage = g.stage.take().unwrap();
        assert_eq!(stage.marked[0], g.player.0);
        stage.setting.mark(&[]);
        stage.paint(g);
        let differ = with.iter().zip(stage.picture().rgb).filter(|(a, b)| a != b).count();
        g.stage = Some(stage);
        differ
    }

    #[test]
    fn the_player_shows_behind_a_house_and_in_the_open_as_they_are() {
        let mut g = town();
        // the tile north of a house, at the middle of its wall
        let walls: Vec<world::Pos> = g.sim.world().built.iter().map(|b| g.sim.world().place(b.place)).map(|p| world::Pos::new(p.corner.x + p.width / 2, p.corner.y - 1)).collect();
        let behind = place(&g, |p| walls.contains(&p));
        g.stand_on(behind);
        let differ = changed_by_marks(&mut g);
        assert!(differ > 200, "{differ} points of the shape behind a house");
        assert!(crate::view::project::hidden(&g, g.player) && crate::view::project::shows(&g, g.player));
        // wide open ground; no tuft at the feet, whose leaves open too
        let tuft = |g: &Game, p: world::Pos| g.sim.world().map.get(p) == world::Tile::Tuft;
        let free = |x: i32, y: i32, p: world::Pos| g.standable(p) && !(x.abs() <= 1 && y.abs() <= 2 && tuft(&g, p));
        let open = place(&g, |p| (-2..=4).all(|y| (-2..=2).all(|x| free(x, y, world::Pos::new(p.x + x, p.y + y)))));
        g.stand_on(open);
        assert_eq!(changed_by_marks(&mut g), 0, "nothing hides the player at {open:?}");
    }

    #[test]
    fn a_picture_asked_for_whole_has_the_leaves_over_the_player_open() {
        let mut g = town();
        let tree = |g: &Game, x: i32, y: i32| g.sim.world().map.get(world::Pos::new(x, y)) == world::Tile::Tree;
        let under = place(&g, |p| tree(&g, p.x, p.y + 1));
        g.stand_on(under);
        crate::view::settle(&mut g);
        let whole = g.stage.as_ref().unwrap().picture().rgb.to_vec();
        let later = rest(&mut g);
        assert_eq!(whole.iter().zip(&later).filter(|(a, b)| a != b).count(), 0, "points came later at {under:?}");
        let differ = changed_by_marks(&mut g);
        assert!(differ > 400, "{differ} points of the opened leaves at {under:?}");
    }

    #[test]
    fn the_player_then_who_they_talk_with_then_the_nearest_who_speak_are_marked() {
        use crate::bubbles::{Mark, SpeechBubble};
        let mut g = noon();
        g.hearing.speech.bubbles.clear();
        g.hearing.talks.clear();
        assert_eq!(marked(&g), [g.player.0]);
        let mut out: Vec<PersonId> = (0..g.player.0).map(PersonId).filter(|&p| g.with_player(p)).collect();
        assert!(out.len() >= 7, "{} people in the street", out.len());
        let last = out.pop().unwrap();
        let bubble = |g: &Game, who: PersonId, until: u64| SpeechBubble { id: town::organic::SpeechId(1000 + u64::from(who.0)), who, mark: Mark::Talking, whisper: false, until: g.age + until };
        // each of them twice, and one whose words are gone
        for &who in out.iter().chain(&out) {
            let b = bubble(&g, who, 100);
            g.hearing.speech.bubbles.push(b);
        }
        let gone = bubble(&g, last, 0);
        g.hearing.speech.bubbles.push(gone);
        let near = |g: &Game, p: PersonId| (i64::from(g.feet(p).0 - g.x).pow(2) + i64::from(g.feet(p).1 - g.y).pow(2), p.0);
        out.sort_by_key(|&p| near(&g, p));
        let first = |g: &Game, own: &[PersonId]| -> Vec<u32> { std::iter::once(g.player).chain(own.iter().copied()).take(MARKED).map(|p| p.0).collect() };
        assert_eq!(marked(&g), first(&g, &out));
        g.hearing.speech.bubbles.reverse();
        assert_eq!(marked(&g), first(&g, &out), "the order they spoke in does not matter");
        g.begin_menu_talk(out[5]);
        assert_eq!(marked(&g)[..2], [g.player.0, out[5].0], "the one of the talk comes before those who are nearer");
        assert_eq!(marked(&g).len(), MARKED);
    }
}
