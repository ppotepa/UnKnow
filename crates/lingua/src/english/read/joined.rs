//! Things and qualities told in a row in one place of a clause ("I need bread and a lamp.", "Do you know the smith or the
//! farmer?", "I'm cold and hungry."): the line is read once for each of them, with the others left out, and the readings
//! are joined by the word between them.

use super::*;
use crate::english::frame::joined_by;
use crate::mcl::{Message, Node, Op, Role};
use crate::speech_plan::{Frame, Link};

/// The most words a phrase of the row has, and the most phrases a row has.
const WORDS: usize = 4;
const PHRASES: usize = 4;

/// A word of the line: its text without marks, where it stands, and whether a comma follows it.
struct Piece {
    word: String,
    span: (usize, usize),
    comma: bool,
}

fn pieces(text: &str) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut at = 0;
    for raw in text.split_whitespace() {
        let Some(from) = text[at..].find(raw).map(|i| at + i) else { break };
        at = from + raw.len();
        let word = raw.trim_end_matches([',', '.', '!', '?']);
        out.push(Piece { word: word.to_string(), span: (from, from + word.len()), comma: raw.ends_with(',') });
    }
    out
}

/// Whether the words can stand in a row of qualities (`quality`), or else in one of things and of people. A word can do both
/// ("cold").
fn fits(words: &[Piece], quality: bool, cx: &LanguageContext) -> bool {
    let Some((_, inner)) = words.split_last() else { return false };
    if inner.iter().any(|p| p.comma) {
        return false;
    }
    if let (true, [one]) = (quality, words) {
        return crate::english::frame::names_quality(&one.word);
    }
    let own: Vec<String> = words.iter().map(|p| p.word.clone()).collect();
    crate::english::frame::names_alone(&own, cx) == Some(quality)
}

/// The row of phrases of one sort around the joining word at `join`, as ranges of words, the first first.
fn row(words: &[Piece], join: usize, quality: bool, cx: &LanguageContext) -> Option<Vec<std::ops::Range<usize>>> {
    let last = (join + 2..=words.len().min(join + 1 + WORDS)).rev().find(|&to| fits(&words[join + 1..to], quality, cx))?;
    let before = |end: usize| (end.saturating_sub(WORDS)..end).find(|&from| fits(&words[from..end], quality, cx)).map(|from| from..end);
    let mut out = vec![join + 1..last, before(join)?];
    while out.len() < PHRASES {
        let from = out.last()?.start;
        if from == 0 || !words[from - 1].comma {
            break;
        }
        match before(from) {
            Some(more) => out.push(more),
            None => break,
        }
    }
    out.reverse();
    Some(out)
}

/// The reading of a line with a row of phrases in one place, when the constructions read it with each of them alone and the
/// readings differ in that place only.
pub(super) fn things(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    let words = pieces(text);
    let joins = words.iter().enumerate().filter_map(|(i, p)| match p.word.as_str() {
        "and" if i > 0 => Some((i, Op::And)),
        "or" if i > 0 => Some((i, Op::Or)),
        _ => None,
    });
    for (join, op, quality) in joins.flat_map(|(i, op)| [(i, op, false), (i, op, true)]) {
        let Some(row) = row(&words, join, quality, cx) else { continue };
        let (from, to) = (words[row.first()?.start].span.0, words[row.last()?.end - 1].span.1);
        let alone = |r: &std::ops::Range<usize>| {
            let line = format!("{}{}{}", &text[..from], &text[words[r.start].span.0..words[r.end - 1].span.1], &text[to..]);
            super::composed::row(&line, cx).filter(|a| a.readings.len() == 1 && a.sentences.len() <= 1)
        };
        let Some(read) = row.iter().map(alone).collect::<Option<Vec<_>>>() else { continue };
        if let Some(a) = join_all(text, op, read) {
            return Some(a);
        }
    }
    None
}

fn join_all(text: &str, op: Op, mut read: Vec<Analysis>) -> Option<Analysis> {
    let told: Vec<Message> = read.iter().map(|a| crate::english::speech::heard(&a.readings[0]).0).collect();
    if told.windows(2).any(|w| !alike(&w[0], &w[1])) {
        return None;
    }
    let message = joined_by(op, told)?;
    let others = read[1..].iter().map(|a| {
        let mut c = a.readings[0].utt.content.clone()?;
        c.frame = None;
        Some(c)
    }).collect::<Option<Vec<_>>>()?;
    let mut a = read.swap_remove(0);
    let reading = a.readings.first_mut()?;
    let c = reading.utt.content.as_mut()?;
    c.link = Some(Box::new(Link { op, others, holder: Arg::None }));
    let blank = Frame { tense: None, aspect: None, modality: crate::mcl::Modality::None, act: None, message: None };
    c.frame.get_or_insert(blank).message = Some(Box::new(message));
    let reading = reading.clone();
    if let [m] = a.seq.messages.as_mut_slice() {
        m.reading = Some(reading.clone());
    }
    a.sentences = vec![reading];
    a.alternatives = Vec::new();
    super::lines::stand_for(text, &mut a);
    Some(a)
}

/// Whether two messages say the same of different things: one act, one event, the same roles.
fn alike(a: &Message, b: &Message) -> bool {
    let shape = |m: &Message| match m.nodes.first() {
        Some(Node::Ev { concept, roles, attrs }) => Some((*concept, roles.iter().map(|(r, _)| if *r == Role::Patient { Role::Theme } else { *r }).collect::<Vec<Role>>(), attrs.clone())),
        _ => None,
    };
    a.act == b.act && shape(a).is_some() && shape(a) == shape(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_told_in_a_row_is_read_one_by_one_and_joined() {
        let cx = LanguageContext::everything();
        super::super::first::set_graph_first(true);
        let spell = |line: &str| things(line, &cx).map(|a| crate::english::speech::heard(&a.readings[0]).0.spell());
        let two = spell("I need bread and a lamp.");
        let three = spell("I have bread, meat and milk.");
        let either = spell("Do you know the smith or the farmer?");
        let how = spell("I am cold and hungry.");
        let clauses = spell("I am Anna and I am a baker.");
        super::super::first::set_graph_first(false);
        assert!(two.is_some_and(|m| m.contains("Op And") && m.contains("Bread") && m.contains("Lamp")));
        assert!(three.is_some_and(|m| m.contains("Op And") && m.contains("Bread") && m.contains("Meat") && m.contains("Milk")));
        assert!(either.is_some_and(|m| m.contains("Op Or") && m.contains("Smith") && m.contains("Farmer")));
        assert!(how.is_some_and(|m| m.contains("Op And") && m.contains("Cold") && m.contains("Hungry")));
        assert_eq!(clauses, None, "two clauses are no row of things");
    }
}
