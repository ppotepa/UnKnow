//! A request to mend the talk, of the two kinds a reply tells apart: "Pardon?" (the line was not heard) and "I don't follow."
//! (the line was heard and its content not taken in).
//!
//! The chart vouches for each shape (`not-heard-*` and `not-followed-*` of `languages/en/constructions/chart-*.ron`) and the kind is the
//! construction's, never a word of the line. The reader keeps no act for it besides the bare `Clarify` that both of them
//! read as in [`super::super::analyze`]; this is the typed reading beside it, for a town that answers them differently
//! (`answers/talk.rs`: [`RepairRequest::Repeat`] is the line again, whole; [`RepairRequest::Reword`] is the same
//! proposition said more plainly, or with more said). It decides nothing about what the line was.

use super::chart;
use super::LanguageContext;

/// What a line asks of the one who spoke the line before it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RepairRequest {
    /// "Pardon?", "Sorry?", "Come again?", "I didn't catch that.": the line was not heard; say it again.
    Repeat,
    /// "I don't follow.", "I don't get it.": the line was heard and not taken in; say the same thing more plainly, or with more.
    Reword,
}

/// The constructions of the grammar that are a request to hear the line again.
const NOT_HEARD: [&str; 4] = ["not-heard-pardon", "not-heard-sorry", "not-heard-again", "not-heard-missed"];
/// The constructions of the grammar that are a request to have the line made plainer.
const NOT_FOLLOWED: [&str; 2] = ["not-followed-follow", "not-followed-get"];

/// The request a whole line makes, or none when the chart reads it as no such request. The line is the whole turn: a request
/// with something else said after it is not one. `cx` is the reader's context; no part of it changes the kind.
pub fn repair_request(text: &str, _cx: &LanguageContext) -> Option<RepairRequest> {
    let accept: Vec<&str> = NOT_HEARD.iter().chain(NOT_FOLLOWED.iter()).copied().collect();
    chart::picked(text, &accept, |name, _, _| {
        Some(if NOT_HEARD.contains(&name) { RepairRequest::Repeat } else { RepairRequest::Reword })
    })
}

#[cfg(test)]
mod repair_tests;
