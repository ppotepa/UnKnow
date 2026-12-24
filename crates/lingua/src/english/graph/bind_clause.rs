//! What follows the verb of a general clause (docs/lingua.md 22.25, decision 405). A row whose head has the word `clause`
//! gives the act, the tense, the modality and the negation; every phrase it does not name is bound here, by the language:
//! - a complement by one pattern of the valency of the verb, which gives the role ("think about it", "tell her the news"), or by
//!   what the family of the verb says of a preposition ("for three coins");
//! - an adjunct in the same way under any verb: a place ("here", "near the well"), a time ("yesterday", "at night"), a
//!   duration ("for two days");
//! - a question word in front by the role its gap leaves ("Who did you see?", "Where did you see it?").
//!
//! A phrase that is none of these refuses the reading: nothing is guessed. A verb the valency does not list takes what the
//! signature of its event has a place for.

use super::cover::{light_word, LIGHT};
use super::ent::{self, View};
use super::valency::{class_of, patterns, someone, ways};
use super::{degree, group, money, Found, Recipe};
use crate::english::frames;
use crate::english::graph::classes::Word;
use crate::english::morph::AForm;
use crate::english::{attach, entry, morph};
use crate::mcl::legend::{self, Class};
use crate::mcl::{Attrs, Concept, Ent, Modality, Node, NodeId, Role, Tense};
use grammar::Tree;

/// The question words that ask for a thing or a person, and stand where a noun group is missing.
const ASKING: [&str; 4] = ["who", "whom", "what", "which"];

/// The adverbs of degree before an adjective ("so expensive"): dropped, for the message has no place for them.
const DEGREE: [&str; 3] = ["so", "very", "quite"];

/// What a phrase after the verb is.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(super) enum Shape {
    /// A noun group, the thing the row itself binds, or the question word of a missing one.
    Group,
    /// A preposition and its noun group.
    Prep(String),
    Quality,
    /// An adverb: only a particle of the verb ("come back") has a place for it.
    Adverb(String),
    /// "here", "there".
    There,
    /// A word of time ("yesterday").
    When,
    /// "where", "when" and "why" in front.
    Asked(&'static [Role]),
}

/// A phrase of the clause, with the node it stands for in the message.
#[derive(Clone, Debug)]
pub(super) struct Item {
    pub shape: Shape,
    pub node: NodeId,
    pub held: Node,
    /// The question word, where the phrase is what is asked.
    pub asks: Option<String>,
    /// A lone "it", "this" or "that": no person.
    pub thing: bool,
    /// The table of families keeps it from the role the pattern of the verb would give (bind_valency.rs).
    pub barred: bool,
}

impl Item {
    fn new(shape: Shape, node: NodeId, held: Node) -> Item {
        Item { shape, node, held, asks: None, thing: false, barred: false }
    }
}

/// One way to bind the phrases: the event, its roles, and the nodes it adds after those of the phrases.
pub(super) struct Bound {
    pub concept: Concept,
    pub roles: Vec<(Role, NodeId)>,
    pub nodes: Vec<Node>,
    /// The verb is one of cognition: a person it takes is what that person told ([`told`]).
    pub minds: bool,
}

/// What the row has already bound, and what is read into.
pub(super) struct Clause<'a> {
    pub tree: &'a Tree,
    pub words: &'a [Word],
    /// The kids of the root the row does not name.
    pub phrases: Vec<usize>,
    pub roles: Vec<(Role, NodeId)>,
    /// Whether the theme of the row is the object of the verb, whose role the valency gives.
    pub object: bool,
    /// Whether the clause asks: what is told and by whom may then be left to the talk.
    pub asks: bool,
}

