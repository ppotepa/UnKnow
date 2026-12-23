//! Affect: one authoritative feeling state per person, directed relations between people,
//! and the appraisal of events that moves both.
//!
//! These are simulation design variables, not a psychological model. The channel list, the
//! weights and the half-lives below are tuned for a town that reads as alive; they claim no
//! more than that.
//!
//! # State
//! * **Channels**: sixteen transient feelings, each a `Unit`. Several may be high at once
//!   (mixed feelings are allowed). Each decays toward a temperament baseline at its own rate.
//! * **Mood**: `valence` and `control` in -1..1 and `arousal` in 0..1. They move slowly.
//! * **Relation**: what one person holds toward one other: familiarity, trust, liking,
//!   respect, resentment, obligation and reliability. Liking and resentment are separate, so
//!   a close friend can be liked and resented in the same hour.
//!
//! # Old tension as a projection
//! `world::Tension` is exactly a view of the channels:
//! * `anxiety` is the `Anxiety` channel;
//! * `suspicion` is the `Suspicion` channel;
//! * `irritability` is the larger of `Frustration` and `Anger`.
//!
//! `from_tension` stores irritability in `Frustration` and leaves `Anger` at zero, so
//! `from_tension(t).tension() == t` holds exactly while nothing else has changed.
//! Mood is seeded from the tension level but is not part of the projection.
//!
//! # Where each part lives in the running town (packet E1)
//! No channel is stored twice. The three tension axes stay authoritative in `sim`; every other
//! part of an `Affect` lives in a per-person [`Feelings`] in `Society::affect`:
//!
//! | `Affect` part | stored in |
//! |---|---|
//! | `Anxiety`, `Suspicion` | `sim` tension, axes anxiety and suspicion |
//! | `Frustration` | `sim` tension, axis irritability |
//! | `Anger` | `Feelings` (the old tension reads irritability as the larger of Frustration and Anger; the sim axis holds Frustration only, so an assembled view may show more irritability than `sim` when Anger is the larger) |
//! | Joy, Relief, Hope, Gratitude, Pride, Fear, Surprise, Sadness, Shame, Guilt, Interest, Boredom | `Feelings` |
//! | `valence`, `arousal`, `control` | `Feelings` |
//!
//! `Affect::assemble(tension, &feelings)` builds the full state on demand and
//! `Affect::feelings` / `Affect::tension_axes` split it back. An appraisal is applied to the
//! assembled state and split: the tension axes go to `sim` through `set_tension`, the rest to
//! `Feelings`. Likewise `world::social::Relation` (familiarity, liking, trust, in points) stays
//! authoritative for what it holds; [`Extra`] holds the rest of `Relation` (respect,
//! resentment, obligation, reliability, and since 2S2 fear, hostility, dependency, shared
//! events and the last meeting) in a side store keyed by (holder, toward), and
//! `AffectStore::view` assembles the two. Points map to `Fx` as `points / 100`. All of this is
//! off unless `Society::enable_affect` was called; then nothing here is stored or hashed.
//!
//! The store keeps the latest game minute it was told (`AffectStore::set_clock`, set by an
//! exchange and by `apply`); an event that comes undated is dated by it, and a meeting sets
//! `last_met`. Fear, hostility and dependency fade with `Society::recover_feelings`; a person who
//! holds any is `stirred`, so the hourly recovery reaches them.
//!
//! # Gates
//! `expression`, `willing_to_talk`, `interrupt_threshold` and `patience` read the state:
//! anger, frustration, fear and sadness lower willingness and patience and make a person
//! interrupt sooner (a lower threshold); joy, interest and gratitude do the opposite.

use kernel::fx::{decay_toward, Fx, Unit};
use kernel::hash::Hash64;
use kernel::id::PersonId;
use know::Minds;
use std::collections::BTreeMap;
use world::{Temperament, Tension};
mod feelings;
pub use feelings::{OWN, FEELINGS, Feelings};
mod store;
pub use store::{AffectStore, Extra, assemble_relation, FEAR_HALF_LIFE, HOSTILITY_HALF_LIFE, DEPENDENCY_HALF_LIFE, RESENTMENT_HALF_LIFE};
mod appraisal;
use appraisal::{NEG1, q, pct, unit_add, fx_add};
pub use appraisal::{appraise, social_appraisal, social_appraisal_at};

/// The number of channels.
pub const CHANNELS: usize = 16;

