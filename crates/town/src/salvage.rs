//! What is made of a line with no reading (switch `salvage`): at most one answer that exists already, about what was caught of the
//! line, said as a guess. It never does a deed.
use kernel::{GameTime, PersonId};
use know::context::Context;
use lingua::plan::Partial;

use crate::reply::{Trade, Turn};
use crate::speech::Ground;

pub(crate) fn answer(_partial: &Partial, _me: PersonId, _asker: PersonId, _ctx: &mut Context, _g: &Ground, _now: GameTime, _tr: &Trade) -> Option<Turn> {
    None
}
