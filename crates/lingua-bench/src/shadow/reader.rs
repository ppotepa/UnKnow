//! Which reader gave the best message of a line, as far as the engine says it: the route (the port's turn reading or the
//! older analysis) and, when the chart reader or the construction reader names one, its construction.

use lingua::english::constructions::read::read as construction_read;
use lingua::english::graph::view;
use lingua::english::LanguageContext;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// Where the best message came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// The port's turn reading stood.
    Turns,
    /// The older analysis gave the message.
    Analyze,
    /// Nothing stood.
    None,
}

/// `route/construction`, or `-` when nothing can be said. The construction is the one the chart reader (`graph::view`) names
/// for the line and, failing that, the kind the construction reader (`constructions::read`) gives. Call it with the switches
/// of the side set.
pub fn name(route: Route, line: &str, cx: &LanguageContext) -> String {
    let route_name = match route {
        Route::Turns => "turns",
        Route::Analyze => "analyze",
        Route::None => return "-".to_string(),
    };
    let found = catch_unwind(AssertUnwindSafe(|| {
        view(line, cx).construction.map(|c| format!("graph:{c}")).or_else(|| construction_read(line, cx).map(|b| format!("kind:{}", b.kind)))
    }));
    format!("{route_name}/{}", found.ok().flatten().unwrap_or_else(|| "-".to_string()))
}
