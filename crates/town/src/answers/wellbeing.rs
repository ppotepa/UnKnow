//! What a resident can tell of its own wellbeing and of the mishaps it was part of (packet P34a): how hungry and how
//! tired it is, by the lines the engine acts on; when it last ate, from a record of its own; the incidents it did,
//! saw or was told of, with the source kept apart; and whom its household feeds.
//!
//! Evidence only: nothing here changes a world, a mind or a conversation, and nothing here words, decides or
//! promises. The levels are named by the lines of the engine that act on them (each function names its lines), and
//! no number is written here as a threshold. What happened to others without this resident's knowing is not in the
//! answer: `mishap` lists only what the resident's own beliefs hold, so an empty list means "nothing held", not
//! "nothing happened".
// P34 wires these functions into the answers; until then nothing calls them.
#![allow(dead_code)]

use kernel::{GameTime, PersonId};

use crate::drive;
use crate::living;
use crate::memory::{self, Memory};
use crate::speech::Ground;
use world::things::Kind;
use world::{Evidence, Moment, Stance};

/// A resident's hunger or tiredness, read from the line the engine acts on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Level {
    /// Hunger below `living::WANTS_MEAL` (living.rs, `Living::meals`: no meal is due, only the home is provided for).
    Fed,
    /// Hunger from `living::WANTS_MEAL` and below `living::HUNGRY`: a meal is due and eaten (`Living::meals`).
    Wants,
    /// Hunger from `living::HUNGRY`: listed as hungry (`Living::hungry_residents`), the shortage tension grows
    /// (`drive::shortage_tension`), the complaint to a friend is made (motive.rs, the hunger complaint).
    Hungry,
    /// Tiredness below `drive::PRESSING` (drive.rs:170): nothing presses.
    Rested,
    /// Tiredness from `drive::PRESSING`: the resident mutters of sleep (motive.rs, the weary-day line) and leans to
    /// doing nothing (`drive::Needs::levels`, `lean`).
    Pressing,
    /// Not known from the ground of an answer, or no town with its own engine.
    Unknown,
}

/// The hunger of a resident: the level of `Living::hunger` against the lines of `living::WANTS_MEAL` and
/// `living::HUNGRY`. Never a number.
pub(crate) fn hunger(me: PersonId, g: &Ground) -> Level {
    let Some(l) = g.living else { return Level::Unknown };
    if !l.is_resident(me) {
        return Level::Unknown;
    }
    let h = l.hunger(me);
    if h < living::WANTS_MEAL {
        Level::Fed
    } else if h < living::HUNGRY {
        Level::Wants
    } else {
        Level::Hungry
    }
}

/// The tiredness of a resident, from the level `drive::Needs` keeps for it.
///
/// The kept level is `drive::Needs::rest` (drive.rs:223), held by `Life` (lib.rs, field `needs`), and `Ground` does
/// not carry it. Until it does, the answer is `Level::Unknown`; `rest_level` is the line for that day. The smallest
/// change: a `needs` reference on `Ground` (speech.rs:136), read with `drive::Needs::rest`.
pub(crate) fn rest(_me: PersonId, _g: &Ground, _now: GameTime) -> Level {
    Level::Unknown
}

/// The level of a kept tiredness (`drive::Needs::rest`, a value of 0 to 100 as `Needs::rest` returns it) against
/// `drive::PRESSING` (drive.rs:170), the line `motive.rs` and `drive::Needs::levels` act on.
pub(crate) fn rest_level(kept: u8) -> Level {
    if kept >= drive::PRESSING {
        Level::Pressing
    } else {
        Level::Rested
    }
}

/// The day the resident last ate, what it ate, and the record it rests on (`Mem::fp`), from a record of its own only
/// (`Memory::note_work`, verb `Eat`). The record carries the hour of the day's pass, not of the meal, so only the day
/// may be said.
pub(crate) fn last_meal(me: PersonId, memory: &Memory) -> Option<(u32, Kind, u64)> {
    memory
        .of(me)
        .into_iter()
        .filter_map(|m| match memory::work_of(m)? {
            ("Eat", kind) => Some((m.day, kind, m.fp)),
            // Make and Cut are products (`making::made`), not a meal. A verb is a string here, so the match cannot be
            // exhaustive; `memory::WORK` lists the three verbs `work_of` can return, and only "Eat" is a meal.
            ("Make", _) | ("Cut", _) => None,
            _ => None,
        })
        .max_by_key(|&(day, _, fp)| (day, fp))
}

