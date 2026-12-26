//! A line no reader takes whole, read by its clauses: the spans between the joints the function words mark (coordinators,
//! subordinators, marks and commas). Each is read by itself with the ordinary reader and counts only when read whole. The
//! line is then answered as the best of those, said no surer than a guess: a question before a statement, a main clause
//! before a dependent one, what the speaker says of themself before the rest, the last before the first.
//!
//! Nothing is taken out of a part that would do something (a request, an offer, a promise, a deal, a tale of somebody
//! else's deed), nor where what is left unread denies, sets a condition, or offers another choice that changes it.

use super::*;
use crate::english::graph::classes::{classify, Word};
use crate::english::token::{tokenize, Tok, TK};
use crate::english::peel::{Mark, Sort};
use crate::mcl::Certainty;

const JOINTS: [&str; 17] = word_list!(CLAUSE_JOINTS);
const CONDITIONS: [&str; 3] = word_list!(CLAUSE_CONDITIONS);
const DENIALS: [&str; 9] = word_list!(CLAUSE_DENIALS);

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
        // to the end of the typed word: "hadn't" is two tokens
        let end = text[t.s..].find(|c: char| c.is_whitespace() || ",.;:!?".contains(c)).map_or(text.len(), |n| t.s + n);
        open = Some((open.map_or(t.s, |(from, _)| from), end));
    }
    if let Some((from, to)) = open {
        out.push(Piece { from, to, joint });
    }
    out
}

/// Whether the words deny or set a condition.
fn turns(text: &str) -> bool {
    classify(text).iter().any(|w| w.cls.iter().any(|c| c.class == "NOT")
        || CONDITIONS.contains(&w.text.as_str()) || DENIALS.contains(&w.text.as_str()))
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
fn read(text: &str, piece: &Piece, asks: bool, cx: &LanguageContext) -> Option<Analysis> {
    let words = &text[piece.from..piece.to];
    if !verbal(words) {
        return None;
    }
    let dependent = dependent(piece);
    let w = classify(words);
    let opens = w.first().is_some_and(|w| is(w, &["WH", "COP", "DO", "HAVE", "MOD"]));
    let line = format!("{words}{}", if opens || asks && !dependent { "?" } else { "." });
    let a = super::analyze(&line, cx);
    if !whole(&a) || !a.class_only.is_empty() || a.sentences.len() > 1 || !harmless(&a.readings[0]) {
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
    (!hedge && !leans && (!dependent || stated && own)).then_some(a)
}

/// Whether the piece hangs on another: what joins it subordinates.
fn dependent(p: &Piece) -> bool {
    !p.joint.iter().all(|j| matches!(j.as_str(), "and" | "but" | "or" | "so" | "yet"))
}

/// The line taken by the best of its clauses; none where it has one clause, or none may be taken.
pub(super) fn by_clause(text: &str, unknown: &[(usize, usize)], cx: &LanguageContext) -> Option<Analysis> {
    let pieces = pieces(text, unknown);
    if pieces.len() < 2 {
        return None;
    }
    let asks = text.trim_end().ends_with('?');
    let choice = pieces.iter().position(|p| p.joint.iter().any(|j| j == "or"));
    let found = pieces.iter().enumerate().filter(|&(at, _)| choice.is_none_or(|or| at < or)).filter_map(|(at, p)| {
        // a clause under a condition is no statement of its own
        if p.joint.iter().any(|j| CONDITIONS.contains(&j.as_str())) {
            return None;
        }
        let a = read(text, p, asks && (at + 1 == pieces.len() || choice == Some(at + 1)), cx)?;
        let r = &a.readings[0];
        let question = matches!(r.utt.act, Act::AskIf | Act::AskWh(_));
        // another choice may be dropped from a yes-or-no question alone
        if choice.is_some() && r.utt.act != Act::AskIf {
            return None;
        }
        let main = !dependent(p);
        let own = r.utt.content.as_ref().is_some_and(|c| c.agent == Arg::Speaker || c.patient == Arg::Speaker);
        Some(((question, main, own, at), a, (p.from, p.to)))
    }).max_by_key(|(rank, ..)| *rank)?;
    let (_, mut a, (from, to)) = found;
    let dropped_choice = choice.map(|or| pieces[or].from);
    let left = [(0, from), (to, text.len())];
    for (start, end) in left {
        // the other choice that was dropped is no part of what must not deny
        let checked = dropped_choice.filter(|&at| at >= start && at < end).map_or(end, |at| at);
        if turns(&text[start..checked]) {
            return None;
        }
    }
    super::lines::stand_for(text, &mut a);
    for r in a.readings.iter_mut().chain(a.sentences.iter_mut()) {
        r.certainty = r.certainty.max(Certainty::Guess);
    }
    for (start, end) in left {
        let words = text[start..end].trim_matches(|c: char| !c.is_alphanumeric());
        if !words.is_empty() {
            let at = start + text[start..end].find(words).unwrap_or(0);
            a.marks.push(Mark { kind: Kind::Unread, text: words.to_string(), span: (at, at + words.len()), grade: None, sort: Sort::Filler });
        }
    }
    a.marks.sort_by_key(|m| m.span);
    a.marks.iter().any(|m| m.kind == Kind::Unread).then_some(a)
}

#[cfg(test)]
#[path = "clause_tests.rs"]
mod tests;
