//! The graph of a recipe that needs operators, a node two events share, or two events (docs/lingua.md 22.22): the MCL text
//! of the `meaning ACT graph TEXT` line, written once in the grammar with named holes, parsed with the text parser of MCL
//! and checked against the legend when the recipe is compiled, and filled at lowering by setting the hole nodes to the
//! entities its captures read. No text is substituted and read again for a parse.
//!
//! A hole is a whole node: `n3 ?a` (the entity the words under `a` say), `n3 ?g:Place` (that, and it must be a place),
//! `n3 ?q:Quality` (the word under `q` names a quality), `n3 ?p:Part(Quality)` or any other reader of a `bind`. `t:@x` in an event takes the tense of the auxiliary under `x`.
//! The event itself can be that of any verb: `n2 Ev @L:verb:base agent:n3 theme:n5` is the event of the verb under `L`, by the
//! same views as `@PATH:FAMILY:form` on a plain `meaning` line, so that a purpose or a condition is one row for every verb.

use super::ent::{self, Read, Reader, View};
use super::group::PartValue;
use super::{class_of, path_of, Lowered};
use crate::english::graph::classes::Word;
use crate::mcl::legend::{self, Class};
use crate::mcl::{Act, Concept, Ent, Message, Node, NodeId, Role};
use grammar::Tree;

/// A node of the graph that a capture fills.
#[derive(Clone, Debug)]
pub(super) struct Hole {
    pub node: usize,
    pub path: Vec<String>,
    pub reader: Reader,
}

/// A compiled graph: the message with every hole an unknown entity and every verb some event of its roles, and where the holes,
/// the tenses and the verbs are.
#[derive(Clone, Debug)]
pub(super) struct GraphSpec {
    pub skeleton: Message,
    pub holes: Vec<Hole>,
    pub tenses: Vec<(usize, Vec<String>)>,
    pub verbs: Vec<(usize, View)>,
}

/// An event of the legend that these roles make whole: it stands in the skeleton where a verb of the line gives the event.
fn stand_in(roles: &[Role]) -> Option<&'static str> {
    (0..).map_while(|i| legend::get(Concept(i)).map(|e| (Concept(i), e))).filter(|(_, e)| e.class == Class::Event).find_map(|(c, e)| {
        let sig = legend::signature(c);
        let allowed = |r: &Role| matches!(r, Role::Time | Role::Place) || sig.may.contains(r) || sig.needs.iter().any(|a| a.contains(r));
        let whole = sig.needs.iter().all(|a| a.iter().any(|r| roles.contains(r)));
        (whole && roles.iter().all(allowed) && !sig.proposition.iter().any(|r| roles.contains(r))).then_some(e.name)
    })
}

/// The goal or the source a motion needs and the line does not say ("I will leave tomorrow."), as unknown entities: the nodes to
/// add from the number `next` on. Any other lack stays a lack.
pub(super) fn unsaid(event: Concept, roles: &mut Vec<(Role, NodeId)>, next: usize) -> Vec<Node> {
    let mut out = Vec::new();
    for need in legend::signature(event).needs {
        let motion = need.iter().all(|r| matches!(r, Role::Goal | Role::Source));
        if motion && !need.iter().any(|r| roles.iter().any(|(k, _)| k == r)) {
            let Ok(id) = u8::try_from(next + out.len()) else { return out };
            roles.push((need[0], NodeId(id)));
            out.push(Node::En(Ent::Unknown));
        }
    }
    roles.sort_by_key(|(r, _)| *r);
    out
}

fn hole_of(node: usize, spec: &str) -> Result<Hole, String> {
    if let Some((label, name)) = spec.split_once(':') {
        if let Some(reader) = ent::reader_of(name)? {
            return Ok(Hole { node, path: path_of(label)?, reader });
        }
    }
    let (label, class) = match spec.split_once(':') {
        Some((label, class)) => (label, Some(class_of(class).ok_or_else(|| format!("unknown class '{class}'"))?)),
        None => (spec, None),
    };
    let reader = match class {
        Some(Class::Quality) => Reader::Word(Class::Quality),
        other => Reader::Ref(other),
    };
    Ok(Hole { node, path: path_of(label)?, reader })
}

