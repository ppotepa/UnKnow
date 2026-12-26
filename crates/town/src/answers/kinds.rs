//! Questions about a kind of thing, answered from the files of the world (switch `worldgraph`): "What is a wolf?", "Is a wolf an
//! animal?", "Are wolves dangerous?", "What do wolves eat?", "What does a smith do?", "Tell me about boars."
//!
//! The entries of `world/packs/core/concepts/` say what each kind is and what it does, with weights. Only facts are taken from the
//! graph; every answer is a message of the language, worded by the game's writer (`speech::plan_of_message`, as `frames_q.rs` and
//! `query.rs` do), so the line reads back as the message. A kind is said as the legend's concept when the entry has a name there
//! and as `Ent::Entry` when it has none. One table ([`ROWS`]) maps the relations of `world/schema.txt` that have an event in the
//! legend to that event and the roles of the one who does it and of what it is done to; no branch names a concept.
//!
//! * What it is: the nearest kind above it that the language can say, and its most telling relation or quality.
//! * Whether it is a kind of something, or has a quality: yes when the files say so, no when they say another, else no answer.
//! * What it does to what, either side asked: the three values of the highest weights.
//! * What it does, and telling about it: its two most telling relations.
//!
//! A kind of the reality `story` or `belief` is told as hearsay (source `Legend`). A kind the files do not hold, or a question the
//! files cannot settle, gives no answer here, and the reply goes on as before.
use lingua::marks::Register;
use lingua::mcl::legend::{self, Class};
use lingua::mcl::{Act as MAct, Attrs, Certainty as MCertainty, Concept, Ent, Message, Node, NodeId, Role, Source as MSource};
use lingua::speech_plan::SpeechPlan;
use worldgraph::data::dim_of;
use worldgraph::{graph, Graph, Named, NodeId as GraphNode, Reality};

use crate::basis::Basis;

/// How many values of one relation, and how many tellings, an answer says.
const VALUES: usize = 3;
const TELLINGS: usize = 2;
/// The weight from which an entry holds a quality, and from which a feature is telling.
const HOLDS: u8 = 50;

/// One relation of `world/schema.txt` that has an event in the legend: the dimension of its feature (the link's `as`, else its
/// own name), the event, the role of the one who does it and the role of what it is done to.
pub(crate) struct Row {
    pub rel: &'static str,
    pub dim: &'static str,
    pub event: &'static str,
    pub subject: Role,
    pub value: Role,
}

pub(crate) const ROWS: [Row; 9] = [
    Row { rel: "eats", dim: "eats", event: "Eat", subject: Role::Agent, value: Role::Theme },
    Row { rel: "hunts", dim: "hunts", event: "Hunt", subject: Role::Agent, value: Role::Patient },
    Row { rel: "lives_in", dim: "lives", event: "Live", subject: Role::Agent, value: Role::Place },
    Row { rel: "sells", dim: "sells", event: "Sell", subject: Role::Agent, value: Role::Theme },
    Row { rel: "makes", dim: "makes", event: "Make", subject: Role::Agent, value: Role::Theme },
    Row { rel: "uses", dim: "uses", event: "Use", subject: Role::Agent, value: Role::Theme },
    Row { rel: "works_at", dim: "works_at", event: "Labour", subject: Role::Agent, value: Role::Place },
    Row { rel: "steals", dim: "steals", event: "Steal", subject: Role::Agent, value: Role::Theme },
    Row { rel: "owns", dim: "owns", event: "Own", subject: Role::Agent, value: Role::Theme },
];

/// What an event asked about is also answered by another relation: what a beast eats includes what it hunts.
const ALSO: [(&str, &str); 1] = [("Eat", "hunts")];

/// The rows that answer a question of this event, the event's own first.
fn rows_for(event: &str) -> Vec<&'static Row> {
    let own = ROWS.iter().filter(|r| r.event == event);
    let also = ALSO.iter().filter(|a| a.0 == event).filter_map(|a| ROWS.iter().find(|r| r.rel == a.1));
    own.chain(also).collect()
}

/// What an answer says: the sentences, each one or several statements that the writer joins when it can, and what they rest on.
#[derive(Debug)]
pub(crate) struct Told {
    pub sentences: Vec<Vec<Message>>,
    pub basis: Basis,
}

fn node(m: &Message, id: NodeId) -> Option<&Node> {
    m.nodes.get(usize::from(id.0))
}

