//! Everything that changes: where people are, what they feel, what time it is.
#![forbid(unsafe_code)]

mod setup;

mod walk;
use walk::{slot_index_at, look_toward};
mod floors;
mod spots;
mod way;
use way::Walker;

mod events;

mod contact;

mod mood;
use mood::{lerp_t, part_of, add_capped, pct, mean2};

mod errand;
mod hold;
mod path;
mod step;
mod digest;
pub mod doors;
pub mod weather;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use kernel::{chance, decay_toward, draw_below, stream, GameTime, GroupId, Hash64, PersonId, PlaceId, Unit};
use world::{Activity, Pos, Tension, World};

use path::{center, hash_floor, hash_pos, tile_of, Pathfinder};

pub use errand::{Errand, Goal};
pub use floors::{Floors, Node};
pub use hold::Call;

/// The day on which the calendar starts, so that deeds can be dated before it.
pub const START_DAY: u64 = 60;

/// Days in a year.
pub const YEAR: u64 = GameTime::DAYS_PER_SEASON * GameTime::SEASONS;

/// The day a town starts on that lives `lived` days before the player comes (at most a year), so that the player still
/// comes on the day of the year and of the week of [`START_DAY`].
pub const fn day_before(lived: u32) -> u64 {
    if lived == 0 { START_DAY } else { START_DAY + YEAR - lived as u64 }
}
/// Seconds between contact passes.
const CONTACT_EVERY: u64 = 5 * GameTime::MINUTE;
/// Seconds between mood updates.
const MOOD_EVERY: u64 = 10 * GameTime::MINUTE;
/// Seconds from midnight to the farm production and trouble count.
const FARM_COUNT_AT: u64 = 7 * GameTime::HOUR;
/// Largest shift of a slot start, in seconds, either way.
const SLOT_JITTER: i64 = 15 * 60;
/// Radius of a shock, in tiles.
const SHOCK_RADIUS: i32 = 12;
/// How long an incident is remembered, in seconds.
const MEMORY: u64 = 3 * GameTime::DAY;
/// Share of the way the mood moves toward the people's mean at each mood pass, in 1/1000.
const PULL: u32 = 1;
/// Share of an incident's strength that goes straight into the mood, in percent.
const SHARE: u8 = 10;
/// Points the evening gathering takes off the mood on a quiet day.
const MOOD_RELIEF: u8 = 2;
/// Highest value the mood reaches.
const MOOD_CAP: u16 = 55705; // 85%

/// Stores the town starts with, at least.
const STORES_START: u16 = 120;
/// Stores regrow by themselves up to this level.
const STORES_NORMAL: u16 = 160;
/// Most the stores can hold.
pub const STORES_MAX: u16 = 200;
/// Below this the town goes hungry and strain rises.
pub const STORES_LOW: u16 = 60;
/// From this up the town is at ease and strain falls.
pub const STORES_FULL: u16 = 150;
/// Days strain keeps falling after a trouble ends.
const RECOVERY_DAYS: u8 = 14;
/// A trouble never pushes a part of the strain above this.
const TROUBLE_CAP: u16 = 29490; // 45%

/// What kind of trouble the town has.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum TroubleKind {
    /// A boar ruins the fields.
    Boar,
}

/// A lasting trouble that is part of the town's state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Trouble {
    pub kind: TroubleKind,
    /// Where the beast lairs.
    pub lair: Pos,
    /// The calendar day on which it began.
    pub since: u64,
    /// How bad it is, 1 to 3.
    pub severity: u8,
}

/// The way a person faces.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Facing {
    Down,
    Up,
    Left,
    Right,
}

/// Which floor somebody is on: the ground out of doors, or a level of a building. A building's floor is its place's
/// rectangle on the map, on every level, so a position means the same on each of them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Floor {
    /// Out of doors, on the map.
    Out,
    /// On a level of the building of a place: 0 is the ground floor, -1 a cellar.
    In { place: PlaceId, level: i8 },
}

