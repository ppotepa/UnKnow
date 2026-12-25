//! One move of the resident's own at the end of a reply (switch `initiative`).
use kernel::{GameTime, PersonId};
use know::context::Context;
use lingua::mcl::Message;
use lingua::speech_plan::SpeechPlan;

use super::compose::Heard;
use super::{Trade, Turn};
use crate::speech::Ground;

pub(crate) enum OwnMove {
    /// A part of a told event that was left open.
    AskOpenRole(Message),
    /// What the visitor asked of the resident, asked of the visitor.
    AskBack(Message),
    Tie(SpeechPlan),
    Related(SpeechPlan),
    Need(SpeechPlan),
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn pick(_turn: &Turn, _heard: &Heard, _me: PersonId, _asker: PersonId, _ctx: &mut Context, _g: &Ground, _now: GameTime, _tr: &Trade) -> Option<OwnMove> {
    None
}
