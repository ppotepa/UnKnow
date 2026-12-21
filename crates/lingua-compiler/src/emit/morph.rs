//! `morph_rules.rs`: the rules of regular forms as the constant tables `grammar::morph` interprets
//! (docs/lingua.md 22.22).

use crate::{Diag, Package};

/// The text of `morph_rules.rs`. Called only when the manifest names the rules.
pub(super) fn text(_p: &Package) -> Result<String, Vec<Diag>> {
    Ok(String::new())
}
