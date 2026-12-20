//! What a resident says to a visitor's line about themselves (decision 307, overmind.md "Facts about a visitor"):
//! the engine picks the reaction from the world, the first rule that holds. Filled by card H5.

use lingua::english::SpeechPlan;

use super::own::Ask;
use crate::player_facts::{Fact, Said};

/// The reaction to `told`, the facts this line gave, with `known` the facts already held of the visitor;
/// `None` when no rule holds and the caller keeps its own answer.
pub(crate) fn react(a: &Ask, told: &[Said], known: &[Fact]) -> Option<SpeechPlan> {
    let _ = (a, told, known);
    None
}

#[cfg(test)]
#[path = "visitor_tests.rs"]
mod tests;
