//! A recipe seen from the speaker's side (docs/lingua.md 22.22, R3, and 22.24): the same compiled lines that read a
//! construction tell the realizer which message it can say. Read-only; no new key, nothing interpreted twice.
//!
//! Three kinds of recipe are said: one that names its event, one whose event is that of any verb of a family
//! (`@PATH:FAMILY:form`), and one that is a graph, where the message is matched with the skeleton node by node and each
//! hole gives the node its words say.

use super::ent::{self, Reader, Told, View};
use super::graphs::GraphSpec;
use super::group::PartValue;
use super::{Direction, Fixed, Recipe};
use crate::english::{families, morph};
use crate::mcl::legend::{self, Class};
use crate::mcl::{Act, Aspect, Attrs, Concept, Ent, Message, Modality, Node, NodeId, Op, Role, Tense};

/// What fills a role of the message that no words of the line fill.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::english) enum Fix {
    Unknown,
    Speaker,
    Addressee,
    Asked,
    /// A description of a concept: the row says it with no words of its own.
    Desc(Concept),
}

/// Where the tense of the event comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::english) enum TenseSpec {
    /// The recipe gives it (`t=past`).
    Is(Tense),
    /// The auxiliary of the line gives it (`t=@x`): any tense of the message.
    Aux,
}

/// The event the row says.
#[derive(Clone, Debug)]
pub(in crate::english) enum Happening {
    /// The recipe names it.
    Is(Concept),
    /// That of any verb the view takes.
    Verb(Verbs),
    /// None: the row is a formula that means an act alone ("Thank you.").
    Formula,
}

/// The verbs a recipe takes at the place of its verb.
#[derive(Clone, Debug)]
pub(in crate::english) struct Verbs(View);

/// A place of the row that words of the message fill.
#[derive(Clone, Debug)]
pub(in crate::english) struct Slot {
    pub role: Role,
    /// The path from the construction root.
    pub path: Vec<String>,
    pub opt: bool,
    reader: Option<Reader>,
    classes: Vec<Class>,
}

/// A recipe that can be said as well as read (`direction both` or `direction output`).
#[derive(Clone, Debug)]
pub(in crate::english) struct Spoken {
    pub act: Act,
    pub event: Happening,
    pub negative: bool,
    pub tense: Option<TenseSpec>,
    pub aspect: Option<Aspect>,
    pub modality: Modality,
    pub binds: Vec<Slot>,
    pub fixed: Vec<(Role, Fix)>,
    /// Path and the words it may be (`require`).
    pub requires: Vec<(Vec<String>, Vec<String>)>,
    /// The graph the message must be, for a recipe that is one.
    graph: Option<GraphSpec>,
    parts: Vec<PartValue>,
}

/// Whether the verb of the event, with these roles, is one the view takes.
fn says(view: &View, event: Concept, roles: &[Role]) -> bool {
    let Some(lemma) = crate::english::constructions::lemma_of(event) else { return false };
    if !morph::analyse(lemma).iter().any(|a| a.cat == morph::Cat::Verb) {
        return false;
    }
    let table = families::families();
    let of = table.view_of(lemma);
    if view.family == ent::ANY_VERB {
        return ent::carries(lemma, of, roles);
    }
    of.is_some_and(|v| table.family_name(v) == view.family && table.concept(v) == event && roles.iter().all(|r| table.carried(v, *r).is_some()))
}

impl Happening {
    /// Whether the event with these roles is one the row says.
    pub fn takes(&self, event: Concept, roles: &[Role]) -> bool {
        match self {
            Happening::Is(concept) => *concept == event,
            Happening::Verb(Verbs(view)) => says(view, event, roles),
            Happening::Formula => false,
        }
    }
}

/// The class of what a node stands for, where the node tells it.
fn class_of(node: &Node) -> Option<Class> {
    match node {
        Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) => legend::get(*concept).map(|e| e.class),
        Node::En(Ent::Speaker | Ent::Addressee | Ent::Person(_) | Ent::Name(_)) => Some(Class::Person),
        Node::En(Ent::Place(_)) => Some(Class::Place),
        Node::En(Ent::Thing(_)) => Some(Class::Thing),
        _ => None,
    }
}

impl Spoken {
    /// Whether the words of the node would be read back at this place: a class the bind asks for is the class of the node.
    pub fn takes(&self, slot: &Slot, node: &Node) -> bool {
        let of = |class: Class| class_of(node).is_none_or(|c| c == class);
        let described = matches!(node, Node::En(Ent::Desc { .. }));
        match slot.reader {
            None => !described || slot.classes.is_empty() || class_of(node).is_some_and(|c| slot.classes.contains(&c)),
            Some(Reader::Coins) => matches!(node, Node::Nu { coins: true, .. }),
            Some(Reader::Count) => matches!(node, Node::Nu { coins: false, .. }),
            Some(Reader::Part(_)) => matches!(node, Node::En(Ent::Desc { concept, .. }) if self.parts.iter().any(|p| p.concept == *concept)),
            Some(Reader::Word(class)) => described && of(class),
            Some(Reader::Name) => matches!(node, Node::En(Ent::Name(_) | Ent::Person(_) | Ent::Record(_))),
            Some(Reader::Poss) => matches!(node, Node::En(Ent::Desc { of: Some(_), .. })),
            Some(Reader::Lot) => matches!(node, Node::En(Ent::Desc { count: Some(_), .. })),
            Some(Reader::Entry) => matches!(node, Node::En(Ent::Entry(_))),
            Some(Reader::Ref(Some(class)) | Reader::Anaphor(Some(class)) | Reader::Back(class)) => of(class),
            // the noun after a written "the": a thing described as known, never a pronoun or a name
            Some(Reader::Given) => matches!(node, Node::En(Ent::Desc { given: true, .. })),
            Some(Reader::Ref(None) | Reader::Anaphor(None) | Reader::Held) => true,
        }
    }

