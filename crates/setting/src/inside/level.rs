//! A level of a building as a world of solids: what stands still, and what lives by itself (leaves, lids, flames).

mod light;

use super::furnish::{leaf, partition, shown, sizes, stairs, walls};
use crate::plan::{turn_of, way_from, House, Span, Town, HATCH_RIM};
use crate::solids::{extent, top_at, Fit, Freedom};
use crate::things::{foot, solid_for};
use crate::{Floor, Lies, Lying, Part, Pick, Season, Spot};
use scenery::kinds::kind_of;
use scenery::plan::round_wells;
use scenery::rooms::Block;
use scenery::scene::{solid_of, window_lamps, FLICKER};
use scenery::usable::{parts_of, usable};
use solid::math::{add, app, fixed, ry, RAD, V3};
use solid::tex::{rough, Rough};
use solid::{Kit, Lamp, Mesh, Stuff, Take, Val, World};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use world::built::{Building, FixtureKind, OpeningKind, RoomUse, Side};
use kernel::PlaceId;
use light::borrowed;

/// The number of the first thing of a level in its worlds; smaller ones are people.
pub(crate) const BASE: i32 = 1 << 24;
/// A dark room larger than this, in square metres, has two lanterns.
const WIDE_ROOM: f64 = 18.0;

/// How far each part stands open and whether it burns, where something was said of it.
pub(crate) type States = BTreeMap<Part, (f64, bool)>;

/// So many fitted solids of a level are kept.
const KEPT: usize = 400;

/// Fitted solids by their thing and description, those used least recently the first to go.
#[derive(Default)]
struct Meshes {
    /// Each solid with the count of the use that was its last.
    by_key: HashMap<String, (u64, Arc<Mesh>)>,
    used: u64,
    /// How many solids had to be made.
    misses: u64,
}
impl Meshes {
    fn get(&mut self, key: &str) -> Option<Arc<Mesh>> {
        self.used += 1;
        let (last, mesh) = self.by_key.get_mut(key)?;
        *last = self.used;
        Some(mesh.clone())
    }
    /// Keeps a solid that had to be made.
    fn put(&mut self, key: String, mesh: Arc<Mesh>) {
        self.misses += 1;
        if self.by_key.len() >= KEPT && !self.by_key.contains_key(&key) {
            let old = self.by_key.iter().min_by_key(|(_, (last, _))| *last).map(|(k, _)| k.clone());
            old.and_then(|k| self.by_key.remove(&k));
        }
        self.used += 1;
        self.by_key.insert(key, (self.used, mesh));
    }
}

/// What one thing puts into a world at a moment, ready to be taken.
type Pieces = Arc<Vec<(Arc<Mesh>, Take)>>;

/// The pieces of a thing for one state of it, by the step of the flicker.
#[derive(Default)]
struct Slot {
    state: Vec<u64>,
    steps: [Option<Pieces>; 8],
}

/// Nothing that is only kept can be left half changed by a panic.
fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What a thing of a level is to the game.
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum What {
    /// The house, its cellar, the ground outside, a lantern on the wall.
    Shell,
    /// An inner wall of a level; its leaves by the name of their part, with their openings.
    Wall { level: i8, leaves: Vec<(String, usize)> },
    Fixture { level: i8, fixture: usize },
    Loose(u32),
}

/// One solid of a level.
#[derive(Clone)]
pub(crate) struct Thing {
    /// Its description; `Null` for one that has no kind.
    pub d: Val,
    /// As it is while nothing is said of it, in its own metres.
    pub mesh: Arc<Mesh>,
    pub at: V3,
    pub turn: f64,
    pub fit: Fit,
    pub what: What,
}

/// A level of a building, ready to be shown.
#[derive(Clone)]
pub(crate) struct Level {
    pub place: PlaceId,
    pub nr: i8,
    pub house: Arc<House>,
    pub things: Vec<Thing>,
    /// The first of `things` that is loose.
    loose: usize,
    /// The light of the windows.
    windows: Vec<Lamp>,
    /// Solids of what lives, by thing, part and state.
    kept: Arc<Mutex<Meshes>>,
    /// What each of `things` last put into a world, so that a picture only looks it up.
    slots: Arc<Mutex<Vec<Slot>>>,
}

