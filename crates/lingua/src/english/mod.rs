//! A native, offline English analyzer and realizer for a bounded domain.
//!
//! Meaning comes first. [`LanguageEngine::analyze`] turns a line of text into
//! typed [`Reading`]s with their uncertainty: spans of words the listener does
//! not know, roles that were not said, a pronoun that could be two things, and
//! syntax that is not supported (which never yields a made-up reading).
//! [`LanguageEngine::realize`] turns a [`SpeechPlan`] into text using only the
//! speaker's productive vocabulary, and reports what could not be said.
//!
//! Free text is never a command: analysis only describes what a line means.
//! Realization of a speech plan lives here and not in `phrase`.
//!
//! Notes on the representation (the interface leaves these open):
//! * `Arg::Third(4)` is "we"; 0 he, 1 she, 2 it, 3 they.
//! * The subject of a clause is its `agent`, also for `Be`; the subject of
//!   `Cost` is its `thing`. Possessive determiners set both the `det` and the
//!   `owner`. `Name` is a predicate: `owner` has the name, `thing` is the name.
//! * `Want`/`Need` with an infinitive hold the inner verb as a `thing` whose
//!   concept is that verb, and the inner object in `patient`.
//! * A question about a role that has no `Arg` (time, reason, amount, count)
//!   is told by the act (`Wh::When`, `Why`, `HowMuch`, `HowMany`).
//! * A reading carries its own `certainty`.
//! * A negated refusal is `Act::Refuse` with the refused action as content and
//!   `neg` false: "I won't lend it", "I will not lend it", "I can't lend it",
//!   "I'm not going to lend it", "I don't want to lend it" and "I refuse to lend
//!   it" all read as `Refuse` + `Lend` + `it`, and `Refuse` is realized as
//!   "I won't lend it." (with "because ..." when there is a reason). A refusal
//!   with no content ("No, I won't.", "I can't.") is `Refuse` with none. A
//!   A second negation ("I won't not help") is unsupported, never a reading.
//!   A negated `Offer` is therefore read back as a `Refuse`.
//! * A predicate adjective of `Be` is the clause's `quality` ("the bread is
//!   good" is `Be`, agent bread, quality `Good`). Reported speech ("the baker
//!   said the bread is ready", "they say ...", "someone told me ...") is the
//!   inner clause with certainty `Heard` and the speaker in `source`. A warning
//!   is `Act::Warn` over a `Be` clause whose agent is the danger.
//! * `LanguageContext::daypart` is the time of day for greetings and farewells:
//!   "Good morning.", "Good day.", "Good evening." and, at night, the farewell
//!   "Good night.". With `None` the wording is as before. Analysis reads all of
//!   these as `Greet` or `Farewell` whatever the daypart.

// The named word lists of the package (languages/en/function/lists-*.ron), as the macros `word_list!` and `pair_list!`.
include!(concat!(env!("OUT_DIR"), "/word_lists.rs"));
/// Whether any deed may take the role whatever its signature says (mcl/valid.rs).
pub(crate) fn any_deed(role: crate::mcl::Role) -> bool {
    use crate::mcl::Role::{Beneficiary, Cause, Instrument, Place, Purpose, Side, Time, Until};
    matches!(role, Time | Place | Until | Side | Instrument | Beneficiary | Purpose | Cause)
}

pub mod about_me;
pub mod adapt;
pub mod choose;
pub mod chunk;
pub mod clarify;
pub mod compat;
pub mod compose;
pub mod constructions;
pub mod dialogue;
pub mod composition;
mod analyze;
mod known;
pub mod entry;
#[doc(hidden)] pub mod dump;
pub mod families;
pub mod formula;
pub mod frame;
pub mod frames;
pub mod graph;
mod general;
pub mod intents;
pub mod irregular;
pub mod lead;
pub mod learn;
pub mod manner;
mod partial;
mod lexicon;
mod attach;
#[cfg(test)] mod attach_tests;
mod questions;
mod told;
mod turns;
pub use lexicon::say_number;

mod quality_impls;
mod engine_impl;
pub use self::engine_impl::repair;
pub use self::engine_impl::rests_on_class;
pub use self::engine_impl::accepted_offer;
use self::engine_impl::askable;
use self::engine_impl::repair_word_is_non_noun;
pub use self::engine_impl::repair_question;

