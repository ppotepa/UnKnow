//! Noun groups and parts as a `bind` reads them (docs/lingua.md 22.24): a noun with its determiner, number, adjectives and
//! possessor; the noun phrase of a bind that names legend classes; and the phrases of a part, each standing for a concept.

use super::ent;
use super::{literal_of, steps, token_of, Bind};
use crate::english::graph::classes::{has, marked, Word};
use crate::english::{entry, lexicon, morph};
use crate::mcl::legend::{self, Class};
use crate::mcl::{Concept, Ent, Node, NodeId};
use grammar::{Capture, Construction, Tree};

/// What a phrase of a part stands for: the rule, the words of the phrase, and the concept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::english) struct PartValue {
    pub rule: String,
    pub words: Vec<String>,
    pub concept: Concept,
}

/// The phrases of the parts a construction reaches, with their concepts; an error names a value that is no concept.
pub(super) fn parts_of(c: &Construction) -> Result<Vec<PartValue>, String> {
    c.gives
        .iter()
        .map(|g| {
            let concept = legend::concept(&g.value).ok_or_else(|| format!("part {}: '{}' is no concept of the legend", g.rule, g.value))?;
            Ok(PartValue { rule: g.rule.clone(), words: g.words.clone(), concept })
        })
        .collect()
}

/// The concept of the phrase under a path that reaches a part, when it is of the class.
pub(super) fn part(class: Class, path: &[String], tree: &Tree, words: &[Word], parts: &[PartValue]) -> Option<Concept> {
    let Capture::One(n) = tree.capture(0, &steps(path)) else { return None };
    let node = tree.nodes.get(n)?;
    let said = words.get(node.from..node.to)?;
    let value = parts.iter().find(|p| p.rule == node.sym && p.words.len() == said.len() && p.words.iter().zip(said).all(|(a, b)| *a == b.text))?;
    (legend::get(value.concept)?.class == class).then_some(value.concept)
}

/// The concept an adjective of the lexicon stands for ("lovely"), by its own entry.
pub(super) fn adjective(lemma: &str) -> Option<Concept> {
    entry::entries_for(lemma).filter(|e| e.cat == morph::Cat::Adj).find_map(|e| e.concept)
}

/// The concept of a noun and whether it is plural: the words of the game first, then the whole lexicon.
pub(in crate::english::graph) fn noun(word: &str) -> Option<(Concept, bool)> {
    if let Some((concept, plural)) = lexicon::lookup(word).noun {
        return Some((concept.mcl(), plural));
    }
    morph::analyse(word).into_iter().filter(|a| a.cat == morph::Cat::Noun).find_map(|a| {
        let concept = entry::entries_for(a.lemma).filter(|e| e.cat == morph::Cat::Noun).find_map(|e| e.concept)?;
        Some((concept, matches!(a.features, morph::Features::Noun(morph::NForm::Plural))))
    })
}

/// The number and the qualities that stand between a determiner and its noun ("two old" of "the two old loaves"): at most one
/// number, first, then adjectives that name a quality, one of them in a degree. None when a word is anything else.
fn between(words: &[Word]) -> Option<(Option<u16>, Vec<Concept>)> {
    let number = |w: &Word| lexicon::number_word(&w.text).or_else(|| w.text.parse::<u32>().ok()).and_then(|n| u16::try_from(n).ok()).filter(|n| *n > 0);
    let (count, rest) = match words.split_first() {
        // "two more loaves": beside those had already, so many
        Some((first, [more, rest @ ..])) if number(first).is_some() && more.text == "more" => (number(first), rest),
        Some((first, rest)) if number(first).is_some() => (number(first), rest),
        _ => (None, words),
    };
    let qualities = super::degree::before_noun(rest)?;
    Some((count, qualities))
}