impl Clause<'_> {
    /// The ways to bind the clause, the likeliest first, over the nodes `ents` (numbered from 1), to which the nodes of the phrases
    /// are added; and whether a question word was bound. None when a phrase is not one the clause can hold.
    pub(super) fn bind(&self, event: Option<Concept>, view: Option<&View>, ents: &mut Vec<Node>, names: &mut Vec<String>) -> Option<(Vec<Bound>, bool)> {
        let (mut items, mut held) = (Vec::new(), self.roles.clone());
        if self.object {
            if let Some(at) = held.iter().position(|(r, _)| *r == Role::Theme) {
                let (_, node) = held.remove(at);
                items.push(Item::new(Shape::Group, node, ents.get(usize::from(node.0).checked_sub(1)?)?.clone()));
            }
        }
        let passive = !items.is_empty();
        let front = self.read(&mut items, ents, names)?;
        if passive {
            done_by(&mut items, &mut held, ents);
        }
        let mut out = Vec::new();
        match (event, view) {
            (Some(concept), _) => ways(&[], &items, None, concept, &mut out),
            (None, Some(view)) => {
                for lemma in view.verbs(self.tree, self.words) {
                    let known = frames::valency(lemma);
                    if let Some(noun) = relation(lemma) {
                        let have = legend::concept("Have")?;
                        let from = out.len();
                        ways(&patterns(known, have), &items, None, have, &mut out);
                        let kept = relate(&mut out[from..], noun, ents.len());
                        out.truncate(from + kept);
                        continue;
                    }
                    let table = attach::table();
                    let Some(concept) = ent::event_of(lemma, table.view_of(lemma)) else { continue };
                    let family = table.view_of(lemma).or_else(|| table.view_of_concept(concept));
                    let from = out.len();
                    if legend::name_of(concept) == "Be" {
                        be(&mut items, &mut held, &mut out);
                        continue;
                    }
                    ways(&patterns(known, concept), &items, family, concept, &mut out);
                    let minds = known.is_some_and(|v| v.class == frames::VerbClass::Cognition);
                    out[from..].iter_mut().for_each(|way| way.minds = minds);
                }
            }
            (None, None) => return None,
        }
        let mut bound = Vec::new();
        for mut way in out {
            way.roles.extend(held.iter().copied());
            let voice = told(&way, &items, ents);
            bound.push(way);
            bound.extend(voice);
        }
        for way in &mut bound {
            self.complete(way, ents.len());
            way.roles.sort_by_key(|(r, _)| *r);
        }
        Some((bound, front))
    }

    /// Reads the phrases into items and their nodes into the message; whether a question word stands in front.
    fn read(&self, items: &mut Vec<Item>, ents: &mut Vec<Node>, names: &mut Vec<String>) -> Option<bool> {
        // "This is very good.": a degree word where the predicate stands is not the predicate
        let grading = |k: usize| self.words.get(self.tree.nodes[k].from).is_some_and(|w| DEGREE.contains(&w.text.as_str()));
        let predicate = self.phrases.iter().any(|&k| self.tree.nodes[k].sym == "Pred" && !grading(k));
        let (mut front, mut strand): (Option<&str>, Option<&str>) = (None, None);
        // the quality read last, which a phrase after it may measure
        let mut compared: Option<(usize, AForm)> = None;
        let push = |shape: Shape, mut nodes: Vec<Node>, items: &mut Vec<Item>, ents: &mut Vec<Node>| -> Option<()> {
            let held = nodes.pop()?;
            ents.extend(nodes);
            ents.push(held.clone());
            items.push(Item::new(shape, NodeId(u8::try_from(ents.len()).ok()?), held));
            Some(())
        };
        for &at in &self.phrases {
            let k = match (self.tree.nodes[at].sym.as_str(), self.tree.nodes[at].kids.as_slice()) {
                // "right there", "over there"
                ("Rest" | "Pred", [only]) | ("Rest", [_, only]) => *only,
                _ => at,
            };
            let node = &self.tree.nodes[k];
            let said = self.words.get(node.from..node.to)?;
            let first = said.first()?.text.as_str();
            match node.sym.as_str() {
                "Np" => {
                    let nodes = thing(said, names, ents.len() + 1)?;
                    push(Shape::Group, nodes, items, ents)?;
                    items.last_mut()?.thing = matches!(said, [w] if matches!(w.text.as_str(), "it" | "this" | "that" | "these" | "those"));
                }
                "Pp" if first == "of" && matches!(compared, Some((_, AForm::Superlative))) => {
                    let nodes = thing(said.get(1..)?, names, ents.len() + 1)?;
                    measured(compared.take(), AForm::Superlative, nodes, ents)?;
                }
                "Pp" => {
                    let nodes = thing(said.get(1..)?, names, ents.len() + 1)?;
                    push(Shape::Prep(first.to_string()), nodes, items, ents)?;
                }
                "ADV" | "ADJ" if light_word(first) || LIGHT.contains(&first) => {}
                // "Did you see anything strange?": the quality of a thing nobody names stands behind it
                "ADJ" if node.from > 0 && matches!(self.words[node.from - 1].text.as_str(), "something" | "anything" | "someone" | "somebody" | "anyone" | "anybody") => {
                    let quality = ent::quality_of(first, Class::Quality)?.0;
                    let Some(Node::En(Ent::Desc { qualities, .. })) = ents.last_mut() else { return None };
                    qualities.push(quality);
                }
                // after the predicate "later" is no quality ("You are at the inn later.")
                "ADJ" if predicate && self.tree.nodes[at].sym != "Pred" => return None,
                "ADJ" | "Pred" | "Topmost" => {
                    let (quality, form) = degree::predicate(said)?;
                    push(Shape::Quality, vec![Node::En(quality)], items, ents)?;
                    compared = Some((ents.len(), form));
                }
                // what a quality in a degree is measured by: "older than the inn", "the oldest of them"
                "Than" => {
                    let nodes = thing(said.get(1..)?, names, ents.len() + 1)?;
                    measured(compared.take(), AForm::Comparative, nodes, ents)?;
                }
                "ADV" if DEGREE.contains(&first) && self.words.get(node.to).is_some_and(|w| w.cls.iter().any(|c| c.class == "ADJ")) => {}
                // it stands for no node: a particle is a part of its verb
                "ADV" => items.push(Item::new(Shape::Adverb(first.to_string()), NodeId(0), Node::En(Ent::Unknown))),
                "THERE" => push(Shape::There, vec![Node::En(Ent::Unknown)], items, ents)?,
                // the tense says "now" already
                "TIME" if first == "now" => {}
                "TIME" => push(Shape::When, vec![plain(ent::quality_of(first, Class::Time)?.0)], items, ents)?,
                "WH" if node.label.as_deref() == Some("w") => front = Some(first),
                "PREP" if node.label.as_deref() == Some("strand") => strand = Some(first),
                _ => return None,
            }
        }
        let shape = match (front, strand) {
            (None, None) => return Some(false),
            (Some(w), None) if ASKING.contains(&w) => Shape::Group,
            (Some(w), Some(p)) if ASKING.contains(&w) => Shape::Prep(p.to_string()),
            (Some("where"), None) => Shape::Asked(&[Role::Goal, Role::Place, Role::Source]),
            (Some("where"), Some("to")) => Shape::Asked(&[Role::Goal]),
            (Some("where"), Some("from")) => Shape::Asked(&[Role::Source]),
            (Some("where"), Some("at" | "in")) => Shape::Asked(&[Role::Place]),
            (Some("when"), None) => Shape::Asked(&[Role::Time]),
            (Some("why"), None) => Shape::Asked(&[Role::Cause]),
            _ => return None,
        };
        push(shape, vec![Node::En(Ent::Asked)], items, ents)?;
        items.last_mut()?.asks = front.map(str::to_string);
        Some(true)
    }

    /// What the event needs and the line leaves to the hearer is unknown: from whom, to whom, where; in a question also what was
    /// told. What is done, given or said is no such role: without it the clause is cut short, and stays without its message.
    fn complete(&self, way: &mut Bound, from: usize) {
        for need in legend::signature(way.concept).needs {
            let open = |r: &Role| matches!(r, Role::Recipient | Role::Source | Role::Goal | Role::Place) || (self.asks && need == [Role::Topic]);
            if need.iter().any(|r| way.roles.iter().any(|(k, _)| k == r)) || !need.iter().all(open) {
                continue;
            }
            let Ok(id) = u8::try_from(from + way.nodes.len() + 1) else { return };
            way.nodes.push(Node::En(Ent::Unknown));
            way.roles.push((need[0], NodeId(id)));
        }
    }
}

