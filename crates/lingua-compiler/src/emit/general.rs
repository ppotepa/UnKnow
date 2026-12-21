//! `general_classes.rs`, `core_words.rs` and `word_lists.rs`: the tables of words kept beside the lexicon, as the
//! constants the engine reads (docs/lingua.md 22.22).

use crate::{Diag, Legend, Package};

/// The text of `general_classes.rs`: the table `CLASSES`.
pub(super) fn classes(_p: &Package, _legend: &Legend) -> Result<String, Vec<Diag>> {
    Ok(String::new())
}

/// The text of `core_words.rs`: the table `LEX`.
pub(super) fn core(_p: &Package) -> Result<String, Vec<Diag>> {
    Ok(String::new())
}

/// The text of `word_lists.rs`: one constant for each named list.
pub(super) fn lists(_p: &Package) -> Result<String, Vec<Diag>> {
    Ok(String::new())
}
