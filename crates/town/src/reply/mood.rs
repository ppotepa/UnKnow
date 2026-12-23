//! How willing, how patient and how fast a speaker answers: willingness toward the asker, the mood of the body and the pace of the reply.

use super::*;

/// How ready `me` is to talk, 0 to 100; steady at 60 while the affect model is off.
pub fn willing(me: PersonId, g: &Ground) -> u8 {
    g.soc.willing_to_talk(me, g.sim.tension(me)).unwrap_or(60)
}

/// Willingness points per 100 points of liking: a liked asker is easier to talk to, a disliked one harder.
pub const WILL_LIKING: i32 = 20;

/// Points per 100 of dependency on the asker (food, work or coin): one does not turn away a supplier.
pub const WILL_DEPENDENCY: i32 = 15;

/// The most points shared events add, reached at `SHARED_FULL` events lived together.
pub const WILL_SHARED: i32 = 10;

/// Shared events at which `WILL_SHARED` is whole.
pub const SHARED_FULL: i32 = 20;

/// Points taken per 100 of fear of the asker: one afraid of someone avoids them.
pub const WILL_FEAR: i32 = 25;

/// Points taken per 100 of hostility toward the asker.
pub const WILL_HOSTILITY: i32 = 40;

/// Points taken per 100 of resentment toward the asker.
pub const WILL_RESENTMENT: i32 = 30;

pub(in crate::reply) fn percent(u: Unit) -> i32 {
    u.0 as i32 * 100 / 65_535
}

pub(in crate::reply) fn points(f: Fx) -> i32 {
    f.0 * 100 / 65_536
}

/// What the relation adds to or takes from willingness to talk to its other (overmind.md 7.1).
pub fn relation_shift(r: &Relation) -> i32 {
    points(r.liking) * WILL_LIKING / 100 + percent(r.dependency) * WILL_DEPENDENCY / 100
        + i32::from(r.shared).min(SHARED_FULL) * WILL_SHARED / SHARED_FULL
        - percent(r.fear) * WILL_FEAR / 100
        - percent(r.hostility) * WILL_HOSTILITY / 100
        - percent(r.resentment) * WILL_RESENTMENT / 100
}

/// How ready `me` is to talk to `asker`, 0 to 100: the willingness of the moment moved by what
/// `me` holds toward `asker` (`relation_shift`). As `willing` while the affect model is off.
pub fn willing_toward(me: PersonId, asker: PersonId, g: &Ground) -> u8 {
    let base = i32::from(willing(me, g));
    match g.soc.relation_view(me, asker) {
        Some(r) => (base + relation_shift(&r)).clamp(0, 100) as u8,
        None => base as u8,
    }
}

/// Whether `me` still resents `asker` enough to greet them coldly.
pub fn cold_toward(me: PersonId, asker: PersonId, g: &Ground) -> bool {
    g.soc.relation_view(me, asker).is_some_and(|r| percent(r.resentment) >= crate::slight::COLD_RESENTMENT)
}

/// Resentment (percent) from which `me` bears a grudge against the asker.
pub const GRUDGE_RESENTMENT: i32 = 60;

/// Hostility (percent) from which `me` bears a grudge against the asker.
pub const GRUDGE_HOSTILITY: i32 = 50;

/// Suspicion of the asker (0 to 100, `Trade::suspicion`) from which `me` bears a grudge.
pub const GRUDGE_SUSPICION: i32 = 60;

/// Anger, frustration or fear (percent) from which `me` is heated and answers shortly.
pub const HEATED_AT: u8 = 60;

/// Whether `me` bears a grudge against `asker` (a request is refused, a question answered curtly)
/// and whether `me` is heated by anger, frustration or fear (an answer is short).
pub fn stance(me: PersonId, asker: PersonId, g: &Ground, suspicion: i32) -> (bool, bool) {
    let grudge = suspicion >= GRUDGE_SUSPICION
        || g.soc.relation_view(me, asker).is_some_and(|r| percent(r.resentment) >= GRUDGE_RESENTMENT || percent(r.hostility) >= GRUDGE_HOSTILITY);
    let heated = g.soc.affect_of(me, g.sim.tension(me)).is_some_and(|a| {
        use overmind::affect::Channel;
        a.percent(Channel::Anger).max(a.percent(Channel::Frustration)) >= HEATED_AT || a.percent(Channel::Fear) >= HEATED_AT
    });
    (grudge, heated)
}