/// One transient feeling.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Channel {
    Joy,
    Relief,
    Hope,
    Gratitude,
    Pride,
    Fear,
    Anxiety,
    Suspicion,
    Surprise,
    Sadness,
    Frustration,
    Anger,
    Shame,
    Guilt,
    Interest,
    Boredom,
}

use Channel::*;

fn ix(c: Channel) -> usize {
    c as usize
}

/// A person's feelings now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Affect {
    /// -1 (bad) to 1 (good).
    pub valence: Fx,
    /// 0 (still) to 1 (stirred).
    pub arousal: Fx,
    /// -1 (helpless) to 1 (in command).
    pub control: Fx,
    pub channels: [Unit; CHANNELS],
}

/// What one person holds toward one other. The signed fields are in -1..1.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Relation {
    pub familiarity: Unit,
    pub trust: Fx,
    pub liking: Fx,
    pub respect: Fx,
    pub resentment: Unit,
    pub obligation: Fx,
    pub reliability: Fx,
    /// Fear of the other: threats and attacks. Fades within hours (`FEAR_HALF_LIFE`).
    pub fear: Unit,
    /// Hostility toward the other: insults, thefts, broken promises, attacks. Lingers (`HOSTILITY_HALF_LIFE`).
    pub hostility: Unit,
    /// How much one relies on the other for food, work or coin. Fades at the pace of the need (`DEPENDENCY_HALF_LIFE`).
    pub dependency: Unit,
    /// Events lived together, saturating. Never decays.
    pub shared: u16,
    /// Game minute of the last meeting; 0 = never. A time, not a level: it does not decay.
    pub last_met: u32,
}

/// Who an event is attributed to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Agency {
    Me,
    Other(PersonId),
    Nobody,
}

/// The social meaning of an event, if it has one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Social {
    None,
    Gift,
    Help,
    KeptPromise,
    BrokenPromise,
    Insult,
    Threat,
    Loss,
    Lie,
    Praise,
    /// A blow struck by a named person (2S6). Not a threat: the harm is done.
    Attack,
    /// Something taken from the person by a named other (2S6).
    Theft,
    /// The other supplies food, work or coin the person relies on: a meal bought, a wage, a loan (2S6).
    Provision,
    /// The other says they are sorry.
    Apology,
}

/// How an event looks to the one it happens to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Appraisal {
    /// -1 against what the person wants, 1 for it.
    pub congruence: Fx,
    /// 0..1, how unexpected it was.
    pub surprise: Fx,
    /// -1 nothing can be done, 1 fully in hand.
    pub control: Fx,
    /// -1 familiar, 1 new.
    pub novelty: Fx,
    /// 0..1, how sure the person is of what it means.
    pub certainty: Fx,
    pub agency: Agency,
    pub social: Social,
    /// How much it matters.
    pub intensity: Unit,
    /// Game minute of the event, which dates the last meeting; 0 when not known.
    pub at: u32,
}

/// A change to an `Affect`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AffectDelta {
    pub valence: Fx,
    pub arousal: Fx,
    pub control: Fx,
    pub channels: [Fx; CHANNELS],
}

/// A change to a `Relation`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RelationDelta {
    pub familiarity: Fx,
    pub trust: Fx,
    pub liking: Fx,
    pub respect: Fx,
    pub resentment: Fx,
    pub obligation: Fx,
    pub reliability: Fx,
    pub fear: Fx,
    pub hostility: Fx,
    pub dependency: Fx,
    /// Events added to `shared` (1 for an event lived together).
    pub shared: u16,
    /// A meeting at this game minute: `last_met` becomes the later of the two.
    pub last_met: Option<u32>,
}

/// What others can see.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Expression {
    Calm,
    Glad,
    Tense,
    Afraid,
    Angry,
    Sad,
    Curious,
    Ashamed,
}

impl AffectDelta {
    const ZERO: AffectDelta =
        AffectDelta { valence: Fx::ZERO, arousal: Fx::ZERO, control: Fx::ZERO, channels: [Fx::ZERO; CHANNELS] };
}

/// Half-lives in minutes, by channel, before temperament.
const HALF_LIFE: [u32; CHANNELS] = [120, 30, 240, 600, 480, 20, 120, 1440, 5, 720, 90, 60, 1000, 1000, 60, 120];
/// Mood half-life in minutes.
const MOOD_HALF_LIFE: u32 = 2880;
/// Distances this small snap to the rest value, so tiny remainders cannot stall.
const SNAP: i64 = 64;

