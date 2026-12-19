//! What the resident thinks of a person, what it believes, and how it compares two people (packet P36a, commit 1).
//! Read only: nothing here words, decides or writes, and nothing calls it yet (P36 wires it in).
//!
//! The numbers of `world::Relation` (familiarity, liking, trust) are read and turned into categories; no number
//! becomes a sentence about a fact. The rule for what is told of a third person is `people::opinion`: the trust in the
//! asker decides whether anything is told, and `people::OPEN_AT` and `people::GUARDED_BELOW` are used as they are.
//! Four thresholds are private in their files (`WELL_AT`, `LIKED_AT` in people.rs; `SURE_AT`, `THINK_AT` in news.rs),
//! so they are copied here with the same values. The smallest change that removes the copies is to make those four `pub`.
#![allow(dead_code)]

use kernel::PersonId;
use world::{Evidence, Kin, Relation};

use super::people;
use crate::speech::Ground;

/// Familiarity from which a person is known well (`people::WELL_AT`, private there).
const WELL_AT: u8 = 60;
/// Liking from which, or below its negative, a person is called good or not good (`people::LIKED_AT`, private there).
const LIKED_AT: i8 = 20;
/// Confidence in percent from which a belief seen is sure, and from which a belief is thought (`news::SURE_AT` and
/// `news::THINK_AT`, private there).
const SURE_AT: u32 = 80;
const THINK_AT: u32 = 50;

/// How the resident feels toward a person: its liking in three steps, or `Unknown` when it has not met them. Met is
/// the rule of `hear::met`: a familiarity above zero.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Feeling {
    Warm,
    Cool,
    Neutral,
    Unknown,
}

/// How openly the resident tells of a person to one who asks: by the trust it has in the asker, as `people::opinion` reads it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tells {
    /// What is held is told.
    Openly,
    /// Only "Fine" is told; nothing held.
    Guarded,
    /// The opinion is refused.
    Not,
}

/// The tie of the resident to a third person, as far as the resident may tell it to the asker.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tie {
    pub whom: PersonId,
    /// What the person is to the resident in the household (`Bio.kin`), if they are kin.
    pub kin: Option<Kin>,
    pub feeling: Feeling,
    pub knows_well: bool,
    pub tells: Tells,
}

/// How openly a third person is told of to an asker, by the resident's trust in that asker: refused below
/// `GUARDED_BELOW`, guarded below `OPEN_AT`, open otherwise. The thresholds are those of `people::opinion`.
pub fn tells(trust: i8) -> Tells {
    if trust < people::GUARDED_BELOW {
        Tells::Not
    } else if trust < people::OPEN_AT {
        Tells::Guarded
    } else {
        Tells::Openly
    }
}

/// The tie of `me` to `whom`, told to `asker`. Kin comes from the bio of `me`; feeling and knowing well from the
/// relation `me` holds toward `whom`; openness from the trust `me` holds in `asker`.
pub fn of(me: PersonId, whom: PersonId, asker: PersonId, g: &Ground) -> Tie {
    let minds = &g.soc.minds;
    let r = minds.relation(me, whom);
    let kin = g
        .sim
        .world()
        .bios
        .get(me.index())
        .and_then(|b| b.kin.iter().find(|(p, _)| *p == whom).map(|&(_, k)| k));
    let feeling = if r.familiarity == 0 {
        Feeling::Unknown
    } else if r.liking >= LIKED_AT {
        Feeling::Warm
    } else if r.liking <= -LIKED_AT {
        Feeling::Cool
    } else {
        Feeling::Neutral
    };
    Tie {
        whom,
        kin,
        feeling,
        knows_well: r.familiarity >= WELL_AT,
        tells: tells(minds.relation(me, asker).trust),
    }
}

/// How sure the resident is of a belief. `Sure` only when it saw the thing (or did it); a belief that was told or heard
/// is `Thinks` or `Doubts`, never `Sure` (as `news::certainty` words it).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Strength {
    Sure,
    Thinks,
    Doubts,
}

/// Where the resident got a belief: what it saw or did, what a person told it, or what it heard as rumour. A told
/// belief with no teller is a board read (`news::from_board`), and counts here as heard. A denial has no `Evidence`
/// value of its own, so it is not a source here.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Source {
    Saw,
    Told(PersonId),
    Heard,
}

/// One belief the resident holds: a claim, how sure it is of it, and where it came from. A belief is what the resident
/// holds; it is no fact of the world, and it may be wrong.
#[derive(Clone)]
pub struct Believes {
    pub claim: know::claim::Claim,
    pub strength: Strength,
    pub from: Source,
    /// The claim involves the resident itself (`me`).
    pub about_me: bool,
}

fn strength_of(h: &know::Held) -> Strength {
    let pct = u32::from(h.confidence.0) * 100 / 65_535;
    match h.evidence {
        Evidence::Own | Evidence::Witnessed if pct >= SURE_AT => Strength::Sure,
        _ if pct >= THINK_AT => Strength::Thinks,
        _ => Strength::Doubts,
    }
}

fn source_of(h: &know::Held) -> Source {
    match h.evidence {
        Evidence::Own | Evidence::Witnessed => Source::Saw,
        Evidence::Told => match h.teller {
            Some(p) => Source::Told(p),
            None => Source::Heard,
        },
        Evidence::Hearsay => Source::Heard,
    }
}

/// What `me` believes about `topic`: every held claim that involves them, in the order the mind keeps them (sorted by claim).
pub fn about(me: PersonId, topic: PersonId, g: &Ground) -> Vec<Believes> {
    g.soc
        .minds
        .held_of(me)
        .iter()
        .filter(|h| h.claim.involves(topic))
        .map(|h| Believes {
            claim: h.claim.clone(),
            strength: strength_of(h),
            from: source_of(h),
            about_me: h.claim.involves(me),
        })
        .collect()
}

/// A measure the resident compares two people on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Measure {
    Liking,
    Trust,
    Familiarity,
}

/// The comparison: which of the two is more on the measure, they are equal, or the resident knows too little of one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Compared {
    First,
    Second,
    Same,
    Unknown,
}

/// How `me` compares `a` and `b` on `of`. Only on what `me` knows of both: a person not met (familiarity 0) makes it
/// `Unknown`.
pub fn more(me: PersonId, a: PersonId, b: PersonId, of: Measure, g: &Ground) -> Compared {
    let minds = &g.soc.minds;
    let (ra, rb) = (minds.relation(me, a), minds.relation(me, b));
    if ra.familiarity == 0 || rb.familiarity == 0 {
        return Compared::Unknown;
    }
    let key = |r: Relation| match of {
        Measure::Liking => i16::from(r.liking),
        Measure::Trust => i16::from(r.trust),
        Measure::Familiarity => i16::from(r.familiarity),
    };
    let (x, y) = (key(ra), key(rb));
    if x > y {
        Compared::First
    } else if y > x {
        Compared::Second
    } else {
        Compared::Same
    }
}