/// What a resident holds of an incident: the gist verbs the town writes for them. An attack is `Happening::Attacked`
/// (happen.rs, `attacked`); the others are `Happening::Incident`, whose board claims are `claims::incident_claim`.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum What {
    Attacked,
    Frightened,
    Quarrel,
    Theft,
    Ruin,
}

/// How the resident came by a claim, kept apart: not one merged source.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) enum Source {
    /// Done by the resident or to it (`Evidence::Own`).
    Own,
    /// Seen by the resident (`Evidence::Witnessed`).
    Seen,
    /// Read on the board, one hop from the event, no teller (`Evidence::Told`, no teller, one hop; as news.rs `from_board`).
    Board,
    /// Told by a named person (`Held::teller`).
    Told(PersonId),
    /// Heard with no teller named.
    Heard,
}

/// One incident the resident holds, with the day it happened and how it came by it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub(crate) struct Mishap {
    pub day: u32,
    pub what: What,
    pub source: Source,
}

/// The incidents a resident holds, in day then kind then source order (ids, not hash order). Read from its own
/// beliefs only (`Minds::held_of`, as news.rs reads them), with the fact mode and a day named in the claim. A claim
/// held after `now` is not listed. Not read: `Happening::Strain`, `Happening::Stores` and `Happening::Shock` (sim
/// and happen.rs emit them, but no town code writes them into a resident's claims), and anything done to others
/// that the resident does not hold: that is `Standing::Unknown`, so an empty list means nothing held.
pub(crate) fn mishap(me: PersonId, g: &Ground, now: GameTime) -> Vec<Mishap> {
    let mut out: Vec<Mishap> = g
        .soc
        .minds
        .held_of(me)
        .iter()
        .filter(|h| h.acquired <= now)
        .filter_map(|h| {
            let gist = h.claim.gist();
            if gist.mode != Stance::Fact {
                return None;
            }
            let what = match gist.verb {
                "Attack" => What::Attacked,
                "Frighten" => What::Frightened,
                "Quarrel" => What::Quarrel,
                "Steal" => What::Theft,
                "Ruin" => What::Ruin,
                // Outside on purpose: a verb that is no mishap of the five `What`s (a gift, an aid, a lie, a broken
                // promise, a kill of a beast, a need or an offer). The verb is a string, so the match cannot be
                // exhaustive; the verbs that `people::deed_held` reads are read there, not here.
                _ => return None,
            };
            let Moment::Day(day) = gist.time else { return None };
            Some(Mishap { day, what, source: source_of(h.evidence, h.teller, h.hops) })
        })
        .collect();
    out.sort();
    out
}

/// The source of a held claim: own and seen first, then a named teller, then the board, then the unnamed.
fn source_of(evidence: Evidence, teller: Option<PersonId>, hops: u8) -> Source {
    match (evidence, teller) {
        (Evidence::Own, _) => Source::Own,
        (Evidence::Witnessed, _) => Source::Seen,
        (Evidence::Hearsay | Evidence::Told | Evidence::Opinion, Some(t)) => Source::Told(t),
        (Evidence::Told, None) if hops == 1 => Source::Board,
        (Evidence::Told | Evidence::Hearsay | Evidence::Opinion, None) => Source::Heard,
    }
}

/// Whom the resident's household feeds: the other people whose home is its home, in id order. The engine feeds
/// a household through its home chest: `Living::provision_home` (living.rs) buys a meal for the chest of the
/// resident's home, and `Living::eat_own` eats from it for any member. The household code (household.rs) is about
/// winter beds and says nothing of feeding, so it is not read. `Vec` empty when there is no engine or the resident
/// is not a resident.
pub(crate) fn cares_for(me: PersonId, g: &Ground) -> Vec<PersonId> {
    let Some(l) = g.living else { return Vec::new() };
    if !l.is_resident(me) {
        return Vec::new();
    }
    let world = g.sim.world();
    let Some(mine) = world.people.get(me.index()) else { return Vec::new() };
    world.people.iter().filter(|q| q.id != me && q.home == mine.home).map(|q| q.id).collect()
}
