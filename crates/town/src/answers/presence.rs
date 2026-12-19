//! Whether the resident is free to talk, where it is due and when, whether it waits for the asker, and how its last talk
//! with a person ended (packet P36a, commit 2). Read only: nothing here words, decides or writes, and nothing calls it
//! yet (P36 wires it in).
//!
//! Each function names the engine line it reads. `turns.rs` ends a talk for work, hunger, the late hour, a grudge or
//! boredom; `wait.rs` and `sim::Sim::hold` keep the player's talk partner in place; `episodes.rs` keeps each talk and
//! how it ended. The grudge and the boredom of `turns::leaving` need the asker and the count of lines, so they are left
//! out here: `leaving` is the intention of the resident's own state, not a prediction of a talk.
#![allow(dead_code)]

use kernel::{GameTime, PersonId, PlaceId};
use lingua::english::lead::Leaving;
use sim::Goal;
use world::Activity;

use crate::episodes::{Ending, Episodes};
use crate::reply;
use crate::speech::Ground;
use crate::turns;

/// Hunger from which a resident leaves to eat, and the hour from which it is late: `turns::HUNGRY` and
/// `turns::LATE_FROM`, private there, copied with the same values. `turns::leaving` tests hunger with `>= 70`, while
/// `reply::Mood::hungry` tests `> 70`; this follows `turns`.
const HUNGRY: u8 = 70;
const LATE_FROM: u32 = 21;

/// What the resident is doing, as far as a talk with it is concerned.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Busy {
    /// Nothing holds it: it can talk.
    Free,
    /// Held in place by a talk with the player (`sim::Sim::held`, as `wait.rs` uses it). The partner is the player
    /// when `None`, since the player has no `PersonId`.
    InTalk(Option<PersonId>),
    /// At work: its body is in `Activity::Work`, or it is pledged (`reply::pledged`). `turns::leaving` reads both as busy.
    Working,
    /// Asleep: its body is in `Activity::Sleep` (`reply::asleep`).
    Resting,
    /// On an errand that has not run out: the place of an errand to a place (`Goal::Place`), `None` for an errand to a
    /// person (whose place is not fixed until the walk is planned), and the time the errand ends (`Errand.until`).
    Expected(Option<PlaceId>, GameTime),
}

fn working(me: PersonId, g: &Ground) -> bool {
    g.sim.bodies().get(me.index()).is_some_and(|b| b.activity == Activity::Work) || reply::pledged(me, g)
}

/// What `me` is doing now, in the order `turns::leaving` reads it: the held talk, then work, then sleep; then an
/// errand that has not run out.
pub fn busy(me: PersonId, g: &Ground, now: GameTime) -> Busy {
    if g.sim.held(me) {
        return Busy::InTalk(None);
    }
    if working(me, g) {
        return Busy::Working;
    }
    if reply::asleep(g, me) {
        return Busy::Resting;
    }
    match g.sim.errand(me) {
        Some(e) if e.until > now => {
            let place = match e.goal {
                Goal::Place(p) => Some(p),
                Goal::Person(_) => None,
            };
            Busy::Expected(place, e.until)
        }
        _ => Busy::Free,
    }
}

/// Why the resident must go, where, and when, as the intention of its own state. The causes are in the order
/// `turns::leaving` tests them: hunger, the late hour, work. Hunger and work are due now. Late is due now when the hour
/// has come, else at 21:00 of this day, so the resident is due to go home then.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Going {
    pub why: Leaving,
    /// `turns::destination` for the cause: the work for work, a place with food for hunger, home when late.
    pub to: Option<PlaceId>,
    pub when: GameTime,
}

/// The intention of `me` to go: see [`Going`]. The grudge and boredom of `turns::leaving` are not here, since they need
/// the asker and the count of lines.
pub fn leaving(me: PersonId, g: &Ground, now: GameTime) -> Going {
    let world = g.sim.world();
    let hungry = g.living.is_some_and(|l| l.hunger(me) >= HUNGRY);
    let late_at = GameTime(now.0 / GameTime::DAY * GameTime::DAY + u64::from(LATE_FROM) * GameTime::HOUR);
    let (why, when) = if hungry {
        (Leaving::Hunger, now)
    } else if now.hour() >= LATE_FROM {
        (Leaving::Late, now)
    } else if working(me, g) {
        (Leaving::Work, now)
    } else {
        (Leaving::Late, late_at)
    };
    Going { why, to: turns::destination(world, me, why), when }
}

/// What the resident waits for from the asker, by its last talk with them: an answer to a question it asked, or a
/// promise of the asker not yet said again. A talk the resident ended itself, or one refused or quarrelled, waits for
/// nothing. No answer is not a refusal: `Answer` says only that the record holds no answer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Waiting {
    Nothing,
    Answer,
    Delivery,
}

/// What `me` waits for from `asker`, from the episodes `me` keeps of its talks with them (`episodes.rs`, `Ask.answered`,
/// `Promise.by_other` and `Promise.recalled`). The episode of a talk still going on is not kept yet, so it is not read.
pub fn waits_for(me: PersonId, asker: PersonId, eps: &Episodes) -> Waiting {
    let Some(last) = eps.of(me, asker).last() else {
        return Waiting::Nothing;
    };
    if matches!(last.ending, Ending::Left | Ending::Refused | Ending::Quarrel) {
        return Waiting::Nothing;
    }
    if last.asked.iter().any(|a| !a.answered) {
        Waiting::Answer
    } else if last.promises.iter().any(|p| p.by_other && !p.recalled) {
        Waiting::Delivery
    } else {
        Waiting::Nothing
    }
}

/// How the last talk of `me` with `whom` ended, as its episode keeps it: by the resident (`Left`), a farewell, a talk
/// gone quiet (`WalkedAway`), a refusal or a quarrel. `None` when they never talked.
pub fn left(me: PersonId, whom: PersonId, eps: &Episodes) -> Option<Ending> {
    eps.of(me, whom).last().map(|e| e.ending)
}
