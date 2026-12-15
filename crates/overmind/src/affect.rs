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

const NEG1: Fx = Fx(-65536);

/// A percentage as `Fx` (`q(60)` is 0.6).
fn q(p: i32) -> Fx {
    Fx(p * 65536 / 100)
}

fn pos(x: Fx) -> Fx {
    x.max(Fx::ZERO)
}

fn pct(u: Unit) -> i32 {
    u.0 as i32 * 100 / 65535
}

fn unit_add(u: Unit, d: Fx) -> Unit {
    let v = u.0 as i64 + ((d.0 as i64 * 65535) >> 16);
    Unit(v.clamp(0, 65535) as u16)
}

fn fx_add(v: Fx, d: Fx, lo: Fx, hi: Fx) -> Fx {
    (v + d).clamp(lo, hi)
}

impl AffectDelta {
    const ZERO: AffectDelta =
        AffectDelta { valence: Fx::ZERO, arousal: Fx::ZERO, control: Fx::ZERO, channels: [Fx::ZERO; CHANNELS] };
}

/// Appraises one event for one person. The delta to the person's own state comes first; the
/// change to the person's view of the other comes second, only when a relation is given and
/// the event has a social meaning.
///
/// Negative events hit harder with neuroticism and when the other is resented, and softer
/// when the other is trusted; positive events land better with warmth and worse when the
/// other is resented.
pub fn appraise(a: &Appraisal, toward: Option<&Relation>, temper: &Temperament) -> (AffectDelta, Option<RelationDelta>) {
    let stranger = Relation::stranger();
    let rel = toward.unwrap_or(&stranger);
    let inten = a.intensity.to_fx();
    let neur = temper.neuroticism.to_fx();
    let warm = temper.warmth.to_fx();
    let resent = rel.resentment.to_fx();
    let gain_neg = q(75) + neur * q(50);
    let gain_pos = q(75) + warm * q(50);
    let neg_mod = (Fx::ONE + resent * q(50) - pos(rel.trust) * q(25)).max(q(25));
    let pos_mod = (Fx::ONE - resent * q(60) + pos(rel.liking) * q(25)).max(q(10));
    let cong = a.congruence.clamp(NEG1, Fx::ONE);
    let (p, n) = (pos(cong), pos(-cong));
    let ctl = a.control.clamp(NEG1, Fx::ONE);
    let ctl01 = (ctl + Fx::ONE) * q(50);
    let low = Fx::ONE - ctl01;
    let cert = a.certainty.clamp(Fx::ZERO, Fx::ONE);
    let surp = a.surprise.clamp(Fx::ZERO, Fx::ONE);
    let nov = a.novelty.clamp(NEG1, Fx::ONE);
    let (is_other, is_me) = (matches!(a.agency, Agency::Other(_)), matches!(a.agency, Agency::Me));

    let mut d = AffectDelta::ZERO;
    let mut add = |c: Channel, v: Fx| d.channels[ix(c)] = d.channels[ix(c)] + v;

    // Generic reading of the event, by congruence.
    let ng = n * inten * gain_neg * neg_mod;
    if is_other {
        add(Anger, ng * (q(40) + q(40) * ctl01));
        add(Frustration, ng * q(40));
        add(Fear, ng * low * q(40));
        add(Suspicion, ng * q(20));
    } else if is_me {
        add(Shame, ng * q(40));
        add(Guilt, ng * q(40));
        add(Sadness, ng * q(30));
        add(Frustration, ng * q(20));
    } else {
        add(Sadness, ng * (q(50) + q(30) * low));
        add(Frustration, ng * q(30) * ctl01);
        add(Anxiety, ng * q(30) * low);
    }
    add(Anxiety, ng * (Fx::ONE - cert) * q(40));
    let ps = p * inten * gain_pos * pos_mod;
    add(Joy, ps * q(60));
    add(Relief, ps * surp * q(50));
    add(Hope, ps * (Fx::ONE - cert) * q(30));
    if is_me {
        add(Pride, ps * q(50));
    }
    if is_other {
        add(Gratitude, ps * q(50));
    }
    add(Sadness, -(ps * q(20)));
    add(Anxiety, -(ps * q(20)));
    add(Frustration, -(ps * q(20)));
    add(Surprise, surp * inten * q(80));
    add(Interest, pos(nov) * inten * q(50));
    add(Boredom, pos(-nov) * (Fx::ONE - surp) * inten * q(30));
    add(Boredom, -(pos(nov) * inten * q(30)));

    // The social meaning.
    let sn = inten * gain_neg * neg_mod;
    let sp = inten * gain_pos * pos_mod;
    match a.social {
        Social::None => {}
        Social::Gift => {
            add(Gratitude, sp * q(60));
            add(Joy, sp * q(30));
            add(Suspicion, -(sp * q(10)));
        }
        Social::Help => {
            add(Gratitude, sp * q(50));
            add(Relief, sp * q(30));
        }
        Social::KeptPromise => {
            add(Relief, sp * q(30));
            add(Gratitude, sp * q(20));
            add(Joy, sp * q(20));
        }
        Social::BrokenPromise => {
            add(Sadness, sn * q(50));
            add(Frustration, sn * q(50));
            add(Anger, sn * (q(20) + resent * q(20)));
        }
        Social::Insult => {
            add(Anger, sn * q(80));
            add(Frustration, sn * q(30));
            add(Shame, sn * q(20) * low);
        }
        Social::Threat => {
            add(Fear, sn * q(70));
            add(Anxiety, sn * q(50));
            add(Suspicion, sn * q(30));
            add(Anger, sn * q(10));
        }
        Social::Loss => {
            add(Sadness, sn * q(80));
            add(Anxiety, sn * q(20));
        }
        Social::Lie => {
            add(Anger, sn * q(40));
            add(Suspicion, sn * q(60));
            add(Sadness, sn * q(20));
        }
        Social::Praise => {
            add(Pride, sp * q(60));
            add(Joy, sp * q(30));
            add(Shame, -(sp * q(20)));
        }
        Social::Attack => {
            add(Fear, sn * q(70));
            add(Anger, sn * q(50));
            add(Anxiety, sn * q(30));
        }
        Social::Theft => {
            add(Anger, sn * q(50));
            add(Frustration, sn * q(40));
            add(Suspicion, sn * q(40));
        }
        Social::Provision => {
            add(Gratitude, sp * q(50));
            add(Relief, sp * q(40));
            add(Joy, sp * q(20));
        }
    }
    // Hurt: a negative social act by someone liked and trusted also saddens and surprises.
    if matches!(a.social, Social::BrokenPromise | Social::Insult | Social::Lie | Social::Threat | Social::Attack | Social::Theft) {
        let hurt = pos(rel.liking) * (q(50) + pos(rel.trust) * q(50));
        add(Sadness, sn * hurt * q(40));
        add(Surprise, sn * hurt * q(30));
    }

    // Mood moves slowly.
    d.valence = cong * inten * (if cong < Fx::ZERO { gain_neg } else { gain_pos }) * q(25);
    d.arousal = (cong.abs() + surp) * inten * q(25);
    d.control = ctl * inten * q(12);

    let rd = if toward.is_some() && a.social != Social::None {
        Some(relation_delta(a.social, inten, rel, gain_neg, gain_pos, a.at))
    } else {
        None
    };
    (d, rd)
}

