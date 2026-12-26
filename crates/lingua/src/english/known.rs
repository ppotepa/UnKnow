//! Whether the reader knows a word, and what of an analysis is reported as not known. The older reader has a narrow table of
//! its own, and what it lacks is its sign to try another reading (`read::respell`); the talk is told a word is not known only
//! when the lexicon does not know it either. A line whose words are all known and that no reader follows is a miss of
//! construction, not of a word.

use super::Analysis;

/// Whether the word is known: a form of the lexicon or of the world's nouns (the morphology), a word of a closed class of
/// the grammar, or a word of talk.
pub(super) fn word(written: &str) -> bool {
    let low = written.to_lowercase();
    !super::morph::analyse(&low).is_empty()
        || super::lexicon::is_function(&low)
        || super::peel::holds_word(&low)
        || !low.contains(' ') && super::graph::classes::classify(&low).first().is_some_and(|w| !w.cls.is_empty())
}

/// The words of a span that are not known, each run of them as one span.
fn strangers(text: &str, (from, to): (usize, usize)) -> Vec<(usize, usize)> {
    let Some(part) = text.get(from..to) else { return vec![(from, to)] };
    let mut out: Vec<(usize, usize)> = Vec::new();
    let (mut start, mut run) = (None, false);
    for (at, c) in part.char_indices().chain([(part.len(), ' ')]) {
        match (start, c.is_alphanumeric() || c == '\'' || c == '-') {
            (None, true) => start = Some(at),
            (Some(s), false) => {
                let strange = !word(part[s..at].trim_matches(|c: char| c == '\'' || c == '-'));
                match out.last_mut() {
                    Some(last) if strange && run => last.1 = from + at,
                    _ if strange => out.push((from + s, from + at)),
                    _ => {}
                }
                (start, run) = (None, strange);
            }
            _ => {}
        }
    }
    out
}

/// Takes the known words out of what is reported as not known. A line or a part of it that was flagged only by such words
/// stays not followed: the first of them marks the place as a construction nobody reads.
pub(super) fn report(text: &str, a: &mut Analysis) {
    if let Some(&first) = a.unknown.first() {
        a.unknown = a.unknown.iter().flat_map(|&span| strangers(text, span)).collect();
        if a.unknown.is_empty() {
            a.unsupported = a.unsupported.or(Some(first));
        }
    }
    for message in &mut a.seq.messages {
        if !message.unknown.is_empty() {
            message.unknown = message.unknown.iter().flat_map(|&span| strangers(text, span)).collect();
            message.unsupported |= message.unknown.is_empty();
        }
    }
}