/// A concept of the legend by name.
fn legend_concept(name: &str) -> Option<Concept> {
    legend::concept(name)
}

/// The entry of the graph a concept of the legend is the name of.
fn entry_of(g: &Graph, c: Concept) -> Option<GraphNode> {
    match g.named("legend", legend::name_of(c)) {
        Some(Named::Concept(n)) => Some(n),
        _ => None,
    }
}

/// The kind a participant of a question names, when it is a kind and not one thing of the town: a description without a holder,
/// qualities or a hearer who knows it, a kind, or an entry.
fn kind_in(g: &Graph, m: &Message, id: NodeId) -> Option<GraphNode> {
    match node(m, id)? {
        Node::En(Ent::Desc { concept, qualities, of: None, given: false, .. }) if qualities.iter().all(|q| Some(*q) == legend_concept("Plural")) => entry_of(g, *concept),
        Node::En(Ent::Kind(concept)) => entry_of(g, *concept),
        Node::En(Ent::Entry(key)) => g.by_key(*key),
        _ => None,
    }
}

/// How a kind is said: as the legend's concept when it has a name there that is no event, else as the entry itself.
fn ent(g: &Graph, n: GraphNode, plural: bool) -> Ent {
    if let Some(c) = g.names_of("legend", n).find_map(legend::concept).filter(|&c| legend::get(c).is_some_and(|e| e.class != Class::Event)) {
        let qualities = if plural { legend_concept("Plural").into_iter().collect() } else { Vec::new() };
        return Ent::Desc { concept: c, count: None, qualities, of: None, given: false };
    }
    Ent::Entry(g.key_of(n))
}

/// A statement of one event with its roles in the canonical order, valid or none; `no` negates it (the one asked says the line back
/// as the files have it, as `habit.rs` does).
fn message(no: bool, event: &str, roles: Vec<(Role, Ent)>, hearsay: bool) -> Option<Message> {
    let attrs = Attrs { negative: no, ..Attrs::NONE };
    let mut nodes = vec![Node::Ev { concept: legend_concept(event)?, roles: Vec::new(), attrs }];
    let mut placed = Vec::new();
    for (role, e) in roles {
        nodes.push(Node::En(e));
        placed.push((role, NodeId(u8::try_from(nodes.len() - 1).ok()?)));
    }
    if let Node::Ev { roles, .. } = &mut nodes[0] {
        *roles = placed;
    }
    let (certainty, source) = if hearsay { (MCertainty::Heard, MSource::Legend) } else { (MCertainty::Sure, MSource::None) };
    let m = Message { act: MAct::Assert, speaker: Ent::Speaker, addressee: Ent::Addressee, certainty, source, nodes, names: Vec::new() }.canonical();
    m.validate().ok()?;
    Some(m)
}

/// Whether the entry is told as hearsay: it belongs to a story or a belief, not to the town or its canon.
fn hearsay(g: &Graph, n: GraphNode) -> bool {
    matches!(g.node(n).reality, Reality::Story | Reality::Belief)
}

