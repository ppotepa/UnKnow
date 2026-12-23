//! The words at one item of a row: for a place of the message, those of its filler as the item's rule takes them; for an
//! item that has no role, those the examples of the row have there.

use super::{grammar_of, said, Item, Row, B};
use crate::english::graph::bind::{Slot, Spoken};
use crate::english::graph::classes;
use crate::english::plan::Case;
use crate::mcl::legend::{self, Class};
use crate::mcl::{Ent, Node, NodeId, Role};

/// The words that take the place of a noun's article.
const DETERMINERS: [&str; 11] = ["a", "an", "the", "any", "no", "some", "every", "each", "my", "your", "our"];

/// The words of the filler `id` at the item, after the words said so far; a preposition the row requires there goes before
/// them, and its `require` is marked as met.
#[allow(clippy::too_many_arguments)]
pub(super) fn slot_words(row: &Row, b: &B, item: &Item, slot: &Slot, id: NodeId, case: Case, out: &[String], met: &mut [bool]) -> Result<Vec<String>, String> {
    let (spec, key, path) = (&row.spec, item.key(), &slot.path);
    let node = b.m.nodes.get(usize::from(id.0)).ok_or("a node that is not there")?;
    if Spoken::is_part(slot) {
        let Node::En(Ent::Desc { concept, .. }) = node else { return Err(format!("item {key}: a part says a concept")) };
        let words = spec.phrase(&item.sym, *concept).filter(|_| path.len() == 1);
        return words.map(<[String]>::to_vec).ok_or_else(|| format!("item {key}: no phrase of the part stands for {}", legend::name_of(*concept)));
    }
    // the class `N` is one noun: a number, a quality or an owner of the thing has no word there
    let plural = crate::english::adapt::plural_quality();
    if item.sym == "N" && path.len() == 1 && matches!(node, Node::En(Ent::Desc { count, qualities, of, .. }) if count.is_some() || of.is_some() || qualities.iter().any(|q| Some(*q) != plural)) {
        return Err(format!("item {key}: one noun cannot say the whole group"));
    }
    // a noun after a written determiner ("any hammer") or of the class `N` has no article of its own
    let bare = item.sym == "N" || out.last().is_some_and(|w| DETERMINERS.contains(&w.as_str()));
    let counted = grammar_of(row, |g| g.rule_uses_class(&item.sym, "NUM")).unwrap_or(false);
    let adjective = match node {
        Node::En(Ent::Desc { concept, .. }) if slot.role == Role::Quality && legend::get(*concept).is_some_and(|e| e.class == Class::Quality) => crate::english::constructions::simple::adjective(*concept),
        _ => None,
    };
    let words = match adjective {
        Some(word) => vec![word.to_string()],
        None => said(b, id, case, bare, counted).ok_or_else(|| format!("item {key}: the filler of {:?} cannot be said", slot.role))?.0,
    };
    let last = path.last().map(String::as_str);
    // a phrase: the preposition is the one the row requires at the same place
    if path.len() > 2 || (path.len() == 2 && !matches!(last, Some("h" | "time" | "TIME" | "Np"))) {
        let mut prep = path[..path.len() - 1].to_vec();
        prep.push("p".to_string());
        let q = spec.requires.iter().position(|(p, _)| *p == prep).ok_or_else(|| format!("item {key}: no preposition is required for the phrase"))?;
        met[q] = true;
        let word = spec.requires[q].1.first().ok_or("a require holds no word")?.clone();
        return Ok(std::iter::once(word).chain(words).collect());
    }
    // the words of a rule of its own ("your name", "north") are those the rule takes; any noun group is taken by `Np`
    let open = matches!(item.sym.as_str(), "Np" | "N" | "ADJ" | "Rest") || matches!(node, Node::En(Ent::Name(_) | Ent::Person(_) | Ent::Record(_)));
    if open {
        return Ok(words);
    }
    let back: &[&str] = match node {
        Node::En(Ent::Desc { concept, count, given: true, .. }) => match (legend::name_of(*concept), count) {
            ("Thing", _) => &["it", "that", "this", "them"],
            ("Place", _) => &["there", "it"],
            ("Person", Some(2)) => &["they", "them"],
            _ => &[],
        },
        _ => &[],
    };
    taken(row, item, &words, back).ok_or_else(|| format!("item {key}: the rule does not take \"{}\"", words.join(" ")))
}

