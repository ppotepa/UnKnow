//! The composer's readings of its own wordings, kept (decision 486, docs/lingua.md 22.28).
//!
//! [`super::dress`] asks what a sentence reads as: the plain wording, every paraphrase of it and the candidate
//! the choice settles on. The same sentence comes back in the same context again and again (a resident that has
//! the same thing to say weighs it at every turn of its mind), so the first reading of each (text, context) is kept
//! for the thread.
//!
//! The key holds the text, the whole context as written out, and the switches of this thread that the reader
//! consults and that can be asked from here. Not in it, because only the laboratory and tests set them and no
//! public question gives them: the readers switched off by name, a test's chart budget, a reloaded composition,
//! question or dialogue grammar, and the speaker's wording of a graph entry. A run with `UKNOWN_KEPT=checked`
//! computes every kept reading again.

use std::cell::RefCell;

use super::super::{composition, dialogue, frame, graph, read, speech, turns};
use super::*;
use crate::english::realize::wording::canon;
use crate::kept::{kept, Store};

/// How many readings a thread keeps.
const MOST: usize = 2048;

/// What a wording reads as: the meaning of the first reading with what a paraphrase may change set aside, and how
/// sure it is. None where the line has no reading.
pub(super) type ReadBack = Option<(Utterance, Certainty)>;

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Key {
    text: String,
    cx: String,
    switches: (u32, u64),
}

thread_local! {
    static READ: RefCell<Store<Key, ReadBack>> = const { RefCell::new(Store::new(MOST)) };
}

/// The switches of this thread, one bit each, and the number of the grammar it reads with.
fn switches() -> (u32, u64) {
    let on = [
        read::graph_first(),
        read::hold_back_on(),
        read::unknown_role_unclean(),
        graph::enabled(),
        graph::native(),
        graph::turn_account(),
        graph::defaults::implied(),
        composition::graph_children(),
        dialogue::message_on(),
        dialogue::is_loaded(),
        frame::enabled(),
        speech::frame_only(),
        turns::scope_pass(),
        crate::english::peel_enabled(),
        crate::english::worldgraph_enabled(),
        crate::english::composer_on(),
        crate::english::from_grammar(),
        crate::english::constructions::town_voice(),
    ];
    (on.iter().enumerate().fold(0, |bits, (i, &b)| bits | u32::from(b) << i), graph::generation())
}

/// The readings of one call of `dress`: the context and the switches are written out once.
pub(super) struct Reader<'a> {
    cx: &'a LanguageContext,
    written: String,
    switches: (u32, u64),
}

impl<'a> Reader<'a> {
    pub(super) fn new(cx: &'a LanguageContext) -> Self {
        Reader { cx, written: format!("{cx:?}"), switches: switches() }
    }

    /// What `text` reads back as in this context.
    pub(super) fn read(&self, text: &str) -> ReadBack {
        let key = Key { text: text.to_string(), cx: self.written.clone(), switches: self.switches };
        kept(&READ, &key, || Engine.analyze(text, self.cx).readings.first().map(|r| (canon(&r.utt), r.certainty)))
    }
}
