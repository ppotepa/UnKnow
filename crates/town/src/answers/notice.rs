//! The notice board as anyone may be pointed to it (RAPORT A5; contract C3 of the playtest work): a posting is public, so
//! what is posted is told with no acquaintance asked for, to one who seeks work and to one who asks what is on the board.
//! Said by the same line the book gives a request (`news::work_line`), never by a string.

use super::news::{work_line, Ask};
use crate::request::Request;
use crate::speech::Ground;
use lingua::english::SpeechPlan;
use crate::Life;

impl Life {
    /// The id of the first open request anyone may be pointed to: a posting is public, so no acquaintance is asked for.
    /// A request that is done or lapsed is not one. (Whether its beast is already dead needs the sim: see [`posted`].)
    pub fn notice_hint(&self) -> Option<u32> {
        self.requests.iter().find(|r| r.open()).map(|r| r.id)
    }
}

/// The first request on the board that can still be done: open, and its cause (the beast) not gone.
pub(crate) fn posted<'a>(g: &Ground<'a>) -> Option<&'a Request> {
    g.requests.iter().find(|r| r.open() && !r.beast_gone(g.sim))
}

/// What the board holds as the listener tells it: the deed of the first request posted ("Someone should kill the boar."),
/// whoever asks and whoever tells.
pub(crate) fn board_line(a: &Ask) -> Option<SpeechPlan> {
    posted(a.g).map(|r| work_line(a, r))
}

#[cfg(test)]
#[path = "notice_tests.rs"]
mod tests;
