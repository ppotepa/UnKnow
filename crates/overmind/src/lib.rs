//! The Overmind of one town: what its people say and believe, and the small
//! machine that turns one exchange of a talk into exact operations.
//!
//! A mind facing a moment gets a `Situation`. A `Policy` reads it and returns
//! a short list of `Op`s. `apply` checks each one against hard limits and
//! carries it out on the minds, the town and tension. The engine in the game
//! builds the situation; nothing here draws a picture or words a sentence.
#![forbid(unsafe_code)]

pub mod affect;
pub mod collective;
pub mod council;
#[cfg(test)]
mod affect_tests;
mod apply;
#[cfg(feature = "fx")]
mod doors;
mod hunt;
pub mod leader;
mod group;
pub mod groups;
mod op;
mod past;
pub mod picture;
pub mod person_reward;
pub mod reward;
mod record;
mod replay;
mod rules;
mod said;
mod society;
mod spell;
mod standing;
mod taste;
mod town;
mod trade;
pub mod wounds;

pub use hunt::{strike, strike_together, thanks_claim, Beast, Blow};
#[cfg(feature = "fx")]
pub use doors::{claim_of, group_catch, group_correction, group_hear, spell_frame, thanks};
pub use group::{group_catch_claim, group_correction_claim, group_hear_claim};
pub use apply::{apply, Book, Change, Done, Note, MAX_OPS};
pub use spell::spell_message;
pub use op::{item_word, spell_claim, Bond, Op, Strand};
pub use past::{past, Roots};
pub use record::{record, record_phase, RecordPhase};
pub use replay::{decode_record_phase, replay_record_phase};
pub use rules::Rules;
pub use said::{claim_from, own_wrong};
pub use society::{hears, Exchange, Flow, Moment, Persona, Situation, Society};
pub use taste::{kind_of, suspicion_score, GiftAppraisal, GiftContext, Reason, TasteKind, Tastes, MAX_TASTES};
pub use town::{impression, Rumour, Town};
pub use trade::{ask, ask_lot, bid, bid_lot, coins_due, give_way, lot_floor, settle_lot, Deal, Haggle, Lot, Refusal, Reply, DISTRUST, LOT_LINES};

/// A mind that decides. `Rules` is the hand-written one; a trained network can
/// stand behind the same trait later.
pub trait Policy {
    fn decide(&mut self, s: &Situation) -> Vec<Op>;

    /// How the answer sits with the speaker, who decides this for themselves:
    /// `s` is the speaker's own situation and `reply` the act they were answered with.
    fn react(&mut self, s: &Situation, reply: Option<talk::Act>) -> Vec<Op> {
        rules::aftermath(s, reply)
    }
}

#[cfg(test)]
mod tests;
