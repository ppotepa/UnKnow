//! Which cause the leader's report of a measure came from (card B01C). `Chain::reports` and every reader of its choice (the
//! G7 trial, the tests) go through [`select`]; there is no second copy of the rule. Integers only; nothing here draws.
//!
//! The people who may report are the town's people but the leader, those not removed and, when a living world runs, its
//! residents. Among them, in this order of rank:
//! 1. workers idle for want of goods of the measure (`IdleForLack`), 30 less 5 for each of the first three, so 15 at least;
//! 2. for Food, the hungry share at 20 percent or more (`Hunger`), 100 less twice the share (the share counts to 50);
//! 3. the lower of the two when both stand (the idle on a tie);
//! 4. for Food, a telling the leader holds, standing alone at the value `told_value` gave it (`Told`);
//! 5. a measure that was low and no longer is, said at 85 (`Recovery`).
//!
//! A measured cause outranks a telling: hearsay is never read as worse than what the town shows, and it is not the cause.

use crate::living::{Living, LivingReport};
use kernel::PersonId;
use overmind::picture::Measure;
use world::things::Kind;
use world::World;

/// The value of a recovery report.
pub const RECOVERED: u8 = 85;

/// What made the day's report of a measure.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Cause {
    /// Nothing is low and nothing recovered: no report.
    #[default]
    NoReport,
    /// A worker is idle for lack of a good of this measure.
    IdleForLack,
    /// The hungry share is 20 percent or more (Food only).
    Hunger,
    /// A credible telling of a shortage stands alone (Food only).
    Told,
    /// The measure was low and is not any more: the people say so (85).
    Recovery,
}

impl Cause {
    /// Whether the town itself shows the cause, so that a telling is not the reason for the report.
    pub fn measured(self) -> bool {
        matches!(self, Cause::IdleForLack | Cause::Hunger)
    }
}

/// One measure's report as chosen: the cause, the value reported and what the choice left aside.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Selected {
    pub cause: Cause,
    /// The value reported; None when there is no report.
    pub value: Option<u8>,
    /// A telling was held but a measure outranked it (counted for the masked cohort, never the cause).
    pub told_outranked: bool,
    /// The hungry share of the people who may report, in percent (the one `Hunger` reads, whether or not it counted).
    pub share: u8,
}

/// The people who may report today and what the town shows of them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Population {
    /// How many may report.
    pub people: usize,
    /// How many of them are hungry.
    pub hungry: usize,
    /// The workers idle for lack, with the kind they lack, in the report's order (only those who may report).
    pub idle: Vec<(PersonId, Kind)>,
}

impl Population {
    /// The people who may report: not the leader, not removed, and residents when a living world runs.
    pub fn of(world: &World, living: Option<&Living>, rep: &LivingReport, removed: &[PersonId], leader: PersonId) -> Population {
        let reportable = |who| !removed.contains(&who) && who != leader && living.is_none_or(|living| living.is_resident(who));
        let (people, hungry) = world.people.iter().filter(|p| reportable(p.id))
            .fold((0, 0), |(people, hungry), p| (people + 1, hungry + usize::from(rep.hungry.contains(&p.id))));
        let idle = rep.idle_for_lack.iter().copied().filter(|&(who, _)| reportable(who)).collect();
        Population { people, hungry, idle }
    }

    /// The hungry share in percent.
    pub fn share(&self) -> usize {
        self.hungry * 100 / self.people.max(1)
    }

    /// How many workers are idle for lack of a good that bears on `m`.
    pub fn idle_for(&self, m: Measure) -> u8 {
        self.idle.iter().filter(|&&(_, kind)| super::measure_of(kind) == m).count().min(u8::MAX as usize) as u8
    }
}

/// What the leader's morning did with a measure, read after `Leader::act` (the trace is `Treasury::day`, then
/// `Leadership::step`, then `Leader::act`, which reads the leader's picture alone):
/// the picture holds the most confident report of the measure not yet forgotten (`Picture::believed`); a measure whose believed
/// value is `alarm_below` or more is not acted on; a measure with a live (open or taken) task is not given a second one; any
/// other gets a task. So a report can come to nothing in three separate ways, and an act can owe nothing to a telling in four.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Decision {
    /// The picture holds nothing of the measure (no report, or all forgotten, or `alarm_below` 0 kept the telling out): no act.
    NothingBelieved,
    /// A value is believed and is at or above the leader's threshold: a report made, no act.
    Calm { value: u8, alarm: u8 },
    /// A value below the threshold is believed, but a live task for the measure stands: no second task.
    Blocked { value: u8, task: u32 },
    /// A task was made today.
    Published { value: u8, task: u32 },
}

/// The decision of one measure from what is left after the leader's act: the believed value, the threshold, the live task
/// that stood and the task made today.
pub fn decide(believed: Option<overmind::picture::Belief>, alarm: u8, live: Option<u32>, made_today: Option<u32>) -> Decision {
    match (believed, made_today, live) {
        (None, ..) => Decision::NothingBelieved,
        (Some(b), Some(task), _) => Decision::Published { value: b.value, task },
        (Some(b), None, _) if b.value >= alarm => Decision::Calm { value: b.value, alarm },
        (Some(b), None, Some(task)) => Decision::Blocked { value: b.value, task },
        // Below the threshold with no live task and none made today cannot follow `act` (it publishes for exactly that); the
        // arm keeps the function total and reads as calm at the value believed.
        (Some(b), None, None) => Decision::Calm { value: b.value, alarm },
    }
}

/// The report of each measure today: `told` is the value a told shortage stands alone at (`told_value`), `was_low` which
/// measures were reported low before and not yet taken back.
pub fn select(pop: &Population, told: Option<u8>, was_low: &[bool; 5]) -> [Selected; 5] {
    let share = pop.share();
    let mut out = [Selected::default(); 5];
    for m in Measure::ALL {
        let idle_n = pop.idle_for(m);
        let idle = (idle_n > 0).then(|| 30u8.saturating_sub(5 * idle_n.min(3)));
        let food = m == Measure::Food;
        let hunger = (food && share >= 20).then(|| 100u8.saturating_sub(2 * share.min(50) as u8));
        let told = if food { told } else { None };
        let (cause, value) = match (idle, hunger) {
            (Some(i), Some(h)) if h < i => (Cause::Hunger, Some(h)),
            (Some(i), _) => (Cause::IdleForLack, Some(i)),
            (None, Some(h)) => (Cause::Hunger, Some(h)),
            (None, None) => match told {
                Some(v) => (Cause::Told, Some(v)),
                None if was_low[m as usize] => (Cause::Recovery, Some(RECOVERED)),
                None => (Cause::NoReport, None),
            },
        };
        out[m as usize] = Selected { cause, value, told_outranked: cause.measured() && told.is_some(), share: if food { share.min(100) as u8 } else { 0 } };
    }
    out
}
