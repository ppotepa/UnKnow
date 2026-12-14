//! What the town did, reported for the chronicle.
//!
//! The town knows nothing of files or event numbers. Each report carries a
//! mark, its serial number over the whole run, and up to two causes, each of
//! which names an event the driver gave, an earlier report by its mark, or
//! something the chronicle itself can look up (where a person got a frame,
//! this morning's snapshot, the trouble, an entry of the board). The game's
//! journal turns each report into one line or a few, with those causes.

use kernel::{EventId, PersonId, PlaceId};
use know::Told;
use overmind::Op;
use world::{Frame, Names, Thing};

use crate::drive::Drive;
use crate::intent::Intent;

/// What a report follows from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cause {
    None,
    /// An event the driver wrote and gave the town.
    Event(EventId),
    /// An earlier report, by its mark.
    Mark(u32),
    /// The event that gave a person this frame.
    Source(PersonId, Frame),
    /// The event a frame on the board reports: its deed, incident or quarrel.
    Claim(Frame),
    /// This morning's snapshot of the town.
    Snap,
    /// The event that began the town's trouble.
    Trouble,
    /// An entry of today's board, by its index.
    Board(usize),
}

impl Cause {
    /// The cause for an event the driver may or may not have written.
    pub fn event(id: Option<EventId>) -> Cause {
        id.map_or(Cause::None, Cause::Event)
    }
}

/// Something a person did in carrying out an intent.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// Set out to find a person. `SEEK edda bram`
    Seek { who: PersonId, to: PersonId },
    /// Set out for a place. `GOTO edda p3`
    Go { who: PersonId, to: PlaceId },
    /// Keeps away from a place until a day. `AVOID edda p15 until:d64`
    Avoid { who: PersonId, place: PlaceId, until: u32 },
    /// Asked a person and got a fuller frame, or nothing. `ASKED edda bram got:-`
    Asked { who: PersonId, of: PersonId, got: Option<Frame> },
    /// Offered a person help, work or goods. `OFFER edda bram help`
    Offered { who: PersonId, to: PersonId, thing: Thing },
    /// Gave up an intent that could not be carried out in time. `GAVEUP edda warn`
    GaveUp { who: PersonId, what: &'static str },
}

impl Act {
    /// The one-line spelling, in the manner of the operations.
    pub fn spell(&self, n: &dyn Names) -> String {
        let name = |p: PersonId| n.person(p).split_whitespace().collect::<Vec<_>>().join("-").to_lowercase();
        match *self {
            Act::Seek { who, to } => format!("SEEK {} {}", name(who), name(to)),
            Act::Go { who, to } => format!("GOTO {} {}", name(who), n.place(to)),
            Act::Avoid { who, place, until } => format!("AVOID {} {} until:d{until}", name(who), n.place(place)),
            Act::Asked { who, of, got } => {
                let got = got.map_or("-".to_string(), |f| overmind::spell_frame(&f, n));
                format!("ASKED {} {} got:{got}", name(who), name(of))
            }
            Act::Offered { who, to, thing } => {
                let t = match thing {
                    Thing::Help => "help".to_string(),
                    Thing::Work => "work".to_string(),
                    Thing::Item(i) => n.item(i),
                    _ => "goods".to_string(),
                };
                format!("OFFER {} {} {t}", name(who), name(to))
            }
            Act::GaveUp { who, what } => format!("GAVEUP {} {what}", name(who)),
        }
    }
}

/// What one report says happened.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum What {
    /// A person gained a belief; `how` says how (`saw`, `attacked`,
    /// `from:board entry:2`); `whole` is the fuller frame it merged into.
    Learnt { who: PersonId, claim: Frame, whole: Option<Frame>, how: String },
    /// A person saw a deed and took in this much of it; `new` when they did not hold it.
    Seen { who: PersonId, took: Frame, new: bool },
    /// One person told another a frame, and how it was taken.
    Told { from: PersonId, to: PersonId, claim: Frame, told: Told, whole: Option<Frame> },
    /// The strength of a frame in the town's talk moved.
    Rumour { claim: Frame, by: i8, before: u8, after: u8 },
    /// An operation carried out, with the value it moved.
    Op { op: Op, before: i32, after: i32 },
    /// A memory lost detail with age, or was forgotten (`now` none).
    Faded { who: PersonId, was: Frame, now: Option<Frame> },
    /// An entry of the board, by its index from the top; index 0 begins a new board.
    Entry { index: usize, claim: Option<Frame>, author: Option<PersonId>, reward: u16, text: String },
    /// A person read the board.
    Read { who: PersonId, entries: usize },
    /// A person formed an intent from what they learnt.
    Intent { who: PersonId, intent: Intent, score: u8, drive: Drive },
    /// A person did something to carry out an intent.
    Act(Act),
}

/// One report: its mark, where it happened, what, and why.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Report {
    pub mark: u32,
    pub place: Option<PlaceId>,
    pub what: What,
    pub because: [Cause; 2],
}
