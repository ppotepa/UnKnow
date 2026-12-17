//! Everything that changes: where people are, what they feel, what time it is.
#![forbid(unsafe_code)]

mod errand;
mod hold;
mod path;
mod digest;
pub mod weather;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use kernel::{chance, decay_toward, draw_below, stream, GameTime, GroupId, Hash64, PersonId, PlaceId, Unit};
use world::{Activity, Pos, Tension, World};

use path::{center, hash_pos, spot, tile_of, Pathfinder};

pub use errand::{Errand, Goal};
pub use hold::Call;

/// The day on which the calendar starts, so that deeds can be dated before it.
pub const START_DAY: u64 = 60;
/// Game seconds a person needs to cross one tile.
const STEP_SECONDS: u32 = 20;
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
/// Seconds a hurrying person needs per tile.
const HURRY_SECONDS: u32 = 13;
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

/// A person's changing state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Body {
    /// Position in 1/256 of a tile. The middle of tile (3, 5) is (3*256+128, 5*256+128).
    pub x: i32,
    pub y: i32,
    /// The way the person faces.
    pub facing: Facing,
    /// Set while the person is inside a building and should not be drawn.
    pub inside: Option<PlaceId>,
    /// True while walking.
    pub moving: bool,
    /// What the person is doing now.
    pub activity: Activity,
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

#[derive(Clone, Debug)]
struct Walker {
    from: Pos,
    path: VecDeque<Pos>,
    progress: u32,
    place: PlaceId,
    face: Option<Pos>,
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
    bodies: Vec<Body>,
    walkers: Vec<Option<Walker>>,
    tension: Vec<Tension>,
    stamp: Vec<u64>,
    mood: Tension,
    queue: BTreeMap<(u64, u64), Event>,
    seq: u64,
    last_talk: BTreeMap<(u32, u32), u64>,
    last_quarrel: Vec<u64>,
    player: Option<Pos>,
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
}

fn lerp_t(a: Tension, b: Tension, t: Unit) -> Tension {
    Tension {
        anxiety: a.anxiety.lerp(b.anxiety, t),
        irritability: a.irritability.lerp(b.irritability, t),
        suspicion: a.suspicion.lerp(b.suspicion, t),
    }
}

fn part_of(t: &mut Tension, part: u32) -> &mut Unit {
    match part {
        0 => &mut t.anxiety,
        1 => &mut t.irritability,
        _ => &mut t.suspicion,
    }
}

fn add_capped(a: Tension, b: Tension) -> Tension {
    let f = |x: Unit, y: Unit| Unit(x.0.saturating_add(y.0).min(MOOD_CAP));
    Tension { anxiety: f(a.anxiety, b.anxiety), irritability: f(a.irritability, b.irritability), suspicion: f(a.suspicion, b.suspicion) }
}

fn pct(p: u8) -> Unit {
    Unit::from_percent(p)
}

fn mean2(a: Unit, b: Unit) -> Unit {
    Unit(((a.0 as u32 + b.0 as u32) / 2) as u16)
}

fn dist2(ax: i32, ay: i32, bx: i32, by: i32) -> i64 {
    let dx = (ax - bx) as i64;
    let dy = (ay - by) as i64;
    dx * dx + dy * dy
}

fn slot_index_at(routine: &[world::Slot], minute: u16) -> usize {
    let mut cur = routine.len() - 1;
    for (i, s) in routine.iter().enumerate() {
        if s.minute <= minute {
            cur = i;
        }
    }
    cur
}

