//! Duties: what one person has bound themselves to toward another in talk (docs/lingua.md section 22.16). A promise makes
//! a duty; it ends as done, broken or void. Reservations and pacts stay in `commitment.rs`, and a reward is paid only
//! by the request book (`request.rs`).

use kernel::{GameTime, PersonId};
use lingua::mcl::Message;

/// How a duty stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DutyStatus {
    Open,
    Done,
    Broken,
    Void,
}

/// One thing `debtor` is bound to toward `creditor`. People in the messages are world ids.
#[derive(Clone, Debug, PartialEq)]
pub struct Duty {
    pub id: u32,
    pub debtor: PersonId,
    pub creditor: PersonId,
    /// What must come about.
    pub content: Message,
    /// What must come about first ("when you kill the boar").
    pub condition: Option<Message>,
    /// The last day it can be kept on (zero-based).
    pub due_day: Option<u32>,
    pub status: DutyStatus,
    pub made: GameTime,
    /// The posted request it belongs to.
    pub request: Option<u32>,
}

/// The most duties kept; the oldest closed one goes first, then the oldest.
pub const MAX_DUTIES: usize = 64;

/// The duties of the town, oldest first.
#[derive(Clone, Debug, Default)]
pub struct Duties {
    list: Vec<Duty>,
}

impl Duties {
    /// The open duties between two people, either way, oldest first.
    pub fn between(&self, a: PersonId, b: PersonId) -> Vec<&Duty> {
        self.list.iter().filter(|d| d.status == DutyStatus::Open
            && ((d.debtor == a && d.creditor == b) || (d.debtor == b && d.creditor == a))).collect()
    }

    /// The open duties of one person, oldest first.
    pub fn of(&self, debtor: PersonId) -> Vec<&Duty> {
        self.list.iter().filter(|d| d.status == DutyStatus::Open && d.debtor == debtor).collect()
    }
}