/// A feeling (percent) from which it shows in the manner: a short line, or a broken one.
pub const MANNER_AT: u8 = 60;

/// Anxiety (percent) from which the speech is broken by itself.
pub const BROKEN_AT: u8 = 80;

/// The points a trait moves the bar by: a short-tempered person (patience 30 or less) is short a
/// little sooner, a talkative one (gossip 70 or more) a little later.
pub const MANNER_TRAIT: u8 = 10;

/// What of a speaker's state shapes how a line is said (docs/overmind.md 7.1, packet 4S10): the
/// feelings that break or shorten speech, a body that is hungry, and the two traits of character
/// that lean the bar. Integers only, read from the state; it never changes what is meant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mood {
    pub anxiety: u8,
    pub fear: u8,
    pub anger: u8,
    pub sadness: u8,
    pub shame: u8,
    pub guilt: u8,
    pub hungry: bool,
    pub patience: u8,
    pub gossip: u8,
}

impl Mood {
    /// A speaker in no state: whole speech (affect off gives this too).
    pub const CALM: Mood = Mood { anxiety: 0, fear: 0, anger: 0, sadness: 0, shame: 0, guilt: 0, hungry: false, patience: 50, gossip: 50 };

    /// The mood of `me` now; calm when the affect model is off.
    pub fn of(me: PersonId, g: &Ground) -> Mood {
        use overmind::affect::Channel;
        let Some(a) = g.soc.affect_of(me, g.sim.tension(me)) else { return Mood::CALM };
        let c = g.sim.world().people.get(me.index()).map_or(world::character::Character::default(), |p| p.character);
        Mood {
            anxiety: a.percent(Channel::Anxiety),
            fear: a.percent(Channel::Fear),
            anger: a.percent(Channel::Anger),
            sadness: a.percent(Channel::Sadness),
            shame: a.percent(Channel::Shame),
            guilt: a.percent(Channel::Guilt),
            hungry: g.living.is_some_and(|l| l.hunger(me) > 70),
            patience: c.patience,
            gossip: c.gossip,
        }
    }

    /// The bar a feeling must reach to shorten speech, moved by the two traits.
    pub(in crate::reply) fn bar(&self) -> u8 {
        let mut bar = MANNER_AT;
        if self.patience <= 30 {
            bar -= MANNER_TRAIT;
        }
        if self.gossip >= 70 {
            bar += MANNER_TRAIT;
        }
        bar
    }

    /// The manner of this mood, in `register`: short (brevity is the number of causes, at most 3)
    /// when anxiety, fear, anger, sadness, shame or guilt reach the bar or the body is hungry, and
    /// broken when anxiety is 80 or more, or fear and anxiety are both at the bar. Calm gives the
    /// whole manner.
    pub fn manner(&self, register: Register) -> lingua::mcl::Manner {
        let bar = self.bar();
        let causes = [self.anxiety, self.fear, self.anger, self.sadness, self.shame.max(self.guilt)].iter().filter(|&&v| v >= bar).count() + usize::from(self.hungry);
        let broken = self.anxiety >= BROKEN_AT || (self.fear >= bar && self.anxiety >= bar);
        lingua::mcl::Manner { register: register, brevity: causes.min(3) as u8, broken, cut_off: false }
    }
}

/// Patience points per 100 of liking and of obligation to the asker.
pub const PATIENCE_LIKING: i32 = 15;

pub const PATIENCE_OBLIGATION: i32 = 15;

/// Patience points lost per 100 of hostility, of resentment and of fear.
pub const PATIENCE_HOSTILITY: i32 = 30;

pub const PATIENCE_RESENTMENT: i32 = 25;

pub const PATIENCE_FEAR: i32 = 10;

/// Seconds of delay added per 100 of fear: one who fears postpones the answer.
pub const FEAR_DELAY_SECS: i32 = 4;

/// The most seconds patience moves a delay either way: the patient wait for the end of a line.
pub const PATIENCE_SECS: i32 = 2;

/// A line of at least this many words is long enough to be cut into.
pub const LONG_LINE: usize = 6;

