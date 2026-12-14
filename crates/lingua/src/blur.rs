//! Lowering the detail of a frame, one role by one step.
//!
//! This one mechanism serves half-heard talk, fading memory and news worn
//! down as it is passed on. A role a verb needs never blurs to nothing: it
//! stops at its last rung (someone, an animal, or an unspecified participant;
//! in town or outside; the thing itself).

use kernel::PersonId;

use crate::frame::Frame;
use crate::parts::{Ref, Thing, When, Where};
use crate::verb::Role;

/// A day counts as "lately" for this many days after it.
const LATELY_DAYS: u32 = 30;

impl Ref {
    /// One step down: person, their kind, someone; beast, unidentified animal.
    /// Required roles keep their last category; optional roles become absent.
    /// An unspecified participant remains neutral and the town stays itself.
    pub fn blur(self, kind_of: &dyn Fn(PersonId) -> u8, needed: bool) -> Ref {
        match self {
            Ref::Person(p) => Ref::Kind(kind_of(p)),
            Ref::Kind(_) => Ref::Someone,
            Ref::Beast(_) => Ref::SomeBeast,
            Ref::Someone | Ref::SomeBeast | Ref::Unspecified if needed => self,
            Ref::Someone | Ref::SomeBeast | Ref::Unspecified => Ref::Unknown,
            Ref::Town => Ref::Town,
            Ref::Unknown => Ref::Unknown,
        }
    }
}

impl Where {
    /// One step down: at, near, in town, unknown; or direction, outside,
    /// unknown. A needed role stops at in town or outside.
    pub fn blur(self, needed: bool) -> Where {
        let next = match self {
            Where::At(p) => Where::Near(p),
            Where::Near(_) => Where::InTown,
            Where::Wild(_) => Where::Outside,
            Where::InTown | Where::Outside | Where::Unknown => Where::Unknown,
        };
        if needed && next == Where::Unknown {
            self
        } else {
            next
        }
    }
}

impl When {
    /// One step down: the day, about then, lately (or long ago when the day is
    /// more than a month before `today`), long ago, unknown.
    pub fn blur(self, today: u32, needed: bool) -> When {
        let next = match self {
            When::Day(d) => When::About(d),
            When::About(d) if today.saturating_sub(d) <= LATELY_DAYS => When::Lately,
            When::About(_) | When::Lately => When::LongAgo,
            When::LongAgo | When::Unknown => When::Unknown,
        };
        if needed && next == When::Unknown {
            self
        } else {
            next
        }
    }
}

impl Thing {
    /// One step down: the thing to nothing. A needed role keeps it.
    pub fn blur(self, needed: bool) -> Thing {
        if needed {
            self
        } else {
            Thing::None
        }
    }
}

impl Frame {
    /// The frame with one role one step less exact. `kind_of` gives the kind
    /// of a person; `today` is the day now. A role the verb does not take is
    /// already empty and stays so. Never raises `specificity`, and never makes
    /// a valid frame invalid.
    pub fn blur(&self, role: Role, kind_of: &dyn Fn(PersonId) -> u8, today: u32) -> Frame {
        let needed = self.verb.needs(role);
        let mut f = *self;
        match role {
            Role::Agent => f.agent = self.agent.blur(kind_of, needed),
            Role::Patient => f.patient = self.patient.blur(kind_of, needed),
            Role::Thing => f.thing = self.thing.blur(needed),
            Role::Place => f.place = self.place.blur(needed),
            Role::Time => f.time = self.time.blur(today, needed),
        }
        f
    }
}