/// The fear, hostility and dependency an event adds, in percent (before the damping and the
/// gain of `relation_delta`). Only these events move the new parts; the rest move none.
fn reliance(s: Social) -> (i32, i32, i32) {
    match s {
        Social::None | Social::Help | Social::KeptPromise | Social::Loss | Social::Lie | Social::Praise => (0, 0, 0),
        // (fear, hostility, dependency)
        Social::Threat => (60, 0, 0),
        Social::Attack => (70, 50, 0),
        Social::Insult => (0, 40, 0),
        Social::Theft => (0, 50, 0),
        Social::BrokenPromise => (0, 30, 0),
        Social::Gift => (0, 0, 30),
        Social::Provision => (0, 0, 40),
    }
}

fn relation_delta(s: Social, inten: Fx, rel: &Relation, gain_neg: Fx, gain_pos: Fx, at: u32) -> RelationDelta {
    // (trust, liking, respect, resentment, obligation, reliability), in percent.
    let (t, l, r, re, o, rl): (i32, i32, i32, i32, i32, i32) = match s {
        Social::None | Social::Loss => (0, 0, 0, 0, 0, 0),
        Social::Gift => (10, 25, 5, 0, 20, 0),
        Social::Help => (15, 20, 15, 0, 25, 5),
        Social::KeptPromise => (25, 5, 10, -10, 0, 30),
        Social::BrokenPromise => (-30, -10, -10, 20, 0, -40),
        Social::Insult => (-10, -30, -15, 30, 0, 0),
        Social::Threat => (-30, -20, 0, 20, 0, 0),
        Social::Lie => (-40, -10, -20, 10, 0, -30),
        Social::Praise => (5, 15, 5, 0, 0, 0),
        Social::Attack => (-40, -30, 0, 30, 0, 0),
        Social::Theft => (-30, -20, -10, 20, 0, -20),
        Social::Provision => (5, 10, 0, 0, 10, 10),
    };
    let (fe, ho, de) = reliance(s);
    let negative = t < 0 || l < 0;
    // Old bonds are sticky, strangers move easily.
    let damp = Fx::ONE - rel.familiarity.to_fx() * q(50);
    let g = if negative { gain_neg * (Fx::ONE + rel.resentment.to_fx() * q(50)) } else { gain_pos };
    let k = inten * damp * g;
    RelationDelta {
        familiarity: inten * q(5) * (Fx::ONE - rel.familiarity.to_fx()),
        trust: k * q(t),
        liking: k * q(l),
        respect: k * q(r),
        resentment: k * q(re),
        obligation: k * q(o),
        reliability: k * q(rl),
        fear: k * q(fe),
        hostility: k * q(ho),
        dependency: k * q(de),
        shared: 1,
        last_met: Some(at),
    }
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

/// The channels `Feelings` holds, in order: all but the three that `sim` tension holds.
pub const OWN: [Channel; FEELINGS] = [Joy, Relief, Hope, Gratitude, Pride, Fear, Surprise, Sadness, Anger, Shame, Guilt, Interest, Boredom];
/// How many channels `Feelings` holds.
pub const FEELINGS: usize = 13;

/// The part of a person's `Affect` that is not tension: mood and thirteen channels.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Feelings {
    pub valence: Fx,
    pub arousal: Fx,
    pub control: Fx,
    pub channels: [Unit; FEELINGS],
}

