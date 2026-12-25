//! A phrase at the edge of a clause (decision 375): "Do you know any hunters in these parts?", "In the morning, where do you work?".
//!
//! A line that no reader read whole is tried once more without a phrase of place or time at its end or at its start: a
//! preposition of the language's lists `EDGE_PREPS_*` (`languages/en/function/lists-3.ron`) with a noun group, or an adverb of
//! the lists `EDGE_ADVS_*` standing alone. The rest is read by the whole order of readers; it must read whole and hold an event of its own. The
//! phrase is read alone as an entity (the reader of the chart's noun groups). It becomes the place, the time or the end of the
//! time of the rest's root event when the legend allows that role there and the line gave none; otherwise it is kept as a mark
//! of the analysis ([`Kind::Edge`]), so that `/why` shows it, and the rest is what the town answers.
//!
//! A line that reads whole never reaches this: the call stands in `reading.rs` after the older readers have all failed.

use std::cell::Cell;

use super::*;
use crate::english::graph::bind::noun_group;
use crate::english::graph::classes::{classify, has, Word};
use crate::english::peel::{Mark, Sort};
use crate::mcl::legend::Class;
use crate::mcl::select::root_event;
use crate::mcl::{Message, NodeId};

/// The most phrases cut from one line, one after the other.
const MOST_PHRASES: u8 = 2;
/// The most prepositions looked at from the end of a line.
const MOST_PREPOSITIONS: usize = 3;
/// The most words of a phrase at the start of a line.
const MOST_START_WORDS: usize = 6;

thread_local! {
    static DEPTH: Cell<u8> = const { Cell::new(0) };
}

/// How many cuts the line being read stands behind.
pub(super) fn depth() -> u8 {
    DEPTH.with(Cell::get)
}

const PREPS_PLACE: [&str; 14] = word_list!(EDGE_PREPS_PLACE);
const PREPS_TIME: [&str; 6] = word_list!(EDGE_PREPS_TIME);
const PREPS_UNTIL: [&str; 1] = word_list!(EDGE_PREPS_UNTIL);
const PREPS_NOTE: [&str; 1] = word_list!(EDGE_PREPS_NOTE);
const ADVS_PLACE: [&str; 3] = word_list!(EDGE_ADVS_PLACE);
const ADVS_TIME: [&str; 2] = word_list!(EDGE_ADVS_TIME);
const ADVS_TOWN: [&str; 1] = word_list!(EDGE_ADVS_TOWN);

/// What a word of the lists makes of a phrase.
#[derive(Clone, Copy, Default)]
struct Kinds {
    place: bool,
    time: bool,
    until: bool,
    town: bool,
}

/// A phrase found at an edge of a line.
struct Phrase {
    /// Its bytes in the line.
    span: (usize, usize),
    /// What its preposition or adverb makes of it.
    kinds: Kinds,
    /// What it stands for, with the class of what it is; none for a pronoun, a name or a word nobody knows.
    ent: Option<(Ent, Option<Class>)>,
    /// A word of it that nobody knows.
    unknown: Option<(usize, usize)>,
}

/// The kinds of phrase a preposition makes; none for a word that is no preposition of the lists.
fn prep_kinds(w: &Word) -> Option<Kinds> {
    let t = w.text.as_str();
    let k = Kinds { place: PREPS_PLACE.contains(&t), time: PREPS_TIME.contains(&t), until: PREPS_UNTIL.contains(&t), town: false };
    (k.place || k.time || k.until || PREPS_NOTE.contains(&t)).then_some(k)
}

/// The kinds of phrase an adverb is alone; none for a word that is no adverb of the lists.
fn adv_kinds(w: &Word) -> Option<Kinds> {
    let t = w.text.as_str();
    let k = Kinds { place: ADVS_PLACE.contains(&t), time: ADVS_TIME.contains(&t), until: false, town: ADVS_TOWN.contains(&t) };
    (k.place || k.time).then_some(k)
}

/// The entity an adverb stands for, as a thing already given: the town, for the adverbs that say it.
fn given_by(k: Kinds) -> Option<(Ent, Option<Class>)> {
    let concept = crate::mcl::legend::concept("Town").filter(|_| k.town)?;
    let class = crate::mcl::legend::get(concept)?.class;
    Some((Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given: true }, Some(class)))
}