/// How a thing is as it was last said: shut and burning until something is said.
fn state(states: &States, part: Part) -> (f64, bool) {
    states.get(&part).copied().unwrap_or((0.0, true))
}
/// Whether the whole solid of a kind changes when it is opened.
fn lidded(d: &Val) -> bool {
    matches!(d.s("kind"), "chest" | "cupboard")
}
/// Whether a kind flickers as a whole while it burns.
fn flickers(d: &Val) -> bool {
    kind_of(d.s("kind")).is_some_and(|k| k.parts.is_none() && k.range.iter().any(|r| r.key == "flicker"))
}

impl Level {
    /// Everything on a level that does not depend on the moment. `None` where the plan has no such level.
    pub fn new(town: &Town, house: Arc<House>, nr: i8, lying: &[Lying]) -> Option<Level> {
        let b = town.building(house.place)?;
        let level = b.level(nr)?;
        let mut out = Level { place: house.place, nr, house: house.clone(), things: Vec::new(), loose: 0, windows: Vec::new(), kept: Default::default(), slots: Default::default() };
        out.shell(town, b);
        out.ways(town, b);
        let own = |f: &world::built::Fixture| level.room_at((f.floor.x0 + f.floor.x1) / 2, (f.floor.y0 + f.floor.y1) / 2);
        // a room without a fire has a candle on a table, or a lantern on a wall; the lights of an altar do not reach far
        let hot = |k: FixtureKind| matches!(k, FixtureKind::Hearth | FixtureKind::Forge | FixtureKind::Oven);
        let mut lit: Vec<bool> = (0..level.rooms.len()).map(|r| level.fixtures.iter().any(|f| hot(f.kind) && own(f) == Some(r))).collect();
        for (i, f) in level.fixtures.iter().enumerate() {
            if matches!(f.kind, FixtureKind::Stairs | FixtureKind::Hatch) {
                continue;
            }
            let carries = matches!(f.kind, FixtureKind::Table | FixtureKind::Counter);
            let light = carries && own(f).is_some_and(|r| !std::mem::replace(&mut lit[r], true));
            let (d, free) = shown(town, &house, b, level, f, light);
            let [x, z] = town.span(f.floor).mid();
            out.put(d, [x, house.floor(nr), z], turn_of(f.facing), Some((sizes(town, f), free)), What::Fixture { level: nr, fixture: i });
        }
        for (room, _) in lit.iter().enumerate().filter(|(_, lit)| !**lit) {
            let r = town.span(level.rooms[room].cells.in_units());
            for _ in 0..if r.wide() * r.deep() > WIDE_ROOM { 2 } else { 1 } {
                out.lantern(town, level, room);
            }
        }
        if let Ok(n) = usize::try_from(nr) {
            out.windows = window_lamps(&house.plan, n).into_iter().map(|l| Lamp { p: add(house.at, app(&ry(house.turn * RAD), l.p)), ..l }).collect();
            out.windows.extend(borrowed(town, level, house.floor(nr)));
        }
        out.loose = out.things.len();
        out.lay(town, lying);
        Some(out)
    }