/// The words of an example as the grammar reads them: lower case, contractions written out, no marks.
fn example_words(example: &str) -> Vec<String> {
    classes::classify(example).into_iter().filter(|w| w.text.chars().any(char::is_alphanumeric)).map(|w| w.text).collect()
}

/// Whether the words stand together in one of the examples.
pub(super) fn in_example<S: AsRef<str>>(examples: &[String], words: &[S]) -> bool {
    examples.iter().any(|e| example_words(e).windows(words.len()).any(|w| w.iter().zip(words).all(|(a, b)| a == b.as_ref())))
}

/// Whether the word can be of the class.
fn is_class(class: &str, word: &str) -> bool {
    classes::classify(word).first().is_some_and(|w| w.cls.iter().any(|c| c.class == class))
}

/// Whether the word can be of the class, for a class whose words say no thing, deed or quality: an item with no role may be
/// said only by such words.
fn is_empty_word(class: &str, word: &str) -> bool {
    !matches!(class, "N" | "ADJ" | "ADV" | "V" | "VOBJ" | "NUM" | "NAME" | "TIME" | "PRON") && is_class(class, word)
}

/// The words at the item, as its rule takes them: as they are, without their article ("travelling north"), with a
/// preposition the rule asks for ("until tomorrow"), or as a word that points back at the thing or the place; none when the
/// rule takes no such words.
fn taken(row: &Row, item: &Item, words: &[String], back: &[&str]) -> Option<Vec<String>> {
    let words: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    let all = |w: &[String]| !w.is_empty() && grammar_of(row, |g| g.covers(&item.sym, w, &is_class).contains(&w.len())) == Some(true);
    let bare = words.split_first().filter(|(w, _)| matches!(w.as_str(), "the" | "a" | "an")).map(|(_, rest)| rest.to_vec());
    let with = ["until", "till", "by", "on", "in", "at", "about", "from"].iter().map(|p| std::iter::once((*p).to_string()).chain(words.iter().cloned()).collect::<Vec<_>>());
    let pointing = back.iter().map(|w| vec![(*w).to_string()]);
    std::iter::once(words.clone()).chain(bare).chain(with).chain(pointing).find(|w| all(w))
}

/// An item that no role and no `require` fills: the words that one of the examples has there. A mandatory item that no example
/// has, when it is a closed word list, is said as the first of the list; an optional item is said only when the first example
/// has it.
pub(super) fn listed_words(row: &Row, item: &Item) -> Option<Vec<String>> {
    if item.lit.is_some() {
        return None;
    }
    let optional = item.opt || item.star;
    let scope = if optional { &row.examples[..row.examples.len().min(1)] } else { &row.examples[..] };
    let used = scope.iter().find_map(|e| {
        let words = example_words(e);
        let longest = |at: usize| grammar_of(row, |g| g.covers(&item.sym, &words[at..], &is_empty_word).first().copied()).flatten().filter(|n| *n > 0);
        let (at, n) = (0..words.len()).filter_map(|at| Some((at, longest(at)?))).max_by_key(|&(at, n)| (n, std::cmp::Reverse(at)))?;
        Some(words[at..at + n].to_vec())
    });
    if used.is_some() || optional {
        return used;
    }
    let first = |g: &grammar::Grammar| g.literal_alternatives(&item.sym).and_then(|a| a.first().map(|w| w.iter().map(|w| (*w).to_string()).collect()));
    grammar_of(row, first).flatten()
}
