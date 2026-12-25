//! The one exit of a reply: the answer is checked against the question (switch `basis`, `covering.rs`), then at most one move of the
//! resident's own is added (switch `initiative`, `own_move.rs`).
use kernel::{GameTime, PersonId};
use know::context::Context;
use lingua::mcl::Message;

use super::{Trade, Turn};
use crate::appraise::Appraisal;
use crate::speech::Ground;

/// The line the turn answers, as it was read, and what it means to the one who answers.
pub(crate) struct Heard<'a> {
    pub message: Option<&'a Message>,
    /// None with the switch `appraise` off.
    pub appraisal: Option<&'a Appraisal>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn compose(turn: Turn, _heard: &Heard, _me: PersonId, _asker: PersonId, _ctx: &mut Context, _g: &Ground, _now: GameTime, _tr: &Trade) -> Turn {
    turn
}