pub use crate::marks::{Daypart, Det, Quality, Time};
pub use crate::mcl::answer::Register;
pub use crate::mcl::Certainty;
pub mod morph;
pub mod noungroup;
pub mod order;
pub mod pack;
pub mod peel;
mod classes;
pub mod plan;
pub mod port;
pub mod quantity;
pub mod read;
pub mod moves;
#[cfg(test)] mod everyday_words_tests;
#[cfg(test)] mod known_words_tests;
#[cfg(test)] mod short_lines_tests;
#[cfg(test)] mod recall_tests;
#[cfg(test)] mod recall_lines_tests;
pub mod reference;
mod response;
pub mod roles;
pub mod sequence;
mod topics;
#[cfg(test)]
mod roles_tests;
pub mod say;
pub use crate::say::{Arg, LinkSay, Np, Say};
pub mod segment;
mod tongue;
pub mod speech;
pub mod verbgroup;
mod realize;
mod token;

/// Byte ranges of the English lexer's tokens, for diagnostics on heard text.
pub fn diagnostic_token_spans(text: &str) -> Vec<(usize, usize)> {
    token::tokenize(text).into_iter().map(|word| (word.s, word.e)).collect()
}
mod vocative;
mod worldread;

pub use crate::acts::{Act, Wh};
pub use crate::concepts::Concept;
pub use port::{listener_facts, taught};
pub use graph::{named_things, set_turn_account, turn_account};
pub use turns::{scope_pass, set_scope_pass};
pub use peel::{peel_enabled, set_peel};
pub use realize::{composer_on, composer_stats, from_grammar, old_realizer_calls, set_composer, set_from_grammar, Variation, PHRASES};
pub use vocative::{vocatives, Vocative};
pub use worldread::{phrase, set_wording, set_worldgraph, take_question, worldgraph_enabled, Phrase, Wording};

/// The word for a quality, as said.
pub fn quality_word(q: Quality) -> &'static str {
    analyze::quality_word(q)
}

pub use crate::speech_plan::{Analysis, Content, Cue, Frame, Link, LanguageContext, OpenOffer, Reading, Realization, Referent, Repair, Role, SpeechPlan, Utterance};

/// Reads and writes English.
pub trait LanguageEngine {
    fn analyze(&self, text: &str, cx: &LanguageContext) -> Analysis;
    fn realize(&self, plan: &SpeechPlan, cx: &LanguageContext) -> Realization;
}

/// The native engine.
#[derive(Clone, Copy, Default, Debug)]
pub struct Engine;

impl LanguageEngine for Engine {
    fn analyze(&self, text: &str, cx: &LanguageContext) -> Analysis {
        read::analyze(text, cx)
    }

    fn realize(&self, plan: &SpeechPlan, cx: &LanguageContext) -> Realization {
        realize::realize(plan, cx)
    }
}

fn noun_repair_question(word: &str) -> Option<String> {
    if !askable(word) {
        return None;
    }
    let noun = match (word.strip_suffix("ies"), word.strip_suffix('s')) {
        (Some(stem), _) => format!("{stem}y"),
        (None, Some(stem)) if !word.ends_with("ss") => stem.to_string(),
        _ => word.to_string(),
    };
    let article = if noun.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
    Some(format!("What is {article} {noun}?"))
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod trade_tests;

#[cfg(test)]
#[path = "tests/gameplay_sentences.rs"]
mod gameplay_sentences;

#[cfg(test)]
mod coverage;

#[cfg(test)]
mod b2c1;

#[cfg(test)]
mod pairs;

#[cfg(test)]
mod dialogue_shapes_tests;
#[cfg(test)]
mod u1_probe_tests;
#[cfg(test)]
mod dialogue_shapes_a_tests;

#[cfg(test)]
mod dialogue_shapes_b_tests;

#[cfg(test)]
mod checklist;
#[cfg(test)]
mod b2c1_reserved;

#[cfg(test)]
mod plan_tests;
#[cfg(test)]
mod tests_lex;
#[cfg(test)] mod noungroup_tests;
#[cfg(test)] mod intents_tests;
#[cfg(test)] mod peel_tests;
#[cfg(test)] mod verbgroup_tests;
#[cfg(test)] mod order_tests;
#[cfg(test)] mod compose_tests;
#[cfg(test)] mod manner_tests;
#[cfg(test)] mod vocab_tests;
#[cfg(test)] mod composer_tests;
#[cfg(test)] mod choose_tests;

#[cfg(test)]
mod reference_tests;
#[cfg(test)] mod number_tests;
#[cfg(test)] mod wording_tests;
#[cfg(test)] mod limit_tests;
#[cfg(test)] mod compat_tests;
