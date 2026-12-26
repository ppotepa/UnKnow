//! A relation noun of a copula clause ("Who is the owner of the mill?"): the event it names, with its complement.

use super::classes::{self, RelationNoun, Word};
use super::meaning::{leaf_cls, leaves_of, stands, token_of, word_text};
use crate::english::frame::{self, Clause};
use crate::english::plan::VerbGroup;
use crate::english::{Frame, LanguageContext};
use crate::mcl::{self, Message, Node};
use grammar::Tree;

/// A relational noun in a parsed noun phrase, taken from the lexical metadata of its head.
fn relation_in_np(tree: &Tree, words: &[Word], np: usize) -> Option<RelationNoun> {
    if tree.nodes.get(np)?.sym != "Np" {
        return None;
    }
    let head = tree.kid(np, "h")?;
    // A qualified relation ("previous owner") needs its qualifier.
    // Do not discard it and assert current ownership.
    if ["m", "n", "q"].iter().any(|label| tree.kid(np, label).is_some()) { return None; }
    let cls = leaf_cls(words, tree, head)?;
    if cls.class != "N" {
        return None;
    }
    classes::relation_noun(cls.lemma?)
}

/// The noun phrase selected by a copular predicate, if it is itself a relation noun.
fn relation_in_pred(tree: &Tree, words: &[Word], pred: usize) -> Option<RelationNoun> {
    if tree.nodes.get(pred)?.sym != "Pred" {
        return None;
    }
    let np = tree.nodes[pred].kids.iter().copied().find(|&k| tree.nodes[k].sym == "Np")?;
    relation_in_np(tree, words, np)
}

/// The parts of a copula clause that may name a relation.
pub(super) struct CopulaShape<'a> {
    pub(super) subject: Option<usize>,
    pub(super) pred: Option<usize>,
    pub(super) question_word: Option<&'a str>,
    pub(super) subject_is_wh: bool,
    pub(super) kind: &'a str,
    pub(super) line_asks: bool,
}

/// The sole `of` complement in a relation clause. Requiring one parsed PP and no other root-level tail keeps
/// this relation from swallowing a second complement or an unrelated continuation.
fn relation_complement(tree: &Tree, words: &[Word], np: usize, prep: &str) -> Option<Vec<String>> {
    if tree.kid(0, "strand").is_some() { return None; }
    // "the owner of Jorl Forge": the group itself holds whose or what it is
    let within = tree.kid(np, "o").map(|o| (tree.nodes[o].from, tree.nodes[np].to)).filter(|(from, _)| from.checked_sub(1).and_then(|k| words.get(k)).is_some_and(|w| w.text == prep));
    let tails: Vec<usize> = tree.nodes[0]
        .kids
        .iter()
        .copied()
        .filter(|&k| tree.nodes[k].label.is_none() && tree.nodes[k].sym != "END" && tree.nodes[k].sym != "PLEASE")
        .collect();
    if let (Some((from, to)), []) = (within, tails.as_slice()) {
        return Some((from..to).map(|t| word_text(words, t)).collect());
    }
    let [tail] = tails.as_slice() else { return None };
    if tree.nodes[*tail].sym != "Rest" {
        return None;
    }
    let [pp] = tree.nodes[*tail].kids.as_slice() else { return None };
    if tree.nodes[*pp].sym != "Pp" {
        return None;
    }
    let [prep_node, np] = tree.nodes[*pp].kids.as_slice() else { return None };
    if tree.nodes[*prep_node].sym != "PREP"
        || token_of(tree, *prep_node).is_none_or(|t| words[t].text != prep)
        || tree.nodes[*np].sym != "Np"
    {
        return None;
    }
    let words: Vec<String> = leaves_of(tree, *np).into_iter().map(|(t, _)| word_text(words, t)).collect();
    (!words.is_empty()).then_some(words)
}

/// A copular relation noun gives an event only when its noun head and prepositional role are both present in the
/// parse. `Err` means a relation noun was found but this shape is incomplete or unsupported, so the ordinary
/// copular reading must not collapse it to an unrelated occupation.
pub(super) fn relational_copula(
    tree: &Tree,
    words: &[Word],
    group: &VerbGroup,
    cx: &LanguageContext,
    shape: CopulaShape<'_>,
) -> Result<Option<(Message, Frame)>, ()> {
    let subject_relation = shape.subject.and_then(|n| relation_in_np(tree, words, n));
    let predicate_relation = shape.pred.and_then(|n| relation_in_pred(tree, words, n));
    let (relation, before) = match (subject_relation, predicate_relation) {
        (None, None) => return Ok(None),
        (Some(_), Some(_)) => return Err(()),
        (Some(relation), None) => {
            let Some(wh @ ("who" | "whom")) = shape.question_word else { return Err(()) };
            if shape.kind != "ask" {
                return Err(());
            }
            (relation, vec![wh.to_string()])
        }
        (None, Some(relation)) => {
            if shape.question_word.is_some() && !shape.subject_is_wh {
                return Err(());
            }
            let before = shape.subject.map(|n| leaves_of(tree, n).into_iter().map(|(t, _)| word_text(words, t)).collect()).unwrap_or_default();
            (relation, before)
        }
    };
    let group_of = |n: usize| if tree.nodes[n].sym == "Pred" { tree.nodes[n].kids.iter().copied().find(|&k| tree.nodes[k].sym == "Np") } else { Some(n) };
    let holder = if subject_relation.is_some() { shape.subject } else { shape.pred }.and_then(group_of).ok_or(())?;
    let after = relation_complement(tree, words, holder, relation.preposition).ok_or(())?;
    let mut event = group.clone();
    event.lemma = relation.event;
    event.perfect = false;
    event.progressive = false;
    event.passive = false;
    let clause = Clause {
        line: String::new(),
        group: event.clone(),
        question: shape.kind == "ask" || shape.line_asks,
        command: false,
        before,
        after,
    };
    for frame in frame::frames_of(&event) {
        let Some(open) = frame::clause_message_open(&clause, &frame, cx) else { continue };
        let message = if open.act == mcl::Act::AskWh {
            open
        } else if clause.question {
            Message { act: mcl::Act::AskIf, ..open }
        } else {
            open
        };
        if stands(&message, cx) && matches!(message.nodes.first(), Some(Node::Ev { roles, .. })
            if roles.iter().any(|(role, _)| *role == relation.head_role)
                && roles.iter().any(|(role, _)| *role == relation.complement_role)) {
            return Ok(Some((message, frame)));
        }
    }
    Err(())
}