    /// Adds a solid of a kind; `floor`: the floor it is brought onto.
    fn put(&mut self, d: Val, at: V3, turn: f64, floor: Option<([f64; 2], Freedom)>, what: What) {
        let Some(mesh) = solid_of(&d) else { return };
        let fit = match (floor, extent(&mesh)) {
            (Some((size, free)), Some((lo, hi))) => Fit::onto(lo, hi, size, free),
            _ => Fit::default(),
        };
        let mesh = if fit == Fit::default() { mesh } else { Arc::new(fit.of(&mesh, [0.0; 3], 0.0)) };
        self.things.push(Thing { d, mesh, at, turn, fit, what });
    }
    /// The house, the ground round it, its cellar and all its inner walls.
    fn shell(&mut self, town: &Town, b: &Building) {
        let house = self.house.clone();
        let mut mesh = house.mesh(Season::Summer);
        // the rooms bring their own fires
        mesh.lamps.clear();
        let mut shell = |mesh: Mesh, at: V3, turn: f64| self.things.push(Thing { d: Val::Null, mesh: Arc::new(mesh), at, turn, fit: Fit::default(), what: What::Shell });
        shell(mesh, house.at, house.turn);
        shell(ground(&house), house.at, house.turn);
        shell(shafts(&house), house.at, house.turn);
        if let Some(c) = house.cellar {
            let [x, z] = c.inner.mid();
            let mut d = Val::map();
            d.set("kind", "cellar").set("seed", house.d.n("seed")).set("house", house.d.n("seed")).set("walls", house.d.s("walls")).set("wealth", house.d.n("wealth")).set("age", house.d.n("age"));
            d.set("wide", fixed(c.inner.wide(), 3)).set("deep", fixed(c.inner.deep(), 3)).set("high", c.high).set("floor", if house.plan.rich > 0.5 { "flags" } else { "earth" }).set("damp", 20.0 + (town.roll(house.place, 9) * 50.0).floor());
            if let Some(w) = house.plan.wells.iter().find(|w| w.storey == 0) {
                let s = house.world_span(&Span { x0: w.x0, x1: w.x1, z0: w.z0, z1: w.z1 });
                let mut well = Val::map();
                well.set("x0", s.x0 - x).set("x1", s.x1 - x).set("z0", s.z0 - z).set("z1", s.z1 - z);
                d.set("well", well);
            }
            self.put(d, [x, c.y, z], 0.0, None, What::Shell);
        }
        for l in &b.levels {
            for w in walls(l) {
                let p = partition(town, &house, l, &w);
                self.put(p.d, [p.mid[0], house.floor(l.nr), p.mid[1]], p.turn, None, What::Wall { level: l.nr, leaves: p.leaves });
            }
        }
    }
    /// The stairs and hatches of the whole house, each once, standing on the lower level or in the floor of the upper.
    fn ways(&mut self, town: &Town, b: &Building) {
        let house = self.house.clone();
        for l in &b.links {
            let Some((i, f)) = way_from(b, l.high.0, l.high.1) else { continue };
            let (low, high) = (house.floor(l.low.0), house.floor(l.high.0));
            let [x, z] = town.span(f.floor).mid();
            let turn = turn_of(f.facing);
            // on a level that has it, it is that level's fixture
            let here = b.level(self.nr).and_then(|own| own.fixtures.iter().position(|q| q.floor == f.floor && q.kind == f.kind)).map(|n| (self.nr, n));
            let (level, fixture) = here.filter(|_| [l.low.0, l.high.0].contains(&self.nr)).unwrap_or((l.high.0, i));
            let what = What::Fixture { level, fixture };
            if f.kind == FixtureKind::Stairs {
                let Some(on) = b.level(l.low.0) else { continue };
                self.put(stairs(town, &house, on, f, high - low), [x, low, z], turn, Some((sizes(town, f), Freedom { grow: 1.0, ..Freedom::default() })), what);
            } else {
                let [a, deep] = sizes(town, f);
                let mut d = Val::map();
                d.set("kind", "hatch").set("seed", f64::from(f.seed) + 1.0).set("wide", fixed(a - 2.0 * HATCH_RIM, 3)).set("long", fixed(deep - 2.0 * HATCH_RIM, 3));
                d.set("drop", fixed(high - low, 3)).set("age", house.d.n("age")).set("open", 0.0);
                self.put(d, [x, high, z], turn, None, what);
            }
        }
    }
    /// Puts the loose things of this level where they lie; those before are gone.
    pub fn lay(&mut self, town: &Town, all: &[Lying]) {
        self.things.truncate(self.loose);
        // the numbers of the loose things mean other things now, and a copy of this level keeps its own
        self.slots = Default::default();
        let own = |place: PlaceId, level: i8| place == self.place && level == self.nr;
        let floor = self.house.floor(self.nr);
        // what lies lowest first, so that what is on it finds its top
        let mut mine: Vec<(usize, &Lying, Lies)> = Vec::new();
        for t in all {
            let Some((at, under)) = foot(all, t) else { continue };
            let here = match at {
                Lies::Floor(Spot { floor: Floor::In { place, level }, .. }) | Lies::OnFixture { place, level, .. } => own(place, level),
                _ => false,
            };
            if here {
                mine.push((under.len(), t, at));
            }
        }
        mine.sort_by_key(|(depth, t, _)| (*depth, t.id));
        let mut on: HashMap<usize, usize> = HashMap::new();
        for (_, t, at) in mine {
            let d = solid_for(t);
            let turn = f64::from(t.id.wrapping_mul(47) % 360);
            let place = match t.lies {
                Lies::Floor(s) => Some(town.metres(s)),
                Lies::OnFixture { fixture, .. } => {
                    let n = on.entry(fixture).or_default();
                    *n += 1;
                    self.slot(fixture, *n - 1)
                }
                // in the middle of what it lies on
                Lies::OnThing(id) => self.things.iter().find(|q| q.what == What::Loose(id)).map(|q| [q.at[0], q.at[1] + top_at(&q.mesh, 0.0, 0.0, 2.0).unwrap_or(0.0), q.at[2]]),
                Lies::Tile(_) => None,
            };
            let place = place.or(match at {
                Lies::Floor(s) => Some(town.metres(s)),
                _ => None,
            });
            if let Some(p) = place {
                self.put(d, [p[0], p[1].max(floor), p[2]], turn, None, What::Loose(t.id));
            }
        }
    }
    /// The `n`-th place on top of a fixture of this level: the evenest first.
    fn slot(&self, fixture: usize, n: usize) -> Option<V3> {
        let wanted = What::Fixture { level: self.nr, fixture };
        let t = self.things.iter().find(|t| t.what == wanted)?;
        let (lo, hi) = extent(&t.mesh)?;
        // of tall things with boards one lies at the height of a hand
        let most = if hi[1] > 1.4 && !t.d.is("kind", "cupboard") { 1.4 } else { 9.0 };
        let mut places: Vec<(f64, V3)> = Vec::new();
        for (i, u) in [0.5, 0.25, 0.75, 0.38, 0.62, 0.14, 0.86].into_iter().enumerate() {
            for (j, w) in [0.62, 0.36].into_iter().enumerate() {
                let (x, z) = (lo[0] + (hi[0] - lo[0]) * u, lo[2] + (hi[2] - lo[2]) * w);
                let tops: Vec<f64> = [[0.0, 0.0], [0.07, 0.0], [-0.07, 0.0], [0.0, 0.07], [0.0, -0.07]].iter().map(|q| top_at(&t.mesh, x + q[0], z + q[1], most).unwrap_or(0.0)).collect();
                let (a, b) = tops.iter().fold((9.0_f64, 0.0_f64), |(a, b), y| (a.min(*y), b.max(*y)));
                places.push((b - a + (i + j) as f64 * 0.004 + if b < 0.2 { 9.0 } else { 0.0 }, [x, b, z]));
            }
        }
        places.sort_by(|a, b| a.0.total_cmp(&b.0));
        let p = places[n % places.len()].1;
        Some(add(t.at, app(&ry(t.turn * RAD), p)))
    }

