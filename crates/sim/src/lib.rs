//! Everything that changes: where people are, what they feel, what time it is.
#![forbid(unsafe_code)]

mod path;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, VecDeque};

use kernel::{chance, decay_toward, draw_below, stream, GameTime, Hash64, PersonId, PlaceId, Unit};
use world::{Activity, Pos, Tension, World};

use path::{bfs, center, hash_pos, spot, tile_of};

/// Game seconds a person needs to cross one tile.
const STEP_SECONDS: u32 = 20;
/// Seconds between contact passes.
const CONTACT_EVERY: u64 = 5 * GameTime::MINUTE;
/// Seconds between mood updates.
const MOOD_EVERY: u64 = 10 * GameTime::MINUTE;
/// Largest shift of a slot start, in seconds, either way.
const SLOT_JITTER: i64 = 15 * 60;
/// Radius of a shock, in tiles.
const SHOCK_RADIUS: i32 = 12;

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
    Incident { day: u64, n: u64 },
    Relief { day: u64 },
}

#[derive(Clone, Debug)]
struct Walker {
    from: Pos,
    path: VecDeque<Pos>,
    progress: u32,
    place: PlaceId,
}

/// The running simulation of one world.
#[derive(Clone, Debug)]
pub struct Sim {
    world: World,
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
    out: Vec<Happening>,
}

