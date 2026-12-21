//! The `agree` lines of a construction or a template: `PATH ~ PATH : FEATURES`, the features declared by the header.

use super::diag;
use crate::diag::{Cursor, Diag};
use crate::load::Package;
use crate::schema::Block;
use std::collections::BTreeSet;

/// Reports each agreement of the block that is not of the form `PATH ~ PATH : FEAT FEAT ...` (a path is names joined
/// by `.`) or that names a feature the header does not declare (`features` is `None` when there is no header).
pub(super) fn check(p: &Package, rel: &str, line: u32, block: &Block, features: Option<&BTreeSet<&str>>, cursor: &Cursor<'_>, out: &mut Vec<Diag>) {
    for entry in &block.agree {
        let at = match cursor.clone().next(None, entry) {
            0 => line,
            found => found,
        };
        let name = &block.name;
        let Some((paths, listed)) = entry.split_once(':') else {
            out.push(diag(p, rel, at, format!("{name}: agree {entry}: expected PATH ~ PATH : FEATURES")));
            continue;
        };
        let Some((left, right)) = paths.split_once('~') else {
            out.push(diag(p, rel, at, format!("{name}: agree {entry}: expected PATH ~ PATH : FEATURES")));
            continue;
        };
        for side in [left, right] {
            let good = |step: &str| !step.is_empty() && step.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-');
            if !side.split('|').all(|alt| alt.trim().split('.').all(good)) {
                out.push(diag(p, rel, at, format!("{name}: agree {entry}: a path is names joined by '.', alternatives joined by '|'")));
            }
        }
        if listed.split_whitespace().next().is_none() {
            out.push(diag(p, rel, at, format!("{name}: agree {entry}: no features")));
        }
        for feature in listed.split_whitespace() {
            if features.is_some_and(|known| !known.contains(feature)) {
                out.push(diag(p, rel, at, format!("{name}: agree {entry}: unknown feature {feature}")));
            }
        }
    }
}