impl Feelings {
    /// The resting state of a temperament.
    pub fn rest(t: &Temperament) -> Feelings {
        let (valence, arousal, control) = mood_baseline(t);
        let base = baseline(t);
        let mut channels = [Unit::ZERO; FEELINGS];
        for (k, c) in OWN.iter().enumerate() {
            channels[k] = base[ix(*c)];
        }
        Feelings { valence, arousal, control, channels }
    }

    /// One channel.
    pub fn get(&self, c: Channel) -> Unit {
        OWN.iter().position(|o| *o == c).map_or(Unit::ZERO, |k| self.channels[k])
    }

    /// Sets one channel; a channel held by `sim` tension is ignored.
    pub fn set(&mut self, c: Channel, v: Unit) {
        if let Some(k) = OWN.iter().position(|o| *o == c) {
            self.channels[k] = v;
        }
    }

    /// Lets `minutes` pass, as `Affect::recover` does for the same channels.
    pub fn recover(&mut self, minutes: u32, t: &Temperament) {
        let mut a = Affect::assemble(Tension::ZERO, self);
        a.recover(minutes, t);
        *self = a.feelings();
    }

    pub fn digest(&self, h: &mut Hash64) {
        h.i32(self.valence.0).i32(self.arousal.0).i32(self.control.0);
        for c in &self.channels {
            h.u16(c.0);
        }
    }

    /// Fixed layout, little endian: three `i32`, then thirteen `u16`.
    pub fn encode(&self, out: &mut Vec<u8>) {
        for v in [self.valence.0, self.arousal.0, self.control.0] {
            out.extend_from_slice(&v.to_le_bytes());
        }
        for c in &self.channels {
            out.extend_from_slice(&c.0.to_le_bytes());
        }
    }

    /// Reads what `encode` wrote and the bytes used; `None` if short or out of range.
    pub fn decode(b: &[u8]) -> Option<(Feelings, usize)> {
        const LEN: usize = 12 + 2 * FEELINGS;
        if b.len() < LEN {
            return None;
        }
        let i = |k: usize| i32::from_le_bytes([b[k], b[k + 1], b[k + 2], b[k + 3]]);
        let (valence, arousal, control) = (Fx(i(0)), Fx(i(4)), Fx(i(8)));
        if valence.abs() > Fx::ONE || control.abs() > Fx::ONE || arousal < Fx::ZERO || arousal > Fx::ONE {
            return None;
        }
        let mut channels = [Unit::ZERO; FEELINGS];
        for (k, c) in channels.iter_mut().enumerate() {
            *c = Unit(u16::from_le_bytes([b[12 + 2 * k], b[13 + 2 * k]]));
        }
        Some((Feelings { valence, arousal, control, channels }, LEN))
    }
}

impl Affect {
    /// The full state from the tension `sim` holds and the person's `Feelings`.
    pub fn assemble(tension: Tension, f: &Feelings) -> Affect {
        let mut channels = [Unit::ZERO; CHANNELS];
        channels[ix(Anxiety)] = tension.anxiety;
        channels[ix(Frustration)] = tension.irritability;
        channels[ix(Suspicion)] = tension.suspicion;
        for (k, c) in OWN.iter().enumerate() {
            channels[ix(*c)] = f.channels[k];
        }
        Affect { valence: f.valence, arousal: f.arousal, control: f.control, channels }
    }

    /// The `Feelings` part of the state.
    pub fn feelings(&self) -> Feelings {
        let mut channels = [Unit::ZERO; FEELINGS];
        for (k, c) in OWN.iter().enumerate() {
            channels[k] = self.channels[ix(*c)];
        }
        Feelings { valence: self.valence, arousal: self.arousal, control: self.control, channels }
    }

    /// The tension axes as `sim` stores them: anxiety, Frustration as irritability, suspicion.
    pub fn tension_axes(&self) -> Tension {
        Tension {
            anxiety: self.channels[ix(Anxiety)],
            irritability: self.channels[ix(Frustration)],
            suspicion: self.channels[ix(Suspicion)],
        }
    }

    /// One channel in percent, 0 to 100.
    pub fn percent(&self, c: Channel) -> u8 {
        pct(self.channels[ix(c)]) as u8
    }