/// A noun group read whole, `DET? NUM? ADJ* N`: the described thing and its class. `given` when a definite determiner opens it.
pub(super) fn described(words: &[Word]) -> Option<(Ent, Class)> {
    let (last, before) = words.split_last()?;
    let Some((concept, plural)) = noun(&last.text) else { return entry_group(&last.text, before) };
    let class = legend::get(concept)?.class;
    let (det, middle) = match before.split_first() {
        Some((first, rest)) if has(first, "DET") => (Some(first), rest),
        _ => (None, before),
    };
    let (count, mut qualities) = between(middle)?;
    // "in town" names the one town there is, with no article
    let given = det.is_some_and(|d| ent::definite(&d.text)) || (det.is_none() && !plural && count.is_none() && class == Class::Place);
    let single = det.is_some_and(|d| matches!(d.text.as_str(), "a" | "an"));
    // a plural noun with no number and no definite article is a plural of its kind (docs/lingua.md 19.6)
    if plural && !given && !single && count.is_none() && ent::counted(concept, class) {
        qualities.extend(crate::english::adapt::plural_quality());
    }
    Some((Ent::Desc { concept, count, qualities, of: None, given }, class))
}

/// A noun with no sense of the lexicon that a noun of an entry of the world's files has ("ale", "healer"), as the clause
/// builder reads it (`worldread::read_noun`): the thing of its legend concept, else the entry itself. An entry has no place
/// for a number or a quality, so a group that says one is not read.
pub(super) fn entry_group(word: &str, before: &[Word]) -> Option<(Ent, Class)> {
    let ent = entry_ent(word)?;
    let (det, middle) = match before.split_first() {
        Some((first, rest)) if has(first, "DET") => (Some(first), rest),
        _ => (None, before),
    };
    let (count, qualities) = between(middle)?;
    match ent {
        Ent::Desc { concept, .. } => {
            let given = det.is_some_and(|d| ent::definite(&d.text));
            Some((Ent::Desc { concept, count, qualities, of: None, given }, legend::get(concept)?.class))
        }
        _ if count.is_none() && qualities.is_empty() || super::loose::loose() => Some((ent, Class::Thing)),
        _ => None,
    }
}

/// The entity of a noun of an entry: only a word the graph holds as a noun, never a guess.
fn entry_ent(word: &str) -> Option<Ent> {
    if !crate::english::worldread::entry_noun(word) {
        return None;
    }
    crate::english::worldread::read_noun(&[word.to_string()])
}

/// A noun group with its possessor ("my good knife", "Tom's old axe", "the mayor's name"): the possessor, itself a group with one of
/// its own or not ("my brother's axe"), then the thing whose `of` points to it. `at` is the number the first node takes in the message.
pub(super) fn owned(words: &[Word], names: &mut Vec<String>, at: usize) -> Option<(Vec<Node>, Class)> {
    if let Some(all) = everyone_of(words, at) {
        return Some((all, Class::Person));
    }
    if let Some(two) = super::parts::parted(words, names, at) {
        return Some(two);
    }
    let split = words.iter().rposition(|w| w.text == "'s").or_else(|| words.iter().position(|w| has(w, "POSS")))? + 1;
    let (owner, rest) = words.split_at(split);
    if rest.first().is_some_and(|w| has(w, "DET")) {
        return None;
    }
    let mut nodes = match super::money::possessor(owner, names) {
        Some(ent) => vec![Node::En(ent)],
        None => match owner.split_last()? {
            (ending, group) if ending.text == "'s" => holder(group, names, at)?,
            // "her cart", "their house": an owner spoken of before, whom the message leaves unknown
            (det, []) if has(det, "POSS") => vec![Node::En(Ent::Unknown)],
            _ => return None,
        },
    };
    let (thing, class) = described(rest)?;
    // "our plan": an entry has no place for an owner, so only a reading that may leave something out keeps it alone
    if matches!(thing, Ent::Entry(_)) && super::loose::loose() {
        return Some((vec![Node::En(thing)], class));
    }
    let Ent::Desc { concept, count, mut qualities, .. } = thing else { return None };
    if class == Class::Event {
        return None;
    }
    // what one owns is known, one or many: the mark of a plural of its kind has no place on it
    let kind: Vec<Concept> = crate::english::adapt::plural_quality().into_iter().collect();
    qualities.retain(|q| !kind.contains(q));
    let of = NodeId(u8::try_from(at + nodes.len() - 1).ok()?);
    nodes.push(Node::En(Ent::Desc { concept, count, qualities, of: Some(of), given: true }));
    Some((nodes, class))
}

