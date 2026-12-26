//! The game's world as a picture: the plan of the map and of its buildings (`world`) turned into worlds of solids
//! (`scenery`), looked at through cameras and drawn (`solid`). Decisions 466 and 467, `docs/gameplay.md` section 10.
//!
//! The game says what lies where, which parts stand open or burn, and where the watcher is; it gets a picture, and
//! answers about it: where a spot is on the screen and what a point of the screen shows. The people come in as a world
//! of solids built elsewhere.
//!
//! World coordinates, in metres: `x` east, `y` up, `z` south. A position of the map in units (1/256 of a tile) is
//! `[x * m, height of the floor, y * m]` with `m` the metres of a unit.
//!
//! What stands still is drawn on a thread of its own (`worker`), which lives as long as the `Setting`. The game's thread
//! only lays finished pictures and draws what moves over them.
//!
//! `plan` turns a building into a house, `inside` shows a level of it, `street` shows the map, `things` the loose
//! things, `frame` answers about a finished picture of a level. The same world and the same calls give the same picture.

mod door;
pub mod frame;
mod inside;
pub mod plan;
mod rest;
mod solids;
mod street;
mod things;
mod worker;
pub use door::Door;
pub use rest::Rest;
pub use street::Times;

use kernel::PlaceId;
use plan::Town;
use solid::{Styling, Weather, World as Solids};
use std::sync::Arc;
use std::time::{Duration, Instant};
use worker::{Work, Worker};
use world::Pos;

/// With at least so many milliseconds `Setting::work` waits for the picture (tools and tests); no frame has them.
const PATIENT: f64 = 16.0;
/// The watcher and four others.
const MARKS: usize = 5;
/// How people are drawn in a talk face to face (`Setting::meet`), where they are seen from near: the sun reaches round
/// them, their finer points are averaged, and the palette of the picture holds their skin in light and shade.
pub(crate) const MET: solid::Close = solid::Close { wrap: 0.45, blend: true, whole: true, fore: None, skins: true };
/// The same in a room, with a weak light from beside the eye: a face against a window is not all shade.
pub(crate) const MET_INSIDE: solid::Close = solid::Close { fore: Some(solid::Fore { strength: 0.35, keep: 0.85, side: 0.7, up: 0.5 }), ..MET };

/// Where something is: on the street, or on a level of a building.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Floor {
    /// Under the sky.
    Out,
    /// On a level of the building of a place.
    In { place: PlaceId, level: i8 },
}
/// A position in the map's units on a floor.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Spot {
    pub floor: Floor,
    pub x: i32,
    pub y: i32,
}

/// A loose thing of the game to show. Furniture comes from the plan's fixtures, not from here.
#[derive(Clone, PartialEq, Debug)]
pub struct Lying {
    pub id: u32,
    pub kind: world::things::Kind,
    pub count: u32,
    pub lies: Lies,
}
/// Where a loose thing lies.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lies {
    /// On a tile of the map.
    Tile(Pos),
    /// At a spot, indoors or out.
    Floor(Spot),
    /// On top of a fixture of a building.
    OnFixture { place: PlaceId, level: i8, fixture: usize },
    /// In or on another loose thing.
    OnThing(u32),
}

/// A part that moves or burns, by its number in the plan.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Part {
    /// The leaf of a doorway: an index into the openings of a level.
    Door { place: PlaceId, level: i8, opening: usize },
    /// A chest, a cupboard, a hatch or a fire: an index into the fixtures of a level.
    Fixture { place: PlaceId, level: i8, fixture: usize },
}

/// The light and the look of a moment.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Moment {
    /// 0 to 24.
    pub hour: f64,
    pub weather: Weather,
    pub season: Season,
    pub day: u32,
}
impl Moment {
    /// What the renderer takes of it.
    pub fn light(&self) -> solid::Moment {
        solid::Moment { hour: self.hour, weather: self.weather, haze: 1.0 }
    }
}
/// A season of the year.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
pub enum Season {
    Spring,
    #[default]
    Summer,
    Autumn,
    Winter,
}
impl Season {
    /// The name the solids know it by.
    pub fn name(self) -> &'static str {
        match self {
            Season::Spring => "spring",
            Season::Summer => "summer",
            Season::Autumn => "autumn",
            Season::Winter => "winter",
        }
    }
}

