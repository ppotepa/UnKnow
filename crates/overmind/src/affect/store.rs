//! The side store of a relation (`Extra`), the whole store of what is felt, its encoding, and what a relation does over time.

use super::*;

/// The part of a `Relation` that `world::social::Relation` does not hold.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Extra {
    pub respect: Fx,
    pub resentment: Unit,
    pub obligation: Fx,
    pub reliability: Fx,
    /// The 2S6 parts, kept per pair since 2S2.
    pub fear: Unit,
    pub hostility: Unit,
    pub dependency: Unit,
    pub shared: u16,
    pub last_met: u32,
}

impl Extra {
    pub const NONE: Extra = Extra {
        respect: Fx::ZERO,
        resentment: Unit::ZERO,
        obligation: Fx::ZERO,
        reliability: Fx::ZERO,
        fear: Unit::ZERO,
        hostility: Unit::ZERO,
        dependency: Unit::ZERO,
        shared: 0,
        last_met: 0,
    };

    /// Lets `minutes` pass: fear, hostility, dependency and resentment fade, the rest stays.
    pub(super) fn recover(&mut self, minutes: u32) {
        let mut r = Relation { fear: self.fear, hostility: self.hostility, dependency: self.dependency, resentment: self.resentment, ..Relation::stranger() };
        r.recover(minutes);
        (self.fear, self.hostility, self.dependency, self.resentment) = (r.fear, r.hostility, r.dependency, r.resentment);
    }
}

pub(super) fn points_fx(p: i32) -> Fx {
    Fx(p * 65536 / 100)
}

/// `Fx` to points, rounded half away from zero.
pub(super) fn fx_points(f: Fx) -> i32 {
    let v = f.0 as i64 * 100;
    ((v + if v >= 0 { 32768 } else { -32768 }) / 65536) as i32
}

/// The assembled relation: the points of `base` as `Fx`, and the side store.
pub fn assemble_relation(base: world::Relation, x: &Extra) -> Relation {
    Relation {
        familiarity: Unit::from_percent(base.familiarity.min(100)),
        trust: points_fx(base.trust as i32),
        liking: points_fx(base.liking as i32),
        respect: x.respect,
        resentment: x.resentment,
        obligation: x.obligation,
        reliability: x.reliability,
        fear: x.fear,
        hostility: x.hostility,
        dependency: x.dependency,
        shared: x.shared,
        last_met: x.last_met,
    }
}

/// Everybody's `Feelings` and the side store of relations; present only when affect is on.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AffectStore {
    pub feelings: Vec<Feelings>,
    pub(super) extra: BTreeMap<(u32, u32), Extra>,
    /// The latest game minute the town has told the store (0 = none yet). It dates events that
    /// come undated, and is in no digest.
    pub(super) clock: u32,
}

impl AffectStore {
    /// Everyone at rest.
    pub fn new(people: &[Temperament]) -> AffectStore {
        AffectStore { feelings: people.iter().map(Feelings::rest).collect(), extra: BTreeMap::new(), clock: 0 }
    }

    /// Tells the store the game time; it keeps the latest minute (never 0 once told).
    pub fn set_clock(&mut self, now: kernel::GameTime) {
        self.clock = self.clock.max(((now.0 / kernel::GameTime::MINUTE).min(u64::from(u32::MAX - 1)) as u32).max(1));
    }

    /// True when `who` holds a fear, hostility or dependency that has not faded.
    pub fn relations_stirred(&self, who: PersonId) -> bool {
        self.extra.range((who.0, 0)..=(who.0, u32::MAX)).any(|(_, x)| x.fear != Unit::ZERO || x.hostility != Unit::ZERO || x.dependency != Unit::ZERO || x.resentment != Unit::ZERO)
    }

    /// Lets `minutes` pass for the fear, hostility and dependency `who` holds toward others.
    pub fn recover_relations(&mut self, who: PersonId, minutes: u32) {
        for (_, x) in self.extra.range_mut((who.0, 0)..=(who.0, u32::MAX)) {
            x.recover(minutes);
        }
    }

    /// The side fields of one relation.
    pub fn extra(&self, me: PersonId, other: PersonId) -> Extra {
        self.extra.get(&(me.0, other.0)).copied().unwrap_or(Extra::NONE)
    }

    /// How `me` holds `other`: the town's relation and the side store, assembled.
    pub fn view(&self, minds: &Minds, me: PersonId, other: PersonId) -> Relation {
        assemble_relation(minds.relation(me, other), &self.extra(me, other))
    }