fn lerp_t(a: Tension, b: Tension, t: Unit) -> Tension {
    Tension {
        anxiety: a.anxiety.lerp(b.anxiety, t),
        irritability: a.irritability.lerp(b.irritability, t),
        suspicion: a.suspicion.lerp(b.suspicion, t),
    }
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
    /// Starts at 06:00 on day 0 with everybody where their routine puts them.
    pub fn new(world: World) -> Sim {
        let start = 6 * GameTime::HOUR;
        let n = world.people.len();
        let mut bodies = Vec::with_capacity(n);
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
            bodies.push(Body { x, y, facing: Facing::Down, inside, moving: false, activity: slot.activity });
        }
        let mut mood = Tension::ZERO;
        if n > 0 {
            let sum = |f: fn(&Tension) -> Unit| {
                (world.people.iter().map(|p| f(&p.rest).0 as u64).sum::<u64>() / n as u64) as u16
            };
            mood = Tension {
                anxiety: Unit(sum(|t| t.anxiety)),
                irritability: Unit(sum(|t| t.irritability)),
                suspicion: Unit(sum(|t| t.suspicion)),
            };
        }
        let mut sim = Sim {
            tension: world.people.iter().map(|p| p.rest).collect(),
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
            world,
        };
        sim.push(start + CONTACT_EVERY, Event::Contact);
        sim.push(start + MOOD_EVERY, Event::Mood);
        sim.schedule_incident(0, 0);
        sim.push(20 * GameTime::HOUR, Event::Relief { day: 0 });
        for who in 0..n {
            let routine = &sim.world.people[who].routine;
            let mut first = None;
            'find: for day in 0..2u64 {
                for (idx, s) in routine.iter().enumerate() {
                    if day * GameTime::DAY + s.minute as u64 * 60 > start {
                        first = Some((day, idx));
                        break 'find;
                    }
                }
            }
            let (day, idx) = first.unwrap_or((1, 0));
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

    /// The bodies of all people, indexed by `PersonId`.
    pub fn bodies(&self) -> &[Body] {
        &self.bodies
    }

    /// A person's tension right now.
    pub fn tension(&self, who: PersonId) -> Tension {
        self.evaluate(who.index(), self.now.0)
    }

    /// The locality's mood: the mind of the place.
    pub fn mood(&self) -> Tension {
        self.mood
    }

    /// Tells the simulation where the player stands, in tiles. A stranger nearby raises suspicion a little.
    pub fn set_player(&mut self, at: Pos) {
        self.player = Some(at);
    }

    /// Advances game time by this many seconds, processing every due event in order.
    pub fn advance(&mut self, seconds: u32) {
        for _ in 0..seconds {
            self.now = self.now.plus(1);
            self.run_due();
            self.step_walkers();
        }
    }

    /// Moves the happenings collected since the last call into `out`.
    pub fn drain(&mut self, out: &mut Vec<Happening>) {
        out.append(&mut self.out);
    }

    /// Something happens at a tile. Nearby people are hit harder than distant ones.
    pub fn shock(&mut self, kind: ShockKind, at: Pos, strength: Unit) {
        self.settle_all();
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
            let gain = strength.mul(falloff).mul(pct(40).lerp(Unit::ONE, neuro));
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
            if gain >= pct(25) {
                self.out.push(Happening::Startle { who: PersonId(i as u32) });
            }
        }
        let share = strength.mul(pct(30));
        let m = &mut self.mood;
        m.anxiety = m.anxiety.saturating_add(share.mul(pct(40)));
        match kind {
            ShockKind::Fright => m.anxiety = m.anxiety.saturating_add(share),
            ShockKind::Insult => m.irritability = m.irritability.saturating_add(share),
            ShockKind::Theft => m.suspicion = m.suspicion.saturating_add(share),
        }
    }

    /// A hash of the whole changing state, for determinism tests.
    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        h.u64(self.now.0).u64(self.seq);
        for (i, b) in self.bodies.iter().enumerate() {
            h.i32(b.x).i32(b.y).u8(b.facing as u8).u8(b.moving as u8).u8(b.activity as u8);
            h.u32(b.inside.map_or(u32::MAX, |p| p.0));
            match &self.walkers[i] {
                None => {
                    h.u8(0);
                }
                Some(w) => {
                    h.u8(1).u32(w.progress).u32(w.place.0);
                    hash_pos(&mut h, w.from);
                    for p in &w.path {
                        hash_pos(&mut h, *p);
                    }
                }
            }
            let t = self.tension[i];
            h.u16(t.anxiety.0).u16(t.irritability.0).u16(t.suspicion.0).u64(self.stamp[i]);
        }
        h.u16(self.mood.anxiety.0).u16(self.mood.irritability.0).u16(self.mood.suspicion.0);
        for ((t, s), e) in &self.queue {
            h.u64(*t).u64(*s);
            match e {
                Event::Slot { who, day, idx } => h.u8(1).u32(*who).u64(*day).u32(*idx),
                Event::Contact => h.u8(2),
                Event::Mood => h.u8(3),
                Event::Incident { day, n } => h.u8(4).u64(*day).u64(*n),
                Event::Relief { day } => h.u8(5).u64(*day),
            };
        }
        for t in &self.last_quarrel {
            h.u64(*t);
        }
        for ((a, b), t) in &self.last_talk {
            h.u32(*a).u32(*b).u64(*t);
        }
        if let Some(p) = self.player {
            hash_pos(&mut h, p);
        }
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
                Event::Incident { day, n } => self.incident(day, n),
                Event::Relief { day } => {
                    self.relief();
                    self.push((day + 1) * GameTime::DAY + 20 * GameTime::HOUR, Event::Relief { day: day + 1 });
                }
            }
        }
    }

    fn slot_starts(&mut self, who: u32, day: u64, idx: u32) {
        let slot = self.world.people[who as usize].routine[idx as usize];
        self.bodies[who as usize].activity = slot.activity;
        let place = self.world.place(slot.place);
        let target = if place.indoor {
            place.entry
        } else {
            spot(&self.world, place, who, day * 1000 + idx as u64)
        };
        self.plan(who as usize, slot.place, target);
        self.schedule_slot(who, day, idx + 1);
    }

    // ----- walking -----

    fn plan(&mut self, i: usize, place: PlaceId, target: Pos) {
        if let Some(w) = &mut self.walkers[i] {
            let front = *w.path.front().expect("a walker always has a next tile");
            if let Some(rest) = bfs(&self.world.map, front, target) {
                w.path = std::iter::once(front).chain(rest).collect();
                w.place = place;
            }
            return;
        }
        let b = self.bodies[i];
        let start = tile_of(b.x, b.y);
        let Some(path) = bfs(&self.world.map, start, target) else { return };
        if path.is_empty() {
            self.arrive(i, place);
            return;
        }
        let first = path[0];
        let b = &mut self.bodies[i];
        b.inside = None;
        b.moving = true;
        b.facing = facing_of(first.x - start.x, first.y - start.y, b.facing);
        self.walkers[i] = Some(Walker { from: start, path: path.into(), progress: 0, place });
    }

    fn arrive(&mut self, i: usize, place: PlaceId) {
        let p = self.world.place(place);
        let b = &mut self.bodies[i];
        b.moving = false;
        if p.indoor {
            b.inside = Some(place);
        }
    }

    fn step_walkers(&mut self) {
        for i in 0..self.walkers.len() {
            let Some(mut w) = self.walkers[i].take() else { continue };
            w.progress += 1;
            if w.progress >= STEP_SECONDS {
                w.from = w.path.pop_front().expect("a walker always has a next tile");
                w.progress = 0;
            }
            let (cx, cy) = center(w.from);
            let b = &mut self.bodies[i];
            let Some(&next) = w.path.front() else {
                b.x = cx;
                b.y = cy;
                self.arrive(i, w.place);
                continue;
            };
            let (dx, dy) = (next.x - w.from.x, next.y - w.from.y);
            let off = (256 * w.progress / STEP_SECONDS) as i32;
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
        lerp_t(self.world.people[i].rest, self.mood, pct(25))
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
        self.mood = lerp_t(self.mood, target, pct(5));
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
                    self.last_talk.insert(key, now);
                    self.out.push(Happening::Talk { a, b, heated: true });
                } else if chance(seed, stream::TALK, i as u64, j as u64, now * 2 + 1, talk) {
                    if pi.warmth >= Unit::HALF && pj.warmth >= Unit::HALF {
                        for k in [i, j] {
                            self.relieve(k, pct(2));
                        }
                    }
                    self.last_talk.insert(key, now);
                    self.out.push(Happening::Talk { a, b, heated: false });
                }
            }
        }
        if let Some(player) = self.player {
            let (px, py) = center(player);
            for i in 0..n {
                let b = self.bodies[i];
                if b.inside.is_none() && dist2(b.x, b.y, px, py) <= 3 * 256 * 3 * 256 {
                    let open = self.world.people[i].temperament.openness;
                    let gain = pct(3).mul(open.complement());
                    let t = &mut self.tension[i];
                    t.suspicion = t.suspicion.saturating_add(gain);
                }
            }
        }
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

    /// Queues the next spontaneous incident one or two days after `day`, at a daytime moment.
    fn schedule_incident(&mut self, day: u64, n: u64) {
        let seed = self.world.params.seed;
        let next = if n == 0 { day } else { day + 1 + draw_below(seed, stream::AFFECT, n, 0, 1, 2) as u64 };
        let secs = 7 * GameTime::HOUR + draw_below(seed, stream::AFFECT, n, 1, 1, 8 * 3600) as u64;
        let t = (next * GameTime::DAY + secs).max(self.now.0);
        self.push(t, Event::Incident { day: next, n: n + 1 });
    }

    fn incident(&mut self, day: u64, n: u64) {
        let seed = self.world.params.seed;
        let outdoors: Vec<usize> = (0..self.bodies.len()).filter(|&i| self.bodies[i].inside.is_none()).collect();
        if !outdoors.is_empty() {
            let who = outdoors[draw_below(seed, stream::AFFECT, n, 2, 1, outdoors.len() as u32) as usize];
            let kind = match draw_below(seed, stream::AFFECT, n, 3, 1, 3) {
                0 => ShockKind::Fright,
                1 => ShockKind::Insult,
                _ => ShockKind::Theft,
            };
            let strength = pct(40).lerp(pct(90), kernel::draw_unit(seed, stream::AFFECT, n, 4, 1));
            let b = self.bodies[who];
            let at = tile_of(b.x, b.y);
            self.out.push(Happening::Incident { kind, at });
            self.shock(kind, at, strength);
        } else {
            self.push(self.now.0 + 1800, Event::Incident { day, n });
            return;
        }
        self.schedule_incident(day, n);
    }

    /// Evening relief: three or more people together in the tavern or the square each lose a little tension.
    fn relief(&mut self) {
        self.settle_all();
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
                for k in here {
                    self.relieve(k, pct(4));
                }
            }
        }
    }
}
