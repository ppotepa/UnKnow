//! A line with its casual spellings written out.

use super::*;

/// The line written out: casual spellings and wrappers gone, and the line's own end mark kept.
/// None when that is the line as it stands.
pub fn respelled(text: &str) -> Option<String> {
    let plain = words(text);
    let toks = soften(plain.clone());
    if toks.is_empty() {
        return None;
    }
    // only a changed word counts: commas and case alone are the reader's own business
    let typed: Vec<String> = text.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()).map(lower).collect();
    if typed == toks.iter().map(|t| t.t.clone()).collect::<Vec<_>>() {
        return None;
    }
    let mut out = toks.iter().map(|t| t.o.as_str()).collect::<Vec<_>>().join(" ");
    let mark = text.trim_end().chars().rev().find(|c| matches!(c, '?' | '!' | '.'));
    if let Some(m) = mark {
        out.push(if m == '?' { '?' } else { '.' });
    }
    if out == text.trim() {
        None
    } else {
        Some(out)
    }
}