    /// The description of a thing as the states say it is: lit or not, open or not.
    fn now(&self, t: &Thing, states: &States) -> Val {
        let mut d = t.d.clone();
        if let Some(part) = self.part_of(t) {
            let (open, burning) = state(states, part);
            if lidded(&d) {
                d.set("open", fixed(open, 2));
            }
            if !burning {
                if d.is("light", "candle") {
                    d.set("light", "none");
                } else if kind_of(d.s("kind")).is_some_and(|k| k.choose.iter().any(|c| c.key == "lit")) {
                    d.set("lit", "no");
                }
            }
        }
        d
    }
    /// The part of the game a fixture is.
    fn part_of(&self, t: &Thing) -> Option<Part> {
        match t.what {
            What::Fixture { level, fixture } => Some(Part::Fixture { place: self.place, level, fixture }),
            _ => None,
        }
    }
    /// What of the states the still picture depends on: another word asks for another picture.
    pub fn still_key(&self, states: &States) -> String {
        let mut out = String::new();
        for (i, t) in self.things.iter().enumerate() {
            if i >= self.loose {
                out += &format!("{i}:{}@{:?}{};", t.d.write(), t.at, t.turn);
            } else if let Some(part) = self.part_of(t) {
                let (open, burning) = state(states, part);
                if lidded(&t.d) && open > 0.0 {
                    out += &format!("{i}:open;");
                }
                if !burning {
                    out += &format!("{i}:out;");
                }
            }
        }
        out
    }

    /// The solid of a description brought onto the floor of its thing, made once.
    fn fitted(&self, i: usize, t: &Thing, d: &Val, at: V3, turn: f64) -> Option<Arc<Mesh>> {
        let key = format!("{i}{}", d.write());
        if let Some(m) = lock(&self.kept).get(&key) {
            return Some(m);
        }
        // made without the lock: the painter's thread and the game's both come here
        let m = Arc::new(t.fit.of(&*solid_of(d)?, at, turn));
        lock(&self.kept).put(key, m.clone());
        Some(m)
    }
    fn take(&self, i: usize, t: &Thing, part: &str, quiet: bool, useful: bool) -> Take {
        Take { at: t.at, turn: t.turn, thing: BASE + i as i32, part: part.to_string(), quiet, useful, ..Take::default() }
    }