    /// Takes one appraisal for `who`: the tension axes are changed in `tension`, the rest in
    /// `Feelings`; if `toward` is a real other person and the event is social, the relation
    /// moves too (points to `minds`, the rest to the side store).
    pub fn feel(&mut self, minds: &mut Minds, temper: &Temperament, who: PersonId, a: &Appraisal, toward: Option<PersonId>, tension: &mut Tension) {
        let n = self.feelings.len();
        if who.index() >= n {
            return;
        }
        let toward = toward.filter(|o| o.index() < n && *o != who);
        let before = toward.map(|o| self.view(minds, who, o));
        let dated = Appraisal { at: if a.at == 0 { self.clock } else { a.at }, ..*a };
        let (d, rd) = appraise(&dated, before.as_ref(), temper);
        let mut af = Affect::assemble(*tension, &self.feelings[who.index()]);
        af.apply(&d);
        *tension = af.tension_axes();
        self.feelings[who.index()] = af.feelings();
        if let (Some(o), Some(before), Some(rd)) = (toward, before, rd) {
            let mut after = before;
            after.apply(&rd);
            let pts = |f: Fx| fx_points(f);
            let fam = |u: Unit| (u.0 as i32 * 100 + 32767) / 65535;
            minds.adjust(who, o, (fam(after.familiarity) - fam(before.familiarity)) as i16, (pts(after.liking) - pts(before.liking)) as i16, (pts(after.trust) - pts(before.trust)) as i16);
            let x = Extra {
                respect: after.respect,
                resentment: after.resentment,
                obligation: after.obligation,
                reliability: after.reliability,
                fear: after.fear,
                hostility: after.hostility,
                dependency: after.dependency,
                shared: after.shared,
                last_met: after.last_met,
            };
            if x == Extra::NONE {
                self.extra.remove(&(who.0, o.0));
            } else {
                self.extra.insert((who.0, o.0), x);
            }
        }
    }

    pub fn hash_into(&self, h: &mut Hash64) {
        // Version 2 (2S2): the relation's fear, hostility, dependency, shared events and last meeting.
        h.u32(2).u64(self.feelings.len() as u64);
        for f in &self.feelings {
            f.digest(h);
        }
        h.u64(self.extra.len() as u64);
        for (&(a, b), x) in &self.extra {
            h.u32(a).u32(b).i32(x.respect.0).u16(x.resentment.0).i32(x.obligation.0).i32(x.reliability.0);
            h.u16(x.fear.0).u16(x.hostility.0).u16(x.dependency.0).u16(x.shared).u32(x.last_met);
        }
    }

    /// Fixed layout, little endian: a `u32` count and that many `Feelings`, then a `u32` count
    /// and that many (holder, toward, respect, resentment, obligation, reliability).
    ///
    /// Version 2 (2S2) starts with `ENCODING_V2`, then the clock, and its records carry twelve
    /// bytes more: fear, hostility, dependency, shared events (`u16` each), last meeting (`u32`).
    /// Version 1 starts straight with the count; it still loads, the new parts at rest.
    pub fn encode(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(&ENCODING_V2.to_le_bytes());
        out.extend_from_slice(&self.clock.to_le_bytes());
        out.extend_from_slice(&(self.feelings.len() as u32).to_le_bytes());
        for f in &self.feelings {
            f.encode(out);
        }
        out.extend_from_slice(&(self.extra.len() as u32).to_le_bytes());
        for (&(a, b), x) in &self.extra {
            for v in [a, b] {
                out.extend_from_slice(&v.to_le_bytes());
            }
            out.extend_from_slice(&x.respect.0.to_le_bytes());
            out.extend_from_slice(&x.resentment.0.to_le_bytes());
            out.extend_from_slice(&x.obligation.0.to_le_bytes());
            out.extend_from_slice(&x.reliability.0.to_le_bytes());
            for v in [x.fear.0, x.hostility.0, x.dependency.0, x.shared] {
                out.extend_from_slice(&v.to_le_bytes());
            }
            out.extend_from_slice(&x.last_met.to_le_bytes());
        }
    }

    /// Reads what `encode` wrote; `None` if short, out of range, or not in key order.
    pub fn decode(b: &[u8]) -> Option<AffectStore> {
        let u32_at = |k: usize| b.get(k..k + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]));
        let v2 = u32_at(0)? == ENCODING_V2;
        let (clock, mut at) = if v2 { (u32_at(4)?, 8) } else { (0, 0) };
        let n = u32_at(at)? as usize;
        at += 4;
        let mut feelings = Vec::new();
        for _ in 0..n {
            let (f, used) = Feelings::decode(b.get(at..)?)?;
            feelings.push(f);
            at += used;
        }
        let m = u32_at(at)? as usize;
        at += 4;
        let mut extra = BTreeMap::new();
        let mut last = None;
        for _ in 0..m {
            let size = if v2 { 34 } else { 22 };
            let rec = b.get(at..at + size)?;
            let w = |k: usize| u32::from_le_bytes([rec[k], rec[k + 1], rec[k + 2], rec[k + 3]]);
            let key = (w(0), w(4));
            if last.is_some_and(|l| l >= key) {
                return None;
            }
            last = Some(key);
            let (respect, obligation, reliability) = (Fx(w(8) as i32), Fx(w(14) as i32), Fx(w(18) as i32));
            let resentment = Unit(u16::from_le_bytes([rec[12], rec[13]]));
            if [respect, obligation, reliability].iter().any(|v| v.abs() > Fx::ONE) {
                return None;
            }
            let mut x = Extra { respect, resentment, obligation, reliability, ..Extra::NONE };
            if v2 {
                let h = |k: usize| u16::from_le_bytes([rec[k], rec[k + 1]]);
                (x.fear, x.hostility, x.dependency, x.shared, x.last_met) = (Unit(h(22)), Unit(h(24)), Unit(h(26)), h(28), w(30));
            }
            extra.insert(key, x);
            at += size;
        }
        (at == b.len()).then_some(AffectStore { feelings, extra, clock })
    }
}