/// The phrase the words are, or none: a preposition and a noun group, a preposition and "here", or an adverb alone.
fn phrase_of(words: &[Word]) -> Option<Phrase> {
    let (first, last) = (words.first()?, words.last()?);
    let span = (first.span.0, last.span.1);
    if words.len() == 1 {
        let kinds = adv_kinds(first)?;
        return Some(Phrase { span, kinds, ent: given_by(kinds), unknown: None });
    }
    let kinds = prep_kinds(first)?;
    let inner = &words[1..];
    if let [only] = inner {
        if let Some(adv) = adv_kinds(only) {
            return Some(Phrase { span, kinds, ent: given_by(adv), unknown: None });
        }
        if has(only, "PRON") {
            return Some(Phrase { span, kinds, ent: None, unknown: None });
        }
    }
    // a determiner, adjectives, then the head: the adjectives are in the text of the mark, the reader of noun groups takes the rest
    let (head, before) = inner.split_last()?;
    let mut group: Vec<Word> = Vec::new();
    for (i, w) in before.iter().enumerate() {
        if i == 0 && (has(w, "DET") || has(w, "POSS")) {
            group.push(w.clone());
        } else if !has(w, "ADJ") {
            return None;
        }
    }
    if head.cls.is_empty() && !head.cap {
        // a word nobody knows ends the group: the phrase is cut, and the word is noted as unknown
        return Some(Phrase { span, kinds, ent: None, unknown: Some(head.span) });
    }
    if !head.cls.iter().any(|c| matches!(c.class, "N" | "V" | "ADJ" | "NAME" | "NUM")) {
        return None;
    }
    group.push(head.clone());
    let ent = match noun_group(&group) {
        // a person is no place and no time: the line stays as it is
        Some((Ent::Name(_), _)) => return None,
        Some(found) => Some(found),
        // a head the reader of noun groups does not read (a possessive group, a word of the morphology only) is noted, not bound
        None => None,
    };
    Some(Phrase { span, kinds, ent, unknown: None })
}

/// The role of the rest's root event the phrase fills and what fills it, when its kind and the class of what it is agree.
fn role_of(p: &Phrase) -> Option<(crate::mcl::Role, Ent)> {
    let (ent, class) = p.ent.as_ref()?;
    let role = match (*class)? {
        Class::Place if p.kinds.place => crate::mcl::Role::Place,
        Class::Time if p.kinds.time => crate::mcl::Role::Time,
        Class::Time if p.kinds.until => crate::mcl::Role::Until,
        _ => return None,
    };
    Some((role, ent.clone()))
}

/// Gives the phrase to the root event of the reading's message, when the event takes the role and has none; the message then
/// stands as the reading's frame message. False, with the reading unchanged, otherwise.
fn bind(r: &mut Reading, role: crate::mcl::Role, ent: &Ent) -> bool {
    let (mut m, _) = crate::english::adapt::reading_to_mcl(r);
    let Some((event, _)) = root_event(&m) else { return false };
    let at = NodeId(match u8::try_from(m.nodes.len()) {
        Ok(n) => n,
        Err(_) => return false,
    });
    let Some(crate::mcl::Node::Ev { roles, .. }) = m.nodes.get_mut(usize::from(event.0)) else { return false };
    if roles.iter().any(|(have, _)| *have == role) {
        return false;
    }
    roles.push((role, at));
    m.nodes.push(crate::mcl::Node::En(ent.clone()));
    let m = m.canonical();
    if m.validate().is_err() {
        return false;
    }
    let Some(c) = r.utt.content.as_mut() else { return false };
    let f = c.frame.get_or_insert(Frame { tense: None, aspect: None, modality: crate::mcl::Modality::None, act: None, message: None });
    f.message = Some(Box::new(m));
    true
}

/// Whether the message holds an event of its own: a clause, not a fragment.
fn has_event(m: &Message) -> bool {
    root_event(m).is_some()
}

/// Whether the rest is read whole: clean, sure enough for a deed, and with an event.
fn whole(a: &Analysis) -> bool {
    clean(a)
        && a.readings.first().is_some_and(|r| r.confidence >= 50 && has_event(&crate::english::speech::heard(r).0))
}