/// "all of you", "we all": every one of those the pronoun points to, as "everyone" is every person.
fn everyone_of(words: &[Word], at: usize) -> Option<Vec<Node>> {
    let only = match words {
        [all, of, only] if all.text == "all" && of.text == "of" => only,
        [only, all] if all.text == "all" => only,
        _ => return None,
    };
    let whom = pointed(only)?;
    let kind = crate::english::adapt::plural_quality().into_iter().collect();
    Some(vec![Node::En(whom), Node::En(Ent::Desc { concept: legend::concept("Person")?, count: None, qualities: kind, of: Some(NodeId(u8::try_from(at).ok()?)), given: true })])
}

/// The one a pronoun says a thing is of, where no noun follows ("mine").
pub(super) fn whose(words: &[Word]) -> Option<Ent> {
    match words {
        [only] if marked(only, "PRON", "own") => pointed(only),
        _ => None,
    }
}

/// The one a pronoun points to, by its person; one of the third person is whom the talk says.
fn pointed(word: &Word) -> Option<Ent> {
    if !word.cls.iter().any(|c| c.class == "PRON") {
        return None;
    }
    Some(if marked(word, "PRON", "speaker") {
        Ent::Speaker
    } else if marked(word, "PRON", "addressee") {
        Ent::Addressee
    } else {
        Ent::Unknown
    })
}

/// The nodes of a possessor that is no name and no one of the talk ("the mayor", "my brother"), the last the possessor.
pub(super) fn holder(words: &[Word], names: &mut Vec<String>, at: usize) -> Option<Vec<Node>> {
    match described(words) {
        Some((ent, _)) => Some(vec![Node::En(ent)]),
        None => owned(words, names, at).map(|(nodes, _)| nodes),
    }
}

/// A noun phrase a bind reaches: its concept and whether the hearer is held to know it.
pub(super) struct Phrase {
    pub ent: Ent,
}

/// The noun phrase at the end of a bind's path: a node of the phrase (its head `h` and determiner `d` are its kids,
/// and no other kid may stand) or the head leaf itself (its determiner is then a kid of its parent).
pub(super) fn phrase(b: &Bind, tree: &Tree, words: &[Word], at: usize) -> Option<Phrase> {
    let (head, owner) = if tree.nodes[at].leaf.is_some() {
        let owner = match b.path.len() {
            1 => 0,
            n => match tree.capture(0, &steps(&b.path[..n - 1])) {
                Capture::One(o) => o,
                _ => return None,
            },
        };
        (at, owner)
    } else {
        if tree.nodes[at].kids.iter().any(|&k| !matches!(tree.nodes[k].label.as_deref(), Some("h" | "d")) && literal_of(tree, k, words).is_none()) {
            return None;
        }
        (tree.kid(at, "h")?, at)
    };
    let word = &words[token_of(tree, head)?].text;
    let (concept, key) = match crate::english::lexicon::lookup(word).noun {
        Some((concept, _)) => (Some(concept.mcl()), None),
        // a noun of an entry: its legend concept, else the entry, which stands where a thing may
        None => match entry_ent(word)? {
            Ent::Desc { concept, .. } => (Some(concept), None),
            entry => (None, Some(entry)),
        },
    };
    let class = match concept {
        Some(c) => legend::get(c)?.class,
        None => Class::Thing,
    };
    if !b.classes.contains(&class) {
        return None;
    }
    let det = tree.kid(owner, "d").and_then(|d| token_of(tree, d)).map(|t| words[t].text.as_str()).or_else(|| tree.nodes[owner].kids.iter().find_map(|&k| literal_of(tree, k, words)));
    let given = det.is_some_and(ent::definite);
    let ent = match concept {
        Some(concept) => Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given },
        None => key?,
    };
    Some(Phrase { ent })
}

#[cfg(test)]
#[path = "bind_group_tests.rs"]
mod tests;
