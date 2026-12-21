//! The canonical form of an intent and its respelling.

use super::*;

/// The class a line belongs to and the line to read in its place, if any.
pub fn canonical(text: &str) -> Option<Matched> {
    let d = data();
    let plain = words(text);
    if plain.is_empty() || plain.len() > 14 {
        return None;
    }
    let soft = soften(plain.clone());
    let mut forms = vec![plain];
    if !soft.is_empty() && soft != forms[0] {
        forms.push(soft);
    }
    // (weight, intent index, pattern index) of the best; the earlier form and the earlier row win ties.
    let mut best: Option<(usize, usize, Matched)> = None;
    for toks in &forms {
        for (ii, intent) in d.intents.iter().enumerate() {
            for p in &intent.patterns {
                let mut caps = Vec::new();
                if walk(&p.parts, toks, 0, true, &mut caps).is_some() {
                    let line = fill(p.canonical.as_deref().unwrap_or(&intent.canonical), &caps);
                    if best.as_ref().is_none_or(|(w, _, _)| p.weight > *w) {
                        best = Some((p.weight, ii, Matched { name: intent.name.clone(), line, soft: intent.soft && !p.always }));
                    }
                }
            }
        }
    }
    best.map(|(_, _, m)| m)
}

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