    /// What stands still: everything but leaves, lids and flames, whose light stays.
    pub fn still(&self, states: &States) -> World {
        let mut w = World::new();
        let mut later: Vec<(usize, Arc<Mesh>, bool)> = Vec::new();
        for (i, t) in self.things.iter().enumerate() {
            if t.d.is_null() {
                let ground = i == 1;
                w.take(&t.mesh, &Take { ground, ..self.take(i, t, "", false, false) });
                continue;
            }
            let d = self.now(t, states);
            let live = d.n("open") > 0.0 && lidded(&d) || flickers(&d) && !d.is("lit", "no");
            let mesh = if d == t.d { Some(t.mesh.clone()) } else { self.fitted(i, t, &d, [0.0; 3], 0.0) };
            let Some(mesh) = mesh else { continue };
            if live || usable(&d) {
                later.push((i, mesh, live));
            } else {
                w.take(&mesh, &self.take(i, t, "", false, false));
            }
            for p in self.parts(t, &d) {
                // flames and leaves are drawn as they are at the moment; a fire that is out lies still
                let burns = p.d.is("kind", "fire") && !p.d.is("lit", "no");
                if p.d.is("kind", "fire") {
                    later.extend(self.fitted(i, t, &p.d, p.at, p.turn).map(|m| (i, m, burns)));
                }
            }
        }
        w.lamps.extend(self.windows.iter().copied());
        for (i, mesh, live) in later {
            let set = self.take(i, &self.things[i], "", false, true);
            if live {
                w.take_lamps(&mesh, &set);
            } else {
                w.take(&mesh, &set);
            }
        }
        w
    }
    /// Takes what lives into a world as it is at a moment (`clock` in seconds). A thing whose state and step of the
    /// flicker were seen before is only looked up.
    pub fn live(&self, states: &States, clock: f64, w: &mut World) {
        let tick = (clock * FLICKER).floor();
        let mut found: Vec<(usize, usize, Option<Pieces>)> = Vec::with_capacity(self.things.len());
        let mut state_now = Vec::new();
        {
            let mut slots = lock(&self.slots);
            slots.resize_with(self.things.len(), Slot::default);
            for (i, t) in self.things.iter().enumerate() {
                // of what has no kind only the house has something that lives: its front door
                if t.d.is_null() && i != 0 {
                    continue;
                }
                let step = if t.d.is_null() { 0 } else { (tick + i as f64 * 3.0).rem_euclid(8.0) as usize };
                self.state_of(t, states, &mut state_now);
                let slot = &mut slots[i];
                if slot.state != state_now {
                    *slot = Slot { state: state_now.clone(), ..Slot::default() };
                }
                found.push((i, step, slot.steps[step].clone()));
            }
        }
        for (i, step, known) in found {
            let pieces = known.unwrap_or_else(|| {
                // made without the lock: the painter's thread and the game's both come here
                let made = Arc::new(self.pieces(i, states, step));
                self.state_of(&self.things[i], states, &mut state_now);
                let slot = &mut lock(&self.slots)[i];
                if slot.state == state_now {
                    slot.steps[step] = Some(made.clone());
                }
                made
            });
            for (mesh, take) in pieces.iter() {
                w.take(mesh, take);
            }
        }
    }
    /// The numbers of the states that what a thing puts into a world depends on.
    fn state_of(&self, t: &Thing, states: &States, out: &mut Vec<u64>) {
        out.clear();
        let door = |level: i8, opening: usize| state(states, Part::Door { place: self.place, level, opening }).0.to_bits();
        match &t.what {
            _ if t.d.is_null() => out.push(door(0, self.house.door)),
            What::Wall { level, leaves } if *level == self.nr => out.extend(leaves.iter().map(|(_, opening)| door(*level, *opening))),
            _ => {
                if let Some(part) = self.part_of(t) {
                    let (open, burning) = state(states, part);
                    out.extend([open.to_bits(), u64::from(burning)]);
                }
            }
        }
    }
    /// What a thing puts into a world as the states say it is, at a step of the flicker.
    fn pieces(&self, i: usize, states: &States, step: usize) -> Vec<(Arc<Mesh>, Take)> {
        let t = &self.things[i];
        if t.d.is_null() {
            return self.front_door(states);
        }
        let mut out = Vec::new();
        let mut d = self.now(t, states);
        let burns = !d.is("lit", "no");
        if burns {
            d.set("flicker", step as f64);
        }
        if lidded(&d) && d.n("open") > 0.0 || burns && flickers(&d) {
            d.remove(if lidded(&d) { "flicker" } else { "" });
            if let Some(m) = self.fitted(i, t, &d, [0.0; 3], 0.0) {
                out.push((without_lamps(&m), self.take(i, t, "", flickers(&d), true)));
            }
        }
        for mut p in self.parts(t, &d) {
            let fire = p.d.is("kind", "fire");
            if fire && p.d.is("lit", "no") {
                continue;
            }
            match &t.what {
                What::Wall { level, leaves } => {
                    let Some((_, opening)) = leaves.iter().find(|(name, _)| *name == p.name).filter(|_| *level == self.nr) else { continue };
                    let (open, _) = state(states, Part::Door { place: self.place, level: *level, opening: *opening });
                    p.d.set("open", fixed(open, 2));
                }
                What::Fixture { .. } if !fire => {
                    p.d.set("open", fixed(self.part_of(t).map_or(0.0, |q| state(states, q).0), 2));
                }
                _ => {}
            }
            if let Some(m) = self.fitted(i, t, &p.d, p.at, p.turn) {
                out.push((without_lamps(&m), self.take(i, t, &p.name, fire, true)));
            }
        }
        out
    }
    fn front_door(&self, states: &States) -> Vec<(Arc<Mesh>, Take)> {
        let (open, _) = state(states, Part::Door { place: self.place, level: 0, opening: self.house.door });
        let leaves = self.house.leaves(fixed(open, 2)).into_iter();
        leaves.filter_map(|(d, at, turn)| Some((solid_of(&d)?, Take { at, turn, thing: BASE, part: "door".to_string(), useful: true, ..Take::default() }))).collect()
    }
    /// The parts of a thing that live by themselves, each with its name and its place in the metres of the thing.
    fn parts(&self, _t: &Thing, d: &Val) -> Vec<PartOf> {
        parts_of(d)
            .into_iter()
            .map(|mut d| {
                let name = d.remove("name").text().unwrap_or("").to_string();
                let (at, turn) = (d.remove("at").row(), d.remove("turn").num_or(0.0));
                PartOf { name, at, turn, d }
            })
            .collect()
    }

