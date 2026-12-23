//! A line of more than one part read by the constructions part by part: several sentences, a lead before a comma, and two
//! clauses joined by a comma or a joining word. Every part must be read by a construction, or be a bare courtesy; the line
//! then has the shape the older readers give it (read/parts.rs), and otherwise they read it as before.

use super::*;

/// The act of a part that is a courtesy and nothing more.
fn bare(piece: &str, cx: &LanguageContext) -> Option<Act> {
    let a = analyze_plain(piece, cx);
    let [r] = a.readings.as_slice() else { return None };
    (clean(&a) && r.utt.content.is_none() && matches!(r.utt.act, Act::Greet | Act::Farewell | Act::Thank | Act::Apologize | Act::Accept | Act::Refuse)).then_some(r.utt.act)
}

/// Whether the constructions read a part of a line, or it is a courtesy that says nothing more.
fn read_part(piece: &str, cx: &LanguageContext) -> bool {
    piece.chars().any(char::is_alphanumeric) && (super::first::constructions(piece, cx).is_some() || bare(piece, cx).is_some())
}

/// Whether the older reader says the whole line in one message that joins its clauses.
fn joined_before(text: &str, cx: &LanguageContext) -> bool {
    let a = analyze_plain(text, cx);
    clean(&a) && a.readings.first().is_some_and(|r| crate::english::adapt::reading_to_mcl(r).0.spell().contains(" Op "))
}

/// A clause of its own on one side of a join: three words or more, read by a construction as more than a thing that is there.
fn clause(piece: &str, cx: &LanguageContext) -> bool {
    piece.split_whitespace().count() >= 3
        && super::first::constructions(piece, cx)
            .is_some_and(|(a, _)| a.readings.iter().all(|r| r.utt.content.as_ref().is_some_and(|c| c.pred != Concept::Exist)))
}

/// A line of several sentences, each read by itself.
pub(super) fn sentences(text: &str, cx: &LanguageContext) -> Option<(Analysis, &'static str)> {
    let pieces = super::super::sequence::sentences(text);
    if pieces.len() < 2 || !pieces.iter().all(|&(from, to)| text.get(from..to).is_some_and(|p| read_part(p, cx))) {
        return None;
    }
    super::parts::by_sentences(text, cx).map(|a| (a, "parts"))
}

/// A line of one sentence cut in two: after a lead that is a courtesy, or between two clauses.
pub(super) fn parts(text: &str, cx: &LanguageContext) -> Option<(Analysis, &'static str)> {
    let commas = text.match_indices(',').map(|(i, _)| (i, i + 1, false));
    let joins = text.match_indices(" and ").map(|(i, w)| (i, i + w.len(), true));
    for (end, from, joined) in commas.chain(joins) {
        let head = text[..end].trim_end_matches(',');
        let tail = &text[from..];
        let tail = tail.strip_prefix(" and ").unwrap_or(tail);
        let from = text.len() - tail.len();
        // "Yes, ..." and "No, ..." answer what was asked and stay with what follows them.
        let opens = !joined && bare(head, cx).is_some_and(|act| !matches!(act, Act::Accept | Act::Refuse));
        let called = !joined && names_in_reach(cx).iter().any(|name| name.eq_ignore_ascii_case(head.trim()));
        let thanked = !joined && bare(tail, cx) == Some(Act::Thank) && clause(head, cx);
        let fits = if (opens || called) && bare(tail, cx).is_none() {
            read_part(tail, cx)
        } else {
            // two clauses the older reader already joins into one message keep that message
            thanked || (bare(head, cx).is_none() && clause(head, cx) && clause(tail, cx) && !joined_before(text, cx))
        };
        if fits {
            let lead = if called { Analysis::default() } else { analyze(head, cx) };
            let rest = analyze(tail, cx);
            return Some((super::parts::assemble(text, from, Analysis::default(), lead, rest), "parts"));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_of_a_line_are_read_by_the_constructions_and_an_answer_stays_whole() {
        let cx = LanguageContext::everything();
        super::super::first::set_graph_first(true);
        let joined = super::super::first::constructions("How old are you and where do you work?", &cx);
        let answer = super::super::first::constructions("No, thank you.", &cx);
        super::super::first::set_graph_first(false);
        assert_eq!(joined.map(|(a, name)| (a.sentences.len(), name)), Some((2, "parts")));
        assert!(answer.is_none(), "an answer with its courtesy is one act");
    }
}