/// The rest of the line read by the whole order of readers, one cut deeper.
fn read_rest(rest: &str, cx: &LanguageContext) -> Option<Analysis> {
    if rest.chars().filter(|c| c.is_alphabetic()).count() < 2 {
        return None;
    }
    DEPTH.with(|d| d.set(d.get() + 1));
    let (a, _) = read_line(rest, cx);
    DEPTH.with(|d| d.set(d.get() - 1));
    whole(&a).then_some(a)
}

/// Puts what the cut took off on the analysis of the rest: the role, where the event takes it, and the mark.
fn put(a: &mut Analysis, text: &str, p: &Phrase) {
    let bound = match role_of(p) {
        Some((role, ent)) => {
            let first = a.readings.first().cloned().is_some_and(|mut r| bind(&mut r, role, &ent));
            if first {
                let listed = a.readings.iter_mut().chain(a.sentences.iter_mut()).chain(a.alternatives.iter_mut());
                for r in listed.chain(a.seq.messages.iter_mut().filter_map(|m| m.reading.as_mut())) {
                    bind(r, role, &ent);
                }
            }
            first
        }
        None => false,
    };
    let sort = match (bound, p.kinds.place, p.kinds.time || p.kinds.until) {
        (false, true, _) => Sort::Place,
        (false, false, true) => Sort::Time,
        _ => Sort::Filler,
    };
    a.marks.push(Mark { kind: Kind::Edge, text: text[p.span.0..p.span.1].to_string(), span: p.span, grade: None, sort });
    if let Some(u) = p.unknown {
        a.unknown.push(u);
    }
    if sort.is_loss() {
        hold_back(a);
    }
}

/// Moves the places of an analysis read from the line without its first `skip` bytes back to the line.
fn shift(a: &mut Analysis, skip: usize) {
    let by = |s: &mut (usize, usize)| *s = (s.0 + skip, s.1 + skip);
    a.unknown.iter_mut().for_each(by);
    a.class_only.iter_mut().for_each(by);
    a.unsupported.iter_mut().for_each(by);
    a.marks.iter_mut().for_each(|m| by(&mut m.span));
    for m in &mut a.seq.messages {
        by(&mut m.span);
        m.unknown.iter_mut().for_each(by);
    }
}

/// The line without a phrase at its end or its start, read whole, with the phrase bound or noted; none when no cut gives that.
/// The shortest phrase that leaves a whole line wins; at most [`MOST_PREPOSITIONS`] prepositions are tried from the end.
pub(super) fn cut(text: &str, cx: &LanguageContext) -> Option<Analysis> {
    if DEPTH.with(Cell::get) >= MOST_PHRASES {
        return None;
    }
    let words: Vec<Word> = classify(text).into_iter().filter(|w| !has(w, "END")).collect();
    if words.len() < 2 || !words.iter().any(|w| prep_kinds(w).or_else(|| adv_kinds(w)).is_some()) {
        return None;
    }
    // the mark that ends the line stays with the rest
    let stop = text.trim_end().chars().last().filter(|c| matches!(c, '?' | '.' | '!'));
    let mut tried = 0;
    for i in (1..words.len()).rev() {
        if prep_kinds(&words[i]).is_some() {
            tried += 1;
            if tried > MOST_PREPOSITIONS {
                break;
            }
        }
        let Some(p) = phrase_of(&words[i..]) else { continue };
        let kept = text[..words[i].span.0].trim_end().trim_end_matches(',');
        let rest = format!("{kept}{}", stop.map(String::from).unwrap_or_default());
        if let Some(mut a) = read_rest(&rest, cx) {
            put(&mut a, text, &p);
            return Some(a);
        }
    }
    for j in 1..words.len().min(MOST_START_WORDS + 1) {
        let Some(p) = phrase_of(&words[..j]) else { continue };
        let skip = words[j].span.0;
        if let Some(mut a) = read_rest(&text[skip..], cx) {
            shift(&mut a, skip);
            put(&mut a, text, &p);
            return Some(a);
        }
    }
    None
}

#[cfg(test)]
#[path = "edge_tests.rs"]
mod tests;
