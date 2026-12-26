//! A line no reader takes whole, read by its clauses: the spans between the joints the function words mark (coordinators,
//! subordinators, marks and commas). Each is read by itself with the ordinary reader and counts only when read whole. The
//! line is then answered as the best of those, said no surer than a guess: a question before a statement, a main clause
//! before a dependent one, what the speaker says of themself before the rest, the last before the first.
//!
//! Nothing is taken out of a part that would do something (a request, an offer, a promise, a deal, a tale of somebody
//! else's deed), nor where what is left unread denies, sets a condition, or offers another choice that changes it. Nor is a
//! question taken without the clause that says of what time it asks, or answered as if it were a statement.
//!
//! Thanks, sorry, a greeting and a farewell are parts of their own: they are answered beside the clause, or alone.

use super::*;
use crate::english::graph::classes::{classify, Word};
use crate::english::token::{tokenize, Tok, TK};
use crate::english::peel::{Mark, Sort};
use crate::mcl::Certainty;

const JOINTS: [&str; 17] = word_list!(CLAUSE_JOINTS);
const CONDITIONS: [&str; 3] = word_list!(CLAUSE_CONDITIONS);
const DENIALS: [&str; 9] = word_list!(CLAUSE_DENIALS);
const TIMES: [&str; 6] = word_list!(CLAUSE_TIMES);
const SAID: [&str; 1] = word_list!(CLAUSE_SAID);

/// Whether a reader took the whole line.
pub(super) fn whole(a: &Analysis) -> bool {
    !a.readings.is_empty() && a.unknown.is_empty() && a.unsupported.is_none() && a.readings[0].confidence > 0
}

/// A span of the line between two joints.
struct Piece {
    from: usize,
    to: usize,
    /// The joining words before it.
    joint: Vec<String>,
}

fn is(w: &Word, classes: &[&str]) -> bool {
    w.cls.iter().any(|c| classes.contains(&c.class))
}

/// Whether the words hold a verb of their own: an auxiliary or a modal, a verb at the head or after who does it, or a verb
/// in a form that only a clause has ("my cart broke").
fn verbal(words: &str) -> bool {
    let w = classify(words);
    (0..w.len()).any(|i| is(&w[i], &["COP", "DO", "HAVE", "MOD"])
        || is(&w[i], &["V", "VOBJ"]) && (i == 0 || is(&w[i - 1], &["PRON", "NAME", "WH", "THERE", "NOT", "ADV"])
            || w[i].cls.iter().any(|c| c.class == "V" && c.feats.iter().any(|f| *f == "past" || *f == "3s"))))
}

/// Whether the word at `at` joins clauses: what follows it, up to the next mark or joining word, holds a verb. "Or" may
/// join two choices of words as well, and "so" before a quality is a degree.
fn joins_at(text: &str, toks: &[Tok], unknown: &[(usize, usize)], at: usize) -> bool {
    let word = toks[at].t.as_str();
    if !JOINTS.contains(&word) {
        return false;
    }
    let after = &toks[at + 1..];
    let run = after.iter().position(|t| matches!(t.k, TK::Punct(_)) || JOINTS.contains(&t.t.as_str())).map_or(after.len(), |n| n);
    let Some(first) = after[..run].first() else { return word == "or" };
    if word == "so" && classify(&first.orig).iter().any(|w| is(w, &["ADJ", "ADV", "MEASURE"])) {
        return false;
    }
    let end = after.get(run).map_or(text.len(), |t| t.s);
    // what holds a word nobody knows may be a clause as well
    let strange = unknown.iter().any(|&(s, _)| s >= first.s && s < end) || classify(&text[first.s..end]).iter().any(|w| w.cls.is_empty());
    word == "or" || strange || verbal(&text[first.s..end])
}