    /// What a thing of this level's worlds is to the game.
    pub fn pick(&self, thing: i32, part: &str) -> Option<Pick> {
        let i = usize::try_from(thing - BASE).ok()?;
        let place = self.place;
        match &self.things.get(i)?.what {
            What::Shell if i == 0 && part == "door" => Some(Pick::Door { place, level: 0, opening: self.house.door }),
            What::Shell => None,
            What::Wall { level, leaves } => leaves.iter().find(|(name, _)| name == part).map(|(_, opening)| Pick::Door { place, level: *level, opening: *opening }),
            What::Fixture { level, fixture } => Some(Pick::Fixture { place, level: *level, fixture: *fixture, part: part.to_string() }),
            What::Loose(id) => Some(Pick::Thing(*id)),
        }
    }

    /// What a thing of this level's worlds shows.
    pub fn what(&self, thing: i32) -> Option<&What> {
        usize::try_from(thing - BASE).ok().and_then(|i| self.things.get(i)).map(|t| &t.what)
    }
    /// For each lump of a world of this level whether it is a wall of the house or in it.
    pub fn walls(&self, world: &World) -> Arc<[bool]> {
        world.lumps.iter().map(|l| matches!(self.what(l.thing), Some(What::Shell | What::Wall { .. }))).collect()
    }
    /// Whether a thing is the house or its cellar.
    pub fn is_shell(&self, thing: i32) -> bool {
        self.what(thing) == Some(&What::Shell)
    }