/// What a point of the picture shows.
#[derive(Clone, PartialEq, Debug)]
pub enum Pick {
    Person(u32),
    Thing(u32),
    /// A fixture of a level; `part` names what lives by itself on it (`fire`, `lid`), empty for the thing itself.
    Fixture { place: PlaceId, level: i8, fixture: usize, part: String },
    Door { place: PlaceId, level: i8, opening: usize },
    Tile(Pos),
    Floor(Spot),
}

/// What a step of the watcher changed.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Change {
    /// Another camera looks now.
    pub cut: bool,
    pub passage: Option<Passage>,
}
/// The watcher went through a door or over stairs: the game may show its scene while the next picture is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Passage {
    Door { place: PlaceId, into: bool },
    Stairs { place: PlaceId, up: bool },
}

/// A set camera of a room and the part of the room it belongs to.
#[derive(Clone, Debug)]
pub struct Set {
    /// The room, an index into the rooms of its level.
    pub room: usize,
    /// The part of the room, in cells of the plan.
    pub zone: world::built::Rect,
    pub camera: solid::Camera,
}

/// How many of these threads draw what stands still, and how many of them what moves meanwhile.
pub(crate) fn shared(threads: usize) -> [usize; 2] {
    let live = (threads / 2).max(1);
    [threads.saturating_sub(live).max(1), live]
}

/// One of the two ways the world is shown: a building from the inside, or the street. `Setting` asks the one the
/// watcher is in; both are told what lies where and which parts move.
pub(crate) trait Scene {
    /// Another size of the picture, and how many threads may draw it.
    fn size(&mut self, w: usize, h: usize, threads: usize);
    /// All loose things, wherever they lie.
    fn lay(&mut self, things: &[Lying]);
    /// How far a part stands open, 0 to 1, and whether it burns.
    fn part(&mut self, part: Part, open: f64, burning: bool);
    /// The watcher is here now; whether another camera looks.
    fn watch(&mut self, eye: Spot, moment: &Moment) -> bool;
    /// These people shall not be lost from sight, the watcher first.
    fn mark(&mut self, who: &[u32]);
    /// The watcher is in the other scene now.
    fn leave(&mut self);
    /// Makes the picture ready that `watch` with the same words would ask for.
    fn prepare(&mut self, eye: Spot, moment: &Moment);
    /// How much of the still picture of the present camera is drawn, 0 to 1.
    fn ready(&self) -> f64;
    /// Whether what `prepare` asked for, or what is under the leaves over who is marked, is not drawn yet.
    fn waits(&self) -> bool;
    /// Takes over what the painter's thread has finished. `hurry`: nobody watches, so nothing changes little by little.
    fn take(&mut self, hurry: bool);
    /// What should be drawn, when that has changed since the last time.
    fn wish(&mut self) -> Option<Work>;
    /// Draws the picture with the people, on so many threads; `words` gives it.
    fn draw(&mut self, folk: Option<Arc<Solids>>, clock: f64, threads: usize);
    /// The last picture, 0x00RRGGBB a point.
    fn words(&self) -> &[u32];
    /// The fourth byte of each point of the last picture: 0 where nothing is drawn yet.
    fn opacity(&self) -> u8 {
        255
    }
    /// Where a place of the world (metres) is on the last picture.
    fn see(&self, p: solid::V3) -> Option<[f64; 2]>;
    /// What a point of the last picture shows.
    fn pick(&self, x: f64, y: f64) -> Option<Pick>;
    /// The points of the last picture that show one of these, as runs `(y, x0, x1)`; `x1` is the last point.
    fn runs(&self, picks: &[Pick]) -> Vec<(u32, u32, u32)>;
    /// Where a place in metres is on the last picture, or would be if it went on past its edges.
    fn toward(&self, p: solid::V3) -> Option<[f64; 2]>;
    /// The place at a height, in metres, in the line of sight through a point of the last picture, and how far over that
    /// height is what is seen there: without end for the sky and for who moves.
    fn level_at(&self, at: [f64; 2], up: f64) -> Option<(solid::V3, f64)>;
    /// Whether what a point of the last picture shows stands nearer than an upright board at a place.
    fn before(&self, at: [f64; 2], board: solid::V3) -> bool;
    /// The box round the solids of the last picture that show this, in metres.
    fn extent(&self, pick: &Pick) -> Option<[solid::V3; 2]>;
    /// The set camera of the next `draw`; `None` where the camera follows the watcher.
    fn looking(&self) -> Option<Looking> {
        None
    }
    /// Whether the next `draw` shows what the watcher's own eyes see (`Setting::meet`).
    fn through_eyes(&self) -> bool {
        false
    }
}