fn baseline(t: &Temperament) -> [Unit; CHANNELS] {
    let (n, w, o) = (t.neuroticism.to_fx(), t.warmth.to_fx(), t.openness.to_fx());
    let mut b = [Unit::ZERO; CHANNELS];
    b[ix(Joy)] = Unit::from_fx(q(8) + w * q(10));
    b[ix(Hope)] = Unit::from_fx(q(5) + w * q(5));
    b[ix(Anxiety)] = Unit::from_fx(q(5) + n * q(15));
    b[ix(Suspicion)] = Unit::from_fx(q(3) + n * q(5));
    b[ix(Frustration)] = Unit::from_fx(q(3) + n * q(8));
    b[ix(Interest)] = Unit::from_fx(q(10) + o * q(20));
    b[ix(Boredom)] = Unit::from_fx(q(5));
    b
}

fn mood_baseline(t: &Temperament) -> (Fx, Fx, Fx) {
    let (n, w, d) = (t.neuroticism.to_fx(), t.warmth.to_fx(), t.discipline.to_fx());
    ((w - n) * q(25), q(20) + n * q(10), (d - n) * q(25))
}

fn decay_fx(v: Fx, rest: Fx, elapsed: u64, hl: u64) -> Fx {
    let dist = (v.0 as i64 - rest.0 as i64).unsigned_abs() as u128;
    let n = elapsed / hl;
    let rem = (elapsed % hl) as u128;
    let cur = if n >= 40 { 0 } else { (dist >> n) - ((dist >> n) - (dist >> (n + 1))) * rem / hl as u128 } as i64;
    if cur < SNAP {
        return rest;
    }
    Fx(if v.0 >= rest.0 { rest.0 + cur as i32 } else { rest.0 - cur as i32 })
}

impl Affect {
    /// The state that projects to `t`: see the module doc for the mapping.
    pub fn from_tension(t: Tension) -> Affect {
        let mut channels = [Unit::ZERO; CHANNELS];
        channels[ix(Anxiety)] = t.anxiety;
        channels[ix(Frustration)] = t.irritability;
        channels[ix(Suspicion)] = t.suspicion;
        Affect { valence: Fx::ZERO, arousal: t.level().to_fx(), control: Fx::ZERO, channels }
    }

    /// The old tension: anxiety, the larger of frustration and anger, suspicion.
    pub fn tension(&self) -> Tension {
        let c = &self.channels;
        Tension {
            anxiety: c[ix(Anxiety)],
            irritability: Unit(c[ix(Frustration)].0.max(c[ix(Anger)].0)),
            suspicion: c[ix(Suspicion)],
        }
    }

    /// Adds a change, clamping every part to its range.
    pub fn apply(&mut self, d: &AffectDelta) {
        self.valence = fx_add(self.valence, d.valence, NEG1, Fx::ONE);
        self.arousal = fx_add(self.arousal, d.arousal, Fx::ZERO, Fx::ONE);
        self.control = fx_add(self.control, d.control, NEG1, Fx::ONE);
        for i in 0..CHANNELS {
            self.channels[i] = unit_add(self.channels[i], d.channels[i]);
        }
    }

    /// Lets `minutes` pass: every channel moves toward the temperament's baseline with its
    /// own half-life, doubled at most by neuroticism; mood moves slowly. Never overshoots.
    pub fn recover(&mut self, minutes: u32, temper: &Temperament) {
        if minutes == 0 {
            return;
        }
        let base = baseline(temper);
        let slow = 100 + pct(temper.neuroticism) as u64;
        for (i, &b) in base.iter().enumerate() {
            let hl = HALF_LIFE[i] as u64 * slow / 100;
            let v = decay_toward(self.channels[i], b, minutes as u64, hl);
            let cur = self.channels[i];
            // Always make progress, so repeated short steps cannot stall.
            let v = if v == cur && cur != b { cur.toward(b, Unit(1)) } else { v };
            self.channels[i] = if (v.0 as i64 - b.0 as i64).abs() < SNAP { b } else { v };
        }
        let (bv, ba, bc) = mood_baseline(temper);
        let hl = MOOD_HALF_LIFE as u64 * slow / 100;
        self.valence = decay_fx(self.valence, bv, minutes as u64, hl);
        self.arousal = decay_fx(self.arousal, ba, minutes as u64, hl);
        self.control = decay_fx(self.control, bc, minutes as u64, hl);
    }

