//! What stands at the edge of a line, and what is joined in it (docs/lingua.md 22.25). A piece before or after a clause ("One more
//! thing, ...", "..., if I may ask?") adds nothing to what the clause says, so the clause is read alone; what a line opens with to
//! speak of ("As for the bread, is it fresh?") stands where its pronoun is said. Two parts joined by "and" or "or" are read each
//! with the rest of the line, and the messages are joined by the operator the word is for.

use super::told::in_full;
use crate::english::frame::joined_by;
use crate::english::graph::classes::{has, marked, Word};
use crate::mcl::{Act, Certainty, Message, Op, Source};
use grammar::Tree;

/// How the parts of a line stand to one another, in place of the event of a recipe.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::english::graph) enum Joint {
    /// Two clauses and the operator between them (`halves op=OP`, bind_told.rs).
    By(Op),
    /// Two parts joined by the word the line has between them (`halves op=said`).
    Said,
    /// One clause and what stands at its edge (`part`).
    Part,
}

/// The kid of the root with the label.
fn labelled(tree: &Tree, label: &str) -> Option<usize> {
    tree.nodes[0].kids.iter().copied().find(|&k| tree.nodes[k].label.as_deref() == Some(label))
}

/// The clause a node is: itself, or the one kind of `EdgeLine` it holds.
fn clause(tree: &Tree, at: usize) -> usize {
    match (tree.nodes[at].sym.as_str(), tree.nodes[at].kids.as_slice()) {
        ("EdgeLine", [only]) => *only,
        _ => at,
    }
}

/// Whether the line pauses before word `k`.
fn pause(words: &[Word], k: usize) -> bool {
    k > 0 && words.get(k).is_some_and(|w| w.span.0 > words[k - 1].span.1 + 1)
}

/// The words of the pieces as a line of its own, closed by the mark; where the words of a piece pause, there is a comma.
fn line(pieces: &[&[Word]], mark: &str) -> String {
    let mut out = String::new();
    for piece in pieces {
        for (i, w) in piece.iter().enumerate() {
            if pause(piece, i) {
                out.push(',');
            }
            if !out.is_empty() {
                out.push(' ');
            }
            let named = w.cls.iter().any(|c| matches!(c.class, "NAME" | "SITESTART" | "SITEMIDDLE" | "SITEHEAD"));
            out.push_str(if w.text == "i" { "I" } else if named { &w.orig } else { &w.text });
        }
    }
    let mut chars = out.chars();
    let first: String = chars.next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
    format!("{first}{}{mark}", chars.as_str())
}

/// The mark that closes the clause where it stands alone.
fn mark(tree: &Tree, at: usize) -> &'static str {
    if tree.nodes[clause(tree, at)].sym == "Asking" { "?" } else { "." }
}

/// The clause with what it is about put where its pronoun is said; none where no pronoun can be it. A name called before a line is
/// the one spoken to, so it is only one whom "he" or "she" can mean.
fn about<'a>(topic: &'a [Word], said: &'a [Word]) -> Option<[&'a [Word]; 3]> {
    let name = topic.first().is_some_and(|w| has(w, "NAME") && !has(w, "DET"));
    let means = |w: &Word| match w.text.as_str() {
        "he" | "she" | "him" => true,
        "it" | "they" | "them" => !name,
        _ => false,
    };
    let at = said.iter().position(means)?;
    Some([&said[..at], topic, &said[at + 1..]])
}

/// A name and nothing with it, which says nothing by itself ("Oops").
fn called(topic: &[Word]) -> bool {
    matches!(topic, [w] if has(w, "NAME") && !has(w, "DET") && in_full(&format!("{}.", w.orig)).is_empty())
}

/// The name set before the clause of the line, where that is all that stands there.
pub(in crate::english::graph) fn named_first<'a>(tree: &Tree, words: &'a [Word]) -> Option<&'a str> {
    let topic = labelled(tree, "t").map(|k| &tree.nodes[k])?;
    let [name] = words.get(topic.from..topic.to)? else { return None };
    (topic.from == 0 && has(name, "NAME")).then_some(name.orig.as_str())
}