fn pieces(text: &str, unknown: &[(usize, usize)]) -> Vec<Piece> {
    let toks: Vec<_> = tokenize(text).into_iter().filter(|t| !matches!(t.k, TK::Cue(_))).collect();
    let mut out = Vec::new();
    let mut joint = Vec::new();
    let mut open: Option<(usize, usize)> = None;
    for (i, t) in toks.iter().enumerate() {
        let mark = matches!(t.k, TK::Punct(_));
        let joins = !mark && joins_at(text, &toks, unknown, i);
        if mark || joins {
            if let Some((from, to)) = open.take() {
                out.push(Piece { from, to, joint: std::mem::take(&mut joint) });
            }
            if joins {
                joint.push(t.t.clone());
            }
            continue;
        }
        // to the end of the typed word: "hadn't" is two tokens; and never past a mark inside it ("well—yes")
        let mark = toks[i + 1..].iter().find(|t| matches!(t.k, TK::Punct(_))).map_or(text.len(), |t| t.s);
        let end = text[t.s..].find(|c: char| c.is_whitespace() || ",.;:!?".contains(c)).map_or(text.len(), |n| t.s + n).min(mark);
        open = Some((open.map_or(t.s, |(from, _)| from), end));
    }
    if let Some((from, to)) = open {
        out.push(Piece { from, to, joint });
    }
    out
}

/// The first word that denies or sets a condition in the omitted part.
fn turns(text: &str) -> Option<(&'static str, (usize, usize))> {
    classify(text).iter().find_map(|w| {
        if w.cls.iter().any(|c| c.class == "NOT") || DENIALS.contains(&w.text.as_str()) {
            Some(("negation", w.span))
        } else if CONDITIONS.contains(&w.text.as_str()) {
            Some(("condition", w.span))
        } else {
            None
        }
    })
}

/// Whether the reading is of an act a part of a line may stand for: to tell of oneself or of how things are, or to ask.
fn harmless(r: &Reading) -> bool {
    let Some(c) = r.utt.content.as_ref() else { return false };
    let deal = matches!(c.pred, Concept::Buy | Concept::Sell | Concept::Pay | Concept::Give | Concept::Take | Concept::Lend)
        || c.coins.is_some();
    match r.utt.act {
        Act::AskIf | Act::AskWh(_) => true,
        // of another than the speaker only how they are, never a deed: that would be an accusation
        Act::Assert => !deal && !matches!(c.agent, Arg::Addressee | Arg::Name(_) | Arg::Third(_)) && !(c.pred == Concept::Want && c.thing != Arg::None),
        _ => false,
    }
}

/// A piece read by itself, asked when it opens as a question does or ends the asking line.
fn read(text: &str, at: usize, piece: &Piece, asks: bool, cx: &LanguageContext) -> Option<Analysis> {
    let words = &text[piece.from..piece.to];
    if !verbal(words) {
        return None;
    }
    let dependent = dependent(piece);
    let w = classify(words);
    let opens = w.first().is_some_and(|w| is(w, &["WH", "COP", "DO", "HAVE", "MOD"]));
    // "is it true": what "it" is stands before this line, not among what a clause alone can name
    if w.iter().any(|w| SAID.contains(&w.text.as_str())) && w.iter().any(|w| is(w, &["PRON"])) {
        return None;
    }
    let line = format!("{words}{}", if opens || asks && !dependent { "?" } else { "." });
    let a = again(text, &line, cx)?;
    if !whole(&a) || !a.class_only.is_empty() || a.sentences.len() > 1 || !harmless(&a.readings[0]) {
        // The extra end mark was supplied by this reader. It has no span in the original line.
        if let Some(&(start, end)) = a.unknown.first().filter(|s| s.1 <= words.len()) {
            crate::diagnostics::reject(text, "clause", at, (piece.from, piece.to),
                "unknown-token", (piece.from + start, piece.from + end));
        }
        return None;
    }
    let r = &a.readings[0];
    let c = r.utt.content.as_ref()?;
    // "do you think", "do you remember": a hedge on what was not read, no question of its own
    let hedge = r.utt.act == Act::AskIf && c.thing == Arg::None && w.len() <= 4
        && w.first().is_some_and(|w| is(w, &["DO", "MOD"])) && w.get(1).is_some_and(|w| is(w, &["PRON"]));
    let stated = r.utt.act == Act::Assert;
    // a statement that stops at its auxiliary leans on what was said before it
    let leans = stated && w.last().is_some_and(|w| is(w, &["COP", "DO", "HAVE", "MOD", "NOT"]));
    // a dependent clause by itself says something only of the speaker
    let own = c.agent == Arg::Speaker || c.patient == Arg::Speaker;
    // a question is never met as a statement
    let turned = stated && (opens || asks && !dependent);
    (!hedge && !leans && !turned && (!dependent || stated && own)).then_some(a)
}

