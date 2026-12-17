//! Multi-hop concept recall and joined answers from `know::Minds` and `lingua::mcl::dict` (stage 9, 9S2).
use crate::speech::Ground;
use kernel::{GameTime, PersonId};
use know::context::Context;
use lingua::english::{Reading, Register, SpeechPlan};

/// Answers multi-hop concept join questions and wide told-fact recall purely from `me`'s `know::Minds`
/// and `lingua::mcl::dict` (never inventing ground truth `me` could not know).
pub fn reply(
    _me: PersonId,
    _asker: PersonId,
    _reading: &Reading,
    _ctx: &Context,
    _g: &Ground,
    _now: GameTime,
    _reg: Register,
) -> Option<SpeechPlan> {
    None
}