/// The eyes of the watcher while they talk with somebody face to face (`Setting::meet`), in metres.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Eye {
    /// Where the eyes are.
    pub from: solid::V3,
    /// What is in the middle of the picture: the other, under the chin.
    pub at: solid::V3,
    /// How much is seen from top to bottom, in degrees.
    pub fov: f64,
    /// How far beside the middle of the picture the other stands.
    pub beside: f64,
}
impl Eye {
    pub(crate) fn camera(&self) -> solid::Camera {
        solid::Camera { at: self.at, eye: Some(self.from), fov: self.fov, shift: self.beside, ..solid::Camera::default() }
    }
}

/// The set camera in use.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Looking {
    /// Its number among the cameras of the level, and how many there are.
    pub nr: usize,
    pub of: usize,
    /// The room it stands in, an index into the rooms of its level.
    pub room: usize,
    /// Where its eye is, in metres.
    pub eye: solid::V3,
}

/// The game's world as a picture.
///
/// The order of the calls in a frame:
///
/// 1. `size`, when the size of the screen has changed (and `lay`, `part`, `mark`, `change` for what has changed);
/// 2. `watch`: where the watcher is now;
/// 3. `work`: takes what the painter's thread has finished and tells it what is wanted next;
/// 4. `ready`: whether the still picture of the present camera is whole (`work` gives the same number);
/// 5. `draw_words` (or `draw`, the same as bytes): the picture with the people;
/// 6. then the questions about that picture: `see`, `pick`, `runs`, `toward`, `floor_at`, `before`, `extent`.
///
/// The budget of `work` is how long it may wait, in milliseconds. Up to `PATIENT` (16 ms) it never waits, whatever the
/// number: the game gives 0, and the pieces that differ only by their light are laid one after another. Above `PATIENT`
/// it waits until the present picture and what `prepare` asked for are drawn, or the budget is spent, and lays every
/// piece at once; only tools and tests do that. Who has no frames of their own uses `wait_until_ready`.
pub struct Setting {
    town: Arc<Town>,
    inside: inside::Inside,
    street: street::Street,
    worker: Worker,
    /// The most threads at work at once.
    threads: usize,
    /// The style of the scenes of the doors.
    styling: Styling,
    /// Where the watcher is.
    eye: Option<Spot>,
    /// A wish was written down since the last picture: the painter's thread may not have said it is busy yet.
    posted: bool,
    /// The last picture as bytes, made only when `draw` asks for them.
    rgba: Vec<u8>,
    /// The rooms of the tools' calls (`cameras`, `level_world`, `named`): the game's own are not pushed out by them.
    tools: inside::Inside,
}
impl Setting {
    /// Copies what it needs of the world; the styling is the game's style file read by `solid::Styling::read`.
    pub fn new(world: &world::World, styling: Styling) -> Setting {
        let town = Arc::new(Town::of(world));
        let (inside, rooms) = inside::Inside::new(town.clone(), styling.clone());
        let (street, pieces) = street::Street::new(town.clone(), styling.clone());
        let tools = inside::Inside::new(town.clone(), styling.clone()).0;
        Setting { inside, street, tools, styling, worker: Worker::new(pieces, rooms), threads: 1, town, eye: None, posted: false, rgba: Vec::new() }
    }
    /// Draws what moves (the people, doors, flames) in another style. The street keeps what it has drawn; rooms are
    /// drawn anew. The still layers of `styling` must be those of the setting: for others make another setting.
    pub fn dress(&mut self, mut styling: Styling) {
        self.street.dress(&mut styling);
        self.inside.dress(&mut styling);
        self.styling = styling;
        self.post();
    }
    fn now(&self) -> &dyn Scene {
        match self.eye {
            Some(Spot { floor: Floor::In { .. }, .. }) => &self.inside,
            _ => &self.street,
        }
    }
    fn at(&mut self, floor: Floor) -> &mut dyn Scene {
        match floor {
            Floor::In { .. } => &mut self.inside,
            Floor::Out => &mut self.street,
        }
    }
    fn now_mut(&mut self) -> &mut dyn Scene {
        self.at(self.eye.map_or(Floor::Out, |e| e.floor))
    }

