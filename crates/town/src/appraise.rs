//! What a line means to the one who hears it (switch `appraise`): the wrong it tells of, whose it is, how grave, whether it is news.
//! The reply (`reply/compose.rs`), the bond and what is kept in memory read one appraisal and not the verb of the line.
use kernel::{GameTime, PersonId};
use lingua::mcl::Message;

use crate::speech::Ground;

/// Who has a part in a wrong, seen from the talk it is told in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Party {
    Speaker,
    Hearer,
    Named(PersonId),
    Someone,
    Unknown,
}

/// A wrong a line tells of. `deed` is a name of the legend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Wrong {
    pub by: Party,
    pub to: Party,
    pub deed: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Novelty {
    New,
    Held,
    Contradicts,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Appraisal {
    /// What the line does to the hearer (`slight::classify`).
    pub slight: Option<crate::slight::Kind>,
    /// The wrong it tells of, after `wrongdoing::normalise`.
    pub wrong: Option<Wrong>,
    /// `world::About::gravity` of the deed as normalised, 0 to 4.
    pub gravity: u8,
    /// The trade of the hearer answers for such a wrong (`answers::statement::heeds::guards`).
    pub duty: bool,
    pub novelty: Novelty,
    /// `interest::interest_in_message`, 0 to 100.
    pub interest: u8,
}

/// The appraisal of `m`, said by `by` to `to`.
pub(crate) fn appraise(m: &Message, by: PersonId, to: PersonId, g: &Ground, _now: GameTime) -> Appraisal {
    Appraisal {
        slight: crate::slight::classify(m, by, to),
        wrong: None,
        gravity: 0,
        duty: false,
        novelty: Novelty::New,
        interest: crate::interest::interest_in_message(to, m, g),
    }
}
