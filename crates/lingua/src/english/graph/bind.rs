//! The meaning of a construction as data (docs/lingua.md 22.22): the recipe lines under a construction of the grammar
//! (`meaning`, `bind`, `fixed`, `require`, `ignore`, `direction`) compiled once into a [`Recipe`], and [`lower`], which
//! builds the message of a parse from its tree by captures (`Tree::capture`). The grammar crate keeps the lines as text;
//! nothing here names a construction, a word list or an English phrase: a second construction with the same lines
//! reads the same.
//!
//! Compiled recipes are not cached: a recipe is a handful of short lines and only a construction that has some is
//! compiled, once per parse that reaches `meaning.rs`, so there is no cache to go stale when [`super::load`] swaps the
//! grammar. [`check`] compiles every recipe of a grammar and is what `load` calls before it takes one.
//!
//! Extensions to contract C1, named in the report: `ignore LABEL...` (labels of the construction's own items that the
//! meaning does not keep, such as the copula `x`), `require PATH = "a"|"b" [opt]` (alternatives; `opt` lets a missing
//! path pass). Everything under a path the recipe walks must be covered by a `bind`, a `require` or an `ignore`; what
//! is not covered makes the line no match, so a recipe reads exactly the shape it names.
//!
//! Round R2 added, still on the five keys the grammar crate keeps (`meaning bind fixed require ignore`):
//! - `meaning ACT EVENT [neg] [t=past|now|fut|@PATH] [a=state|ong|done|hab|doneong] [m=may|can|must|should|intend]`:
//!   the tense, aspect and modality of the event; `t=@x` takes the tense from the auxiliary under `x` (a form with the
//!   feature `past` gives the past, any other the present).
//! - `bind ROLE <- PATH : Ref` or `Ref(CLASS)`: the entity the words under the path say (a pronoun of the talk, a name, a
//!   noun with its article), of the class when one is given; `: Word(CLASS)`: the word names a concept of that class.
//! - `fixed ROLE = desc CONCEPT [given]`: a description for a filler ("somewhere known", "a thing", "the shut state").
//! - `meaning ACT @PATH:FAMILY:past|base`: the event is that of the verb under the path, in that form, when its view is of
//!   the family and carries every role of the recipe (the families table, `families.ron`).
//! - `meaning ACT graph TEXT`: the MCL text of the nodes (`n0 Op Not n1 | n1 Ev ...`) with holes `n3 ?a`, `n3 ?g:Place`,
//!   `n3 ?q:Quality`, `t:@x` and an event `Ev @L:verb:base` of the verb under `L`, compiled once with the text parser of MCL and filled from captures (see bind_graph.rs).
//! - `ignore` names a label, or the symbol of an item with no label (`Can`, `Do`); a literal word of a rule that no path
//!   reads is a word of the pattern and is covered.
//! A construction may keep its `means` beside the recipe: the older reader serves it when the native switch is off or the
//! recipe does not match. This loosens contract C1 of the lingua-graph batch, which said a construction has `means` OR
//! `meaning`: the two sit together, and the `means` is the fallback (R2).
//!
//! Round R3 added two readers of entities for the dialogue recipes (the recipes of `constructions/turns-*.ron`, which give
//! the lines of the turns by construction name and are compiled by `check_construction`):
//! `: Lot` (a number and a noun: "three loaves") and `: Anaphor` or `Anaphor(CLASS)` (as `Ref`, and a lone "it", "that",
//! "this" or "there" is the entity the talk gives, an unknown). Round W8 added `: Back(CLASS)` (a lone "it", "that" or "he"
//! read as the thing, person or place already given: the port names the entity, `port/back.rs`).
//!
//! Parts (22.24): `: Part(CLASS)` is the concept the phrase of a part stands for (`gives` lines of the grammar), and `Ref`,
//! `Given`, `Held`, `Anaphor` read a whole noun group, its number, qualities and possessor with it (bind_group.rs).
//!
//! `: Count` (bind_money.rs) is a number alone ("two"). Round W6 added three readers of a phrase, in bind_money.rs: `: Coins` (a sum of coins), `: Name` (a name of up to three
//! capitalised words) and `: Poss` (a possessor and its noun: the thing, and the owner it points to).

use std::cell::Cell;

use super::classes::Word;
use crate::mcl::legend::{self, Class};
use crate::mcl::{Act, Attrs, Certainty, Concept, Ent, Message, Node, NodeId, Op, Role, Source};
pub(super) use cover::light_word;
use cover::{literal_of, unnamed};
use ent::{AttrSpec, Reader, View};
use graphs::GraphSpec;
use grammar::{Capture, Construction, Grammar, Tree};

