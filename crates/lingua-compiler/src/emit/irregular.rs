//! `irregular.rs`: the six tables of forms that rules do not give, made from the typed forms of the lexicon
//! (docs/lingua.md 22.22).

use crate::{Diag, Package};

/// The text of `irregular.rs`.
pub(super) fn text(_p: &Package) -> Result<String, Vec<Diag>> {
    Ok(String::new())
}