impl Floor {
    /// The building the floor is in.
    pub const fn place(self) -> Option<PlaceId> {
        match self {
            Floor::Out => None,
            Floor::In { place, .. } => Some(place),
        }
    }
    /// The level; 0 out of doors.
    pub const fn level(self) -> i8 {
        match self {
            Floor::Out => 0,
            Floor::In { level, .. } => level,
        }
    }
}

/// A person's changing state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Body {
    /// Position in 1/256 of a tile. The middle of tile (3, 5) is (3*256+128, 5*256+128). Who uses a station is
    /// where the station says: on the bed, on the seat.
    pub x: i32,
    pub y: i32,
    /// The way the person faces.
    pub facing: Facing,
    /// The floor the person is on.
    pub floor: Floor,
    /// True while walking.
    pub moving: bool,
    /// What the person is doing now.
    pub activity: Activity,
}

impl Body {
    /// The building the person is inside.
    pub const fn inside(&self) -> Option<PlaceId> {
        self.floor.place()
    }
}

/// Something notable that just happened, for the game to show.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Happening {
    /// Two people who are near each other exchanged a word. `heated` when it was a quarrel.
    Talk { a: PersonId, b: PersonId, heated: bool },
    /// A person reacted to a shock.
    Startle { who: PersonId },
    /// A spontaneous incident struck at a tile.
    Incident { kind: ShockKind, at: Pos },
    /// One person told another about an incident.
    News { from: PersonId, to: PersonId, incident: u64 },
    /// A lasting trouble began (`rising`) or ended.
    Strain { rising: bool },
    /// News from outside moved the mood of the world, up (`rising`) or down.
    Tidings { rising: bool },
    /// A shock hit at a tile, whether spontaneous or made by a call to `shock`.
    Shock { kind: ShockKind, at: Pos, strength: Unit, incident: u64 },
    /// A person was hit by the shock that just came before, by `gain` of tension.
    Hit { who: PersonId, kind: ShockKind, gain: Unit },
    /// The evening gathering at a place eased `count` people; `mood` when it eased the town's mood too.
    Relief { place: PlaceId, count: u8, mood: bool },
    /// One person eased by the evening gathering at a place.
    Eased { who: PersonId, place: PlaceId },
    /// The town's trouble began (reported once, when the simulation starts).
    TroubleBegan { kind: TroubleKind, lair: Pos, severity: u8 },
    /// The town's trouble ended.
    TroubleEnded { kind: TroubleKind },
    /// The stores moved from `before` to `after`, for `why`.
    Stores { before: u16, after: u16, why: StoresWhy },
    /// The calendar turned to `day` (at midnight).
    DayTurned { day: u64 },
    /// A person left a place to walk elsewhere.
    Departed { who: PersonId, place: PlaceId },
    /// A person arrived at a place (the end of a walk, not a single step).
    Arrived { who: PersonId, place: PlaceId },
    /// A beast of the wild (by its code) went for a person near the wild at a
    /// tile. `hurt` is the health it cost them; 0 when they got away unhurt.
    Attacked { who: PersonId, beast: u8, at: Pos, hurt: u8 },
    /// A person stayed home instead of going to a place they avoid.
    Shunned { who: PersonId, place: PlaceId },
}

/// Why the stores moved.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StoresWhy {
    /// The boar ruined the fields.
    Trouble,
    /// The stores regrew by themselves.
    Regrowth,
    /// Someone added to them (a gift, a hunt).
    Gift,
    /// Fields went unworked because their hands kept away from them.
    Unworked,
}

/// A happening with the game time at which it occurred.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Timed {
    pub at: GameTime,
    pub what: Happening,
}

/// What binds a group together.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GroupKind {
    Household,
    Crew,
}

/// A set of people with a shared mind.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Group {
    pub id: GroupId,
    pub kind: GroupKind,
    pub place: PlaceId,
    pub members: Vec<PersonId>,
}

/// What kind of shock hit.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ShockKind {
    Fright,
    Insult,
    Theft,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Event {
    Slot { who: u32, day: u64, idx: u32 },
    Contact,
    Mood,
    Incident { n: u64 },
    Relief { day: u64 },
    Strain { n: u64 },
    Tidings { n: u64 },
    WorldDay { day: u64 },
    Trouble { day: u64 },
    Prowl { n: u64 },
}