#[path = "bind_ent.rs"]
mod ent;
#[path = "bind_graph.rs"]
mod graphs;
#[path = "bind_cover.rs"]
mod cover;
#[path = "bind_clause.rs"]
mod clause;
#[path = "bind_thing.rs"]
mod things;
#[path = "bind_loose.rs"]
pub(in crate::english) mod loose;
#[path = "bind_source.rs"]
mod source;
#[path = "bind_valency.rs"]
mod valency;
#[path = "bind_group.rs"]
pub(in crate::english::graph) mod group;
#[path = "bind_parts.rs"]
mod parts;
#[path = "bind_lemma.rs"]
mod lemma;
pub(in crate::english) use lemma::SKY;
#[path = "bind_degree.rs"]
mod degree;
#[path = "bind_told.rs"]
mod told;
#[path = "bind_edge.rs"]
mod edge;
pub(super) use self::edge::{left_out, named_first};
#[path = "bind_inner.rs"]
mod inner;
#[path = "bind_open.rs"]
mod open;
#[path = "bind_money.rs"]
mod money;
#[cfg(test)]
#[path = "bind_money_tests.rs"]
mod money_tests;
#[path = "bind_legacy.rs"]
mod legacy;
#[path = "bind_cache.rs"]
mod cache;
#[allow(unused_imports)]
pub(crate) use cache::{faults, recipe};
pub(crate) use source::{check, check_construction, compile};
use source::class_of;
pub(super) use source::path_of;
pub(crate) use ent::generic;
pub(in crate::english) use ent::{degree_marks, noun_group};
#[cfg(test)]
pub(in crate::english) use ent::graded;
#[path = "bind_dialogue.rs"]
pub(in crate::english) mod dialogue_read;
#[path = "bind_speak.rs"]
mod speak;
pub(in crate::english) use speak::{spoken, Fix, Happening, Slot, Spoken, TenseSpec};
#[cfg(test)]
#[path = "bind_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "bind_questions_tests.rs"]
mod questions_tests;
#[cfg(test)]
#[path = "bind_none_tests.rs"]
mod none_tests;
#[cfg(test)]
#[path = "bind_dialogue_tests.rs"]
mod dialogue_tests;

thread_local! {
    /// Whether this thread reads constructions by their recipes: on by default since the shadow report of wave 6 (3 of 1849
    /// lines differ, all the same meaning); off only where a test or the lab compares with the older readers.
    static NATIVE: Cell<bool> = const { Cell::new(true) };
}

/// The switch of this thread: with it off a construction that has a recipe is read by the older readers (`means`, and for
/// the told lack `told_lack`).
#[allow(dead_code)] // switched by the lab and the tests
pub fn set_native(on: bool) {
    NATIVE.with(|n| n.set(on));
}

/// Whether recipes read constructions (the default).
pub fn native() -> bool {
    NATIVE.with(|n| n.get())
}

/// What lowering a parse gave.
#[allow(dead_code)]
#[derive(Debug)]
pub(crate) enum Lowered {
    /// The message of the parse.
    Meaning(Message),
    /// The tree is not the shape the recipe names.
    NoMatch,
    /// Materially different messages from one tree (not given by a single recipe today).
    Conflict(Vec<Message>),
    /// A message that lacks these roles.
    Incomplete(Vec<Role>),
    /// A recipe that is not for reading (`direction output`).
    Refused,
}

/// Which way a recipe works.
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Direction {
    Input,
    Output,
    Both,
    Lossy,
}

/// What a path found in the words of a line.
enum Found<'a> {
    Missing,
    No,
    Words(&'a [Word]),
}

/// A role no capture fills.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fixed {
    Unknown,
    Speaker,
    Addressee,
    Asked,
    /// A description of a concept, known to the hearer or not.
    Desc(Concept, bool),
}

#[derive(Clone, Debug)]
struct Bind {
    role: Role,
    path: Vec<String>,
    classes: Vec<Class>,
    /// A reader of words instead of a legend class: the bind says `Ref`, `Ref(CLASS)` or `Word(CLASS)`.
    reader: Option<Reader>,
    opt: bool,
}

#[derive(Clone, Debug)]
struct Require {
    path: Vec<String>,
    words: Vec<String>,
    opt: bool,
}