impl GraphSpec {
    /// The graph of the text, for the act; the first fault is the error.
    pub(super) fn compile(text: &str, act: Act) -> Result<GraphSpec, String> {
        let (mut parts, mut holes, mut tenses, mut verbs) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for part in text.split(" | ") {
            let (id, rest) = part.trim().split_once(' ').ok_or("a graph node is 'n<k> <kind> ...'")?;
            let k: usize = id.strip_prefix('n').and_then(|n| n.parse().ok()).ok_or_else(|| format!("'{id}' is no node number"))?;
            if k != parts.len() {
                return Err(format!("the nodes of a graph run n0, n1, ...; found {id} at place {}", parts.len()));
            }
            let mut words: Vec<String> = rest.split_whitespace().map(str::to_string).collect();
            if let [only] = words.as_slice() {
                if let Some(spec) = only.strip_prefix('?') {
                    holes.push(hole_of(k, spec)?);
                    words = vec!["En".to_string(), "unknown".to_string()];
                }
            }
            if let Some(view) = words.get(1).filter(|_| words[0] == "Ev").and_then(|w| w.strip_prefix('@')) {
                verbs.push((k, View::parse(view)?));
                let roles: Vec<Role> = words[2..].iter().filter_map(|w| w.split_once(":n")).filter(|(_, n)| n.parse::<u8>().is_ok()).filter_map(|(r, _)| Role::from_name(r)).collect();
                words[1] = stand_in(&roles).ok_or_else(|| format!("no event of the legend has just the roles of n{k}"))?.to_string();
            }
            for word in &mut words {
                if let Some(label) = word.strip_prefix("t:@") {
                    tenses.push((k, path_of(label)?));
                    *word = "t:now".to_string();
                }
            }
            parts.push(format!("n{k} {}", words.join(" ")));
        }
        let certainty = if matches!(act, Act::AskIf | Act::AskWh) { "DontKnow" } else { "Sure" };
        let full = format!("mcl1 {} sp:speaker ad:addressee c:{certainty} s:None | {}", act.name(), parts.join(" | "));
        let skeleton = Message::parse(&full).map_err(|e| format!("the graph is no message: {e:?}"))?;
        if skeleton.nodes.len() != parts.len() {
            return Err("the graph names a node it does not use".to_string());
        }
        // the holes are unknown entities here, which a message may hold: a graph that is no message then never fits a line
        skeleton.validate().map_err(|why| format!("the graph is no message: {why:?}"))?;
        for (k, path) in tenses.iter().map(|(k, p)| (*k, p)) {
            if !matches!(skeleton.nodes[k], Node::Ev { .. }) {
                return Err(format!("t:@{} is on n{k}, which is no event", path.join(".")));
            }
        }
        Ok(GraphSpec { skeleton, holes, tenses, verbs })
    }

    /// The paths the graph reads: the holes, the auxiliaries of its tenses and its verbs.
    pub(super) fn paths(&self) -> Vec<&[String]> {
        self.holes.iter().map(|h| h.path.as_slice()).chain(self.tenses.iter().map(|(_, p)| p.as_slice())).chain(self.verbs.iter().map(|(_, v)| v.path.as_slice())).collect()
    }

    /// The message of a parse: the holes set to what the captures read.
    pub(super) fn fill(&self, tree: &Tree, words: &[Word], parts: &[PartValue]) -> Lowered {
        let mut m = self.skeleton.clone();
        let mut names: Vec<String> = Vec::new();
        for h in &self.holes {
            match ent::read(h.reader, &h.path, tree, words, &mut names, m.nodes.len(), parts) {
                Read::Got(e) => m.nodes[h.node] = Node::En(e),
                // the last node fills the hole; those it points to stand after the nodes of the skeleton, where it counts them
                Read::Nodes(mut nodes) => match nodes.pop() {
                    Some(last) => {
                        m.nodes[h.node] = last;
                        m.nodes.extend(nodes);
                    }
                    None => return Lowered::NoMatch,
                },
                Read::Missing | Read::No => return Lowered::NoMatch,
            }
        }
        for (k, path) in &self.tenses {
            let Some(tense) = ent::aux_tense(path, tree, words) else { return Lowered::NoMatch };
            if let Node::Ev { attrs, .. } = &mut m.nodes[*k] {
                attrs.tense = Some((tense, None));
            }
        }
        for (k, view) in &self.verbs {
            let blank = matches!(&m.nodes[*k], Node::Ev { roles, .. } if roles.iter().any(|(r, n)| *r == Role::Theme && matches!(m.nodes.get(usize::from(n.0)), Some(Node::En(Ent::Unknown | Ent::Asked)))));
            let Node::Ev { roles, .. } = &mut m.nodes[*k] else { return Lowered::NoMatch };
            let used: Vec<Role> = roles.iter().map(|(r, _)| *r).collect();
            // a skeleton writes `theme` for the object of any verb: the verb's own role stands in
            let Some(event) = view.event(&used, tree, words).or_else(|| (!blank).then(|| view.event_by_valency(&mut roles[..], tree, words)).flatten()) else { return Lowered::NoMatch };
            let next = m.nodes.len();
            let mut more = Vec::new();
            if let Node::Ev { concept, roles, .. } = &mut m.nodes[*k] {
                *concept = event;
                more = unsaid(event, roles, next);
            }
            m.nodes.extend(more);
        }
        m.names = names;
        if m.validate().is_ok() {
            Lowered::Meaning(m.canonical())
        } else {
            Lowered::NoMatch
        }
    }
}

/// The message of an event as what its agent wants, under the act of the recipe ("Do you want to buy my wood?" asks whether
/// the addressee wants to buy it). An event with no agent entity stays as it is.
pub(super) fn wished(m: &Message, act: Act, certainty: crate::mcl::Certainty) -> Message {
    let holder = match m.nodes.first() {
        Some(Node::Ev { roles, .. }) => roles.iter().find(|(r, _)| *r == crate::mcl::Role::Agent).and_then(|(_, id)| m.nodes.get(usize::from(id.0))),
        _ => None,
    };
    let Some(holder @ Node::En(_)) = holder else { return m.clone() };
    let wanted = crate::mcl::edit::wanted_by(m, &crate::mcl::edit::Val::Node(holder.clone()));
    Message { act, certainty, ..wanted }
}
