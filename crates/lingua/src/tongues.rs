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