    /// Sets the size of the picture and how many threads may draw it, all together: half of them draw what moves on
    /// the game's thread, the others what stands still; all of them what moves when nothing else is to be drawn.
    pub fn size(&mut self, w: usize, h: usize, threads: usize) {
        self.threads = threads;
        self.inside.size(w, h, threads);
        self.street.size(w, h, threads);
    }
    /// The watcher looks at the street from another side, so many degrees from the north; at 90 it looks west. `going`:
    /// they are still turning, and a plainer picture that is soon there is wanted. The street is shown from the side
    /// before until the new picture is whole.
    pub fn face(&mut self, turn: f64, going: bool) {
        self.street.face(street::Facing { turn: turn.rem_euclid(360.0), going });
    }
    /// Says what lies in the world: all of it, each time.
    pub fn lay(&mut self, things: &[Lying]) {
        self.inside.lay(things);
        self.street.lay(things);
        self.tools.lay(things);
    }
    /// Says how far a part stands open (0 to 1) and whether it burns. Until it is said, doors and lids are shut and
    /// fires burn.
    pub fn part(&mut self, part: Part, open: f64, burning: bool) {
        self.inside.part(part, open, burning);
        self.street.part(part, open, burning);
        self.tools.part(part, open, burning);
    }
    /// The watcher (the player) is here now. Outside the camera follows them; inside it is the set camera of the zone
    /// of the room they stand in. Says what changed.
    pub fn watch(&mut self, eye: Spot, moment: &Moment) -> Change {
        let before = self.eye.replace(eye).map(|e| e.floor);
        let passage = match (before, eye.floor) {
            (Some(Floor::Out), Floor::In { place, .. }) => Some(Passage::Door { place, into: true }),
            (Some(Floor::In { place, .. }), Floor::Out) => Some(Passage::Door { place, into: false }),
            (Some(Floor::In { place, level }), Floor::In { place: there, level: to }) if place == there && level != to => Some(Passage::Stairs { place, up: to > level }),
            _ => None,
        };
        match eye.floor {
            Floor::Out => self.inside.leave(),
            Floor::In { .. } => self.street.leave(),
        }
        let turned = self.now_mut().watch(eye, moment);
        self.post();
        Change { cut: turned || before != Some(eye.floor), passage }
    }
    /// Tells the painter's thread what is wanted now. What was prepared comes first: a scene of a door plays meanwhile.
    fn post(&mut self) {
        let indoors = matches!(self.eye, Some(Spot { floor: Floor::In { .. }, .. }));
        let first = if self.inside.waits() { true } else { indoors && !self.street.waits() };
        let mut works = self.street.wish().into_iter().chain(self.inside.wish()).peekable();
        self.posted |= works.peek().is_some();
        self.worker.post(works, first);
    }
    /// How many threads draw what moves: all of them only while the painter's thread has nothing to do.
    fn draw_threads(&mut self) -> usize {
        let posted = std::mem::take(&mut self.posted);
        if !posted && self.worker.idle() {
            self.threads
        } else {
            shared(self.threads)[1]
        }
    }
    /// How long the steps of the last pictures of the street took.
    pub fn street_times(&self) -> Times {
        self.street.times()
    }
    /// How many pieces of the street in the last picture were not drawn yet; indoors 1 when it was not the present
    /// camera's. The game should not show such a picture.
    pub fn gaps(&self) -> usize {
        match self.eye {
            Some(Spot { floor: Floor::In { .. }, .. }) => usize::from(!self.inside.shows()),
            _ => self.street.gaps(),
        }
    }
    /// About how many bytes the pictures and their worlds take: those of the street and those of the insides.
    pub fn bytes(&self) -> [usize; 2] {
        [self.street.bytes(), self.inside.bytes()]
    }
    /// How much of the still picture of the present camera is drawn, 0 to 1. Until it is 1, `draw` shows the picture
    /// before it: the same place in the light before, or the camera before.
    pub fn ready(&self) -> f64 {
        self.now().ready()
    }
    /// Whether the leaves over who is marked can be opened: what is under them comes after the picture is whole.
    pub fn opened(&self) -> bool {
        !matches!(self.eye, Some(Spot { floor: Floor::Out, .. })) || !self.street.waits()
    }
    /// Takes over what the painter's thread has finished and tells it what is wanted next, in far less than a
    /// millisecond; call it every frame. Only with a budget longer than a frame it waits for the present picture and for
    /// what `prepare` asked for, up to that time. Gives `ready`.
    ///
    /// # Panics
    /// When the painter's thread has ended by a fault.
    pub fn work(&mut self, budget_ms: f64) -> f64 {
        let hurry = budget_ms > PATIENT;
        let until = Instant::now() + Duration::from_secs_f64(budget_ms.max(0.0) / 1000.0);
        loop {
            assert!(self.worker.lives(), "the painter's thread has ended");
            self.street.take(hurry);
            self.inside.take(hurry);
            self.post();
            let done = self.ready();
            let waits = done < 1.0 || self.inside.waits() || self.street.waits();
            if !hurry || !waits || Instant::now() >= until {
                return done;
            }
            std::thread::sleep(Duration::from_micros(500));
        }
    }
    /// Works as the game does, frame after frame with a short sleep between, until the still picture that a watcher at
    /// `eye` sees is whole, or `timeout_ms` are over. Gives `ready`: less than 1 when the time ran out.
    pub fn wait_until_ready(&mut self, eye: Spot, moment: &Moment, timeout_ms: u64) -> f64 {
        let until = Instant::now() + Duration::from_millis(timeout_ms);
        loop {
            self.watch(eye, moment);
            let done = self.work(0.0);
            if done >= 1.0 || Instant::now() >= until {
                return done;
            }
            std::thread::sleep(Duration::from_millis(4));
        }
    }
    /// Asks for the picture ahead that a watcher at `eye` will see: call it when a scene of a door or of stairs begins,
    /// or earlier. It comes before everything else.
    pub fn prepare(&mut self, eye: Spot, moment: &Moment) {
        self.at(eye.floor).prepare(eye, moment);
        self.post();
    }
    /// The picture: red, green, blue and opacity, `w * h * 4` bytes, with the people: `thing` of a part of their world
    /// is the person's number. `clock` in seconds, for flames and wind.
    pub fn draw(&mut self, folk: Option<Arc<Solids>>, clock: f64) -> &[u8] {
        self.draw_words(folk, clock);
        let scene: &dyn Scene = match self.eye {
            Some(Spot { floor: Floor::In { .. }, .. }) => &self.inside,
            _ => &self.street,
        };
        let (words, opacity) = (scene.words(), scene.opacity());
        self.rgba.resize(words.len() * 4, 0);
        for (to, word) in self.rgba.as_chunks_mut::<4>().0.iter_mut().zip(words) {
            let [_, r, g, b] = word.to_be_bytes();
            *to = [r, g, b, opacity];
        }
        &self.rgba
    }
    /// The same picture as words, 0x00RRGGBB a point, `w * h` of them: nothing is turned into another form on the way.
    pub fn draw_words(&mut self, folk: Option<Arc<Solids>>, clock: f64) -> &[u32] {
        let threads = self.draw_threads();
        self.now_mut().draw(folk, clock, threads);
        self.words()
    }
    /// The picture as it was last drawn, as `draw_words` gave it.
    pub fn words(&self) -> &[u32] {
        self.now().words()
    }
    /// Where a point of the world is on the last picture; `up_cm` above the floor (a head, a hand). `None` when it is
    /// not in view or on another floor.
    pub fn see(&self, at: Spot, up_cm: i32) -> Option<[f64; 2]> {
        if self.eye?.floor != at.floor {
            return None;
        }
        let [x, y, z] = self.metres(at);
        self.now().see([x, y + f64::from(up_cm) / 100.0, z])
    }
    /// What a point of the last picture shows.
    pub fn pick(&self, x: f64, y: f64) -> Option<Pick> {
        self.now().pick(x, y)
    }
    /// The points of the last picture that show this, as runs `(y, x0, x1)` with both ends in it, for an outline.
    pub fn runs(&self, pick: &Pick) -> Vec<(u32, u32, u32)> {
        self.runs_of(std::slice::from_ref(pick))
    }
    /// The same for several things at once.
    pub fn runs_of(&self, picks: &[Pick]) -> Vec<(u32, u32, u32)> {
        self.now().runs(picks)
    }
    /// The set cameras of a level of a building; the watcher's zone picks one.
    pub fn cameras(&mut self, place: PlaceId, level: i8) -> Vec<Set> {
        self.tools.cameras(place, level)
    }
    /// What stands still on a level as a world of solids, for tests and tools.
    pub fn level_world(&mut self, place: PlaceId, level: i8) -> Option<Solids> {
        self.tools.world(place, level)
    }
    /// What a thing of `level_world` is, by its number.
    pub fn named(&mut self, place: PlaceId, level: i8, thing: i32) -> Option<Pick> {
        self.tools.named(place, level, thing)
    }
    /// World coordinates in metres of a spot, for who builds the people.
    pub fn metres(&self, at: Spot) -> [f64; 3] {
        self.town.metres(at)
    }
    /// How finely the trees of a wood are made in the street: 0.3 unless the game says otherwise, 1 for the full make
    /// that a single tree always has (`scenery`'s setting `detail`).
    pub fn detail(&mut self, detail: f64) {
        self.street.detail(detail);
    }
    /// The watcher talks with somebody face to face: the picture is what these eyes see, with the room or the street
    /// behind the other, until `None` is said; the picture of the set camera, or the street from above, is shown until
    /// that one is drawn (`through_eyes`). The same eyes are to be said in every frame of a talk: other eyes are another
    /// picture. Say it before `watch`.
    pub fn meet(&mut self, eye: Option<Eye>) {
        self.inside.meet(eye);
        self.street.meet(eye);
    }
    /// Whether the next `draw` shows what the watcher's own eyes see: the picture of `meet` is there. Until then it is
    /// the set camera of the room, or the street from above, and the watcher is in the picture.
    pub fn through_eyes(&self) -> bool {
        self.now().through_eyes()
    }
    /// Who shall not be lost from sight, by their numbers among the people: first the watcher, then four others at the
    /// most. Where the still picture hides them their shape is drawn over it, and the leaves over the watcher's head
    /// open. Say it before `watch`: what is under the leaves is drawn only while somebody is marked.
    pub fn mark(&mut self, who: &[u32]) {
        let who = &who[..who.len().min(MARKS)];
        self.inside.mark(who);
        self.street.mark(who);
    }
    /// The map of the world has changed: a gate opened, a crop grew, a tree was felled. Only what stands near the tiles
    /// that differ is drawn anew, and what was there is shown until then. False when the houses differ too: then the
    /// game needs a new `Setting`.
    pub fn change(&mut self, world: &world::World) -> bool {
        let town = Town { board: self.town.board, ..Town::of(world) };
        let same = town.same_houses(&self.town);
        if same {
            self.turn(town);
        }
        same
    }
    /// Where the notice board of the town stands, if it has one. `change` keeps it.
    pub fn board(&mut self, at: Option<Pos>) {
        if at != self.town.board {
            self.turn(Town { board: at, ..(*self.town).clone() });
        }
    }
    /// The front door of a house, for the dark scene of a passage. `None` when the opening of the ground floor is not the
    /// front door.
    pub fn door_of(&self, place: PlaceId, opening: usize) -> Option<Door> {
        let house = plan::house_of(&self.town, place).filter(|h| h.door == opening)?;
        Some(Door::of(house, &mut self.styling.clone()))
    }
    fn turn(&mut self, town: Town) {
        let tiles = town.changed(&self.town);
        if !tiles.is_empty() {
            self.town = Arc::new(town);
            self.street.turn(self.town.clone(), &tiles);
        }
    }
}