/// The message of the one clause of the line, whose act the row may turn into a question ("You built it, is that right?").
pub(super) fn part(act: Act, tree: &Tree, words: &[Word]) -> Option<Message> {
    let mut m = in_full(&part_line(tree, words)?).into_iter().next()?;
    if act == Act::AskIf && matches!(m.act, Act::Assert | Act::Report) {
        m = Message { act, certainty: Certainty::DontKnow, source: Source::None, ..m };
    }
    m.validate().is_ok().then(|| m.canonical())
}

/// The words of the one clause of the line, as a line of its own.
pub(super) fn part_line(tree: &Tree, words: &[Word]) -> Option<String> {
    let a = labelled(tree, "a")?;
    let node = &tree.nodes[a];
    let mut to = node.to;
    let kids: Vec<usize> = tree.nodes[0].kids.iter().copied().filter(|&k| k != a && tree.nodes[k].sym != "END").collect();
    let before: Vec<usize> = kids.iter().copied().filter(|&k| tree.nodes[k].from < node.from).collect();
    let after: Vec<usize> = kids.iter().copied().filter(|&k| tree.nodes[k].from >= node.to).collect();
    // where the clause and an answer could part at more than one word ("Who took the axe, the smith?"), they part at the pause
    if after.iter().any(|&k| matches!(tree.nodes[k].sym.as_str(), "EdgeAnswer" | "NamedAgain")) && !pause(words, to) {
        to = (node.from + 2..words.len()).rev().find(|&k| pause(words, k))?;
        // what is said after the pause is an answer or a name, and no clause ("Wait a moment, I will bring it.")
        let talks = |w: &Word| marked(w, "PRON", "speaker") && !marked(w, "PRON", "own") || marked(w, "PRON", "addressee");
        if words[to..].first().is_some_and(talks) || words[to..].iter().any(|w| ["MOD", "COP", "DO", "HAVE"].iter().any(|c| has(w, c))) {
            return None;
        }
    }
    // a word that leads on ("And what did you do?") needs no pause behind it; any other piece is set apart by one
    let leads = |k: usize| matches!(tree.nodes[k].sym.as_str(), "Lead" | "Whether");
    if before.iter().any(|&k| !leads(k)) && !pause(words, node.from) || !after.is_empty() && !pause(words, to) {
        return None;
    }
    // "Bran, is it going to rain, do you think?": the one called before a question is not who the clause is about
    let inner = &tree.nodes[clause(tree, a)];
    if inner.sym == "Sub" && inner.kids.iter().any(|&k| tree.nodes[k].label.as_deref() == Some("S") && pause(words, tree.nodes[k].to)) {
        return None;
    }
    let said = words.get(node.from..to)?;
    // an answer is offered to an open question only: "Do you sell bread, ale?" is a list
    if after.iter().any(|&k| tree.nodes[k].sym == "EdgeAnswer") && !said.first().is_some_and(|w| has(w, "WH")) {
        return None;
    }
    let whether = before.iter().any(|&k| tree.nodes[k].sym == "Whether");
    let end = words.last().map(|w| w.text.as_str()).filter(|t| after.is_empty() && !whether && !t.is_empty()).unwrap_or(mark(tree, a));
    let topic = labelled(tree, "t").and_then(|k| words.get(tree.nodes[k].from..tree.nodes[k].to));
    match topic.map(|t| about(t, said)) {
        Some(Some(pieces)) => Some(line(&pieces, end)),
        // "As for the inn, is the ale good?": what is said of it names it no more; "Ada, is it far?": one called before it is spoken to
        Some(None) if tree.nodes[0].kids.iter().any(|&k| tree.nodes[k].sym == "AsFor") || topic.is_some_and(called) => Some(line(&[said], end)),
        Some(None) => None,
        None => Some(line(&[said], end)),
    }
}

/// The words of a line that its clause leaves out: an answer offered with the question, and what one named is called again. The hearer
/// is told that they were not taken in, and does not answer as if they were.
pub(in crate::english::graph) fn left_out(tree: &Tree, words: &[Word]) -> Option<(usize, usize)> {
    let over = tree.nodes[0].kids.iter().map(|&k| &tree.nodes[k]).find(|n| matches!(n.sym.as_str(), "EdgeAnswer" | "NamedAgain"))?;
    let from = (2..words.len()).rev().find(|&k| pause(words, k)).unwrap_or(over.from);
    Some((words.get(from)?.span.0, words.get(over.to.checked_sub(1)?)?.span.1))
}