/// Whether the piece hangs on another: what joins it subordinates.
fn dependent(p: &Piece) -> bool {
    !p.joint.iter().all(|j| matches!(j.as_str(), "and" | "but" | "or" | "so" | "yet"))
}

/// A piece read again as a line of its own. Only one shorter than the line it is of: the reader takes lines apart here, so a
/// piece as long as its line would be read without end.
fn again(text: &str, line: &str, cx: &LanguageContext) -> Option<Analysis> {
    (line.len() < text.len()).then(|| super::analyze(line, cx))
}

/// A piece that is thanks, sorry, a greeting or a farewell, read by itself.
fn courtesy(text: &str, piece: &Piece, cx: &LanguageContext) -> Option<Analysis> {
    let a = again(text, &format!("{}.", &text[piece.from..piece.to]), cx)?;
    (whole(&a) && a.sentences.len() <= 1 && social_part(a.readings[0].utt.act)).then_some(a)
}

fn social_part(act: Act) -> bool {
    matches!(act, Act::Greet | Act::Farewell | Act::Thank | Act::Apologize)
}

/// "What did you do this morning?": a question of what was done, not of how one was or where one lived.
fn past_deed(words: &str, r: &Reading) -> bool {
    let state = r.utt.content.as_ref().is_none_or(|c| matches!(c.pred, Concept::Be | Concept::Have | Concept::Live | Concept::Stay));
    !state && classify(words).iter().any(|w| w.cls.iter().any(|c| c.class == "DO" && c.feats.iter().any(|f| *f == "past")))
}

/// The best of the clauses that may stand for the line, and which piece it is.
fn best(text: &str, pieces: &[Piece], cx: &LanguageContext) -> Option<(usize, Analysis)> {
    let asks = text.trim_end().ends_with('?');
    let choice = pieces.iter().position(|p| p.joint.iter().any(|j| j == "or"));
    let found = pieces.iter().enumerate().filter(|&(at, _)| choice.is_none_or(|or| at < or)).filter_map(|(at, p)| {
        // a clause under a condition is no statement of its own
        if p.joint.iter().any(|j| CONDITIONS.contains(&j.as_str())) {
            return None;
        }
        let a = read(text, at, p, asks && (at + 1 == pieces.len() || choice == Some(at + 1)), cx)?;
        let r = &a.readings[0];
        let question = matches!(r.utt.act, Act::AskIf | Act::AskWh(_));
        // another choice may be dropped from a yes-or-no question alone
        if choice.is_some() && r.utt.act != Act::AskIf {
            return None;
        }
        let main = !dependent(p);
        let own = r.utt.content.as_ref().is_some_and(|c| c.agent == Arg::Speaker || c.patient == Arg::Speaker);
        Some(((question, main, own, at), a))
    }).max_by_key(|(rank, _)| *rank)?;
    let ((question, _, _, at), a) = found;
    // "where did you live before you came": without the clause of time the question asks of another time
    let timed = |p: &Piece| p.joint.iter().any(|j| TIMES.contains(&j.as_str())) && verbal(&text[p.from..p.to]);
    // of a deed in the past the clause after it only narrows the time, and the question is answered without it
    let narrowed = past_deed(&text[pieces[at].from..pieces[at].to], &a.readings[0]);
    let span = (pieces[at].from, pieces[at].to);
    if question {
        if let Some((_, p)) = pieces.iter().enumerate().find(|&(i, p)| i != at && timed(p) && !(narrowed && i > at)) {
            crate::diagnostics::reject(text, "clause", at, span, "time", (p.from, p.to));
            return None;
        }
    }
    let dropped_choice = choice.map(|or| pieces[or].from);
    for (start, end) in [(0, pieces[at].from), (pieces[at].to, text.len())] {
        // the other choice that was dropped is no part of what must not deny
        let checked = dropped_choice.filter(|&c| c >= start && c < end).unwrap_or(end);
        if let Some((reason, (lo, hi))) = turns(&text[start..checked]) {
            crate::diagnostics::reject(text, "clause", at, span, reason, (start + lo, start + hi));
            return None;
        }
    }
    Some((at, a))
}

