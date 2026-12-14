//! The Overmind of one town: what its people say and believe, and the small
//! machine that turns one exchange of a talk into exact operations.
//!
//! A mind facing a moment gets a `Situation`. A `Policy` reads it and returns
//! a short list of `Op`s. `apply` checks each one against hard limits and
//! carries it out on the minds, the town and tension. The engine in the game
//! builds the situation; nothing here draws a picture or words a sentence.
#![forbid(unsafe_code)]

mod apply;
mod op;
mod past;
mod rules;
mod society;
mod town;

pub use apply::{apply, Book, Done, Note, MAX_OPS};
pub use op::{spell_claim, Bond, Op, Strand};
pub use past::{past, Roots};
pub use rules::Rules;
pub use society::{hears, Exchange, Moment, Persona, Situation, Society};
pub use town::{impression, Rumour, Town};

/// A mind that decides. `Rules` is the hand-written one; a trained network can
/// stand behind the same trait later.
pub trait Policy {
    fn decide(&mut self, s: &Situation) -> Vec<Op>;
}

#[cfg(test)]
mod tests;