impl Sim {
    /// Starts at 06:00 on day [`START_DAY`] with everybody where their routine puts them.
    pub fn new(world: World) -> Sim {
        let start = START_DAY * GameTime::DAY + 6 * GameTime::HOUR;
        let n = world.people.len();
        let mut bodies = Vec::with_capacity(n);
        let mut at_place = Vec::with_capacity(n);
        for person in &world.people {
            let idx = slot_index_at(&person.routine, 360);
            let slot = person.routine[idx];
            let place = world.place(slot.place);
            let (at, inside) = if place.indoor {
                (place.entry, Some(place.id))
            } else {
                (spot(&world, place, person.id.0, idx as u64), None)
            };
            let (x, y) = center(at);
            at_place.push(Some(place.id));
            bodies.push(Body { x, y, facing: Facing::Down, inside, moving: false, activity: slot.activity });
        }
        let mut mean_rest = Tension::ZERO;
        let seed = world.params.seed;
        if n > 0 {
            let sum = |f: fn(&Tension) -> Unit| {
                (world.people.iter().map(|p| f(&p.rest).0 as u64).sum::<u64>() / n as u64) as u16
            };
            mean_rest = Tension {
                anxiety: Unit(sum(|t| t.anxiety)),
                irritability: Unit(sum(|t| t.irritability)),
                suspicion: Unit(sum(|t| t.suspicion)),
            };
        }
        // Lasting strain: calm, uneasy or troubled.
        let pts = |p: u32| Unit((p * 655) as u16);
        let mut strain = Tension::ZERO;
        match draw_below(seed, stream::AFFECT, 9000, 0, 0, 3) {
            0 => {
                for part in 0..3 {
                    *part_of(&mut strain, part) = pts(draw_below(seed, stream::AFFECT, 9000, 6 + part as u64, 0, 6));
                }
            }
            1 => {
                for part in 0..3 {
                    *part_of(&mut strain, part) = pts(draw_below(seed, stream::AFFECT, 9000, 6 + part as u64, 0, 6));
                }
                let part = draw_below(seed, stream::AFFECT, 9000, 1, 0, 3);
                *part_of(&mut strain, part) = pts(10 + draw_below(seed, stream::AFFECT, 9000, 2, 0, 11));
            }
            _ => {
                for part in 0..3 {
                    *part_of(&mut strain, part) = pts(draw_below(seed, stream::AFFECT, 9000, 6 + part as u64, 0, 6));
                }
                let part = draw_below(seed, stream::AFFECT, 9000, 1, 0, 3);
                *part_of(&mut strain, part) = pts(20 + draw_below(seed, stream::AFFECT, 9000, 2, 0, 16));
                if draw_below(seed, stream::AFFECT, 9000, 3, 0, 2) == 1 {
                    let other = (part + 1 + draw_below(seed, stream::AFFECT, 9000, 4, 0, 2)) % 3;
                    *part_of(&mut strain, other) = pts(20 + draw_below(seed, stream::AFFECT, 9000, 5, 0, 16));
                }
            }
        }
        let mood = add_capped(mean_rest, strain);
        let mut groups = Vec::new();
        for (kind, pick) in [(GroupKind::Household, true), (GroupKind::Crew, false)] {
            for place in &world.places {
                let members: Vec<PersonId> = world
                    .people
                    .iter()
                    .filter(|p| (if pick { p.home } else { p.work }) == place.id)
                    .map(|p| p.id)
                    .collect();
                if members.len() >= 2 {
                    groups.push(Group { id: GroupId(groups.len() as u32), kind, place: place.id, members });
                }
            }
        }
        let mut member_of = vec![Vec::new(); n];
        for (g, group) in groups.iter().enumerate() {
            for m in &group.members {
                member_of[m.index()].push(g);
            }
        }
        let mut world_mood = Tension::ZERO;
        for part in 0..3 {
            *part_of(&mut world_mood, part) = pts(10 + draw_below(seed, stream::AFFECT, 9500, part as u64, 0, 26));
        }
        let mut sim = Sim {
            world_hash: digest::world_hash(&world),
            pathfinder: Pathfinder::new(&world.map),
            terrain: world::terrain::Terrain::new(world.map.clone()),
            groups,
            group_moods: Vec::new(),
            member_of,
            world_mood,
            tidings_on: true,
            contact_on: true,
            trouble: world.lair.map(|lair| Trouble {
                kind: TroubleKind::Boar,
                lair,
                since: START_DAY,
                severity: 1 + draw_below(seed, stream::AFFECT, 9100, 0, 0, 3) as u8,
            }),
            stores: STORES_START + draw_below(seed, stream::AFFECT, 9100, 1, 0, 41) as u16,
            recovering: 0,
            tension: world.people.iter().map(|p| lerp_t(p.rest, mood, pct(50))).collect(),
            mean_rest,
            recs: Vec::new(),
            known: vec![Vec::new(); n],
            next_id: 0,
            last_incident_day: None,
            incidents_on: true,
            hurry: vec![false; n],
            errands: vec![None; n],
            avoided: vec![Vec::new(); n],
            farm_coverage: BTreeSet::new(),
            last_attack: None,
            holds: Vec::new(),
            strain,
            strain_on: true,
            stamp: vec![start; n],
            walkers: vec![None; n],
            bodies,
            mood,
            now: GameTime(start),
            queue: BTreeMap::new(),
            seq: 0,
            last_talk: BTreeMap::new(),
            last_quarrel: vec![0; n],
            player: None,
            out: Vec::new(),
            at_place,
            world,
        };
        if let Some(t) = sim.trouble {
            sim.emit(Happening::TroubleBegan { kind: t.kind, lair: t.lair, severity: t.severity });
        }
        sim.group_moods = (0..sim.groups.len()).map(|g| sim.group_mean(g)).collect();
        sim.push(start + CONTACT_EVERY, Event::Contact);
        sim.schedule_tidings(0);
        sim.push(START_DAY * GameTime::DAY + 12 * GameTime::HOUR, Event::WorldDay { day: START_DAY });
        sim.push(start + MOOD_EVERY, Event::Mood);
        if sim.world.lair.is_some() {
            sim.push(START_DAY * GameTime::DAY + FARM_COUNT_AT, Event::Trouble { day: START_DAY });
            sim.push(start + errand::PROWL_EVERY, Event::Prowl { n: 0 });
        }
        sim.schedule_incident(0);
        sim.schedule_strain(0);
        sim.push(START_DAY * GameTime::DAY + 20 * GameTime::HOUR, Event::Relief { day: START_DAY });
        for who in 0..n {
            let routine = &sim.world.people[who].routine;
            let mut first = None;
            'find: for day in START_DAY..START_DAY + 2 {
                for (idx, s) in routine.iter().enumerate() {
                    if day * GameTime::DAY + s.minute as u64 * 60 > start {
                        first = Some((day, idx));
                        break 'find;
                    }
                }
            }
            let (day, idx) = first.unwrap_or((START_DAY + 1, 0));
            sim.schedule_slot(who as u32, day, idx as u32);
        }
        sim
    }

    /// The world being simulated.
    pub fn world(&self) -> &World {
        &self.world
    }

    /// The current game time.
    pub fn now(&self) -> GameTime {
        self.now
    }

    /// The weather of today: a function of the seed, the day and the season (`weather::weather_of`).
    pub fn weather(&self) -> weather::Weather {
        weather::weather_of(self.world.params.seed, self.now.day(), self.now.season())
    }

    /// The bodies of all people, indexed by `PersonId`.
    pub fn bodies(&self) -> &[Body] {
        &self.bodies
    }

    /// The tiles a person is walking through now: the tile they leave first, then the rest of
    /// the route. Empty while they stand. For the developer's view only; nothing here changes.
    pub fn route(&self, who: PersonId) -> Vec<Pos> {
        match self.walkers.get(who.index()).and_then(|w| w.as_ref()) {
            Some(w) => std::iter::once(w.from).chain(w.path.iter().copied()).collect(),
            None => Vec::new(),
        }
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

    /// Switches tidings from afar on or off.
    pub fn set_tidings(&mut self, on: bool) {
        self.tidings_on = on;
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

    /// The town's trouble, if it has one: a boar that ruins the fields. While
    /// it lasts the fields see an incident on most days, the stores shrink by
    /// 2 plus its severity each day, and the strain rises.
    pub fn trouble(&self) -> Option<Trouble> {
        self.trouble
    }

    /// Ends the trouble. Strain then falls over the following days.
    pub fn end_trouble(&mut self) {
        if let Some(t) = self.trouble.take() {
            self.recovering = RECOVERY_DAYS;
            self.emit(Happening::TroubleEnded { kind: t.kind });
            self.emit(Happening::Strain { rising: false });
        }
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

    /// The mean of the current tensions of a group's members.
    fn group_mean(&self, g: usize) -> Tension {
        let members = &self.groups[g].members;
        let n = members.len() as u64;
        let mean = |f: fn(&Tension) -> Unit| Unit((members.iter().map(|m| f(&self.tension[m.index()]).0 as u64).sum::<u64>() / n) as u16);
        Tension { anxiety: mean(|t| t.anxiety), irritability: mean(|t| t.irritability), suspicion: mean(|t| t.suspicion) }
    }

    /// The locality's mood: the mind of the place.
    pub fn mood(&self) -> Tension {
        self.mood
    }

    /// Switches spontaneous incidents on or off. Shocks made by calling `shock` still happen.
    pub fn set_incidents(&mut self, on: bool) {
        self.incidents_on = on;
    }

    /// The lasting strain: troubles that do not pass in days.
    pub fn strain(&self) -> Tension {
        self.strain
    }

    /// Switches strain events on or off.
    pub fn set_strain_events(&mut self, on: bool) {
        self.strain_on = on;
    }

    /// Sets the strain; the mood and the people move to their resting levels for it.
    pub fn set_strain(&mut self, strain: Tension) {
        self.strain = strain;
        self.set_mood(self.rest_target());
    }

    /// Where the mood rests: the people's mean rest plus the strain.
    fn rest_target(&self) -> Tension {
        lerp_t(add_capped(self.mean_rest, self.strain), self.world_mood, pct(15))
    }

    /// Sets the locality's mood and moves everybody to their resting level for it.
    pub fn set_mood(&mut self, mood: Tension) {
        self.mood = mood;
        for i in 0..self.tension.len() {
            self.tension[i] = self.resting(i);
            self.stamp[i] = self.now.0;
        }
    }

    /// True when the person is suspicious enough to keep away from the stranger.
    pub fn wary_of_stranger(&self, who: PersonId) -> bool {
        self.tension(who).suspicion > pct(40)
    }

    /// Tells the simulation where the player stands, in tiles. A stranger nearby raises suspicion a little.
    pub fn set_player(&mut self, at: Pos) {
        self.player = Some(at);
    }

    /// Removes the player's presence from simulation contacts.
    pub fn clear_player(&mut self) {
        self.player = None;
    }

    /// Advances game time by this many seconds, processing every due event in order.
    pub fn advance(&mut self, seconds: u32) {
        let mut remaining = seconds;
        while remaining != 0 {
            remaining -= self.advance_span(remaining);
        }
    }

    /// Advances through the first second that emits a new happening, or the
    /// whole limit. Already buffered output does not stop progress. Every
    /// event and movement due within the stopping second finishes first.
    pub fn advance_until_happening(&mut self, limit: u32) -> u32 {
        let before = self.out.len();
        let mut elapsed = 0;
        while elapsed < limit {
            elapsed += self.advance_span(limit - elapsed);
            if self.out.len() != before {
                break;
            }
        }
        elapsed
    }

    fn advance_second(&mut self) {
        self.now = self.now.plus(1);
        if self.now.0.is_multiple_of(GameTime::DAY) {
            self.emit(Happening::DayTurned { day: self.now.day() });
        }
        self.run_due();
        self.step_walkers(1);
    }

    fn advance_span(&mut self, limit: u32) -> u32 {
        #[cfg(not(feature = "reference-step"))]
        {
            // Skip only seconds with no scheduled or calendar work. Tile
            // completions bound a span so arrival times and order stay exact.
            let before_midnight = GameTime::DAY - self.now.0 % GameTime::DAY - 1;
            let mut span = u64::from(limit).min(before_midnight);
            if let Some((&(due, _), _)) = self.queue.first_key_value() {
                span = span.min(due.saturating_sub(self.now.0).saturating_sub(1));
            }
            for (walker, &hurry) in self.walkers.iter().zip(&self.hurry) {
                if let Some(walker) = walker {
                    let step = if hurry { HURRY_SECONDS } else { STEP_SECONDS };
                    span = span.min(u64::from(step.saturating_sub(walker.progress).max(1)));
                }
            }
            if span > 0 {
                self.now = self.now.plus(span);
                self.step_walkers(span as u32);
                return span as u32;
            }
        }
        #[cfg(feature = "reference-step")]
        let _ = limit;
        self.advance_second();
        1
    }

    /// Moves the happenings collected since the last call into `out`.
    pub fn drain(&mut self, out: &mut Vec<Happening>) {
        out.extend(self.out.drain(..).map(|t| t.what));
    }

    /// Like `drain`, with the game time of each happening. Both take from the same store.
    pub fn drain_timed(&mut self, out: &mut Vec<Timed>) {
        out.append(&mut self.out);
    }

    /// Something happens at a tile. Nearby people are hit harder than distant ones.
    pub fn shock(&mut self, kind: ShockKind, at: Pos, strength: Unit) {
        self.settle_all();
        self.forget();
        let id = self.next_id;
        self.next_id += 1;
        self.last_incident_day = Some(self.now.day());
        self.recs.push(Rec { id, kind, strength, time: self.now.0 });
        self.emit(Happening::Shock { kind, at, strength, incident: id });
        let (ax, ay) = center(at);
        let r2 = (SHOCK_RADIUS as i64 * 256) * (SHOCK_RADIUS as i64 * 256);
        for i in 0..self.bodies.len() {
            let b = self.bodies[i];
            if b.inside.is_some() && b.activity == Activity::Sleep {
                continue;
            }
            let d2 = dist2(b.x, b.y, ax, ay);
            if d2 > r2 {
                continue;
            }
            let falloff = Unit((((r2 - d2) * 65535) / r2) as u16);
            let neuro = self.world.people[i].temperament.neuroticism;
            let gain = strength.mul(falloff).mul(pct(40).lerp(Unit::ONE, neuro)).mul(self.habit(i));
            self.known[i].push((id, self.now.0));
            self.jolt(i, kind, gain);
            self.emit(Happening::Hit { who: PersonId(i as u32), kind, gain });
            if gain >= pct(25) {
                for k in 0..self.member_of[i].len() {
                    let g = self.member_of[i][k];
                    let gm = &mut self.group_moods[g];
                    let part = match kind {
                        ShockKind::Fright => &mut gm.anxiety,
                        ShockKind::Insult => &mut gm.irritability,
                        ShockKind::Theft => &mut gm.suspicion,
                    };
                    *part = Unit(part.0.saturating_add(gain.mul(pct(10)).0).min(MOOD_CAP));
                }
                self.emit(Happening::Startle { who: PersonId(i as u32) });
            }
        }
        let share = strength.mul(pct(SHARE));
        let m = &mut self.mood;
        let add = |v: Unit, by: Unit| Unit(v.0.saturating_add(by.mul(v.complement()).0).min(MOOD_CAP));
        m.anxiety = add(m.anxiety, share.mul(pct(40)));
        match kind {
            ShockKind::Fright => m.anxiety = add(m.anxiety, share),
            ShockKind::Insult => m.irritability = add(m.irritability, share),
            ShockKind::Theft => m.suspicion = add(m.suspicion, share),
        }
    }

    /// Version 2 of the simulation domain digest. Pending output is excluded
    /// so draining it for logging does not change domain state; compare
    /// `pending_hash` separately when checking an undrained transition.
    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        h.bytes(b"sim-domain").u32(2).u64(self.world_hash).u64(self.now.0).u64(self.seq).u64(self.bodies.len() as u64);
        for (i, b) in self.bodies.iter().enumerate() {
            h.i32(b.x).i32(b.y).u8(b.facing as u8).u8(b.moving as u8).u8(b.activity as u8);
            h.u32(b.inside.map_or(u32::MAX, |p| p.0));
            match &self.walkers[i] {
                None => {
                    h.u8(0);
                }
                Some(w) => {
                    h.u8(1).u32(w.progress).u32(w.place.0);
                    h.u64(w.path.len() as u64).u8(w.face.is_some() as u8);
                    if let Some(face) = w.face { hash_pos(&mut h, face); }
                    hash_pos(&mut h, w.from);
                    for p in &w.path {
                        hash_pos(&mut h, *p);
                    }
                }
            }
            let t = self.tension[i];
            h.u16(t.anxiety.0).u16(t.irritability.0).u16(t.suspicion.0).u64(self.stamp[i]);
            h.u8(self.hurry[i] as u8).u8(self.at_place[i].is_some() as u8).u32(self.at_place[i].map_or(0, |p| p.0));
        }
        h.u16(self.mean_rest.anxiety.0).u16(self.mean_rest.irritability.0).u16(self.mean_rest.suspicion.0);
        h.u8(self.last_incident_day.is_some() as u8).u64(self.last_incident_day.unwrap_or(0));
        h.u64(self.recs.len() as u64);
        for r in &self.recs { h.u64(r.id).u8(r.kind as u8).u16(r.strength.0).u64(r.time); }
        h.u64(self.next_id).u8(self.incidents_on as u8).u8(self.strain_on as u8);
        h.u16(self.strain.anxiety.0).u16(self.strain.irritability.0).u16(self.strain.suspicion.0);
        h.u64(self.known.len() as u64);
        for k in &self.known {
            h.u64(k.len() as u64);
            for (a, t) in k {
                h.u64(*a).u64(*t);
            }
        }
        h.u8(self.tidings_on as u8).u8(self.contact_on as u8);
        h.u16(self.stores).u8(self.recovering);
        match self.trouble {
            Some(t) => h.u8(1 + t.kind as u8).i32(t.lair.x).i32(t.lair.y).u64(t.since).u8(t.severity),
            None => h.u8(0),
        };
        h.u64(self.groups.len() as u64);
        for g in &self.groups {
            h.u32(g.id.0).u8(g.kind as u8).u32(g.place.0).u64(g.members.len() as u64);
            for m in &g.members { h.u32(m.0); }
        }
        h.u64(self.member_of.len() as u64);
        for groups in &self.member_of {
            h.u64(groups.len() as u64);
            for &g in groups { h.u64(g as u64); }
        }
        h.u64(self.group_moods.len() as u64);
        for t in self.group_moods.iter().chain(std::iter::once(&self.world_mood)) {
            h.u16(t.anxiety.0).u16(t.irritability.0).u16(t.suspicion.0);
        }
        h.u16(self.mood.anxiety.0).u16(self.mood.irritability.0).u16(self.mood.suspicion.0);
        h.u64(self.queue.len() as u64);
        for ((t, s), e) in &self.queue {
            h.u64(*t).u64(*s);
            match e {
                Event::Slot { who, day, idx } => h.u8(1).u32(*who).u64(*day).u32(*idx),
                Event::Contact => h.u8(2),
                Event::Mood => h.u8(3),
                Event::Incident { n } => h.u8(4).u64(*n),
                Event::Relief { day } => h.u8(5).u64(*day),
                Event::Strain { n } => h.u8(6).u64(*n),
                Event::Tidings { n } => h.u8(7).u64(*n),
                Event::WorldDay { day } => h.u8(8).u64(*day),
                Event::Trouble { day } => h.u8(9).u64(*day),
                Event::Prowl { n } => h.u8(10).u64(*n),
            };
        }
        h.u64(self.last_quarrel.len() as u64);
        for t in &self.last_quarrel {
            h.u64(*t);
        }
        h.u64(self.last_talk.len() as u64);
        for ((a, b), t) in &self.last_talk {
            h.u32(*a).u32(*b).u64(*t);
        }
        h.u8(self.player.is_some() as u8);
        if let Some(p) = self.player {
            hash_pos(&mut h, p);
        }
        self.hash_errands(&mut h);
        self.hash_holds(&mut h);
        h.finish()
    }

    // ----- events -----

    fn push(&mut self, time: u64, event: Event) {
        self.queue.insert((time, self.seq), event);
        self.seq += 1;
    }

    fn schedule_slot(&mut self, who: u32, day: u64, idx: u32) {
        let routine = &self.world.people[who as usize].routine;
        let (day, idx) = if idx as usize >= routine.len() { (day + 1, 0) } else { (day, idx) };
        let minute = routine[idx as usize].minute as u64;
        let seed = self.world.params.seed;
        let off = draw_below(seed, stream::ROUTINE, who as u64, day * 1000 + idx as u64, 1, 2 * SLOT_JITTER as u32 + 1);
        let t = (day * GameTime::DAY + minute * 60) as i64 + off as i64 - SLOT_JITTER;
        let t = (t.max(0) as u64).max(self.now.0);
        self.push(t, Event::Slot { who, day, idx });
    }

    fn run_due(&mut self) {
        while let Some((&key, _)) = self.queue.first_key_value() {
            if key.0 > self.now.0 {
                break;
            }
            let event = self.queue.remove(&key).expect("key was just seen");
            match event {
                Event::Slot { who, day, idx } => self.slot_starts(who, day, idx),
                Event::Contact => {
                    self.contact_pass();
                    self.push(self.now.0 + CONTACT_EVERY, Event::Contact);
                }
                Event::Mood => {
                    self.mood_pass();
                    self.push(self.now.0 + MOOD_EVERY, Event::Mood);
                }
                Event::Incident { n } => self.incident(n),
                Event::Strain { n } => self.strain_event(n),
                Event::Tidings { n } => self.tidings(n),
                Event::WorldDay { day } => {
                    self.world_mood = lerp_t(self.world_mood, self.mood, pct(2));
                    self.push((day + 1) * GameTime::DAY + 12 * GameTime::HOUR, Event::WorldDay { day: day + 1 });
                }
                Event::Trouble { day } => {
                    self.trouble_day(day);
                    self.push((day + 1) * GameTime::DAY + FARM_COUNT_AT, Event::Trouble { day: day + 1 });
                }
                Event::Relief { day } => {
                    self.relief();
                    self.push((day + 1) * GameTime::DAY + 20 * GameTime::HOUR, Event::Relief { day: day + 1 });
                }
                Event::Prowl { n } => self.prowl(n),
            }
        }
    }

    fn slot_starts(&mut self, who: u32, day: u64, idx: u32) {
        let mut slot = self.world.people[who as usize].routine[idx as usize];
        if matches!(slot.activity, Activity::Social | Activity::Errand) {
            let t = self.evaluate(who as usize, self.now.0);
            if self.stays_in(t, who, day, idx) {
                slot.activity = Activity::Home;
                slot.place = self.world.people[who as usize].home;
            }
        }
        self.schedule_slot(who, day, idx + 1);
        if self.on_errand(who as usize, slot.activity) {
            return;
        }
        let slot = self.shun(who as usize, slot);
        self.bodies[who as usize].activity = slot.activity;
        let place = self.world.place(slot.place);
        let target = if place.indoor {
            place.entry
        } else {
            spot(&self.world, place, who, day * 1000 + idx as u64)
        };
        self.plan(who as usize, slot.place, target);
    }

    // ----- walking -----

    /// Hands the sim a changed terrain. The town keeps the editable `Terrain`
    /// and calls this after edits or regrowth with the same terrain it edited.
    /// The route cache is rebuilt, and every held path that crosses a chunk
    /// whose revision changed is re-planned to its destination before its next
    /// step; a walker left with no route stops where it stands. Without a
    /// change in revision nothing happens.
    pub fn set_terrain(&mut self, terrain: &world::terrain::Terrain) {
        if terrain == &self.terrain {
            return;
        }
        let old = std::mem::replace(&mut self.terrain, terrain.clone());
        self.world.map = terrain.map().clone();
        self.pathfinder.rebuild(&self.world.map);
        for i in 0..self.walkers.len() {
            let Some(w) = &self.walkers[i] else { continue };
            let path: Vec<Pos> = std::iter::once(w.from).chain(w.path.iter().copied()).collect();
            if self.terrain.still_valid(&old.stamp(&path)) {
                continue;
            }
            let (front, target) = (*w.path.front().expect("a walker always has a next tile"), *w.path.back().unwrap());
            match self.pathfinder.find(&self.world.map, front, target) {
                Some(rest) => {
                    let w = self.walkers[i].as_mut().unwrap();
                    w.path = std::iter::once(front).chain(rest).collect();
                }
                None => {
                    let w = self.walkers[i].take().unwrap();
                    let (cx, cy) = center(w.from);
                    let b = &mut self.bodies[i];
                    b.x = cx;
                    b.y = cy;
                    b.moving = false;
                }
            }
        }
    }

    fn plan(&mut self, i: usize, place: PlaceId, target: Pos) {
        if self.defer_plan(i, place, target) {
            return;
        }
        if let Some(w) = &mut self.walkers[i] {
            let front = *w.path.front().expect("a walker always has a next tile");
            if let Some(rest) = self.pathfinder.find(&self.world.map, front, target) {
                w.path = std::iter::once(front).chain(rest).collect();
                w.place = place;
            }
            return;
        }
        let b = self.bodies[i];
        let start = tile_of(b.x, b.y);
        let Some(path) = self.pathfinder.find(&self.world.map, start, target) else { return };
        if path.is_empty() {
            self.arrive(i, place);
            return;
        }
        let first = path[0];
        if let Some(from) = self.at_place[i].take() {
            self.emit(Happening::Departed { who: PersonId(i as u32), place: from });
        }
        let b = &mut self.bodies[i];
        b.inside = None;
        b.moving = true;
        b.facing = facing_of(first.x - start.x, first.y - start.y, b.facing);
        self.walkers[i] = Some(Walker { from: start, path: path.into(), progress: 0, place, face: None });
    }

    fn arrive(&mut self, i: usize, place: PlaceId) {
        if self.at_place[i] != Some(place) {
            self.at_place[i] = Some(place);
            self.emit(Happening::Arrived { who: PersonId(i as u32), place });
        }
        let p = self.world.place(place);
        let b = &mut self.bodies[i];
        b.moving = false;
        if p.indoor {
            b.inside = Some(place);
        }
    }

    fn step_walkers(&mut self, seconds: u32) {
        for i in 0..self.walkers.len() {
            if self.is_held(i) {
                continue;
            }
            let Some(mut w) = self.walkers[i].take() else { continue };
            w.progress += seconds;
            let step = if self.hurry[i] { HURRY_SECONDS } else { STEP_SECONDS };
            if w.progress >= step {
                w.from = w.path.pop_front().expect("a walker always has a next tile");
                w.progress = 0;
            }
            let (cx, cy) = center(w.from);
            let b = &mut self.bodies[i];
            let Some(&next) = w.path.front() else {
                b.x = cx;
                b.y = cy;
                if let Some(p) = w.face {
                    let (px, py) = center(p);
                    b.facing = look_toward(px - cx, py - cy, b.facing);
                }
                self.arrive(i, w.place);
                continue;
            };
            let (dx, dy) = (next.x - w.from.x, next.y - w.from.y);
            let off = (256 * w.progress.min(step) / step) as i32;
            b.x = cx + dx * off;
            b.y = cy + dy * off;
            b.facing = facing_of(dx, dy, b.facing);
            b.moving = true;
            self.walkers[i] = Some(w);
        }
    }

    // ----- tension -----

    fn half_life(&self, i: usize) -> u64 {
        let n = self.world.people[i].temperament.neuroticism.0 as u64;
        2 * GameTime::HOUR + n * 6 * GameTime::HOUR / 65535
    }

    fn resting(&self, i: usize) -> Tension {
        let base = lerp_t(self.world.people[i].rest, self.mood, pct(50));
        let gs = &self.member_of[i];
        if gs.is_empty() {
            return base;
        }
        let k = gs.len() as u32;
        let mean = |f: fn(&Tension) -> Unit| Unit((gs.iter().map(|&g| f(&self.group_moods[g]).0 as u32).sum::<u32>() / k) as u16);
        let gm = Tension { anxiety: mean(|t| t.anxiety), irritability: mean(|t| t.irritability), suspicion: mean(|t| t.suspicion) };
        lerp_t(base, gm, pct(25))
    }

    fn evaluate(&self, i: usize, at: u64) -> Tension {
        let rest = self.resting(i);
        let t = self.tension[i];
        let (el, hl) = (at.saturating_sub(self.stamp[i]), self.half_life(i));
        Tension {
            anxiety: decay_toward(t.anxiety, rest.anxiety, el, hl),
            irritability: decay_toward(t.irritability, rest.irritability, el, hl),
            suspicion: decay_toward(t.suspicion, rest.suspicion, el, hl),
        }
    }

    fn settle_all(&mut self) {
        let now = self.now.0;
        for i in 0..self.tension.len() {
            self.tension[i] = self.evaluate(i, now);
            self.stamp[i] = now;
            self.hurry[i] = self.tension[i].anxiety > pct(38);
        }
    }

    fn mood_pass(&mut self) {
        self.settle_all();
        let n = self.tension.len() as u64;
        if n == 0 {
            return;
        }
        let mean = |f: fn(&Tension) -> Unit| Unit((self.tension.iter().map(|t| f(t).0 as u64).sum::<u64>() / n) as u16);
        let target = Tension {
            anxiety: mean(|t| t.anxiety),
            irritability: mean(|t| t.irritability),
            suspicion: mean(|t| t.suspicion),
        };
        let m = self.mood;
        let rest = self.rest_target();
        let back = |v: Unit, r: Unit| decay_toward(v, r, MOOD_EVERY, 3 * GameTime::DAY);
        let moved = Tension {
            anxiety: back(m.anxiety, rest.anxiety),
            irritability: back(m.irritability, rest.irritability),
            suspicion: back(m.suspicion, rest.suspicion),
        };
        self.mood = lerp_t(moved, target, Unit((PULL * 65535 / 1000) as u16));
        for g in 0..self.groups.len() {
            let mean = self.group_mean(g);
            self.group_moods[g] = lerp_t(self.group_moods[g], mean, pct(10));
        }
    }

    fn near(&self, i: usize, j: usize) -> bool {
        let (a, b) = (&self.bodies[i], &self.bodies[j]);
        match (a.inside, b.inside) {
            (None, None) => dist2(a.x, a.y, b.x, b.y) <= 512 * 512,
            (Some(p), Some(q)) => p == q,
            _ => false,
        }
    }

    fn contact_pass(&mut self) {
        self.settle_all();
        if !self.contact_on {
            return;
        }
        self.forget();
        let now = self.now.0;
        let seed = self.world.params.seed;
        let n = self.bodies.len();
        for i in 0..n {
            for j in i + 1..n {
                if !self.near(i, j) {
                    continue;
                }
                let (ti, tj) = (self.tension[i], self.tension[j]);
                let (pi, pj) = (self.world.people[i].temperament, self.world.people[j].temperament);
                let step_i = pct(4).lerp(pct(12), pj.sociability);
                let step_j = pct(4).lerp(pct(12), pi.sociability);
                self.tension[i] = lerp_t(ti, tj, step_i);
                self.tension[j] = lerp_t(tj, ti, step_j);
                let key = (i as u32, j as u32);
                if self.bodies[i].activity == Activity::Sleep || self.bodies[j].activity == Activity::Sleep {
                    continue;
                }
                self.gossip(i, j, now);
                if self.last_talk.get(&key).is_some_and(|&t| now - t < GameTime::HOUR) {
                    continue;
                }
                let (a, b) = (PersonId(i as u32), PersonId(j as u32));
                let q = ti.irritability.mul(tj.irritability);
                let quarrel = q.mul(q).mul(pct(50));
                let talk = mean2(pi.sociability, pj.sociability).mul(pct(3));
                let rested = |s: &Sim, k: usize| s.last_quarrel[k] == 0 || now - s.last_quarrel[k] >= 3 * GameTime::HOUR;
                if rested(self, i) && rested(self, j) && chance(seed, stream::TALK, i as u64, j as u64, now * 2, quarrel) {
                    self.last_quarrel[i] = now;
                    self.last_quarrel[j] = now;
                    for k in [i, j] {
                        let t = &mut self.tension[k];
                        let room = t.irritability.complement();
                        t.irritability = t.irritability.saturating_add(pct(1).mul(room));
                    }
                    self.bystanders(i, j);
                    let m = &mut self.mood;
                    m.irritability = Unit(m.irritability.0.saturating_add(Unit(131).mul(m.irritability.complement()).0).min(MOOD_CAP));
                    self.last_talk.insert(key, now);
                    self.emit(Happening::Talk { a, b, heated: true });
                } else if chance(seed, stream::TALK, i as u64, j as u64, now * 2 + 1, talk) {
                    if pi.warmth >= Unit::HALF && pj.warmth >= Unit::HALF {
                        for k in [i, j] {
                            self.relieve(k, pct(2));
                        }
                    }
                    self.last_talk.insert(key, now);
                    self.emit(Happening::Talk { a, b, heated: false });
                }
            }
        }
        if let Some(player) = self.player {
            let (px, py) = center(player);
            for i in 0..n {
                let b = self.bodies[i];
                if b.inside.is_none() && !b.moving && self.tension[i].suspicion > pct(40) && dist2(b.x, b.y, px, py) <= 2 * 256 * 2 * 256 {
                    self.keep_away(i, player);
                }
                let b = self.bodies[i];
                if b.inside.is_none() && dist2(b.x, b.y, px, py) <= 3 * 256 * 3 * 256 {
                    let open = self.world.people[i].temperament.openness;
                    // A calm town shrugs at a stranger and a troubled one does not: the
                    // effect is nothing at a mood of 20% and full from 45%. Without this
                    // everyone near the player turned wary in every town alike.
                    let above = (self.mood.level().0 as u32).saturating_sub(pct(20).0 as u32);
                    let span = pct(25).0 as u32;
                    let share = Unit((above.min(span) * 65535 / span) as u16);
                    let gain = pct(3).mul(open.complement()).mul(share);
                    let t = &mut self.tension[i];
                    t.suspicion = t.suspicion.saturating_add(gain);
                }
            }
        }
    }
}

fn look_toward(dx: i32, dy: i32, keep: Facing) -> Facing {
    if dx.abs() >= dy.abs() {
        facing_of(dx, 0, keep)
    } else {
        facing_of(0, dy, keep)
    }
}

fn facing_of(dx: i32, dy: i32, keep: Facing) -> Facing {
    match (dx.signum(), dy.signum()) {
        (0, 1) => Facing::Down,
        (0, -1) => Facing::Up,
        (-1, 0) => Facing::Left,
        (1, 0) => Facing::Right,
        _ => keep,
    }
}

impl Sim {
    /// Lowers a person's tension parts by `amount`, never below their own rest.
    fn relieve(&mut self, k: usize, amount: Unit) {
        let floor = self.world.people[k].rest;
        let t = self.tension[k];
        self.tension[k] = Tension {
            anxiety: t.anxiety.saturating_sub(amount).max(floor.anxiety.min(t.anxiety)),
            irritability: t.irritability.saturating_sub(amount).max(floor.irritability.min(t.irritability)),
            suspicion: t.suspicion.saturating_sub(amount).max(floor.suspicion.min(t.suspicion)),
        };
    }

    /// People near a quarrel, other than the pair, grow a little anxious.
    fn bystanders(&mut self, i: usize, j: usize) {
        for k in 0..self.bodies.len() {
            if k == i || k == j {
                continue;
            }
            let (b, a) = (self.bodies[k], self.bodies[i]);
            let near = match (b.inside, a.inside) {
                (None, None) => dist2(a.x, a.y, b.x, b.y) <= 3 * 256 * 3 * 256,
                (Some(p), Some(q)) => p == q,
                _ => false,
            };
            if near {
                let t = &mut self.tension[k];
                t.anxiety = t.anxiety.saturating_add(Unit(328));
            }
        }
    }

    /// Queues the next spontaneous incident. The busier the mood, the sooner.
    fn schedule_incident(&mut self, n: u64) {
        let seed = self.world.params.seed;
        let level = self.mood.level().0 as i64;
        let (lo, hi) = (pct(20).0 as i64, pct(60).0 as i64);
        let t = (level.clamp(lo, hi) - lo) * 1000 / (hi - lo);
        let mean = (48 * 3600 - t * (36 * 3600) / 1000) as u64;
        let gap = mean / 2 + draw_below(seed, stream::AFFECT, n, 1, 1, mean as u32) as u64;
        self.push(self.now.0 + gap, Event::Incident { n: n + 1 });
    }

    fn incident(&mut self, n: u64) {
        let seed = self.world.params.seed;
        if !self.incidents_on {
            self.schedule_incident(n);
            return;
        }
        let outdoors: Vec<usize> = (0..self.bodies.len()).filter(|&i| self.bodies[i].inside.is_none()).collect();
        if outdoors.is_empty() {
            self.push(self.now.0 + 1800, Event::Incident { n });
            return;
        }
        let who = outdoors[draw_below(seed, stream::AFFECT, n, 2, 1, outdoors.len() as u32) as usize];
        let w = |v: Unit| 200 + (v.mul(v).0 as u32) * 800 / 65535;
        let m = self.mood;
        let ws = [w(m.anxiety), w(m.irritability), w(m.suspicion)];
        let mut pick = draw_below(seed, stream::AFFECT, n, 3, 1, ws.iter().sum());
        let mut k = 0;
        while k < 2 && pick >= ws[k] {
            pick -= ws[k];
            k += 1;
        }
        let kind = [ShockKind::Fright, ShockKind::Insult, ShockKind::Theft][k];
        let strength = pct(40).lerp(pct(90), kernel::draw_unit(seed, stream::AFFECT, n, 4, 1));
        let b = self.bodies[who];
        let at = tile_of(b.x, b.y);
        self.emit(Happening::Incident { kind, at });
        self.shock(kind, at, strength);
        self.schedule_incident(n);
    }

    /// Whether a person stays home for a social or errand slot: a chance that grows with tension and mood.
    fn stays_in(&self, t: Tension, who: u32, day: u64, idx: u32) -> bool {
        let top = t.anxiety.max(t.suspicion).0 as i64;
        let level = self.mood.level().0 as i64;
        let p = 2 * (top - pct(15).0 as i64) + 3 * (level - pct(20).0 as i64) / 2;
        let p = p.clamp(0, pct(90).0 as i64) as u16;
        chance(self.world.params.seed, stream::AFFECT, who as u64, day * 1000 + idx as u64, 77, Unit(p))
    }

    /// Queues the next strain event, 6 to 14 days away.
    fn schedule_strain(&mut self, n: u64) {
        let seed = self.world.params.seed;
        let gap = 6 * GameTime::DAY + draw_below(seed, stream::AFFECT, n, 20, 2, (8 * GameTime::DAY) as u32) as u64;
        self.push(self.now.0 + gap, Event::Strain { n: n + 1 });
    }

    /// Queues the next tidings from afar, 10 to 20 days away.
    fn schedule_tidings(&mut self, n: u64) {
        let seed = self.world.params.seed;
        let gap = 10 * GameTime::DAY + draw_below(seed, stream::AFFECT, n, 40, 3, (10 * GameTime::DAY) as u32) as u64;
        self.push(self.now.0 + gap, Event::Tidings { n: n + 1 });
    }

    /// News from outside moves one part of the world mood.
    fn tidings(&mut self, n: u64) {
        let seed = self.world.params.seed;
        if self.tidings_on {
            let part = draw_below(seed, stream::AFFECT, n, 41, 3, 3);
            let rising = draw_below(seed, stream::AFFECT, n, 42, 3, 2) == 0;
            let by = ((5 + draw_below(seed, stream::AFFECT, n, 43, 3, 11)) * 655) as u16;
            let p = part_of(&mut self.world_mood, part);
            *p = Unit(if rising { p.0.saturating_add(by) } else { p.0.saturating_sub(by) }.clamp(pct(3).0, pct(80).0));
            self.emit(Happening::Tidings { rising });
        }
        self.schedule_tidings(n);
    }

    /// A lasting trouble starts or ends.
    fn strain_event(&mut self, n: u64) {
        let seed = self.world.params.seed;
        if self.strain_on {
            let s = self.strain;
            let rising = s.level() <= pct(30) && draw_below(seed, stream::AFFECT, n, 21, 2, 2) == 0;
            let mut strain = s;
            if rising {
                let part = draw_below(seed, stream::AFFECT, n, 22, 2, 3);
                let by = 10 + draw_below(seed, stream::AFFECT, n, 23, 2, 16);
                let p = match part {
                    0 => &mut strain.anxiety,
                    1 => &mut strain.irritability,
                    _ => &mut strain.suspicion,
                };
                *p = Unit(p.0.saturating_add((by * 655) as u16).min(pct(40).0));
            } else {
                let big = strain.anxiety.max(strain.irritability).max(strain.suspicion);
                let p = if strain.anxiety == big {
                    &mut strain.anxiety
                } else if strain.irritability == big {
                    &mut strain.irritability
                } else {
                    &mut strain.suspicion
                };
                *p = Unit(p.0 / 2);
            }
            self.strain = strain;
            self.emit(Happening::Strain { rising });
        }
        self.schedule_strain(n);
    }

    /// One morning of the town's trouble and stores. Stores shrink while the
    /// boar is about (2 plus severity a day) and regrow by 2 otherwise, up to
    /// 160. Strain rises by `severity * 0.9%` of anxiety and a third of that of
    /// irritability each day of trouble, never past 45%; after the trouble ends
    /// each part falls by a sixth, at least 0.3%, for 14 days. Stores under 60
    /// add 0.5% anxiety and 0.3% irritability; stores of 150 or more take 0.2%
    /// off every part. On most days (7 in 10) the boar strikes a field.
    fn trouble_day(&mut self, day: u64) {
        let seed = self.world.params.seed;
        let raise = |v: Unit, by: u32| Unit((v.0 as u32 + by).min(TROUBLE_CAP as u32).max(v.0 as u32) as u16);
        let mut strain = self.strain;
        let stores_before = self.stores;
        let why = if self.trouble.is_some() { StoresWhy::Trouble } else { StoresWhy::Regrowth };
        match self.trouble {
            Some(t) => {
                self.stores = self.stores.saturating_sub(2 + t.severity as u16);
                strain.anxiety = raise(strain.anxiety, 600 * t.severity as u32);
                strain.irritability = raise(strain.irritability, 200 * t.severity as u32);
            }
            None => {
                if self.stores < STORES_NORMAL {
                    self.stores = (self.stores + 2).min(STORES_NORMAL);
                }
                if self.recovering > 0 {
                    self.recovering -= 1;
                    let fall = |v: Unit| Unit(v.0 - (v.0 / 6).max(200).min(v.0));
                    strain = Tension { anxiety: fall(strain.anxiety), irritability: fall(strain.irritability), suspicion: fall(strain.suspicion) };
                }
            }
        }
        self.moved_stores(stores_before, why);
        self.unworked(day);
        if self.stores < STORES_LOW {
            strain.anxiety = raise(strain.anxiety, 330);
            strain.irritability = raise(strain.irritability, 200);
        } else if self.stores >= STORES_FULL {
            let ease = |v: Unit| v.saturating_sub(Unit(131));
            strain = Tension { anxiety: ease(strain.anxiety), irritability: ease(strain.irritability), suspicion: ease(strain.suspicion) };
        }
        self.strain = strain;
        if let Some(t) = self.trouble {
            let strikes = draw_below(seed, stream::AFFECT, 9101, day, 0, 10) < 7;
            let farms: Vec<usize> = (0..self.world.places.len()).filter(|&k| self.world.places[k].kind == world::PlaceKind::Farm).collect();
            if strikes && self.incidents_on && !farms.is_empty() {
                let farm = &self.world.places[farms[draw_below(seed, stream::AFFECT, 9101, day, 1, farms.len() as u32) as usize]];
                let at = Pos::new(
                    farm.corner.x + draw_below(seed, stream::AFFECT, 9101, day, 2, farm.width as u32) as i32,
                    farm.corner.y + draw_below(seed, stream::AFFECT, 9101, day, 3, farm.height as u32) as i32,
                );
                let strength = pct(30 + 10 * t.severity).lerp(pct(60 + 10 * t.severity), kernel::draw_unit(seed, stream::AFFECT, 9101, day, 4));
                self.emit(Happening::Incident { kind: ShockKind::Fright, at });
                self.shock(ShockKind::Fright, at, strength);
            }
        }
    }

    /// Drops incidents and knowledge older than the memory.
    fn forget(&mut self) {
        let now = self.now.0;
        self.recs.retain(|r| r.time + MEMORY > now);
        for k in &mut self.known {
            k.retain(|&(_, t)| t + MEMORY > now);
        }
    }

    /// How much of a new jolt a person feels: each incident already known takes 30% off.
    fn habit(&self, i: usize) -> Unit {
        let mut f = Unit::ONE;
        for _ in 0..self.known[i].len().min(10) {
            f = f.mul(pct(70));
        }
        f
    }

    fn jolt(&mut self, i: usize, kind: ShockKind, gain: Unit) {
        let side = gain.mul(pct(15));
        let t = &mut self.tension[i];
        let main = match kind {
            ShockKind::Fright => {
                t.irritability = t.irritability.saturating_add(side);
                t.suspicion = t.suspicion.saturating_add(side);
                &mut t.anxiety
            }
            ShockKind::Insult => {
                t.anxiety = t.anxiety.saturating_add(side);
                t.suspicion = t.suspicion.saturating_add(side);
                &mut t.irritability
            }
            ShockKind::Theft => {
                t.anxiety = t.anxiety.saturating_add(side);
                t.irritability = t.irritability.saturating_add(side);
                &mut t.suspicion
            }
        };
        *main = main.saturating_add(gain);
    }

    /// In a contact, someone who knows an incident may tell someone who does not.
    fn gossip(&mut self, i: usize, j: usize, now: u64) {
        let seed = self.world.params.seed;
        for (from, to) in [(i, j), (j, i)] {
            let Some(&(id, _)) = self.known[from].iter().rev().find(|(id, _)| !self.known[to].iter().any(|(o, _)| o == id)) else {
                continue;
            };
            let Some(rec) = self.recs.iter().find(|r| r.id == id).copied() else { continue };
            if !chance(seed, stream::TALK, i as u64, j as u64, now + (1 << 40), Unit::HALF) {
                return;
            }
            let neuro = self.world.people[to].temperament.neuroticism;
            let gain = rec.strength.mul(pct(40)).mul(pct(40).lerp(Unit::ONE, neuro)).mul(self.habit(to));
            self.known[to].push((id, now));
            self.jolt(to, rec.kind, gain);
            self.emit(Happening::News { from: PersonId(from as u32), to: PersonId(to as u32), incident: id });
            return;
        }
    }

    /// Steps away from the player to a free tile 3 or 4 tiles off, facing the player.
    fn keep_away(&mut self, i: usize, player: Pos) {
        let Some(place) = self.world.places.iter().find(|p| !p.indoor).map(|p| p.id) else { return };
        let b = self.bodies[i];
        let here = tile_of(b.x, b.y);
        let mut best: Option<(u32, Pos)> = None;
        for dy in -4..=4i32 {
            for dx in -4..=4i32 {
                let c = dx.abs().max(dy.abs());
                if !(3..=4).contains(&c) {
                    continue;
                }
                let p = Pos::new(player.x + dx, player.y + dy);
                if !self.world.map.walkable(p) {
                    continue;
                }
                let taken = (0..self.bodies.len()).any(|k| k != i && self.bodies[k].inside.is_none() && tile_of(self.bodies[k].x, self.bodies[k].y) == p);
                if taken {
                    continue;
                }
                let d = here.steps_to(p);
                if best.is_none_or(|(bd, _)| d < bd) && self.pathfinder.find(&self.world.map, here, p).is_some() {
                    best = Some((d, p));
                }
            }
        }
        if let Some((_, target)) = best {
            self.plan(i, place, target);
            if let Some(w) = &mut self.walkers[i] {
                w.face = Some(player);
            }
        }
    }

    /// Evening relief: three or more people together in the tavern or the square each lose a little tension.
    fn relief(&mut self) {
        self.settle_all();
        let mut eased = false;
        for pi in 0..self.world.places.len() {
            let place = self.world.places[pi].clone();
            if !matches!(place.kind, world::PlaceKind::Tavern | world::PlaceKind::Square) {
                continue;
            }
            let here: Vec<usize> = (0..self.bodies.len())
                .filter(|&k| {
                    let b = self.bodies[k];
                    if place.indoor {
                        b.inside == Some(place.id)
                    } else {
                        let t = tile_of(b.x, b.y);
                        b.inside.is_none()
                            && t.x >= place.corner.x - 1
                            && t.x <= place.corner.x + place.width
                            && t.y >= place.corner.y - 1
                            && t.y <= place.corner.y + place.height
                    }
                })
                .collect();
            if here.len() >= 3 {
                let mut mood_eased = false;
                if self.last_incident_day != Some(self.now.day()) && !eased {
                    eased = true;
                    mood_eased = true;
                    let m = self.mood;
                    let rest = self.rest_target();
                    let down = |v: Unit, r: Unit| v.saturating_sub(pct(MOOD_RELIEF)).max(r.min(v));
                    self.mood = Tension {
                        anxiety: down(m.anxiety, rest.anxiety),
                        irritability: down(m.irritability, rest.irritability),
                        suspicion: down(m.suspicion, rest.suspicion),
                    };
                }
                self.emit(Happening::Relief { place: place.id, count: here.len().min(255) as u8, mood: mood_eased });
                for k in here {
                    self.relieve(k, pct(4));
                    self.emit(Happening::Eased { who: PersonId(k as u32), place: place.id });
                }
            }
        }
    }
}
