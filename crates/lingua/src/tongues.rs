//! The languages of this crate as `Tongue` objects: the one door composition roots and tests use, so that no game crate
//! names a language module.

use crate::bridge::Tongue;
use crate::english::port::English;

/// English with no settings of its own, made once per process.
pub fn english() -> &'static dyn Tongue {
    static ENGLISH: std::sync::OnceLock<English<'static>> = std::sync::OnceLock::new();
    ENGLISH.get_or_init(English::without_settings)
}

/// A new English object, for a chat that owns its language.
pub fn english_owned() -> Box<dyn Tongue> {
    Box::new(English::without_settings())
}

/// A direct question read through `language` (a port of a test or a lab), by the rule of the language of this crate
/// (`english::speech::direct_question`): a whole, unambiguous reading, or none.
pub fn direct_question(language: &dyn crate::plan::LanguagePort, text: &str, context: &crate::mcl::Context) -> Option<crate::turn_parts::DirectQuestion> {
    crate::english::speech::direct_question(language, text, context)
}

/// A line read by the graph reader alone, as a test pins it (`english::graph::read`): `None` when the graph has no reading.
pub fn graph_read(text: &str, cx: &crate::speech_plan::LanguageContext) -> Option<crate::speech_plan::Analysis> {
    crate::english::graph::read(text, cx)
}