    /// The two strongest channels, strongest first; ties go to the lower channel.
    pub fn top_two(&self) -> [(Channel, Unit); 2] {
        const ALL: [Channel; CHANNELS] = [Joy, Relief, Hope, Gratitude, Pride, Fear, Anxiety, Suspicion, Surprise, Sadness, Frustration, Anger, Shame, Guilt, Interest, Boredom];
        let mut best = [(Joy, Unit::ZERO); 2];
        let mut order: Vec<(Channel, Unit)> = ALL.iter().map(|&c| (c, self.channels[ix(c)])).collect();
        order.sort_by(|a, b| b.1.cmp(&a.1).then((a.0 as u8).cmp(&(b.0 as u8))));
        best[0] = order[0];
        best[1] = order[1];
        best
    }
}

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
    fn recover(&mut self, minutes: u32) {
        let mut r = Relation { fear: self.fear, hostility: self.hostility, dependency: self.dependency, resentment: self.resentment, ..Relation::stranger() };
        r.recover(minutes);
        (self.fear, self.hostility, self.dependency, self.resentment) = (r.fear, r.hostility, r.dependency, r.resentment);
    }
}

fn points_fx(p: i32) -> Fx {
    Fx(p * 65536 / 100)
}

/// `Fx` to points, rounded half away from zero.
fn fx_points(f: Fx) -> i32 {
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

/// How a social act looks to the one it is done to, with a standard reading per kind.
pub fn social_appraisal(social: Social, by: Option<PersonId>, intensity: Unit) -> Appraisal {
    social_appraisal_at(social, by, intensity, 0)
}

/// `social_appraisal`, dated at game minute `at` (0 leaves the event undated).
pub fn social_appraisal_at(social: Social, by: Option<PersonId>, intensity: Unit, at: u32) -> Appraisal {
    // (congruence, surprise, control) in percent.
    let (cong, surp, ctl): (i32, i32, i32) = match social {
        Social::None => (0, 0, 0),
        Social::Gift => (60, 30, 30),
        Social::Help => (60, 20, 30),
        Social::KeptPromise => (50, 10, 40),
        Social::BrokenPromise => (-60, 40, -20),
        Social::Insult => (-60, 40, 0),
        Social::Threat => (-70, 40, -50),
        Social::Loss => (-70, 50, -40),
        Social::Lie => (-50, 30, -10),
        Social::Praise => (50, 30, 30),
        Social::Attack => (-80, 60, -60),
        Social::Theft => (-60, 50, -40),
        Social::Provision => (50, 10, 30),
    };
    Appraisal {
        congruence: q(cong),
        surprise: q(surp),
        control: q(ctl),
        novelty: Fx::ZERO,
        certainty: q(80),
        agency: by.map_or(Agency::Nobody, Agency::Other),
        social,
        intensity,
        at,
    }
}

/// Everybody's `Feelings` and the side store of relations; present only when affect is on.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct AffectStore {
    pub feelings: Vec<Feelings>,
    extra: BTreeMap<(u32, u32), Extra>,
    /// The latest game minute the town has told the store (0 = none yet). It dates events that
    /// come undated, and is in no digest.
    clock: u32,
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
const ENCODING_V2: u32 = 0xFFFF_FF02;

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
const RELATION_SNAP: i64 = 64;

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
fn decay_part(v: Unit, minutes: u32, half_life: u32) -> Unit {
    let d = decay_toward(v, Unit::ZERO, minutes as u64, half_life as u64);
    let d = if d == v && v != Unit::ZERO { v.toward(Unit::ZERO, Unit(1)) } else { d };
    if (d.0 as i64) < RELATION_SNAP {
        Unit::ZERO
    } else {
        d
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::rng::{draw_unit, stream};

    fn temper(n: u8, w: u8) -> Temperament {
        let p = Unit::from_percent;
        Temperament { openness: p(50), discipline: p(50), sociability: p(50), warmth: p(w), neuroticism: p(n) }
    }

    fn ev(social: Social, cong: i32, agency: Agency) -> Appraisal {
        Appraisal {
            congruence: q(cong),
            surprise: q(30),
            control: Fx::ZERO,
            novelty: Fx::ZERO,
            certainty: q(80),
            agency,
            social,
            intensity: Unit::ONE,
            at: 0,
        }
    }

    const BOB: Agency = Agency::Other(PersonId(2));

    fn friend() -> Relation {
        Relation {
            familiarity: Unit::from_percent(80),
            trust: q(80),
            liking: q(70),
            respect: q(50),
            resentment: Unit::ZERO,
            obligation: Fx::ZERO,
            reliability: q(60),
            ..Relation::stranger()
        }
    }

    fn resented() -> Relation {
        Relation { familiarity: Unit::from_percent(80), trust: q(-20), liking: q(-30), resentment: Unit::from_percent(80), ..Relation::stranger() }
    }

    #[test]
    fn tension_round_trips() {
        for i in 0..1000u64 {
            let t = Tension {
                anxiety: draw_unit(7, stream::AFFECT, i, 0, 0),
                irritability: draw_unit(7, stream::AFFECT, i, 1, 0),
                suspicion: draw_unit(7, stream::AFFECT, i, 2, 0),
            };
            assert_eq!(Affect::from_tension(t).tension(), t);
        }
    }

    #[test]
    fn broken_promise_and_gift() {
        let tp = temper(50, 50);
        let (d, r) = appraise(&ev(Social::BrokenPromise, -60, BOB), Some(&Relation::stranger()), &tp);
        assert!(d.channels[ix(Sadness)] > Fx::ZERO && d.channels[ix(Frustration)] > Fx::ZERO);
        let r = r.unwrap();
        assert!(r.trust < Fx::ZERO && r.reliability < Fx::ZERO);

        let mut rel = Relation::stranger();
        let (d, r) = appraise(&ev(Social::Gift, 60, BOB), Some(&rel), &tp);
        assert!(d.channels[ix(Gratitude)] > Fx::ZERO);
        rel.apply(&r.unwrap());
        assert!(rel.liking > Fx::ZERO && rel.liking < q(30), "one gift buys a little liking only");
    }

    #[test]
    fn relation_and_temperament_change_the_delta() {
        let tp = temper(50, 50);
        let e = ev(Social::Insult, -60, BOB);
        let (a, ra) = appraise(&e, Some(&friend()), &tp);
        let (b, rb) = appraise(&e, Some(&resented()), &tp);
        assert!(b.channels[ix(Anger)] > a.channels[ix(Anger)]);
        assert!(a.channels[ix(Sadness)] > b.channels[ix(Sadness)]);
        assert_ne!(ra, rb);
        let (calm, _) = appraise(&e, Some(&friend()), &temper(10, 50));
        let (jumpy, _) = appraise(&e, Some(&friend()), &temper(90, 50));
        assert!(jumpy.channels[ix(Anger)] > calm.channels[ix(Anger)]);
        let g = ev(Social::Gift, 60, BOB);
        let (cold, rc) = appraise(&g, Some(&friend()), &temper(50, 10));
        let (warm, rw) = appraise(&g, Some(&friend()), &temper(50, 90));
        assert!(warm.channels[ix(Gratitude)] > cold.channels[ix(Gratitude)]);
        assert!(rw.unwrap().liking > rc.unwrap().liking);
    }

    #[test]
    fn mixed_feelings() {
        let tp = temper(50, 50);
        let mut rel = friend();
        let mut af = Affect::from_tension(Tension::ZERO);
        let (d, r) = appraise(&ev(Social::Insult, -80, BOB), Some(&rel), &tp);
        af.apply(&d);
        rel.apply(&r.unwrap());
        assert!(rel.liking > Fx::ZERO, "still liked");
        assert!(af.ch(Anger) >= 40, "anger {}", af.ch(Anger));
    }

    #[test]
    fn recovery_is_monotone_and_complete() {
        let tp = temper(60, 40);
        let base = baseline(&tp);
        let mut af = Affect::from_tension(Tension::ZERO);
        for i in 0..CHANNELS {
            af.channels[i] = if i % 2 == 0 { Unit::ONE } else { Unit::ZERO };
        }
        af.valence = q(-90);
        let mut prev = af;
        for _ in 0..3000 {
            af.recover(60, &tp);
            #[allow(clippy::needless_range_loop)]
            for i in 0..CHANNELS {
                let (p, c, b) = (prev.channels[i].0 as i32, af.channels[i].0 as i32, base[i].0 as i32);
                assert!((c - b).abs() <= (p - b).abs(), "channel {i}");
                assert!((c - b) as i64 * (p - b) as i64 >= 0, "overshoot {i}");
            }
            assert!((af.valence - mood_baseline(&tp).0).abs() <= (prev.valence - mood_baseline(&tp).0).abs());
            prev = af;
        }
        let mut once = Affect::from_tension(Tension::ZERO);
        once.channels = [Unit::ONE; CHANNELS];
        once.recover(1_000_000, &tp);
        assert_eq!(once.channels, base);
        assert_eq!(af.channels, base);
        assert_eq!(once.valence, mood_baseline(&tp).0);
    }

    #[test]
    fn gates_move_in_the_documented_direction() {
        let calm = Affect::from_tension(Tension::ZERO);
        assert_eq!(calm.expression(), Expression::Calm);
        let set = |c: Channel, p: u8| {
            let mut a = calm;
            a.channels[ix(c)] = Unit::from_percent(p);
            a
        };
        let angry = set(Anger, 80);
        assert_eq!(angry.expression(), Expression::Angry);
        assert_eq!(set(Fear, 80).expression(), Expression::Afraid);
        assert_eq!(set(Sadness, 80).expression(), Expression::Sad);
        assert_eq!(set(Joy, 80).expression(), Expression::Glad);
        assert_eq!(set(Shame, 80).expression(), Expression::Ashamed);
        assert_eq!(set(Interest, 80).expression(), Expression::Curious);
        assert_eq!(set(Anxiety, 80).expression(), Expression::Tense);
        assert!(angry.willing_to_talk() < calm.willing_to_talk());
        assert!(angry.interrupt_threshold() < calm.interrupt_threshold());
        assert!(set(Frustration, 80).patience() < calm.patience());
        let glad = set(Joy, 80);
        assert!(glad.willing_to_talk() > calm.willing_to_talk());
        let mut bored = calm;
        bored.channels[ix(Boredom)] = Unit::ONE;
        assert!(bored.patience() < calm.patience());
        for a in [calm, angry, glad, bored] {
            assert!(a.willing_to_talk() <= 100 && a.interrupt_threshold() <= 100 && a.patience() <= 100);
        }
    }

    #[test]
    fn controlled_change_recovers() {
        let tp = temper(50, 50);
        let mut af = Affect::from_tension(Tension::ZERO);
        af.recover(100_000, &tp);
        let rest = af;
        let (d, _) = appraise(&ev(Social::Insult, -80, BOB), None, &tp);
        af.apply(&d);
        assert!(af.willing_to_talk() < rest.willing_to_talk());
        af.recover(100_000, &tp);
        assert_eq!(af, rest);
    }

    #[test]
    fn encode_decode_and_digest() {
        let tp = temper(50, 50);
        let mut af = Affect::from_tension(Tension {
            anxiety: Unit(1234),
            irritability: Unit(40000),
            suspicion: Unit(7),
        });
        let (d, _) = appraise(&ev(Social::Threat, -70, BOB), None, &tp);
        af.apply(&d);
        let mut buf = Vec::new();
        af.encode(&mut buf);
        buf.push(99);
        let (back, n) = Affect::decode(&buf).unwrap();
        assert_eq!((back, n), (af, buf.len() - 1));
        assert!(Affect::decode(&buf[..10]).is_none());
        let (mut h1, mut h2) = (Hash64::new(), Hash64::new());
        af.digest(&mut h1);
        back.digest(&mut h2);
        assert_eq!(h1.finish(), h2.finish());
        let mut other = af;
        other.channels[0] = Unit(other.channels[0].0 ^ 1);
        let mut h3 = Hash64::new();
        other.digest(&mut h3);
        assert_ne!(h1.finish(), h3.finish());
        // Same inputs, same outputs.
        let e = ev(Social::Lie, -50, BOB);
        assert_eq!(appraise(&e, Some(&friend()), &tp), appraise(&e, Some(&friend()), &tp));
        let mut r = Relation::stranger();
        let mut h4 = Hash64::new();
        r.digest(&mut h4);
        r.apply(&appraise(&e, Some(&friend()), &tp).1.unwrap());
        let mut h5 = Hash64::new();
        r.digest(&mut h5);
        assert_ne!(h4.finish(), h5.finish());
    }

    // ---- the running town (packet E1) ----

    use crate::{apply, Moment, Op, Persona, Society};
    use kernel::{GameTime, PlaceId};
    use talk::{read, Act, Move, Outcome, Tone, Weight};
    use world::items::Item;
    use world::{Sheet, Skill};

    fn society(n: usize) -> Society {
        let p = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: temper(50, 50) };
        let mut s = Society::new(vec![p; n]);
        s.enable_affect();
        s
    }

    const A: PersonId = PersonId(0);
    const B: PersonId = PersonId(1);
    const C: PersonId = PersonId(2);

    #[test]
    fn assemble_and_split_lose_nothing_and_store_nothing_twice() {
        let tp = temper(40, 60);
        let mut f = Feelings::rest(&tp);
        f.set(Fear, Unit(777));
        f.set(Anger, Unit(4242));
        f.set(Anxiety, Unit(9)); // held by sim tension: ignored here
        let t = Tension { anxiety: Unit(100), irritability: Unit(200), suspicion: Unit(300) };
        let a = Affect::assemble(t, &f);
        assert_eq!(a.feelings(), f);
        assert_eq!(a.tension_axes(), t);
        assert_eq!(a.channels[ix(Frustration)], t.irritability);
        assert_eq!(a.channels[ix(Anger)], Unit(4242));
        assert_eq!(f.get(Anxiety), Unit::ZERO);
        // The old tension is a view: the larger of Frustration and Anger.
        assert_eq!(a.tension().irritability, Unit(4242));
        assert_eq!(Affect::assemble(t, &Feelings::rest(&tp)).tension().anxiety, t.anxiety);
    }

    #[test]
    fn store_round_trips_and_digests() {
        let mut soc = society(3);
        let t = soc.feel_social(B, Social::BrokenPromise, Some(A), Unit::from_percent(60), Tension::ZERO);
        assert!(t.irritability > Unit::ZERO);
        let store = soc.affect.clone().unwrap();
        let mut buf = Vec::new();
        store.encode(&mut buf);
        assert_eq!(AffectStore::decode(&buf), Some(store.clone()));
        assert!(AffectStore::decode(&buf[..buf.len() - 1]).is_none());
        let (mut h1, mut h2) = (Hash64::new(), Hash64::new());
        store.hash_into(&mut h1);
        AffectStore::decode(&buf).unwrap().hash_into(&mut h2);
        assert_eq!(h1.finish(), h2.finish());
        let off = Society::new(vec![soc.people[0]; 3]);
        assert_ne!(off.hash(), soc.hash(), "the digest holds the affect state only when it is on");
        let mut off2 = Society::new(vec![soc.people[0]; 3]);
        assert_eq!(off.hash(), off2.hash());
        off2.enable_affect();
        assert_ne!(off.hash(), off2.hash());
    }

    #[test]
    fn the_new_relation_parts_are_stored_and_saved() {
        let mut soc = society(3);
        soc.affect.as_mut().unwrap().set_clock(GameTime(600 * 60));
        let mut t = Tension::ZERO;
        t = soc.feel_social(B, Social::Attack, Some(A), Unit::from_percent(80), t);
        soc.feel_social(B, Social::Insult, Some(A), Unit::from_percent(60), t);
        soc.feel_social(C, Social::Provision, Some(A), Unit::from_percent(60), Tension::ZERO);
        let v = soc.relation_view(B, A).unwrap();
        assert!(v.fear > Unit::ZERO && v.hostility > Unit::ZERO, "fear {} hostility {}", v.fear.0, v.hostility.0);
        assert_eq!((v.shared, v.last_met), (2, 600), "two events, dated at the game minute");
        assert!(soc.relation_view(C, A).unwrap().dependency > Unit::ZERO);
        assert_eq!(soc.relation_view(A, B).unwrap().shared, 0, "the other way is untouched");
        assert!(soc.stirred(B), "a fearful person is stirred, so the hour's recovery reaches the relation");
        // A save and a load keep every part, the clock and the digest.
        let store = soc.affect.clone().unwrap();
        let mut buf = Vec::new();
        store.encode(&mut buf);
        let back = AffectStore::decode(&buf).unwrap();
        assert_eq!(back, store);
        assert_eq!(back.view(&soc.minds, B, A), v);
        let (mut h1, mut h2) = (Hash64::new(), Hash64::new());
        store.hash_into(&mut h1);
        back.hash_into(&mut h2);
        assert_eq!(h1.finish(), h2.finish());
        // An older save (version 1: no marker, 22-byte records) loads with the new parts at rest.
        let mut old = Vec::new();
        old.extend_from_slice(&(store.feelings.len() as u32).to_le_bytes());
        for f in &store.feelings {
            f.encode(&mut old);
        }
        old.extend_from_slice(&1u32.to_le_bytes());
        for k in [B.0, A.0] {
            old.extend_from_slice(&k.to_le_bytes());
        }
        let x = store.extra(B, A);
        old.extend_from_slice(&x.respect.0.to_le_bytes());
        old.extend_from_slice(&x.resentment.0.to_le_bytes());
        old.extend_from_slice(&x.obligation.0.to_le_bytes());
        old.extend_from_slice(&x.reliability.0.to_le_bytes());
        let loaded = AffectStore::decode(&old).unwrap();
        let lv = loaded.view(&soc.minds, B, A);
        assert_eq!((lv.fear, lv.hostility, lv.dependency, lv.shared, lv.last_met), (Unit::ZERO, Unit::ZERO, Unit::ZERO, 0, 0));
        assert_eq!(lv.resentment, v.resentment);
        // Fear fades within hours, hostility lingers, the meeting and the count stay.
        soc.recover_feelings(B, 24 * 60);
        let after = soc.relation_view(B, A).unwrap();
        assert!(after.fear.0 < v.fear.0 / 20 && after.hostility.0 > v.hostility.0 / 2);
        assert_eq!((after.shared, after.last_met), (2, 600));
    }

    #[test]
    fn broken_promise_hurts_the_one_it_is_done_to_only() {
        let mut soc = society(3);
        let rest = soc.affect.as_ref().unwrap().feelings.clone();
        let before = soc.relation_view(B, A).unwrap();
        let t = soc.feel_social(B, Social::BrokenPromise, Some(A), Unit::from_percent(60), Tension::ZERO);
        let after = soc.relation_view(B, A).unwrap();
        assert!(after.trust < before.trust && after.reliability < before.reliability && after.resentment > before.resentment);
        assert!(soc.minds.relation(B, A).trust < 0, "the town's relation is the one that moved");
        assert_eq!(soc.affect.as_ref().unwrap().extra(B, A).reliability, after.reliability);
        assert!(soc.affect_of(B, t).unwrap().percent(Sadness) > 0 && t.irritability > Unit::ZERO);
        assert_eq!(soc.affect.as_ref().unwrap().feelings[A.index()], rest[A.index()], "the breaker is untouched");
        assert_eq!(soc.affect.as_ref().unwrap().feelings[C.index()], rest[C.index()]);
        assert_eq!(soc.relation_view(A, B).unwrap(), affect_stranger(&soc, A, B));
    }

    fn affect_stranger(soc: &Society, a: PersonId, b: PersonId) -> Relation {
        assemble_relation(soc.minds.relation(a, b), &soc.affect.as_ref().unwrap().extra(a, b))
    }

    #[test]
    fn a_gift_in_apply_warms_the_receiver_and_those_in_earshot_a_little() {
        let mut soc = society(3);
        soc.goods[A.index()].add(Item::Bread, 2);
        let mv = Move { actor: A, target: B, act: Act::Give, tone: Tone::Warm, topic: None };
        let mut tension = vec![Tension::ZERO; 3];
        let moment = Moment { now: GameTime(1000), seed: 3, mood: Tension::ZERO, place: PlaceId(0), tension: &mut tension, near: &[], deal: None };
        let mut s = soc.situation(A, mv.clone(), read(&mv, false, 1), Weight { power: 0, resistance: 0 }, Outcome::Yields, &moment);
        s.earshot = vec![C];
        let rest = soc.affect.as_ref().unwrap().feelings.clone();
        let ops = [Op::Give { from: A, to: B, item: Item::Bread, n: 1 }];
        let done = apply(&ops, &s, &mut soc.book(&mut tension), GameTime(1000));
        assert!(done[0].changed());
        let f = &soc.affect.as_ref().unwrap().feelings;
        let g = |i: usize| f[i].get(Gratitude).0;
        assert!(g(B.index()) > rest[B.index()].get(Gratitude).0 + 1000, "the receiver is grateful");
        assert_eq!(g(A.index()), rest[A.index()].get(Gratitude).0, "the giver feels nothing new");
        assert!(f[C.index()].get(Pride) > rest[C.index()].get(Pride), "a witness admires");
        assert!(g(C.index()) > rest[C.index()].get(Gratitude).0 && g(C.index()) < g(B.index()), "a witness feels less than the receiver");
        assert!(soc.relation_view(B, A).unwrap().obligation > Fx::ZERO);
        assert!(soc.minds.relation(B, A).liking > 0);
    }

    #[test]
    fn insult_and_wound_in_a_talk_are_felt_and_off_changes_nothing() {
        for on in [false, true] {
            let mut soc = society(3);
            if !on {
                soc.affect = None;
            }
            let mv = Move { actor: A, target: B, act: Act::Insult, tone: Tone::Firm, topic: None };
            let mut tension = vec![Tension::ZERO; 3];
            let before = tension.clone();
            let m = Moment { now: GameTime(1000), seed: 3, mood: Tension::ZERO, place: PlaceId(0), tension: &mut tension, near: &[], deal: None };
            let reading = read(&mv, false, 0);
            soc.feel_move_for_test(&mv, &reading, m);
            if on {
                assert!(tension[B.index()].irritability > Unit::ZERO && soc.affect.as_ref().unwrap().feelings[B.index()].get(Anger) > Unit::ZERO);
            } else {
                assert_eq!(tension, before);
            }
        }
    }

    #[test]
    fn recovery_returns_every_channel_toward_rest_over_a_day() {
        let tp = temper(50, 50);
        let mut f = Feelings::rest(&tp);
        for c in OWN {
            f.set(c, Unit::ONE);
        }
        f.valence = q(-90);
        let rest = Feelings::rest(&tp);
        let mut prev = f;
        for _ in 0..24 {
            f.recover(60, &tp);
            for k in 0..FEELINGS {
                assert!((f.channels[k].0 as i32 - rest.channels[k].0 as i32).abs() <= (prev.channels[k].0 as i32 - rest.channels[k].0 as i32).abs());
            }
            prev = f;
        }
        assert!(f.get(Fear).0 < 100, "fear is gone in a day: {}", f.get(Fear).0);
        assert!(f.get(Joy).0 < Unit::ONE.0 / 2, "joy is back near rest: {}", f.get(Joy).0);
        assert!(f.valence > q(-90));
        let mut soc = society(2);
        soc.set_feelings(A, f);
        assert!(soc.stirred(A) && !soc.stirred(B));
        soc.recover_feelings(A, 1_000_000);
        assert!(!soc.stirred(A));
    }

    #[test]
    fn the_gates_read_assembled_state() {
        let mut soc = society(2);
        let calm = soc.willing_to_talk(A, Tension::ZERO).unwrap();
        let mut f = Feelings::rest(&soc.people[0].temperament);
        f.set(Fear, Unit::ONE);
        f.set(Sadness, Unit::ONE);
        f.valence = -Fx::ONE;
        soc.set_feelings(A, f);
        assert!(soc.willing_to_talk(A, Tension::ZERO).unwrap() + 20 < calm);
        assert!(soc.willing_to_talk(B, Tension::ZERO).unwrap() == calm);
        soc.affect = None;
        assert_eq!(soc.willing_to_talk(A, Tension::ZERO), None);
    }
}
