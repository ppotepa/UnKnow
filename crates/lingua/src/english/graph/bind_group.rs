//! Noun groups and parts as a `bind` reads them (docs/lingua.md 22.24): a noun with its determiner, number, adjectives and
//! possessor; the noun phrase of a bind that names legend classes; and the phrases of a part, each standing for a concept.

use super::ent;
use super::{literal_of, steps, token_of, Bind};
use crate::english::graph::classes::{has, Word};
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
pub(super) fn noun(word: &str) -> Option<(Concept, bool)> {
    if let Some((concept, plural)) = lexicon::lookup(word).noun {
        return Some((concept.mcl(), plural));
    }
    morph::analyse(word).into_iter().filter(|a| a.cat == morph::Cat::Noun).find_map(|a| {
        let concept = entry::entries_for(a.lemma).filter(|e| e.cat == morph::Cat::Noun).find_map(|e| e.concept)?;
        Some((concept, matches!(a.features, morph::Features::Noun(morph::NForm::Plural))))
    })
}

/// The number and the qualities that stand between a determiner and its noun ("two old" of "the two old loaves"): at most one
/// number, first, then adjectives that name a quality in their plain form. None when a word is anything else.
fn between(words: &[Word]) -> Option<(Option<u16>, Vec<Concept>)> {
    let number = |w: &Word| lexicon::number_word(&w.text).or_else(|| w.text.parse::<u32>().ok()).and_then(|n| u16::try_from(n).ok()).filter(|n| *n > 0);
    let (count, rest) = match words.split_first() {
        Some((first, rest)) if number(first).is_some() => (number(first), rest),
        _ => (None, words),
    };
    let qualities = rest
        .iter()
        .map(|w| ent::quality_of(&w.text, Class::Quality).filter(|(_, degree)| degree.is_none()).map(|(c, _)| c))
        .collect::<Option<Vec<Concept>>>()?;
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
        _ if count.is_none() && qualities.is_empty() => Some((ent, Class::Thing)),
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

/// A noun group with its possessor ("my good knife", "Tom's old axe"): the possessor, then the thing whose `of` points to it.
/// `at` is the number the first node takes in the message.
pub(super) fn owned(words: &[Word], names: &mut Vec<String>, at: usize) -> Option<(Vec<Node>, Class)> {
    let split = words.iter().position(|w| has(w, "POSS") || w.orig == "'s")? + 1;
    let (owner, rest) = words.split_at(split);
    if rest.first().is_some_and(|w| has(w, "DET")) {
        return None;
    }
    let owner = super::money::possessor(owner, names)?;
    let (thing, class) = described(rest)?;
    let Ent::Desc { concept, count, mut qualities, .. } = thing else { return None };
    if class == Class::Event {
        return None;
    }
    // what one owns is known, one or many: the mark of a plural of its kind has no place on it
    let kind: Vec<Concept> = crate::english::adapt::plural_quality().into_iter().collect();
    qualities.retain(|q| !kind.contains(q));
    let of = NodeId(u8::try_from(at).ok()?);
    Some((vec![Node::En(owner), Node::En(Ent::Desc { concept, count, qualities, of: Some(of), given: true })], class))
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