    /// The boxes the fixtures and lanterns of a level take, heights over its floor, for the cameras: their floor in the plan, as
    /// high as their solid. Stairs count to the ceiling.
    pub fn blocks(&self, town: &Town, level: &world::built::Level) -> Vec<Block> {
        let mut out = Vec::new();
        for (i, f) in level.fixtures.iter().enumerate().filter(|(_, f)| f.kind.in_the_way()) {
            let s = town.span(f.floor);
            let mine = What::Fixture { level: level.nr, fixture: i };
            let solid = self.things.iter().find(|t| t.what == mine);
            let high = match f.kind {
                FixtureKind::Stairs => self.house.high(level.nr),
                FixtureKind::Hatch => 0.05,
                _ => solid.and_then(|t| extent(&t.mesh)).map_or(1.0, |(_, hi)| hi[1]),
            };
            let kind = solid.and_then(|t| kind_of(t.d.s("kind"))).map_or("", |k| k.name);
            out.push(Block { x0: s.x0, x1: s.x1, z0: s.z0, z1: s.z1, y0: 0.0, y1: high, kind, x: s.mid()[0], z: s.mid()[1], ..Block::default() });
        }
        // the lanterns
        for t in self.things.iter().filter(|t| t.d.is("kind", "wallLamp")) {
            let ([x, _, z], r) = (t.at, 0.45);
            out.push(Block { x0: x - r, x1: x + r, z0: z - r, z1: z + r, y0: 1.6, y1: 2.3, kind: "wallLamp", x, z, on_wall: true, ..Block::default() });
        }
        out
    }
    /// The floor the open leaves of a level's doorways stand over.
    pub fn swings(&self, town: &Town, level: &world::built::Level) -> Vec<Span> {
        let mut out = Vec::new();
        for (i, o) in level.openings.iter().enumerate().filter(|(_, o)| o.kind == OpeningKind::Door) {
            let s = town.span(o.cells.in_units());
            let into = match o.out {
                Some(side) => Some(side.back()),
                None => self.things.iter().find(|t| matches!(&t.what, What::Wall { level: nr, leaves } if *nr == level.nr && leaves.iter().any(|(_, w)| *w == i))).and_then(|t| Side::ALL.into_iter().find(|q| turn_of(q.back()) == t.turn)),
            };
            if let Some(into) = into {
                let (a, b) = (leaf(town, o.cells, into, true), leaf(town, o.cells, into, false));
                out.push(Span { x0: a.x0.min(b.x0).min(s.x0), x1: a.x1.max(b.x1).max(s.x1), z0: a.z0.min(b.z0).min(s.z0), z1: a.z1.max(b.z1).max(s.z1) });
            }
        }
        out
    }
    /// What draws the eye in a room, heights over the floor, each with its worth: its fires and its windows.
    pub fn bright(&self, town: &Town, level: &world::built::Level, room: usize) -> Vec<(V3, f64)> {
        let r = &level.rooms[room];
        let mut out = Vec::new();
        for f in &level.fixtures {
            let worth = match f.kind {
                FixtureKind::Hearth | FixtureKind::Forge | FixtureKind::Oven | FixtureKind::Altar => 1.5,
                FixtureKind::Counter | FixtureKind::Bed => 0.8,
                _ => continue,
            };
            if r.cells.in_units().holds((f.floor.x0 + f.floor.x1) / 2, (f.floor.y0 + f.floor.y1) / 2) {
                let [x, z] = town.span(f.floor).mid();
                out.push(([x, 0.7, z], worth));
            }
        }
        for o in level.openings.iter().filter(|o| o.beside(r)) {
            let [x, z] = town.span(o.cells.in_units()).mid();
            out.push(([x, 1.3, z], if o.kind == OpeningKind::Window { 1.0 } else { 0.5 }));
        }
        if matches!(r.purpose, RoomUse::Hall) {
            out.extend(level.fixtures_of(FixtureKind::Stairs).map(|(_, f)| town.span(f.floor).mid()).map(|[x, z]| ([x, 1.0, z], 1.0)));
        }
        out
    }
}
struct PartOf {
    name: String,
    at: V3,
    turn: f64,
    d: Val,
}
/// What moves gives no light of its own: the light of its lamps stays in the still world.
fn without_lamps(m: &Arc<Mesh>) -> Arc<Mesh> {
    if m.lamps.is_empty() {
        return m.clone();
    }
    Arc::new(Mesh { lamps: Vec::new(), ..(**m).clone() })
}