impl Recipe {
    pub(in crate::english::graph) fn binds_clause(&self) -> bool {
        self.clause
    }

    /// The modal of the clause, when the head takes the modality from it (`m=@PATH`).
    pub(in crate::english::graph) fn modal<'a>(&self, tree: &Tree, words: &'a [Word]) -> Option<&'a str> {
        match ent::words_at(self.attrs.modal.as_ref()?, tree, words) {
            Found::Words([modal]) => Some(&modal.text),
            _ => None,
        }
    }
}

/// The tense and the modality the modal of a clause says; none for one that says neither ("would").
fn modal(word: &str) -> Option<(Tense, Modality)> {
    Some(match word {
        "can" | "could" => (Tense::Now, Modality::Can),
        "may" | "might" => (Tense::Now, Modality::May),
        "must" => (Tense::Now, Modality::Must),
        "should" => (Tense::Now, Modality::Should),
        "will" => (Tense::Future, Modality::None),
        _ => return None,
    })
}

/// The attributes with what the modal of the clause says.
pub(super) fn under(modal_word: &str, attrs: Attrs) -> Option<Attrs> {
    let (tense, modality) = modal(modal_word)?;
    Some(Attrs { tense: Some((tense, None)), modality, ..attrs })
}

fn plain(concept: Concept) -> Node {
    Node::En(Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given: false })
}