    /// Whether the place is that of a part: its words are the phrase of a concept and not a noun group.
    pub fn is_part(slot: &Slot) -> bool {
        matches!(slot.reader, Some(Reader::Part(_)))
    }

    /// The words of the part `rule` for the concept: the first phrase that stands for it.
    pub fn phrase(&self, rule: &str, concept: Concept) -> Option<&[String]> {
        self.parts.iter().find(|p| p.rule == rule && p.concept == concept).map(|p| p.words.as_slice())
    }

    /// The item of the row that holds the verb, where the row takes the event from it.
    pub fn verb_key(&self) -> Option<&str> {
        match &self.event {
            Happening::Verb(Verbs(view)) => view.path.first().map(String::as_str),
            Happening::Is(_) | Happening::Formula => None,
        }
    }

    /// Whether the row is a graph, which [`Spoken::fits`] matches.
    pub fn is_graph(&self) -> bool {
        self.graph.is_some()
    }

    /// Where a message is the graph of the recipe: the event the verb of the row stands for, and the node of each place.
    pub fn fits(&self, m: &Message) -> Option<(NodeId, Vec<NodeId>)> {
        let g = self.graph.as_ref()?;
        let mut fit = Fit { g, m, met: vec![None; g.skeleton.nodes.len()] };
        if !fit.same(0, NodeId(0)) {
            return None;
        }
        let holes = g.holes.iter().map(|h| fit.met[h.node]).collect::<Option<Vec<NodeId>>>()?;
        if matches!(self.event, Happening::Formula) {
            return Some((NodeId(0), holes));
        }
        Some((fit.met[event_at(g)?]?, holes))
    }
}

/// A message held against a skeleton: the node of the message each node of the skeleton met.
struct Fit<'a> {
    g: &'a GraphSpec,
    m: &'a Message,
    met: Vec<Option<NodeId>>,
}

impl Fit<'_> {
    /// Whether the node of the skeleton, with all it points to, is the node of the message.
    fn same(&mut self, k: usize, id: NodeId) -> bool {
        if let Some(known) = self.met[k] {
            return known == id;
        }
        let (g, m) = (self.g, self.m);
        let Some(there) = m.nodes.get(usize::from(id.0)) else { return false };
        self.met[k] = Some(id);
        if g.holes.iter().any(|h| h.node == k) {
            return matches!(there, Node::Nu { .. }) || matches!(there, Node::En(e) if !matches!(e, Ent::Unknown | Ent::Asked));
        }
        match (&g.skeleton.nodes[k], there) {
            (Node::Ev { concept: a, roles: r, attrs: x }, Node::Ev { concept: b, roles: s, attrs: y }) => {
                let free = g.tenses.iter().any(|(n, _)| *n == k);
                let held: Vec<Role> = s.iter().map(|(role, _)| *role).collect();
                let verb = g.verbs.iter().find(|(n, _)| *n == k);
                verb.map_or(a == b, |(_, view)| says(view, *b, &held))
                    && attrs_same(x, y, free)
                    && r.len() == s.len()
                    && r.iter().all(|(role, n)| s.iter().find(|(q, _)| q == role).is_some_and(|(_, to)| self.same(usize::from(n.0), *to)))
            }
            (Node::Op { op: a, args: p }, Node::Op { op: b, args: q }) if a == b && p.len() == q.len() => {
                let before = self.met.clone();
                if p.iter().zip(q).all(|(n, to)| self.same(usize::from(n.0), *to)) {
                    return true;
                }
                // the canonical form orders the members of "and" and "or" its own way
                self.met = before;
                matches!(a, Op::And | Op::Or) && p.iter().zip(q.iter().rev()).all(|(n, to)| self.same(usize::from(n.0), *to))
            }
            (
                Node::En(Ent::Desc { concept: a, count: c, qualities: x, of: o, given: v }),
                Node::En(Ent::Desc { concept: b, count: d, qualities: y, of: p, given: w }),
            ) => {
                a == b && c == d && x == y && v == w
                    && match (o, p) {
                        (None, None) => true,
                        (Some(n), Some(to)) => self.same(usize::from(n.0), *to),
                        _ => false,
                    }
            }
            (a, b) => a == b,
        }
    }
}