    fn ch(&self, c: Channel) -> i32 {
        pct(self.channels[ix(c)])
    }

    /// What a face shows: the strongest group of feelings once it passes 25%, else calm.
    pub fn expression(&self) -> Expression {
        let m = |cs: &[Channel]| cs.iter().map(|&c| self.ch(c)).max().unwrap_or(0);
        let groups = [
            (Expression::Afraid, m(&[Fear])),
            (Expression::Angry, m(&[Anger])),
            (Expression::Sad, m(&[Sadness])),
            (Expression::Ashamed, m(&[Shame, Guilt])),
            (Expression::Tense, m(&[Anxiety, Suspicion, Frustration])),
            (Expression::Glad, m(&[Joy, Gratitude, Pride, Relief])),
            (Expression::Curious, m(&[Interest])),
        ];
        let mut best = (Expression::Calm, 24);
        for (e, v) in groups {
            if v > best.1 {
                best = (e, v);
            }
        }
        best.0
    }

    /// 0..100: how ready the person is to start or keep talking. Falls with anger, fear,
    /// sadness, anxiety, shame and suspicion; rises with joy, interest, gratitude and good mood.
    pub fn willing_to_talk(&self) -> u8 {
        let up = self.ch(Joy) + self.ch(Interest) + self.ch(Gratitude);
        let down = self.ch(Fear) + self.ch(Anxiety) + self.ch(Sadness) + self.ch(Anger) + self.ch(Shame) + self.ch(Suspicion);
        let v = 55 + self.valence.0 * 20 / 65536 + up / 6 - down / 6;
        v.clamp(0, 100) as u8
    }

    /// 0..100: how little it takes for the person to cut in. Lower interrupts sooner.
    /// Falls with anger, frustration, anxiety and arousal; rises with control.
    pub fn interrupt_threshold(&self) -> u8 {
        let hot = self.ch(Anger) + self.ch(Frustration) + self.ch(Anxiety);
        let v = 60 + self.control.0 * 10 / 65536 - hot / 5 - self.arousal.0 * 10 / 65536;
        v.clamp(0, 100) as u8
    }

    /// 0..100: how long the person bears a slow or tiresome talk. Falls with frustration,
    /// anger, boredom and anxiety; rises with a good mood.
    pub fn patience(&self) -> u8 {
        let v = 70 + self.valence.0 * 10 / 65536
            - self.ch(Frustration) * 4 / 10
            - self.ch(Anger) * 3 / 10
            - self.ch(Boredom) * 2 / 10
            - self.ch(Anxiety) / 10;
        v.clamp(0, 100) as u8
    }

    pub fn digest(&self, h: &mut Hash64) {
        h.i32(self.valence.0).i32(self.arousal.0).i32(self.control.0);
        for c in &self.channels {
            h.u16(c.0);
        }
    }

    /// Fixed layout, little endian: three `i32`, then sixteen `u16`.
    pub fn encode(&self, out: &mut Vec<u8>) {
        for v in [self.valence.0, self.arousal.0, self.control.0] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for c in &self.channels {
            out.extend_from_slice(&c.0.to_le_bytes());
        }
    }

    /// Reads what `encode` wrote and the bytes used; `None` if short or out of range.
    pub fn decode(b: &[u8]) -> Option<(Affect, usize)> {
        const LEN: usize = 12 + 2 * CHANNELS;
        if b.len() < LEN {
            return None;
        }
        let i = |k: usize| i32::from_le_bytes([b[k], b[k + 1], b[k + 2], b[k + 3]]);
        let (valence, arousal, control) = (Fx(i(0)), Fx(i(4)), Fx(i(8)));
        if valence.abs() > Fx::ONE || control.abs() > Fx::ONE || arousal < Fx::ZERO || arousal > Fx::ONE {
            return None;
        }
        let mut channels = [Unit::ZERO; CHANNELS];
        for (k, c) in channels.iter_mut().enumerate() {
            *c = Unit(u16::from_le_bytes([b[12 + 2 * k], b[13 + 2 * k]]));
        }
        Some((Affect { valence, arousal, control, channels }, LEN))
    }
}

#[cfg(test)]
mod tests;