/// Puts what a quality is measured by on the quality of that degree at the node `of`.
fn measured(quality: Option<(usize, AForm)>, degree: AForm, nodes: Vec<Node>, ents: &mut Vec<Node>) -> Option<()> {
    let (at, _) = quality.filter(|(_, d)| *d == degree)?;
    ents.extend(nodes);
    let by = NodeId(u8::try_from(ents.len()).ok()?);
    let Some(Node::En(Ent::Desc { of, .. })) = ents.get_mut(at.checked_sub(1)?) else { return None };
    *of = Some(by);
    Some(())
}

/// The nodes a noun group stands for, the last the thing itself. A sum of coins is an amount. A group with "no"
/// denies the clause, which its row must say.
fn thing(said: &[Word], names: &mut Vec<String>, at: usize) -> Option<Vec<Node>> {
    // "every day" is a habit, no day
    if said.first().is_some_and(|w| matches!(w.text.as_str(), "no" | "every" | "each")) {
        return None;
    }
    if let Some(sum) = money::coins(said) {
        return Some(vec![sum]);
    }
    // "Do you have one?", "Will you take five?": so many of what was spoken of, or so many coins, which the talk so far says
    if money::count(said).is_some() {
        return None;
    }
    // "we" are the speaker and those with them, as the older clause reader has it
    if matches!(said, [w] if w.text == "us") {
        return Some(vec![Node::En(Ent::Speaker)]);
    }
    if let Some((mut held, _)) = ent::entity(said, names) {
        // "this morning" is the one of today
        if let (Ent::Desc { concept, count, .. }, Some("this")) = (&mut held, said.first().map(|w| w.text.as_str())) {
            if legend::get(*concept).is_some_and(|e| e.class == Class::Time) {
                *count = Some(1);
            }
        }
        return Some(vec![Node::En(held)]);
    }
    match said {
        [only] if ent::points_back(only) => Some(vec![Node::En(Ent::Unknown)]),
        _ => group::owned(said, names, at).map(|(nodes, _)| nodes),
    }
}