/// Below this readiness (0 to 100) to cut in, a listener cuts into a long line.
pub const CUT_IN_BELOW: i32 = 45;

/// Interruption readiness points lost per 100 of hostility and of resentment, and gained per 100 of fear.
pub const CUT_HOSTILITY: i32 = 20;

pub const CUT_RESENTMENT: i32 = 15;

pub const CUT_FEAR: i32 = 30;

/// How `me` paces an answer to `asker`'s line: seconds more or less before it, and whether `me`
/// cuts into the line before it is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pace {
    pub delay: i32,
    pub cut_in: bool,
}

/// How patient `me` is with `asker`, 0 to 100 (steady at 70 with affect off).
pub fn patience_toward(me: PersonId, asker: PersonId, g: &Ground) -> i32 {
    let base = g.soc.patience(me, g.sim.tension(me)).map_or(70, i32::from);
    let Some(r) = g.soc.relation_view(me, asker) else { return base };
    (base + points(r.liking) * PATIENCE_LIKING / 100 + points(r.obligation) * PATIENCE_OBLIGATION / 100
        - percent(r.hostility) * PATIENCE_HOSTILITY / 100
        - percent(r.resentment) * PATIENCE_RESENTMENT / 100
        - percent(r.fear) * PATIENCE_FEAR / 100)
        .clamp(0, 100)
}

/// The pace of `me`'s answer to a line of `words` words from `asker` (overmind.md 7.1): a patient
/// listener waits out the line, an impatient one answers at once, one who fears postpones, and
/// one who is ready to cut in (anger, frustration, hostility, resentment) does so on a long line.
pub fn pace(me: PersonId, asker: PersonId, g: &Ground, words: usize) -> Pace {
    let Some(a) = g.soc.affect_of(me, g.sim.tension(me)) else { return Pace { delay: 0, cut_in: false } };
    let r = g.soc.relation_view(me, asker).unwrap_or_else(Relation::stranger);
    let patience = patience_toward(me, asker, g);
    let delay = (patience - 50) * PATIENCE_SECS / 50 + percent(r.fear) * FEAR_DELAY_SECS / 100;
    let ready = i32::from(a.interrupt_threshold()) - percent(r.hostility) * CUT_HOSTILITY / 100 - percent(r.resentment) * CUT_RESENTMENT / 100
        + percent(r.fear) * CUT_FEAR / 100;
    Pace { delay, cut_in: words >= LONG_LINE && ready < CUT_IN_BELOW }
}

pub(crate) fn register_for(me: PersonId, asker: PersonId, g: &Ground) -> Register {
    let w = willing_toward(me, asker, g);
    let r = g.soc.minds.relation(me, asker);
    let base = base_register(w, r.familiarity, r.liking);
    let tuned = g.projects.norms().tune_register(me, base, w, r.familiarity);
    crate::idiolect::in_register(tuned, crate::idiolect::bearing_toward(me, asker, g))
}

/// A resident wary of the one who asks answers more coolly: warm turns plain, and a strong
/// suspicion turns any register curt.
pub(in crate::reply) fn cooler(reg: Register, suspicion: i32) -> Register {
    match (reg, suspicion) {
        (_, s) if s >= 40 => Register::Curt,
        (Register::Warm, s) if s >= 15 => Register::Plain,
        (Register::Plain | Register::Polite, s) if s >= 25 => Register::Curt,
        _ => reg,
    }
}

pub(in crate::reply) fn base_register(w: u8, familiarity: u8, liking: i8) -> Register {
    if w < 45 {
        Register::Curt
    } else if w >= 60 && familiarity >= 40 && liking >= 10 {
        Register::Warm
    } else if familiarity < 15 {
        Register::Polite
    } else {
        Register::Plain
    }
}

/// Seconds added by a stirred mind or an empty stomach.
pub(in crate::reply) fn slowness(me: PersonId, g: &Ground) -> u32 {
    let stir = g.soc.affect_of(me, g.sim.tension(me)).map_or(0, |a| (a.arousal.0.max(0) * 2 / 65_536) as u32);
    let hungry = g.living.is_some_and(|l| l.hunger(me) > 70) as u32;
    stir + hungry
}