/// An incident that people may still talk about.
#[derive(Clone, Copy, Debug)]
struct Rec {
    id: u64,
    kind: ShockKind,
    strength: Unit,
    time: u64,
}

/// The running simulation of one world.
#[derive(Clone, Debug)]
pub struct Sim {
    world: World,
    world_hash: u64,
    /// Scratch space derived from the immutable world map.
    pathfinder: Pathfinder,
    /// The terrain the cached routes and held paths were planned under.
    terrain: world::terrain::Terrain,
    now: GameTime,
    /// Day 1 of the player's count.
    first_day: u64,
    bodies: Vec<Body>,
    walkers: Vec<Option<Walker>>,
    /// The spot in a building each person has, or walks to; none out of doors.
    spots: Vec<Option<spots::Spot>>,
    /// The floors of `world.built`, in the same order.
    floors: Vec<floors::Floors>,
    /// Everybody's own bed at home: the level and the index of the station. It follows from the world.
    beds: Vec<Option<(i8, usize)>>,
    tension: Vec<Tension>,
    stamp: Vec<u64>,
    mood: Tension,
    queue: BTreeMap<(u64, u64), Event>,
    seq: u64,
    last_talk: BTreeMap<(u32, u32), u64>,
    last_quarrel: Vec<u64>,
    /// Where the player stands: the position in units, and the floor.
    player: Option<(i32, i32, Floor)>,
    out: Vec<Timed>,
    at_place: Vec<Option<PlaceId>>,
    mean_rest: Tension,
    recs: Vec<Rec>,
    known: Vec<Vec<(u64, u64)>>,
    next_id: u64,
    last_incident_day: Option<u64>,
    incidents_on: bool,
    hurry: Vec<bool>,
    strain: Tension,
    strain_on: bool,
    groups: Vec<Group>,
    group_moods: Vec<Tension>,
    member_of: Vec<Vec<usize>>,
    world_mood: Tension,
    tidings_on: bool,
    contact_on: bool,
    trouble: Option<Trouble>,
    stores: u16,
    recovering: u8,
    /// Each person's errand, set by whoever drives their intents.
    errands: Vec<Option<Errand>>,
    /// Each person's avoided places, with the day they avoid them until.
    avoided: Vec<Vec<(PlaceId, u64)>>,
    /// Completed substitute work, keyed by production day, worker and farm.
    farm_coverage: BTreeSet<(u64, PersonId, PlaceId)>,
    /// The day of the last attack by a beast, so that there is one a day at most.
    last_attack: Option<u64>,
    /// People held in place for a talk with the player (`hold.rs`).
    holds: Vec<hold::Hold>,
    /// How worn each tile of the map is, index `y * size + x`: walkers add to it and days ease it (`walk.rs`).
    wear: Vec<u8>,
    /// The doors that are shut and the hatches that stand open (`doors.rs`).
    pub doors: doors::Doors,
    /// How often a door was asked whether it lets somebody in.
    #[cfg(test)]
    asked_doors: std::cell::Cell<u32>,
}

impl Sim {
    /// The world being simulated.
    pub fn world(&self) -> &World {
        &self.world
    }

    /// The current game time.
    pub fn now(&self) -> GameTime {
        self.now
    }

    /// The day the player counts as the first: the day the simulation started on, or the one `count_from_today` made it.
    pub fn first_day(&self) -> u64 {
        self.first_day
    }

    /// From now on today is day 1 of the player's count.
    pub fn count_from_today(&mut self) {
        self.first_day = self.now.day();
    }

    /// The number a day of the calendar has in the player's count; a day before the first has none.
    pub fn day_number(&self, day: u64) -> Option<u64> {
        day.checked_sub(self.first_day).map(|n| n + 1)
    }