/// The line taken by the best of its clauses and its words of courtesy; none where it has one part, or none may be taken.
pub(super) fn by_clause(text: &str, unknown: &[(usize, usize)], cx: &LanguageContext) -> Option<Analysis> {
    let pieces = pieces(text, unknown);
    if pieces.len() < 2 {
        return None;
    }
    // "if so, goodbye" is no farewell: nothing after a condition is taken for one
    let free = pieces.iter().take_while(|p| !p.joint.iter().any(|j| CONDITIONS.contains(&j.as_str())));
    let mut taken: Vec<(usize, Analysis)> = free.enumerate().filter_map(|(i, p)| Some((i, courtesy(text, p, cx)?))).collect();
    if let Some((at, mut a)) = best(text, &pieces, cx) {
        for r in a.readings.iter_mut().chain(a.sentences.iter_mut()) {
            r.certainty = r.certainty.max(Certainty::Guess);
        }
        taken.retain(|t| t.0 != at);
        taken.push((at, a));
        taken.sort_by_key(|t| t.0);
    }
    let used: Vec<(usize, usize)> = taken.iter().map(|(i, _)| (pieces[*i].from, pieces[*i].to)).collect();
    let mut a = join(text, &pieces, taken)?;
    let mut from = 0;
    for &(start, end) in used.iter().chain([&(text.len(), text.len())]) {
        let words = text[from..start].trim_matches(|c: char| !c.is_alphanumeric());
        if !words.is_empty() {
            let at = from + text[from..start].find(words).unwrap_or(0);
            a.marks.push(Mark { kind: Kind::Unread, text: words.to_string(), span: (at, at + words.len()), grade: None, sort: Sort::Filler });
        }
        from = end;
    }
    a.marks.sort_by_key(|m| m.span);
    a.marks.iter().any(|m| m.kind == Kind::Unread).then_some(a)
}

/// The parts taken, as one line's analysis in the order said.
fn join(text: &str, pieces: &[Piece], taken: Vec<(usize, Analysis)>) -> Option<Analysis> {
    let mut taken = taken.into_iter();
    let (first, mut out) = taken.next()?;
    let rest: Vec<(usize, Analysis)> = taken.collect();
    if rest.is_empty() {
        super::lines::stand_for(text, &mut out);
        return Some(out);
    }
    let mut seq = crate::english::sequence::Sequence::default();
    super::parts::append(&mut seq, &out.seq, pieces[first].from);
    for (i, part) in rest {
        super::parts::append(&mut seq, &part.seq, pieces[i].from);
        out.sentences.extend(part.sentences);
        out.readings.extend(part.readings);
        out.missing.extend(part.missing);
        out.ambiguous_ref |= part.ambiguous_ref;
    }
    // what is said of substance stands before the courtesies
    out.readings.sort_by_key(|r| social_part(r.utt.act));
    for m in &mut seq.messages {
        m.span = (m.span.0.min(text.len()), m.span.1.min(text.len()));
    }
    out.seq = seq;
    out.marks.clear();
    out.unknown.clear();
    out.unsupported = None;
    Some(out)
}

#[cfg(test)]
#[path = "clause_tests.rs"]
mod tests;
