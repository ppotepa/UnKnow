//! A line of several clauses, one of which states the speaker's name ("Good morning, my name is Oren and I come from the
//! north.", "I'm Kael, a hunter."): the name reaches the reading as the short line gives it, whatever stands beside it.

use crate::english::analyze::says_own_name;
use crate::english::read::analyze;
use crate::english::{Act, Analysis, LanguageContext, Reading};

/// The most clauses of a line that are looked through for a name.
const MOST: usize = 6;

/// The courtesies that stand after the substantive readings of a line.
fn social(act: Act) -> bool {
    matches!(act, Act::Greet | Act::Farewell | Act::Thank | Act::Praise | Act::Apologize | Act::Accept | Act::Refuse | Act::Exclaim)
}

/// `whole` as it is when it reads the name without loss or the line states none; else the analysis made of the line's
/// clauses: the name first, then the other clauses that read alone, in the order said; one that reads nothing is let go.
pub(crate) fn introduced(text: &str, whole: Analysis, cx: &LanguageContext) -> Analysis {
    let clean = whole.unknown.is_empty() && whole.unsupported.is_none() && whole.readings.first().is_some_and(|r| says_own_name(&r.utt));
    if clean { whole } else { by_clauses(text, cx).unwrap_or(whole) }
}

fn by_clauses(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    let clauses = clauses(text);
    if clauses.len() < 2 || clauses.len() > MOST {
        return None;
    }
    let read: Vec<Analysis> = clauses.iter().map(|&(from, to)| analyze(&text[from..to], cx)).collect();
    let at = read.iter().position(|a| a.unknown.is_empty() && a.readings.first().is_some_and(|r| says_own_name(&r.utt)))?;
    let name = read[at].readings.first()?.clone();
    let mut out = Analysis::default();
    for (i, a) in read.iter().enumerate() {
        let whole = a.unknown.is_empty() && a.class_only.is_empty() && a.unsupported.is_none() && a.missing.is_empty() && !a.ambiguous_ref;
        if i == at || (whole && a.sentences.iter().all(|r| r.confidence >= 50)) {
            out.sentences.extend(a.sentences.iter().cloned());
        }
    }
    let others: Vec<Reading> = out.sentences.iter().filter(|r| r.utt != name.utt).cloned().collect();
    let after = |last: bool| others.iter().filter(move |r| social(r.utt.act) == last).cloned();
    out.readings = std::iter::once(name.clone()).chain(after(false)).chain(after(true)).collect();
    // No sequence of its own: the line is one message, the name, so that a clause read as nothing is no gap of the turn.
    Some(out)
}

/// The clauses of a line: what stands between its marks and its "and"s, each as its bytes.
fn clauses(text: &str) -> Vec<(usize, usize)> {
    const AND: &str = " and ";
    let marks = text.char_indices().filter(|(_, c)| matches!(c, ',' | ';' | ':' | '.' | '!' | '?')).map(|(i, c)| (i + c.len_utf8(), 0));
    let mut ends: Vec<(usize, usize)> = marks.chain(text.match_indices(AND).map(|(i, _)| (i, AND.len()))).collect();
    ends.sort_unstable();
    ends.push((text.len(), 0));
    let (mut from, mut out) = (0, Vec::new());
    for (to, skip) in ends {
        if from < to && text[from..to].chars().any(char::is_alphanumeric) {
            out.push((from, to));
        }
        from = (to + skip).max(from);
    }
    out
}