/// For what the game lays over the picture.
impl Setting {
    /// Where a place is on the last picture as if it went on past its edges: what hangs on somebody out of it hangs at
    /// its edge. `None` when there is no picture or the place is on another floor.
    pub fn toward(&self, at: Spot, up_cm: i32) -> Option<[f64; 2]> {
        let [x, y, z] = self.metres(at);
        self.toward_place([x, y + f64::from(up_cm) / 100.0, z]).filter(|_| self.eye.is_some_and(|e| e.floor == at.floor))
    }
    /// The same for a place in metres.
    pub fn toward_place(&self, p: solid::V3) -> Option<[f64; 2]> {
        self.now().toward(p)
    }
    /// The place of the watcher's floor in the line of sight through a point of the last picture, and how far over that
    /// floor, in metres, is what is seen there: nothing where it is the floor itself, less than nothing down a
    /// shaft, without end for who moves.
    pub fn floor_at(&self, x: f64, y: f64) -> Option<(Spot, f64)> {
        let floor = self.eye?.floor;
        let up = self.metres(Spot { floor, x: 0, y: 0 })[1];
        let (place, over) = self.now().level_at([x, y], up)?;
        let (x, y) = self.town.units(place);
        Some((Spot { floor, x, y }, over))
    }
    /// Whether what a point of the last picture shows stands nearer than an upright board at a spot would.
    pub fn before(&self, x: f64, y: f64, board: Spot) -> bool {
        self.now().before([x, y], self.metres(board))
    }
    /// The box round the solids of the last picture that show this, in metres: its least and its greatest corner.
    pub fn extent(&self, pick: &Pick) -> Option<[solid::V3; 2]> {
        self.now().extent(pick)
    }
    /// The set camera the next `draw` looks through; `None` out of doors, where the camera follows the watcher.
    pub fn looking(&self) -> Option<Looking> {
        self.now().looking()
    }
    /// The spot of the watcher's floor under a place in metres.
    pub fn spot_under(&self, p: solid::V3) -> Option<Spot> {
        let (x, y) = self.town.units(p);
        Some(Spot { floor: self.eye?.floor, x, y })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_just_after_a_wish_does_not_take_all_threads() {
        let world = genesis::generate(&world::Params { seed: 1, size: 48, ..world::Params::default() });
        let style = solid::Val::parse(include_str!("../../app-game/src/world-style.json")).expect("the style file");
        let mut s = Setting::new(&world, Styling::read(&style).expect("a styling"));
        s.size(320, 200, 8);
        while !s.worker.idle() {
            std::thread::sleep(Duration::from_millis(1));
        }
        let moment = Moment { hour: 12.0, weather: Weather::Clear, season: Season::Summer, day: 1 };
        let at = world.places[0].entry;
        s.watch(Spot { floor: Floor::Out, x: at.x * 256 + 128, y: at.y * 256 + 128 }, &moment);
        assert_eq!(s.draw_threads(), shared(8)[1]);
    }
}
