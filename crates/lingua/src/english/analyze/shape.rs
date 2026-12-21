//! The count of the shapes of the older readers (docs/lingua.md 22.22): which function that recognises one kind of line gave a
//! reading. The count exists only in the test build; in the game `shape!` is its expression and nothing else.

/// `shape!("module/name", expr)` is `expr`; in the test build it also records that the shape gave a reading when `expr` is `Some`.
macro_rules! shape {
    ($name:expr, $e:expr) => {{
        let got = $e;
        #[cfg(test)]
        $crate::english::analyze::shape::seen($name, got.is_some());
        got
    }};
}
pub(in crate::english) use shape;

#[cfg(test)]
thread_local! {
    static HITS: std::cell::RefCell<std::collections::BTreeSet<&'static str>> = const { std::cell::RefCell::new(std::collections::BTreeSet::new()) };
}

/// Notes a shape that gave a reading.
#[cfg(test)]
pub(in crate::english) fn seen(name: &'static str, gave: bool) {
    if gave {
        HITS.with(|h| {
            h.borrow_mut().insert(name);
        });
    }
}

/// The shapes that gave a reading since the last call, and forgets them.
#[cfg(test)]
pub(in crate::english) fn take() -> Vec<&'static str> {
    HITS.with(|h| std::mem::take(&mut *h.borrow_mut()).into_iter().collect())
}

#[cfg(test)]
mod count;

/// The message the turn reading gives a line (the reading the game uses): the first valid move of the first turn, or none.
/// The older-route tests that pinned a shape assert through this.
#[cfg(test)]
pub(in crate::english) fn turn_message(line: &str, cx: &crate::english::LanguageContext) -> Option<crate::mcl::Message> {
    use crate::plan::LanguagePort;
    let turns = crate::english::port::English::new(cx).read_turn(line, &crate::mcl::Context::default());
    turns.turns.iter().flat_map(|t| &t.moves).map(|m| m.meaning.clone()).find(|m| m.validate().is_ok())
}