/// The values of one relation of an entry, the highest weights first, at most [`VALUES`]; a value that names no concept is left out.
fn values(g: &Graph, n: GraphNode, row: &Row) -> Vec<GraphNode> {
    let mut found: Vec<(u8, GraphNode)> = Vec::new();
    for &(f, w) in &g.node(n).eff {
        let feat = &g.feats[usize::from(f)];
        if feat.dim == row.dim && w > 0 {
            if let Some(v) = g.look(&feat.val) {
                found.push((w, v));
            }
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|x| x.1).take(VALUES).collect()
}

/// The entries that stand in a relation to a value, the highest weights first, at most [`VALUES`].
fn holders(g: &Graph, value: GraphNode, row: &Row) -> Vec<GraphNode> {
    let short = if g.by_name(&g.node(value).name) == Some(value) { g.node(value).name.clone() } else { g.node(value).id.clone() };
    let Some(f) = g.feat(&format!("{}:{short}", row.dim)) else { return Vec::new() };
    let mut found: Vec<(u8, GraphNode)> = g.fidx[usize::from(f)].iter().map(|&l| (worldgraph::data::wv(&g.node(l).eff, f), l)).filter(|x| x.0 > 0).collect();
    found.sort_by(|a, b| b.0.cmp(&a.0));
    found.into_iter().map(|x| x.1).take(VALUES).collect()
}

/// What an entry does through a relation, as statements: the one subject, each value its own statement.
fn relation_says(g: &Graph, subject: &Ent, n: GraphNode, row: &Row, hear: bool) -> Vec<Message> {
    values(g, n, row).into_iter().filter_map(|v| message(false, row.event, vec![(row.subject, subject.clone()), (row.value, ent(g, v, true))], hear)).collect()
}

/// The telling things about an entry, the most telling first: a relation of the table (by its row), or a quality of the legend.
enum Telling {
    Relation(&'static Row),
    Quality(Concept),
}

/// The quality of the legend a feature of the files is, when it has a name there.
fn quality_named(g: &Graph, f: worldgraph::FeatId) -> Option<Concept> {
    g.names_in("legend").find_map(|(name, to)| (to == Named::Feature(f)).then(|| legend_concept(name)).flatten())
}

/// The features that set the entry apart (`Graph::distinct`), as tellings; `qualities` lets a quality of the legend be one.
fn tellings(g: &Graph, n: GraphNode, qualities: bool, limit: usize) -> Vec<Telling> {
    let mut out: Vec<Telling> = Vec::new();
    for d in g.distinct(n) {
        if out.len() >= limit {
            break;
        }
        if d.w < HOLDS || d.d_num <= 0 {
            continue;
        }
        let dim = dim_of(g.key(d.f));
        if let Some(row) = ROWS.iter().find(|r| r.dim == dim) {
            if !out.iter().any(|t| matches!(t, Telling::Relation(r) if r.rel == row.rel)) && !values(g, n, row).is_empty() {
                out.push(Telling::Relation(row));
            }
        } else if qualities {
            if let Some(c) = quality_named(g, d.f) {
                if !out.iter().any(|t| matches!(t, Telling::Quality(q) if *q == c)) {
                    out.push(Telling::Quality(c));
                }
            }
        }
    }
    out
}

/// A quality said of the kind: "Wolves are dangerous."
fn quality_says(subject: &Ent, c: Concept, hear: bool) -> Option<Message> {
    let quality = Ent::Desc { concept: c, count: None, qualities: Vec::new(), of: None, given: false };
    message(false, "Be", vec![(Role::Theme, subject.clone()), (Role::Quality, quality)], hear)
}

fn telling_says(g: &Graph, subject: &Ent, n: GraphNode, t: &Telling, hear: bool) -> Vec<Message> {
    match t {
        Telling::Relation(row) => relation_says(g, subject, n, row, hear),
        Telling::Quality(c) => quality_says(subject, *c, hear).into_iter().collect(),
    }
}

/// The nearest kind above an entry that the language can say, as "X is a kind": the first one the legend names and whose statement
/// the writer words as it stands (an entry without a name in the legend is no quality the writer can say).
fn is_a(g: &Graph, subject: &Ent, n: GraphNode, hear: bool, can_say: &dyn Fn(&Message) -> bool) -> Option<Message> {
    // The nearest kind above that the writer can say: first one the legend names (but "a thing" says nothing; the legend has no marker of its root, Person and Place are roots of their ladders too, so it is named), then one that is
    // itself an entry of the files ("silver is a metal"), which is said by its word, "Silver is a metal." is not said: the plan cannot carry an entry in the quality slot, so the nearest parent with a word is said.
    for pass in 0..2 {
        let mut up = g.node(n).parent;
        while let Some(p) = up {
            let node = g.node(p);
            if node.parent.is_some() {
                let kind = ent(g, p, false);
                let fits = match &kind {
                    Ent::Desc { concept, .. } => legend::name_of(*concept) != "Thing" && pass == 0,
                    _ => pass == 1 && g.words.noun(p).is_some(),
                };
                if fits {
                    if let Some(m) = message(false, "Be", vec![(Role::Theme, subject.clone()), (Role::Quality, kind)], hear) {
                        if can_say(&m) {
                            return Some(m);
                        }
                    }
                }
            }
            up = node.parent;
        }
    }
    None
}

/// What the files hold of a quality for an entry: yes when it holds the value with the weight [`HOLDS`] or more, no when it holds
/// another value of the same dimension, else nothing.
fn holds(g: &Graph, n: GraphNode, f: worldgraph::FeatId) -> Option<bool> {
    if worldgraph::data::wv(&g.node(n).eff, f) >= HOLDS {
        return Some(true);
    }
    let dim = g.feats[usize::from(f)].dim.as_str();
    g.node(n).eff.iter().any(|&(x, w)| w > 0 && x != f && g.feats[usize::from(x)].dim == dim).then_some(false)
}

/// The statements and what they rest on of the answer to a question as the reader read it; `can_say` tells whether the writer can
/// word a statement (an ancestor it has no word for is passed over). `None` for a line this does not answer.
pub(crate) fn read(m: &Message, can_say: &dyn Fn(&Message) -> bool) -> Option<Told> {
    read_in(graph(), m, can_say)
}

fn read_in(g: &Graph, m: &Message, can_say: &dyn Fn(&Message) -> bool) -> Option<Told> {
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    let role = |r: Role| roles.iter().find(|x| x.0 == r).map(|x| x.1);
    let asked = |r: Role| role(r).is_some_and(|id| matches!(node(m, id), Some(Node::En(Ent::Asked))));
    let ent_of = |r: Role| role(r).and_then(|id| node(m, id)).and_then(|n| if let Node::En(e) = n { Some(e.clone()) } else { None });
    let to_addressee = |r: Role| matches!(role(r).and_then(|id| node(m, id)), Some(Node::En(Ent::Addressee)));
    let event = legend::name_of(*concept);
    let told = |n: GraphNode, sentences: Vec<Vec<Message>>| {
        let sentences: Vec<Vec<Message>> = sentences.into_iter().map(|s| s.into_iter().filter(|x| can_say(x)).collect::<Vec<_>>()).filter(|s| !s.is_empty()).collect();
        let basis = if hearsay(g, n) { Basis::Canon(g.key_of(n)) } else { Basis::World("kinds") };
        (!sentences.is_empty()).then_some(Told { sentences, basis })
    };
    match (m.act, event) {
        // "What is a hoe?" is read with the kind as the theme; "What is silver?" or "What is soup?", where the reader takes the entry
        // for what is asked about, with the kind as the quality: the same question, so the kind is the one defined.
        (MAct::AskWh, "Be") if asked(Role::Quality) || asked(Role::Theme) => {
            let of = if asked(Role::Quality) { Role::Theme } else { Role::Quality };
            let n = kind_in(g, m, role(of)?)?;
            let (subject, hear) = (ent_of(of)?, hearsay(g, n));
            let plural = ent(g, n, true);
            let first = is_a(g, &subject, n, hear, can_say);
            let more = tellings(g, n, true, 1).iter().map(|t| telling_says(g, &plural, n, t, hear)).collect::<Vec<_>>();
            told(n, first.into_iter().map(|x| vec![x]).chain(more).collect())
        }
        // What the files hold of a kind is timeless: it answers no question of what happened.
        (MAct::AskIf, "Be") if !matches!(m.nodes.first(), Some(Node::Ev { attrs, .. }) if matches!(attrs.tense, Some((lingua::mcl::Tense::Past, _)))) => {
            let n = kind_in(g, m, role(Role::Theme)?)?;
            let (subject, hear) = (ent_of(Role::Theme)?, hearsay(g, n));
            let c = match node(m, role(Role::Quality)?)? {
                Node::En(Ent::Desc { concept, qualities, of: None, .. }) if qualities.iter().all(|q| Some(*q) == legend_concept("Plural")) => *concept,
                Node::En(Ent::Kind(concept)) => *concept,
                _ => return None,
            };
            let quality = ent_of(Role::Quality)?;
            let yes = match g.named("legend", legend::name_of(c))? {
                Named::Concept(k) => g.under(n, &g.node(k).id),
                Named::Feature(f) => holds(g, n, f)?,
                Named::InCode => return None,
            };
            told(n, vec![vec![message(!yes, "Be", vec![(Role::Theme, subject), (Role::Quality, quality)], hear)?]])
        }
        (MAct::AskWh, "Know") if to_addressee(Role::Agent) => about(g, m, role(Role::Topic)?, can_say),
        (MAct::Order | MAct::Request, "Tell") if to_addressee(Role::Agent) => about(g, m, role(Role::Topic)?, can_say),
        (MAct::AskWh, "Do") if asked(Role::Theme) => {
            let n = kind_in(g, m, role(Role::Agent)?)?;
            let (subject, hear) = (ent_of(Role::Agent)?, hearsay(g, n));
            let said = tellings(g, n, false, TELLINGS).iter().map(|t| telling_says(g, &subject, n, t, hear)).collect();
            told(n, said)
        }
        // What a thing is made of, what it is used for and what parts a place has: the relations of the files.
        (MAct::AskWh, "Make") if asked(Role::Source) => linked_says(g, m, role(Role::Theme)?, "made_of", ("Make", Role::Theme, Role::Source), can_say),
        (MAct::AskWh, "Use") if asked(Role::Purpose) => linked_says(g, m, role(Role::Theme)?, "used_for", ("Use", Role::Theme, Role::Purpose), can_say),
        (MAct::AskWh, "Have") if asked(Role::Theme) => linked_says(g, m, role(Role::Agent)?, "has_part", ("Have", Role::Agent, Role::Theme), can_say),
        (MAct::AskWh, ev) => {
            let rows = rows_for(ev);
            let base = rows.first()?;
            if asked(base.value) {
                let n = kind_in(g, m, role(base.subject)?)?;
                // Where a kind of person lives or works is a question of this town, which its own places answer.
                if base.value == Role::Place && g.node(n).dom == "person" {
                    return None;
                }
                let (subject, hear) = (ent_of(base.subject)?, hearsay(g, n));
                // The relation the question names, then the ones it also takes: the first that the files fill and the writer can say.
                for row in rows {
                    let said: Vec<Message> = relation_says(g, &subject, n, row, hear).into_iter().filter(|x| can_say(x)).collect();
                    if !said.is_empty() {
                        return told(n, vec![said]);
                    }
                }
            } else if asked(base.subject) {
                let v = kind_in(g, m, role(base.value)?)?;
                let value = ent_of(base.value)?;
                let said: Vec<Vec<Message>> = holders(g, v, base).iter().filter_map(|&h| {
                    message(false, base.event, vec![(base.subject, ent(g, h, true)), (base.value, value.clone())], hearsay(g, h)).filter(|x| can_say(x)).map(|x| vec![x])
                }).collect();
                return told(v, said);
            }
            None
        }
        _ => None,
    }
}

/// The values the files link to the kind asked about, each said as one statement of the event.
fn linked_says(g: &Graph, m: &Message, subject: NodeId, rel: &str, (event, of, value): (&str, Role, Role), can_say: &dyn Fn(&Message) -> bool) -> Option<Told> {
    let n = kind_in(g, m, subject)?;
    let hear = hearsay(g, n);
    let Some(Node::En(subject)) = node(m, subject) else { return None };
    let sentence: Vec<Message> = g.linked(n, rel).into_iter().take(VALUES)
        .filter_map(|v| {
            // the writer words a deed by someone, not one by nobody
            let mut roles = vec![(of, subject.clone()), (value, ent(g, v, false))];
            if of != Role::Agent {
                roles.insert(0, (Role::Agent, Ent::Unknown));
            }
            message(false, event, roles, hear)
        })
        .filter(|x| can_say(x))
        .collect();
    let basis = if hear { Basis::Canon(g.key_of(n)) } else { Basis::World("kinds") };
    (!sentence.is_empty()).then(|| Told { sentences: vec![sentence], basis })
}

/// Telling about a kind, or what is known of it: its two most telling relations or qualities.
fn about(g: &Graph, m: &Message, topic: NodeId, can_say: &dyn Fn(&Message) -> bool) -> Option<Told> {
    let n = kind_in(g, m, topic)?;
    let hear = hearsay(g, n);
    let subject = ent(g, n, true);
    let mut sentences: Vec<Vec<Message>> = tellings(g, n, true, TELLINGS).iter()
        .map(|t| telling_says(g, &subject, n, t, hear).into_iter().filter(|x| can_say(x)).collect::<Vec<_>>()).filter(|s| !s.is_empty()).collect();
    // To be told about a thing is at least to be told what it is: with nothing else to tell, the answer is that of "What is it?".
    if sentences.is_empty() {
        sentences.extend(is_a(g, &subject, n, hear, can_say).map(|x| vec![x]));
    }
    let basis = if hear { Basis::Canon(g.key_of(n)) } else { Basis::World("kinds") };
    (!sentences.is_empty()).then_some(Told { sentences, basis })
}

/// The kind a question of what it is or what it does is about, as a concept of the legend: the one the town can then tell its
/// holdings of.
pub(crate) fn kind_told(m: &Message) -> Option<Concept> {
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    let (event, of) = (legend::name_of(*concept), |r: Role| roles.iter().find(|x| x.0 == r).map(|x| x.1));
    let id = match (m.act, event) {
        (MAct::AskWh, "Be") => of(Role::Theme)?,
        (MAct::AskWh, "Do") => of(Role::Agent)?,
        _ => return None,
    };
    match node(m, id)? {
        Node::En(Ent::Desc { concept, of: None, given: false, .. } | Ent::Kind(concept)) => Some(*concept),
        _ => None,
    }
}

/// How many sentences an answer says at most.
const SENTENCES: usize = 3;

/// The plans of a told answer in the order they are said, at most [`SENTENCES`]: the statements of one relation are one sentence
/// where the writer joins them ("sells candles and lamps", `Plans::joined_values`), else each is a sentence of its own, and the
/// first of every group is said before the second of any.
pub(crate) fn plans(told: &Told, reg: Register) -> Vec<SpeechPlan> {
    let tongue = crate::speech::default_tongue();
    let groups: Vec<Vec<SpeechPlan>> = told.sentences.iter().map(|sentence| {
        let joined = tongue.joined_values(sentence).and_then(|m| tongue.plan_of(&m, reg).filter(|p| tongue.preserves_plan(&m, p)));
        match joined {
            Some(plan) => vec![plan],
            None => sentence.iter().filter_map(|m| tongue.plan_of(m, reg)).collect(),
        }
    }).collect();
    let mut out = Vec::new();
    let longest = groups.iter().map(Vec::len).max().unwrap_or(0);
    for round in 0..longest {
        out.extend(groups.iter().filter_map(|g| g.get(round).cloned()));
    }
    out.truncate(SENTENCES);
    out
}

/// The answer to a line the reader read: the plan to say first, the plans after it, and what they rest on. `None` for any other line.
pub(crate) fn read_reply(m: &Message, reg: Register) -> Option<(SpeechPlan, Vec<SpeechPlan>, Basis)> {
    let tongue = crate::speech::default_tongue();
    let told = read(m, &|x| tongue.plan_of(x, reg).is_some_and(|p| tongue.preserves_plan(x, &p)))?;
    let mut all = plans(&told, reg).into_iter();
    let first = all.next()?;
    Some((first, all.collect(), told.basis))
}

/// The answer to a question of what a thing is made of or used for, or what parts it has, when the files link something
/// to it; `None` for any other line.
pub(crate) fn linked_reply(m: &Message, reg: Register) -> Option<(SpeechPlan, Basis)> {
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    let asked = |r: Role| roles.iter().any(|x| x.0 == r && matches!(node(m, x.1), Some(Node::En(Ent::Asked))));
    let linked = match legend::name_of(*concept) {
        "Make" => asked(Role::Source),
        "Use" => asked(Role::Purpose),
        "Have" => asked(Role::Theme),
        _ => false,
    };
    if m.act != MAct::AskWh || !linked {
        return None;
    }
    read_reply(m, reg).map(|(plan, _, basis)| (plan, basis))
}

/// "What does a clerk do?" asked of a clerk: the same facts said in the first person, so that nobody else is named as
/// "the clerk" (switch `worldgraph`). `mine` is the entry of the trade of the one asked; `None` when the kind asked of is
/// another.
pub(crate) fn own_reply(m: &Message, mine: GraphNode, reg: Register) -> Option<(SpeechPlan, Vec<SpeechPlan>, Basis)> {
    let g = graph();
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    let role = |r: Role| roles.iter().find(|x| x.0 == r).map(|x| x.1);
    let asked = role(Role::Theme).is_some_and(|id| matches!(node(m, id), Some(Node::En(Ent::Asked))));
    if m.act != MAct::AskWh || legend::name_of(*concept) != "Do" || !asked || kind_in(g, m, role(Role::Agent)?) != Some(mine) {
        return None;
    }
    let tongue = crate::speech::default_tongue();
    let can_say = |x: &Message| tongue.plan_of(x, reg).is_some_and(|p| tongue.preserves_plan(x, &p));
    let sentences: Vec<Vec<Message>> = tellings(g, mine, false, TELLINGS).iter()
        .map(|t| telling_says(g, &Ent::Speaker, mine, t, false).into_iter().filter(|x| can_say(x)).collect::<Vec<_>>())
        .filter(|s| !s.is_empty()).collect();
    let mut all = plans(&Told { sentences, basis: Basis::SelfModel }, reg).into_iter();
    let first = all.next()?;
    Some((first, all.collect(), Basis::SelfModel))
}

mod own_work;
pub(crate) use own_work::reply as own_work;

#[cfg(test)]
#[path = "kinds_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "kinds_town_tests.rs"]
mod town_tests;
