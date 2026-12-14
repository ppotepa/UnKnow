//! The book in the side: the five tabs and the words of each, as the old book
//! words them. The open tab is the section the old book last had open.

use crate::game::Game;
use pane::model::{Book, Person};

/// Wide enough that the old book's wrapping never breaks a sentence: each entry
/// comes back as whole sentences, and the side wraps them to its own width.
const UNWRAPPED: i32 = 1 << 20;

/// The tab of the side for a section of the old book (Things, Self, Requests, Journal,
/// People): 0 self, 1 things, 2 people, 3 requests, 4 journal.
fn tab_of(section: usize) -> usize {
    match section {
        0 => 1,
        1 => 0,
        2 => 3,
        3 => 4,
        _ => 2,
    }
}

/// The lines of one entry of the old book joined into one text.
fn joined(e: &crate::book::Entry) -> String {
    e.lines.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>().join(" ")
}

/// The book of the player's character, from their own state only.
pub(crate) fn model(g: &Game) -> Book {
    let held = g.soc.goods[g.player.index()];
    let on = |item| held.wielded == Some(item) || held.worn == Some(item);
    let mut things: Vec<String> = vec![format!("{} coins", held.coins)];
    things.extend(g.inventory().into_iter().map(|(item, n)| format!("{n} x {}{}", item.name(), if on(item) { "  (on)" } else { "" })));
    let people = g
        .people_entries(UNWRAPPED)
        .iter()
        .map(|e| {
            let mut lines = e.lines.iter().map(|(l, _)| l.clone());
            let name = lines.next().unwrap_or_default();
            Person { name, known: lines.collect::<Vec<_>>().join(" ") }
        })
        .collect();
    Book {
        tab: tab_of(g.book.section),
        self_lines: g.self_lines(),
        things,
        people,
        requests: g.request_entries(UNWRAPPED).iter().map(joined).collect(),
        journal: g.journal_entries(UNWRAPPED).iter().map(joined).collect(),
    }
}
