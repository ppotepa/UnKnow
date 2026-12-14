//! The frame itself: one concept with its roles, held in one mode.

use kernel::Hash64;

use crate::parts::{Ref, Thing, When, Where};
use crate::verb::{Role, Verb};

/// How a frame is held: as so, as not so, as perhaps so, as wished by
/// someone, or as a question (about one role, or whether it is so at all).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Mode {
    Fact,
    Not,
    Maybe,
    Wants(Ref),
    Asks(Role),
    AsksIf,
}

/// One thing meant: a concept with its roles, held in a mode.
///
/// A role that says nothing is `Ref::Unknown`, `Thing::None`, `Where::Unknown`
/// or `When::Unknown`. Said is not so: see [`Frame::asserts`].
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Frame {
    pub verb: Verb,
    pub agent: Ref,
    pub patient: Ref,
    pub thing: Thing,
    pub place: Where,
    pub time: When,
    pub mode: Mode,
}

impl Frame {
    /// A frame of this verb with nothing said, held as so.
    pub fn new(verb: Verb) -> Frame {
        Frame {
            verb,
            agent: Ref::Unknown,
            patient: Ref::Unknown,
            thing: Thing::None,
            place: Where::Unknown,
            time: When::Unknown,
            mode: Mode::Fact,
        }
    }

    /// Sets who did it.
    pub fn agent(mut self, r: Ref) -> Frame {
        self.agent = r;
        self
    }

    /// Sets to whom it was done.
    pub fn patient(mut self, r: Ref) -> Frame {
        self.patient = r;
        self
    }

    /// Sets what was given, taken, needed or felt.
    pub fn thing(mut self, t: Thing) -> Frame {
        self.thing = t;
        self
    }

    /// Sets where.
    pub fn at(mut self, w: Where) -> Frame {
        self.place = w;
        self
    }

    /// Sets when.
    pub fn on(mut self, t: When) -> Frame {
        self.time = t;
        self
    }

    /// Sets how the frame is held.
    pub fn mode(mut self, m: Mode) -> Frame {
        self.mode = m;
        self
    }

    /// True when the role says nothing.
    pub fn is_absent(&self, role: Role) -> bool {
        match role {
            Role::Agent => self.agent == Ref::Unknown,
            Role::Patient => self.patient == Ref::Unknown,
            Role::Thing => self.thing == Thing::None,
            Role::Place => self.place == Where::Unknown,
            Role::Time => self.time == When::Unknown,
        }
    }

    /// True when the frame is well formed: it says nothing in a role its verb
    /// does not take, every needed role is said (unless the frame asks for
    /// that very role), and a question asks for a role the verb takes.
    pub fn valid(&self) -> bool {
        let asked = match self.mode {
            Mode::Asks(r) => Some(r),
            _ => None,
        };
        if asked.is_some_and(|r| !self.verb.takes(r)) {
            return false;
        }
        Role::ALL.into_iter().all(|r| {
            let absent = self.is_absent(r);
            let stray = absent || self.verb.takes(r);
            let missing = absent && self.verb.needs(r) && asked != Some(r);
            stray && !missing
        })
    }

    /// True for `Fact` and `Not` only. A wish, a guess and a question assert
    /// nothing: said is not so.
    pub fn asserts(&self) -> bool {
        matches!(self.mode, Mode::Fact | Mode::Not)
    }

    /// How much is still known: the sum of the rungs of the five roles.
    pub fn specificity(&self) -> u8 {
        self.agent.rank()
            + self.patient.rank()
            + self.thing.rank()
            + self.place.rank()
            + self.time.rank()
    }

    /// Feeds the frame into a hash, so that memory can hash what it holds.
    pub fn hash_into(&self, h: &mut Hash64) {
        h.u8(self.verb as u8);
        self.agent.hash_into(h);
        self.patient.hash_into(h);
        self.thing.hash_into(h);
        self.place.hash_into(h);
        self.time.hash_into(h);
        match self.mode {
            Mode::Fact => h.u8(0),
            Mode::Not => h.u8(1),
            Mode::Maybe => h.u8(2),
            Mode::Wants(r) => {
                h.u8(3);
                r.hash_into(h);
                h.u8(3)
            }
            Mode::Asks(role) => h.u8(4).u8(role as u8),
            Mode::AsksIf => h.u8(5),
        };
    }
}