/// A compiled `meaning` block: immutable.
#[derive(Clone, Debug)]
pub(crate) struct Recipe {
    act: Act,
    /// The event of the message; none when a view or a graph gives it.
    event: Option<Concept>,
    attrs: AttrSpec,
    view: Option<View>,
    graph: Option<GraphSpec>,
    negative: bool,
    wants: bool, // `wants` on the meaning line: the event is what its agent wants
    heard: bool, // `heard`: the speaker has it by hearsay
    saw: bool,   // `saw`: the speaker saw it
    /// `clause`: what the row does not name after the verb is bound by the valency of the verb and as adjuncts (bind_clause.rs).
    clause: bool,
    /// `halves op=OP` or `part` in place of the event: clauses read each alone and joined (bind_told.rs, bind_edge.rs).
    halves: Option<edge::Joint>,
    beneficiary: bool, // `beneficiary`: done for the one addressed, where the event takes one
    fixed: Vec<(Role, Fixed)>,
    binds: Vec<Bind>,
    requires: Vec<Require>,
    ignore: Vec<String>,
    direction: Direction,
    /// What the phrases of the parts the construction reaches stand for (`: Part(CLASS)`).
    parts: Vec<group::PartValue>,
}

impl Recipe {
    /// Every path the recipe reads: binds, requires, the auxiliary of a tense, a view and the holes of a graph.
    fn paths(&self) -> Vec<&[String]> {
        let mut out: Vec<&[String]> = self.binds.iter().map(|b| b.path.as_slice()).chain(self.requires.iter().map(|q| q.path.as_slice())).collect();
        out.extend(self.attrs.aux());
        out.extend(self.view.iter().map(|v| v.path.as_slice()));
        out.extend(self.graph.iter().flat_map(|g| g.paths()));
        out
    }
}

/// The nodes a capture found.
fn found(c: Capture) -> Vec<usize> {
    match c {
        Capture::Missing => Vec::new(),
        Capture::One(n) => vec![n],
        Capture::Many(v) => v,
    }
}

fn token_of(tree: &Tree, n: usize) -> Option<usize> {
    tree.nodes.get(n)?.leaf.as_ref().map(|l| l.token)
}

/// The token of a leaf, or of the one leaf under a rule node (`Aux:x`); none for a node of several words.
fn sole_token(tree: &Tree, n: usize) -> Option<usize> {
    match tree.leaves(n).as_slice() {
        [leaf] => token_of(tree, *leaf),
        _ => None,
    }
}

pub(super) fn steps(path: &[String]) -> Vec<&str> {
    path.iter().map(String::as_str).collect()
}

/// The message of a parse by the recipe: the roles filled by captures of the tree and the fixed ones, checked and
/// canonical; or why there is none.
/// The line that stands for the parse where its construction says no more than that the pieces beside the one clause add nothing to it
/// ("And where is the mill?"): it is read as any line, by the talk so far.
pub(in crate::english::graph) fn one_clause(c: &Construction, tree: &Tree, words: &[Word]) -> Option<String> {
    match &*recipe(c) {
        Ok(Some(r)) if matches!(r.halves, Some(edge::Joint::Part)) && r.act != Act::AskIf => edge::part_line(tree, words),
        _ => None,
    }
}