    /// How worn the ground at a tile is, from 0: footfall wears it, a day eases it. Zero outside the map.
    pub fn wear(&self, p: Pos) -> u8 {
        if self.world.map.contains(p) {
            self.wear[(p.y * self.world.map.size() + p.x) as usize]
        } else {
            0
        }
    }

    /// The weather of today: a function of the seed, the day and the season (`weather::weather_of`).
    pub fn weather(&self) -> weather::Weather {
        weather::weather_of(self.world.params.seed, self.now.day(), self.now.season())
    }

    /// The bodies of all people, indexed by `PersonId`.
    pub fn bodies(&self) -> &[Body] {
        &self.bodies
    }

    /// Whether this person hurries on their way. Who is no body of the town (the player) does not.
    pub fn hurries(&self, who: PersonId) -> bool {
        self.hurry.get(who.index()).copied().unwrap_or(false)
    }

    /// A person's tension right now.
    pub fn tension(&self, who: PersonId) -> Tension {
        self.evaluate(who.index(), self.now.0)
    }

    /// The groups, in a fixed order: households first, then crews.
    pub fn groups(&self) -> &[Group] {
        &self.groups
    }

    /// The mood of a group's shared mind.
    pub fn group_mood(&self, id: GroupId) -> Tension {
        self.group_moods[id.index()]
    }

    /// The groups a person belongs to.
    pub fn groups_of(&self, who: PersonId) -> Vec<GroupId> {
        self.member_of[who.index()].iter().map(|&g| self.groups[g].id).collect()
    }

    /// The mood of the world beyond this locality.
    pub fn world_mood(&self) -> Tension {
        self.world_mood
    }

    /// Sets the world mood, each part kept between 0 and 1.
    pub fn set_world_mood(&mut self, mood: Tension) {
        self.world_mood = mood;
    }

    /// Switches the contact pass (people meeting each other) on or off.
    pub fn set_contact(&mut self, on: bool) {
        self.contact_on = on;
    }

    /// Sets a person's tension, as of now.
    /// Gives a person a trade word (E-14: `--newcomer` makes one a newcomer before the first day).
    pub fn set_trade(&mut self, who: PersonId, trade: &str) {
        if let Some(p) = self.world.people.get_mut(who.index()) { p.trade = trade.to_string(); }
    }

    pub fn set_tension(&mut self, who: PersonId, t: Tension) {
        self.tension[who.index()] = t;
        self.stamp[who.index()] = self.now.0;
    }

    /// What the town holds in store, 0 to [`STORES_MAX`].
    pub fn stores(&self) -> u16 {
        self.stores
    }

    /// Adds to the stores, up to [`STORES_MAX`].
    pub fn add_stores(&mut self, n: u16) {
        let before = self.stores;
        self.stores = self.stores.saturating_add(n).min(STORES_MAX);
        self.moved_stores(before, StoresWhy::Gift);
    }

    fn emit(&mut self, what: Happening) {
        self.out.push(Timed { at: self.now, what });
    }

    fn moved_stores(&mut self, before: u16, why: StoresWhy) {
        if self.stores != before {
            self.emit(Happening::Stores { before, after: self.stores, why });
        }
    }

    /// Tells the simulation where the player stands: a position in 1/256 of a tile and the floor. The game moves the
    /// player itself. A stranger nearby raises suspicion a little.
    pub fn set_player(&mut self, x: i32, y: i32, floor: Floor) {
        self.player = Some((x, y, floor));
    }

    /// Where the player stands, as `set_player` told it.
    pub fn player(&self) -> Option<(i32, i32, Floor)> {
        self.player
    }

    /// Removes the player's presence from simulation contacts.
    pub fn clear_player(&mut self) {
        self.player = None;
    }

    /// Moves the happenings collected since the last call into `out`.
    pub fn drain(&mut self, out: &mut Vec<Happening>) {
        out.extend(self.out.drain(..).map(|t| t.what));
    }

    /// Like `drain`, with the game time of each happening. Both take from the same store.
    pub fn drain_timed(&mut self, out: &mut Vec<Timed>) {
        out.append(&mut self.out);
    }

    // ----- events -----

    // ----- walking -----

    // ----- tension -----
}

