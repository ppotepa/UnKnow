//! An opt-in laboratory view of the wrongs and losses felt in `deeds`.
//! A later speech choice has its own evidence in [super::Trace].

use std::collections::VecDeque;

use kernel::{EventId, GameTime, PersonId};
use overmind::affect::{Affect, Appraisal, Social};

use crate::Life;

/// Maximum records kept between drains, across the town.
pub const KEEP: usize = 64;

/// The interest at stake in the event, not a goal assigned to the resident.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Interest {
    Safety,
    Property,
    Respect,
    Honesty,
    Other,
}

/// The gate in the town and the store in society are separate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Update {
    Disabled,
    Missing,
    /// The input to Society before it dates the appraisal. Use [Cause::at] for the clock.
    Applied { input: Appraisal, before: Affect, after: Affect },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cause {
    pub at: GameTime,
    pub event: Option<EventId>,
    /// Whose feelings were considered.
    pub who: PersonId,
    /// Who suffered the wrong, if known. A confession may be heard by someone else.
    pub target: Option<PersonId>,
    /// Only the actor known to the resident, never an unseen thief.
    pub by: Option<PersonId>,
    pub social: Social,
    pub hunger: Option<u8>,
    pub update: Update,
}

impl Cause {
    pub fn interest(&self) -> Interest {
        match self.social {
            Social::Loss | Social::Attack => Interest::Safety,
            Social::Theft => Interest::Property,
            Social::Insult => Interest::Respect,
            Social::Lie => Interest::Honesty,
            _ => Interest::Other,
        }
    }
}

/// The newest records in chronological order. Draining starts a fresh count.
#[derive(Clone, Debug, Default)]
pub struct AppraisalTrace {
    pub records: VecDeque<Cause>,
    pub dropped: u32,
}

impl AppraisalTrace {
    pub(crate) fn push(&mut self, cause: Cause) {
        if self.records.len() == KEEP {
            self.records.pop_front();
            self.dropped = self.dropped.saturating_add(1);
        }
        self.records.push_back(cause);
    }
}

impl Life {
    /// Off by default. Switching off also discards pending observations.
    pub fn watch_appraisals(&mut self, on: bool) {
        if on {
            self.deeds.appraisals.get_or_insert_with(Default::default);
        } else {
            self.deeds.appraisals = None;
        }
    }

    /// Inspect the bounded history without taking it.
    pub fn appraisal_observations(&self) -> Option<&AppraisalTrace> {
        self.deeds.appraisals.as_deref()
    }

    /// None while disabled. Taking the records leaves the observer on.
    pub fn take_appraisals(&mut self) -> Option<AppraisalTrace> {
        self.deeds.appraisals.as_deref_mut().map(std::mem::take)
    }
}
