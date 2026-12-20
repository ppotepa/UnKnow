//! What the short `/why` line adds when the engine says more than the first six keys.
//!
//! An old engine sends six keys and the line stays as it was. A newer one adds `limit`, `chosen_moves`, `tied` and
//! others; only what changes the reading of the answer is shown, in a few words, so the answer stays two lines.
//! A key this build does not know is ignored.

use crate::protocol::Event;

fn value<'a>(events: &'a [Event], wanted: &str) -> Option<&'a str> {
    events.iter().find_map(|event| match event {
        Event::Why { key, value } if key == wanted => Some(value.as_str()),
        _ => None,
    })
}

/// The words appended to the reasons line: the limit the reader hit (the cause is not always known), a tie between
/// readings, and how many moves of the chosen plan there are. Empty for an answer of the first six keys.
pub fn extras(events: &[Event]) -> String {
    let mut out = String::new();
    match value(events, "limit") {
        Some("none") | None => {}
        Some("unspecified") => out.push_str(" · limit (cause unknown)"),
        Some(other) => out.push_str(&format!(" · limit {other}")),
    }
    if let Some(tied) = value(events, "tied").and_then(|t| t.parse::<usize>().ok()).filter(|t| *t > 1) {
        out.push_str(&format!(" · tied {tied}"));
    }
    match value(events, "chosen_moves") {
        Some("none") | None => {}
        Some(moves) => out.push_str(&format!(" · moves {}", moves.split(" || ").count())),
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::App;
    use crate::engine::{Engine, FakeEngine};

    fn why(key: &str, value: &str) -> Event {
        Event::Why { key: key.to_string(), value: value.to_string() }
    }

    fn reasons(events: &[Event]) -> String {
        let actions = App::new().on_why(events);
        assert_eq!(actions.len(), 2, "{actions:?}");
        match &actions[0] {
            crate::app::Action::Print(entry) => entry.text.clone(),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn an_old_answer_of_six_keys_keeps_its_line() {
        let events = FakeEngine::new().send("/why").unwrap();
        assert_eq!(extras(&events), "");
        assert_eq!(reasons(&events), "read yes · kept yes · listening calm · focus Wina");
    }

    #[test]
    fn an_extended_answer_shows_the_limit_and_the_tie_in_two_lines() {
        let events = FakeEngine::with_extended_why().send("/why").unwrap();
        assert_eq!(
            reasons(&events),
            "read yes · kept yes · listening calm · focus Wina · limit (cause unknown) · tied 2"
        );
    }

    #[test]
    fn chosen_moves_are_counted_and_a_foreign_key_is_ignored() {
        let events = [why("chosen_moves", "a || b"), why("limit", "none"), why("tied", "1"), why("from_the_future", "?")];
        assert_eq!(extras(&events), " · moves 2");
        assert_eq!(extras(&[why("limit", "unsupported")]), " · limit unsupported");
        assert_eq!(extras(&[why("tied", "x")]), "");
    }
}