pub(crate) fn lower(r: &Recipe, tree: &Tree, words: &[Word]) -> Lowered {
    if r.direction == Direction::Output {
        return Lowered::Refused;
    }
    if let Some(joint) = r.halves {
        let message = match joint {
            edge::Joint::By(op) => told::halves(op, tree, words),
            edge::Joint::Said => edge::said(tree, words),
            edge::Joint::Part => edge::part(r.act, tree, words),
        };
        return message.map_or(Lowered::NoMatch, Lowered::Meaning);
    }
    if let Some(message) = edge::spread(tree, words) {
        return message.map_or(Lowered::NoMatch, Lowered::Meaning);
    }
    let left = unnamed(r, tree, words);
    // a clause binds the phrases under the root itself; anything else a recipe does not name is no shape of its own
    if left.iter().any(|(under, _)| !r.clause || *under != 0) {
        return Lowered::NoMatch;
    }
    for q in &r.requires {
        match tree.capture(0, &steps(&q.path)) {
            Capture::Missing if q.opt => {}
            Capture::One(n) => match sole_token(tree, n) {
                Some(t) if q.words.iter().any(|w| *w == words[t].text) => {}
                _ => return Lowered::NoMatch,
            },
            _ => return Lowered::NoMatch,
        }
    }
    // "Sara, are you still up?": a comma parts the one spoken to from the line; no subject stands so before its verb
    let parted = |k: &usize| tree.nodes[*k].label.as_deref() == Some("S") && words.get(tree.nodes[*k].to).zip(words.get(tree.nodes[*k].to.wrapping_sub(1))).is_some_and(|(next, last)| next.span.0 > last.span.1 + 1);
    if r.clause && r.act == Act::Assert && tree.nodes[0].kids.iter().any(|k| parted(k)) {
        return Lowered::NoMatch;
    }
    if let Some(g) = &r.graph {
        return g.fill(tree, words, &r.parts);
    }
    let mut names: Vec<String> = Vec::new();
    let mut ents: Vec<Node> = Vec::new();
    let mut roles: Vec<(Role, NodeId)> = Vec::new();
    let mut lacking: Vec<Role> = Vec::new();
    let mut push = |role: Role, node: Node, ents: &mut Vec<Node>| {
        ents.push(node);
        roles.push((role, NodeId(ents.len() as u8)));
    };
    for (role, what) in &r.fixed {
        let ent = match what {
            Fixed::Unknown => Ent::Unknown,
            Fixed::Speaker => Ent::Speaker,
            Fixed::Addressee => Ent::Addressee,
            Fixed::Asked => Ent::Asked,
            Fixed::Desc(concept, given) => Ent::Desc { concept: *concept, count: None, qualities: Vec::new(), of: None, given: *given },
        };
        push(*role, Node::En(ent), &mut ents);
    }
    let mut filled: Vec<Role> = Vec::new();
    for b in &r.binds {
        if filled.contains(&b.role) {
            continue;
        }
        if !matches!(tree.capture(0, &steps(&b.path)), Capture::Missing) {
            filled.push(b.role);
        }
        if let Some(reader) = b.reader {
            match ent::read(reader, &b.path, tree, words, &mut names, ents.len() + 1, &r.parts) {
                ent::Read::Got(e) => push(b.role, Node::En(e), &mut ents),
                ent::Read::Nodes(mut nodes) => match nodes.pop() {
                    Some(last) => {
                        ents.extend(nodes);
                        push(b.role, last, &mut ents);
                    }
                    None => return Lowered::NoMatch,
                },
                ent::Read::Missing if b.opt => {}
                ent::Read::Missing => lacking.push(b.role),
                ent::Read::No => return Lowered::NoMatch,
            }
            continue;
        }
        match tree.capture(0, &steps(&b.path)) {
            Capture::Missing if b.opt => {}
            Capture::Missing => lacking.push(b.role),
            Capture::Many(_) => return Lowered::NoMatch,
            Capture::One(n) => {
                let Some(p) = group::phrase(b, tree, words, n) else { return Lowered::NoMatch };
                push(b.role, Node::En(p.ent), &mut ents);
            }
        }
    }
    if !lacking.is_empty() {
        return Lowered::Incomplete(lacking);
    }
    // a theme the row writes itself ("unknown", "asked") is no object the line names: it takes no role of the verb
    let placeholder = r.fixed.iter().any(|(role, what)| *role == Role::Theme && matches!(what, Fixed::Unknown | Fixed::Asked));
    // "Who was killed?": but a passive asks for what is its object
    let asked = r.clause && r.view.is_some() && r.fixed.contains(&(Role::Theme, Fixed::Asked));
    if r.clause {
        let asks = matches!(r.act, Act::AskIf | Act::AskWh);
        let Some(attrs) = r.attrs.resolve(r.negative, tree, words) else { return Lowered::NoMatch };
        let read = |phrases: Vec<usize>| {
            let (mut ents, mut names) = (ents.clone(), names.clone());
            let clause = clause::Clause { tree, words, root: 0, phrases, roles: roles.clone(), object: (!placeholder || asked) && r.view.is_some(), asks, gap: None };
            let (ways, front) = clause.bind(r.event, r.view.as_ref().map(|v| v.verbs(tree, words)).as_deref(), &mut ents, &mut names)?;
            // a question word in front asks for its role
            let act = if front && r.act == Act::AskIf { Act::AskWh } else { r.act };
            ways.into_iter().find_map(|mut way| {
                let mut attrs = attrs;
                if r.supposes(tree, words) {
                    clause::wished(&mut way, &mut attrs);
                }
                let mut nodes: Vec<Node> = ents.iter().cloned().chain(way.nodes).collect();
                if let Some((place, by)) = way.at {
                    if let Some(Node::En(Ent::Desc { of, .. })) = nodes.get_mut(usize::from(place.0) - 1) {
                        *of = Some(by);
                    }
                }
                let inner = tree.nodes[0].kids.iter().any(|&k| matches!(tree.nodes[k].sym.as_str(), "Told" | "Bare"));
                let m = finish(r, act, way.concept, way.roles, attrs, nodes, names.clone(), Over { purpose: way.purpose, which: way.which })?;
                Some(if inner || way.small { told::attitude(m, told::act_within(tree, words)).canonical() } else { m })
            })
        };
        let left: Vec<usize> = left.into_iter().map(|(_, k)| k).collect();
        let without = |some: Vec<usize>| {
            let m = read(some.clone())?;
            let out = left.iter().find(|k| !some.contains(k)).map(|&k| &tree.nodes[k])?;
            loose::leave(words.get(out.from..out.to)?);
            Some(m)
        };
        let read = read(left.clone()).or_else(|| loose::fewer(&left, tree, words, asks).into_iter().find_map(without));
        return read.map_or(Lowered::NoMatch, Lowered::Meaning);
    }
    roles.sort_by_key(|(role, _)| *role);
    let used: Vec<Role> = roles.iter().map(|(role, _)| *role).collect();
    let concept = match (r.event, &r.view) {
        (Some(concept), _) => concept,
        // "I will hunt the wolf.": the thing after the verb is what the valency of the verb says its object is
        (None, Some(view)) => match view.event(&used, tree, words).or_else(|| (!placeholder).then(|| view.event_by_valency(&mut roles[..], tree, words)).flatten()) {
            Some(concept) => concept,
            None => return Lowered::NoMatch,
        },
        (None, None) => return Lowered::NoMatch,
    };
    let Some(attrs) = r.attrs.resolve(r.negative, tree, words) else { return Lowered::NoMatch };
    // what a verb of motion leaves unsaid is unknown; a recipe that names its event says all its roles itself
    if r.view.is_some() {
        let more = graphs::unsaid(concept, &mut roles, ents.len() + 1);
        ents.extend(more);
    }
    finish(r, r.act, concept, roles, attrs, ents, names, Over::default()).map_or(Lowered::NoMatch, Lowered::Meaning)
}

