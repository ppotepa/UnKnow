//! A line a repair completed from a short answer is read again whole to see whether it is an introduction (RAPORT A3): "My name is"
//! was asked about ("What is your name?"), "Tom" answers it, and the line the answer completes ("My name is Tom") goes the way
//! of "My name is Tom": the greeting and the resident's own name, not "What do you mean?". Only the introduction is taken from
//! the completed line; every other binding stays as the answer alone gave it.

use super::*;

impl Chat {
    /// The introduction binding of the line `completed` (the whole line the repair made), or none.
    pub(super) fn completed_introduction(&self, completed: &str, cx: &LanguageContext, analysis: &Analysis, dialogue: &Dialogue) -> Option<Binding> {
        let facts = lingua::english::listener_facts(cx);
        let turns = self.language.read_for_listener(completed, &lingua::mcl::Context::default(), &facts.view()).turns;
        binding(&turns, analysis, dialogue, completed).filter(|b| matches!(b, Binding::Introduction))
    }
}