/// "He will be cold.": the subject of "be" is what is so, not one who does a thing; to be back is to have come back ("I will be back
/// tomorrow.").
fn be(items: &mut Vec<Item>, held: &mut [(Role, NodeId)], out: &mut Vec<Bound>) {
    let back = items.iter().position(|i| i.shape == Shape::Adverb("back".to_string()));
    if let Some(at) = back {
        items.remove(at);
    } else if let Some(subject) = held.iter_mut().find(|(r, _)| *r == Role::Agent) {
        subject.0 = Role::Theme;
    }
    if let Some(concept) = legend::concept(if back.is_some() { "Come" } else { "Be" }) {
        ways(&[], items, None, concept, out);
    }
}

/// "The bread was stolen by a boy.": in a passive, a phrase with "by" that names someone is the doer the row leaves unknown.
fn done_by(items: &mut Vec<Item>, held: &mut [(Role, NodeId)], ents: &[Node]) {
    let Some(agent) = held.iter_mut().find(|(r, id)| *r == Role::Agent && matches!(ents.get(usize::from(id.0).wrapping_sub(1)), Some(Node::En(Ent::Unknown)))) else { return };
    let doer = |i: &Item| i.shape == Shape::Prep("by".to_string()) && (someone(&i.held) || class_of(&i.held) == Some(Class::Animal));
    if let Some(at) = items.iter().position(doer) {
        agent.1 = items.remove(at).node;
    }
}

/// The noun of the lexicon that a verb with no event of its own is the having of, when it names how one stands to another: "I
/// trust him." is the trust one has of him.
fn relation(lemma: &str) -> Option<Concept> {
    let of = |cat: morph::Cat| entry::entries_for(lemma).filter(move |e| e.cat == cat).find_map(|e| e.concept);
    of(morph::Cat::Noun).filter(|c| of(morph::Cat::Verb).is_none() && legend::get(*c).is_some_and(|e| e.class == Class::Relation))
}

/// Makes the one a relation is to the holder of its noun, in every way that has one; how many ways are left.
fn relate(ways: &mut [Bound], noun: Concept, next: usize) -> usize {
    let mut kept = 0;
    for at in 0..ways.len() {
        let Some(role) = ways[at].roles.iter_mut().find(|(r, _)| !matches!(r, Role::Time | Role::Place | Role::Until)) else { continue };
        let of = std::mem::replace(role, (Role::Theme, NodeId(u8::try_from(next + 1).unwrap_or(u8::MAX)))).1;
        ways[at].nodes = vec![Node::En(Ent::Desc { concept: noun, count: None, qualities: Vec::new(), of: Some(of), given: false })];
        ways.swap(kept, at);
        kept += 1;
    }
    kept
}

/// A person believed is what they told: where the event needs a proposition as its topic and the line names an entity, the topic is
/// what that one told the agent.
fn told(way: &Bound, items: &[Item], ents: &[Node]) -> Option<Bound> {
    let topic = way.roles.iter().position(|(r, _)| *r == Role::Topic)?;
    let agent = way.roles.iter().find(|(r, _)| *r == Role::Agent)?.1;
    let item = items.iter().find(|i| i.node == way.roles[topic].1 && i.shape == Shape::Group)?;
    let voice = someone(&item.held) && !matches!(item.asks.as_deref(), Some("what" | "which"));
    if !way.minds || !voice || !legend::signature(way.concept).proposition.contains(&Role::Topic) {
        return None;
    }
    let next = u8::try_from(ents.len() + way.nodes.len()).ok()?;
    let (tell, matter) = (NodeId(next.checked_add(1)?), NodeId(next.checked_add(2)?));
    let attrs = Attrs { tense: Some((Tense::Past, None)), aspect: None, negative: false, modality: Modality::None };
    let mut nodes = way.nodes.clone();
    nodes.push(Node::Ev { concept: legend::concept("Tell")?, roles: vec![(Role::Agent, item.node), (Role::Recipient, agent), (Role::Topic, matter)], attrs });
    nodes.push(Node::En(Ent::Unknown));
    let mut roles = way.roles.clone();
    roles[topic].1 = tell;
    Some(Bound { concept: way.concept, roles, nodes, minds: true })
}

#[cfg(test)]
#[path = "bind_clause_tests.rs"]
mod clause_tests;