/// What stands over the event of a clause: what it is for, or the one of a kind it is asked of.
#[derive(Default)]
struct Over {
    purpose: Option<NodeId>,
    which: Option<NodeId>,
}

/// The message of the event a recipe gave, with what the head says over it; none when it is no message.
fn finish(r: &Recipe, act: Act, concept: Concept, mut roles: Vec<(Role, NodeId)>, attrs: Attrs, mut ents: Vec<Node>, names: Vec<String>, over: Over) -> Option<Message> {
    if r.beneficiary {
        ents.push(Node::En(Ent::Addressee));
        roles.push((Role::Beneficiary, NodeId(ents.len() as u8)));
        roles.sort_by_key(|(role, _)| *role);
    }
    // "Are you happy with your life?": a feeling is toward one the talk can name again, and of a thing the legend has no concept
    // for only the state is said, which the copula's own row does
    let nameless = |(r, id): &(Role, NodeId)| *r == Role::Patient && matches!(ents.get(usize::from(id.0).wrapping_sub(1)), Some(Node::En(Ent::Entry(_))));
    if legend::name_of(concept) == "Feel" && roles.iter().any(nameless) {
        return None;
    }
    let mut nodes = vec![Node::Ev { concept, roles, attrs }];
    nodes.extend(ents);
    let certainty = if matches!(act, Act::AskIf | Act::AskWh) { Certainty::DontKnow } else if r.heard { Certainty::Heard } else { Certainty::Sure };
    let source = if r.saw { Source::Saw } else { Source::None };
    let m = Message { act, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty, source, nodes, names };
    let m = over.purpose.map_or(m.clone(), |p| told::purposed(&m, p));
    let m = match over.which {
        Some(one) => told::which(&m, one)?,
        None => m,
    };
    let m = if r.wants { graphs::wished(&m, act, certainty) } else { m };
    m.validate().is_ok().then(|| m.canonical())
}

/// With the native switch off: what the older `told_lack` made of a tree whose construction has a recipe.
pub(super) fn legacy_lack(tree: &Tree, words: &[Word]) -> Option<Message> {
    legacy::told_lack(tree, words)
}