/// The operator of the word that joins; what is denied of one or the other is denied of both.
fn operator(joint: &[Word], shared: &[Word]) -> Op {
    let or = joint.iter().any(|w| w.text == "or");
    if or && !shared.iter().any(|w| has(w, "NOT") || marked(w, "ADV", "none")) { Op::Or } else { Op::And }
}

fn both(op: Op, lines: Vec<String>) -> Option<Message> {
    let mut parts: Vec<Message> = Vec::new();
    for text in lines {
        let found = in_full(&text);
        let m = match parts.first() {
            Some(first) => found.into_iter().find(|m| m.act == first.act)?,
            None => found.into_iter().next()?,
        };
        parts.push(m);
    }
    joined_by(op, parts)
}

/// Two clauses joined by the word between them. A second one that begins with its verb has all that stands before the verb of the
/// first: "Can you bake bread and sell it?".
pub(super) fn said(tree: &Tree, words: &[Word]) -> Option<Message> {
    let (a, b, c) = (labelled(tree, "a")?, labelled(tree, "b")?, labelled(tree, "c")?);
    let of = |k: usize| words.get(tree.nodes[k].from..tree.nodes[k].to);
    let subject = labelled(tree, "S").and_then(of).unwrap_or(&[]);
    // "Cas, is it late, or is the night young?": who is called is not who does it
    if !subject.is_empty() && pause(words, tree.nodes[a].from) {
        return None;
    }
    let first = clause(tree, a);
    let shared = match (tree.nodes[first].sym.as_str(), tree.nodes[clause(tree, b)].sym.as_str()) {
        ("Asking" | "Sub", "Order") => {
            let verb = tree.nodes[first].kids.iter().copied().find(|&k| tree.nodes[k].label.as_deref() == Some("L"))?;
            words.get(tree.nodes[first].from..tree.nodes[verb].from)?
        }
        _ => subject,
    };
    let denied = if shared.is_empty() { of(a)?.get(..2).unwrap_or(&[]) } else { shared };
    let second = if tree.nodes[clause(tree, b)].sym == "Order" { mark(tree, a) } else { mark(tree, b) };
    both(operator(of(c)?, denied), vec![line(&[subject, of(a)?], mark(tree, a)), line(&[shared, of(b)?], second)])
}

/// The rules whose inner words are read as a line of their own: what is joined in them is joined there.
const WITHIN: [&str; 4] = ["Sub", "Told", "Asked", "Bare"];

/// The phrase of the clause in which parts are joined, the first said.
fn joined(tree: &Tree, at: usize) -> Option<usize> {
    let node = &tree.nodes[at];
    if WITHIN.contains(&node.sym.as_str()) {
        return None;
    }
    if matches!(node.sym.as_str(), "Pair" | "Joined") {
        return Some(at);
    }
    node.kids.iter().find_map(|&k| joined(tree, k))
}

/// A clause with a phrase of joined parts: "I'll take a jug of cider and a plate of eggs.", "Is it near the well or the inn?". The line
/// is read with each part alone. The outer none: no phrase of the clause is one.
pub(super) fn spread(tree: &Tree, words: &[Word]) -> Option<Option<Message>> {
    let pair = &tree.nodes[joined(tree, 0)?];
    let part = |k: usize| matches!(tree.nodes[k].label.as_deref(), Some("a" | "m" | "b"));
    let (head, tail) = (words.get(..pair.from)?, words.get(pair.to..)?);
    let (end, tail) = tail.split_last()?;
    // "between the inn and the mill": both of them are one place
    if head.last().is_some_and(|w| w.text == "between") {
        return Some(None);
    }
    // the parts of a list of three are set apart by a pause
    if pair.kids.iter().any(|&k| tree.nodes[k].label.as_deref() == Some("m") && !pause(words, tree.nodes[k].from)) {
        return Some(None);
    }
    let joint = pair.kids.iter().find(|&&k| tree.nodes[k].label.as_deref() == Some("c")).and_then(|&k| words.get(tree.nodes[k].from..tree.nodes[k].to))?;
    let end = if end.text.is_empty() { "." } else { end.text.as_str() };
    let lines = pair.kids.iter().copied().filter(|&k| part(k)).map(|k| line(&[head, &words[tree.nodes[k].from..tree.nodes[k].to], tail], end)).collect();
    Some(both(operator(joint, head), lines))
}