/// The boards round a way down, between the ceiling of the cellar and the floor over it, in the house's own metres.
/// Where the way reaches over the wall of a smaller cellar, that wall steps back behind it down to the ground.
fn shafts(house: &House) -> Mesh {
    let mut k = Kit::new();
    let Some(cellar) = house.cellar else { return k.mesh };
    let board = k.mat("#5a4430", Stuff::Wood, rough(Rough { size: 0.4, much: 0.15, seed: 5.0 }));
    let stone = k.mat("#5d5850", Stuff::Stone, rough(Rough { size: 0.4, much: 0.2, seed: 6.0 }));
    // the four sides of a box, seen from its middle; one of them may be left open
    let mut sides = |s: &Span, m: usize, [y0, y1]: [f64; 2], open: Option<usize>| {
        let c = [[s.x0, s.z0], [s.x1, s.z0], [s.x1, s.z1], [s.x0, s.z1]];
        for n in (0..4).filter(|n| Some(*n) != open) {
            let (a, b) = (c[n], c[(n + 1) % 4]);
            k.face("shaft", m, &[[a[0], y0, a[1]], [b[0], y0, b[1]], [b[0], y1, b[1]], [a[0], y1, a[1]]], None);
        }
        if open.is_some() {
            k.face("shaft", m, &[[s.x0, y0, s.z1], [s.x1, y0, s.z1], [s.x1, y0, s.z0], [s.x0, y0, s.z0]], None);
        }
    };
    let inner = house.local_span(&cellar.inner);
    for w in house.plan.wells.iter().filter(|w| w.storey == 0) {
        let s = Span { x0: w.x0, x1: w.x1, z0: w.z0, z1: w.z1 }.within(-0.005);
        sides(&s, board, [-0.05, house.floor(0) - 0.01], None);
        let over = [Span { z0: inner.z1, ..s }, Span { z1: inner.z0, ..s }, Span { x0: inner.x1, ..s }, Span { x1: inner.x0, ..s }];
        for (q, open) in over.iter().zip([0, 2, 3, 1]).filter(|(q, _)| q.wide() > 0.01 && q.deep() > 0.01) {
            sides(q, stone, [cellar.y, 0.0], Some(open));
        }
    }
    k.mesh
}

/// The ground round a house as one sees it through an open door: trodden earth. In the house's own metres.
fn ground(house: &House) -> Mesh {
    let mut k = Kit::new();
    let earth = k.mat("#7a6a50", Stuff::Earth, rough(Rough { size: 0.3, much: 0.2, seed: 3.0 }));
    let (w, d) = (house.plan.w / 2.0 - 0.02, house.plan.d / 2.0 - 0.02);
    let hole = scenery::plan::Well { storey: 0, x0: -w, x1: w, z0: -d, z1: d };
    for [x0, x1, z0, z1] in round_wells([-w - 14.0, w + 14.0, -d - 14.0, d + 14.0], &[hole]) {
        let pts = [[x0, 0.0, z1], [x1, 0.0, z1], [x1, 0.0, z0], [x0, 0.0, z0]];
        k.face("ground", earth, &pts, Some(&pts.map(|p| [p[0], p[2]])));
    }
    k.mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::house_of;

    #[test]
    fn a_picture_at_a_moment_seen_before_makes_nothing() {
        let world = genesis::generate(&world::Params { seed: 1, ..world::Params::default() });
        let town = Town::of(&world);
        let tavern = world.places.iter().find(|p| p.kind == world::PlaceKind::Tavern).expect("a tavern").id;
        let house = Arc::new(house_of(&town, tavern).expect("a house"));
        let level = Level::new(&town, house.clone(), 0, &[]).expect("a level");
        let taken = |states: &States, clock: f64| {
            let mut w = World::new();
            level.live(states, clock, &mut w);
            (w.lumps.len(), w.bytes())
        };
        let shut = States::new();
        let first = taken(&shut, 0.3);
        let made = lock(&level.kept).misses;
        assert_eq!(taken(&shut, 0.3), first);
        assert_eq!(lock(&level.kept).misses, made);
        // the front door swings and is shut again: nothing of the room is made anew
        let door = Part::Door { place: tavern, level: 0, opening: house.door };
        for n in 1..=10 {
            taken(&States::from([(door, (f64::from(n) / 10.0, true))]), 0.3);
        }
        assert_eq!(taken(&shut, 0.3), first);
        assert_eq!(lock(&level.kept).misses, made);
    }

    #[test]
    fn the_solid_used_least_recently_goes_first() {
        let mut meshes = Meshes::default();
        for n in 0..KEPT {
            meshes.put(n.to_string(), Arc::new(Mesh::default()));
        }
        assert!(meshes.get("0").is_some());
        meshes.put("one more".to_string(), Arc::new(Mesh::default()));
        assert!(meshes.get("0").is_some() && meshes.get("1").is_none());
        assert_eq!(meshes.misses, KEPT as u64 + 1);
    }
}