fn attrs_same(a: &Attrs, b: &Attrs, free: bool) -> bool {
    let tense = if free { b.tense.is_some() } else { a.tense.map(|t| t.0) == b.tense.map(|t| t.0) };
    tense && a.aspect == b.aspect && a.negative == b.negative && a.modality == b.modality
}

/// The event of a graph that the verb and the auxiliary of the row stand for: that of its verb, else the one whose tense the
/// auxiliary gives, else the first.
fn event_at(g: &GraphSpec) -> Option<usize> {
    g.verbs.first().map(|(k, _)| *k).or_else(|| g.tenses.first().map(|(k, _)| *k)).or_else(|| g.skeleton.nodes.iter().position(|n| matches!(n, Node::Ev { .. })))
}

/// The recipe's speaking side; none for a recipe that only reads (`input`, `lossy`) or that says what its agent wants
/// (`wants`), whose message has another shape than its lines.
pub(in crate::english) fn spoken(r: &Recipe) -> Option<Spoken> {
    if !matches!(r.direction, Direction::Both | Direction::Output) || r.wants {
        return None;
    }
    let requires = r.requires.iter().map(|q| (q.path.clone(), q.words.clone())).collect();
    if let Some(g) = &r.graph {
        return of_graph(r, g, requires);
    }
    let tense = r.attrs.tense.as_ref().map(|t| match t {
        Told::Is(t) => TenseSpec::Is(*t),
        Told::Aux(_) => TenseSpec::Aux,
    });
    let event = match (r.event, &r.view) {
        (Some(concept), _) => Happening::Is(concept),
        (None, Some(view)) => Happening::Verb(Verbs(view.clone())),
        (None, None) => return None,
    };
    Some(Spoken {
        act: r.act,
        event,
        negative: r.negative,
        tense,
        aspect: r.attrs.aspect,
        modality: r.attrs.modality.unwrap_or(Modality::None),
        binds: r.binds.iter().map(|b| Slot { role: b.role, path: b.path.clone(), opt: b.opt, reader: b.reader, classes: b.classes.clone() }).collect(),
        fixed: r
            .fixed
            .iter()
            .map(|(role, f)| {
                let fix = match f {
                    Fixed::Unknown => Fix::Unknown,
                    Fixed::Speaker => Fix::Speaker,
                    Fixed::Addressee => Fix::Addressee,
                    Fixed::Asked => Fix::Asked,
                    Fixed::Desc(concept, _) => Fix::Desc(*concept),
                };
                (*role, fix)
            })
            .collect(),
        requires,
        graph: None,
        parts: r.parts.clone(),
    })
}

/// The speaking side of a graph: its holes are the places, each under the role by which an event points to it, the event of
/// the verb before the others.
fn of_graph(r: &Recipe, g: &GraphSpec, requires: Vec<(Vec<String>, Vec<String>)>) -> Option<Spoken> {
    let nodes = &g.skeleton.nodes;
    let Some(at) = event_at(g) else {
        let bare = Spoken {
            act: r.act,
            event: Happening::Formula,
            negative: false,
            tense: None,
            aspect: None,
            modality: Modality::None,
            binds: Vec::new(),
            fixed: Vec::new(),
            requires,
            graph: Some(g.clone()),
            parts: Vec::new(),
        };
        return g.holes.is_empty().then_some(bare);
    };
    // the words of a row have one verb to give a form to: a graph with two, or with its auxiliary on another event, only reads
    if g.verbs.len() > 1 || (!g.verbs.is_empty() && g.tenses.iter().any(|(k, _)| *k != at)) {
        return None;
    }
    let Node::Ev { concept, roles, attrs } = &nodes[at] else { return None };
    let role_of = |k: usize| {
        let under = |n: &Node| match n {
            Node::Ev { roles, .. } => roles.iter().find(|(_, id)| usize::from(id.0) == k).map(|(role, _)| *role),
            _ => None,
        };
        under(&nodes[at]).or_else(|| nodes.iter().find_map(under)).unwrap_or(Role::Theme)
    };
    let negated = nodes.iter().any(|n| matches!(n, Node::Op { op: Op::Not, args } if args.iter().any(|a| usize::from(a.0) == at)));
    let fixed = roles
        .iter()
        .filter_map(|(role, id)| match &nodes[usize::from(id.0)] {
            Node::En(Ent::Speaker) => Some((*role, Fix::Speaker)),
            Node::En(Ent::Addressee) => Some((*role, Fix::Addressee)),
            _ => None,
        })
        .collect();
    Some(Spoken {
        act: r.act,
        event: g.verbs.first().map_or(Happening::Is(*concept), |(_, view)| Happening::Verb(Verbs(view.clone()))),
        negative: negated || attrs.negative,
        tense: if g.tenses.is_empty() { attrs.tense.map(|(t, _)| TenseSpec::Is(t)) } else { Some(TenseSpec::Aux) },
        aspect: attrs.aspect,
        modality: attrs.modality,
        binds: g.holes.iter().map(|h| Slot { role: role_of(h.node), path: h.path.clone(), opt: false, reader: Some(h.reader), classes: Vec::new() }).collect(),
        fixed,
        requires,
        graph: Some(g.clone()),
        parts: r.parts.clone(),
    })
}