/// Starts the version 2 encoding of an `AffectStore`; no version 1 count can be this large.
pub(super) const ENCODING_V2: u32 = 0xFFFF_FF02;

/// Half-life in minutes of fear toward someone: it fades within a few hours.
pub const FEAR_HALF_LIFE: u32 = 240;

/// Half-life in minutes of hostility: it lingers, about a week to halve.
pub const HOSTILITY_HALF_LIFE: u32 = 10_080;

/// Half-life in minutes of dependency: the pace of the food need, which rises 25 points a
/// day in the living town, so reliance on a supplier fades in about a day.
pub const DEPENDENCY_HALF_LIFE: u32 = 1_440;

/// Half-life in minutes of resentment: a grudge outlasts hostility, about a month to halve. Before
/// W10 it never faded, which the quarrels of the town (an insult each) turned into grudges for good.
pub const RESENTMENT_HALF_LIFE: u32 = 43_200;

/// Distances this small (of 65535) snap to zero, as `SNAP` does for the channels.
pub(super) const RELATION_SNAP: i64 = 64;

impl Relation {
    /// Someone never met: nothing known, nothing owed.
    pub fn stranger() -> Relation {
        Relation {
            familiarity: Unit::ZERO,
            trust: Fx::ZERO,
            liking: Fx::ZERO,
            respect: Fx::ZERO,
            resentment: Unit::ZERO,
            obligation: Fx::ZERO,
            reliability: Fx::ZERO,
            fear: Unit::ZERO,
            hostility: Unit::ZERO,
            dependency: Unit::ZERO,
            shared: 0,
            last_met: 0,
        }
    }

    /// Adds a change, clamping every part to its range.
    pub fn apply(&mut self, d: &RelationDelta) {
        self.familiarity = unit_add(self.familiarity, d.familiarity);
        self.trust = fx_add(self.trust, d.trust, NEG1, Fx::ONE);
        self.liking = fx_add(self.liking, d.liking, NEG1, Fx::ONE);
        self.respect = fx_add(self.respect, d.respect, NEG1, Fx::ONE);
        self.resentment = unit_add(self.resentment, d.resentment);
        self.obligation = fx_add(self.obligation, d.obligation, NEG1, Fx::ONE);
        self.reliability = fx_add(self.reliability, d.reliability, NEG1, Fx::ONE);
        self.fear = unit_add(self.fear, d.fear);
        self.hostility = unit_add(self.hostility, d.hostility);
        self.dependency = unit_add(self.dependency, d.dependency);
        self.shared = self.shared.saturating_add(d.shared);
        if let Some(m) = d.last_met {
            self.last_met = self.last_met.max(m);
        }
    }

    /// Lets `minutes` pass: fear, hostility and dependency move toward zero, each with its own
    /// half-life. Shared events and the last meeting do not decay. Never overshoots.
    pub fn recover(&mut self, minutes: u32) {
        if minutes == 0 {
            return;
        }
        self.fear = decay_part(self.fear, minutes, FEAR_HALF_LIFE);
        self.hostility = decay_part(self.hostility, minutes, HOSTILITY_HALF_LIFE);
        self.dependency = decay_part(self.dependency, minutes, DEPENDENCY_HALF_LIFE);
        self.resentment = decay_part(self.resentment, minutes, RESENTMENT_HALF_LIFE);
    }

    /// Hashes every part, the fear, hostility, dependency, shared events and last meeting of
    /// 2S2 included (they are read by speech now).
    pub fn digest(&self, h: &mut Hash64) {
        h.u16(self.familiarity.0).i32(self.trust.0).i32(self.liking.0).i32(self.respect.0);
        h.u16(self.resentment.0).i32(self.obligation.0).i32(self.reliability.0);
        h.u16(self.fear.0).u16(self.hostility.0).u16(self.dependency.0).u16(self.shared).u32(self.last_met);
    }
}

/// Decays one relation part toward zero by the rule of `Affect::recover`: it always makes
/// progress, and a remainder under `RELATION_SNAP` is zero.
pub(super) fn decay_part(v: Unit, minutes: u32, half_life: u32) -> Unit {
    let d = decay_toward(v, Unit::ZERO, minutes as u64, half_life as u64);
    let d = if d == v && v != Unit::ZERO { v.toward(Unit::ZERO, Unit(1)) } else { d };
    if (d.0 as i64) < RELATION_SNAP {
        Unit::ZERO
    } else {
        d
    }
}
