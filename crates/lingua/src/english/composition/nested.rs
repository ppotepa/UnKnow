//! A child of a composition that is itself a composition (R3): "... and <question and question> ..." read as a turn of
//! its own inside the turn, in the turn's limits.
//!
//! The limits are explicit. At most [`MAX_NESTING`] compositions stand in one another (the turn, and a child of it); a
//! composition one level deeper is named, never read: its child is `QuestionChild::Beyond`, which makes the turn
//! incomplete and which the reader of turns turns into a `Gap::Unsupported` over its bytes. The questions of the whole
//! tree, children of children included, are counted against the one limit of moves a turn has (`MAX_MOVES`); the
//! questions past it are the turn's `over` bytes, and the turn is incomplete.

use super::*;
use crate::plan::turn::MAX_MOVES;
use std::cell::Cell;

/// The most compositions that stand in one another: the turn itself and a child of it.
pub const MAX_NESTING: usize = 2;

thread_local! {
    /// How many compositions are being read on this thread, from the outermost in.
    static LEVEL: Cell<usize> = const { Cell::new(0) };
}

/// One composition being read: the level goes up for as long as it lives.
pub(super) struct Level;

impl Level {
    pub(super) fn enter() -> Level {
        LEVEL.with(|level| level.set(level.get() + 1));
        Level
    }
}

impl Drop for Level {
    fn drop(&mut self) {
        LEVEL.with(|level| level.set(level.get().saturating_sub(1)));
    }
}

/// The level of the composition being read.
pub(in crate::english) fn level() -> usize {
    LEVEL.with(Cell::get)
}

/// What a child is when it is looked at as a composition.
pub(super) enum Nest {
    /// It is no composition of two or more questions.
    No,
    /// It is one, within the limits.
    Inside(Box<Turn>),
    /// It is one, and it lies past [`MAX_NESTING`].
    Beyond,
}

/// The child at `at` of the line `text`, read as a composition of its own. Its spans are those of the line.
pub(super) fn nest(composition: &Composition, text: &str, at: (usize, usize)) -> Nest {
    // one level past the limit is read, to name what lies beyond it; nothing deeper
    if level() > MAX_NESTING {
        return Nest::No;
    }
    let Some(child) = text.get(at.0..at.1) else { return Nest::No };
    // the child that is the whole line is the composition being read, not one inside it
    if at.0 == 0 && child.trim_end().len() >= text.trim_end_matches(|c: char| c.is_whitespace() || matches!(c, '?' | '.' | '!')).len() {
        return Nest::No;
    }
    let line = format!("{}?", child.trim_end());
    let found = parses_with(composition, &line).into_iter().find(|turn| !turn.is_incomplete() && turn.questions.len() >= 2);
    match found {
        None => Nest::No,
        Some(_) if level() >= MAX_NESTING => Nest::Beyond,
        Some(turn) => Nest::Inside(Box::new(turn.shifted(at.0))),
    }
}

/// Counts the questions of the whole turn against the limit of moves. Past it the turn is incomplete and the bytes from
/// the first question past the limit to the last are `over`.
pub(super) fn limit(turn: &mut Turn) {
    let spans: Vec<(usize, usize)> = turn.leaves().iter().map(|q| q.span).collect();
    if spans.len() > MAX_MOVES {
        turn.over = Some((spans[MAX_MOVES].0, spans[spans.len() - 1].1));
        turn.incomplete = true;
    }
}

#[cfg(test)]
#[path = "nested_tests.rs"]
mod tests;
