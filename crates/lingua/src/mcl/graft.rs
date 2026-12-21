//! The one checked way to put messages together (docs/lingua.md 22.22): the graphs of several messages become one
//! under an operator, their node ids and names rebased, the speaker and the addressee shared on request. Every
//! caller that joined or rebased graphs by hand (`frame/b2.rs`, `frame/conjoined.rs`, `frame/direct.rs`,
//! `turns/parts.rs`) goes through here.
//!
//! The operation refuses before it changes anything: it counts nodes and names first, builds a new message, and checks
//! it. A refusal gives no message; no input is touched. Bounds are those of MCL (`MAX_NODES`, `MAX_DEPTH`, `MAX_NAMES`).

use super::{Ent, Invalid, Message, Node, NodeId, Op, Source, MAX_NAMES, MAX_NODES};

/// Where the header of the joined message (act, speaker, addressee, certainty, source) comes from.
#[derive(Clone, Copy)]
pub enum Header<'a> {
    /// The header of this message as it is (its names are not part of the join).
    Like(&'a Message),
    /// The header all the parts share: the first part's, with names rebased; a part with another header refuses.
    Shared,
    /// As `Shared`, but the acts of the parts may differ (the first part's act is kept): the join the older
    /// `frame/conjoined.rs` made, which compared speaker, addressee, certainty and source only.
    SharedActless,
}

/// What to join and how.
pub struct Graft<'a> {
    pub op: Op,
    /// A node placed first under the operator, as its first argument (a holder: "she says ...").
    pub holder: Option<Node>,
    /// The names the holder refers to, put before the names of the parts.
    pub holder_names: Vec<String>,
    pub parts: &'a [&'a Message],
    pub header: Header<'a>,
    /// A name already held is not added again: its nodes share the one place.
    pub intern: bool,
    /// The speaker and the addressee are one node each, however many parts name them.
    pub one_speaker: bool,
}

/// Why a join was refused. Nothing is built then.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// No part to join.
    NoParts,
    /// More than `MAX_NODES` nodes would result.
    Nodes,
    /// More than `MAX_NAMES` names would result.
    Names,
    /// A path longer than `MAX_DEPTH` would result.
    Depth,
    /// `Header::Shared` and the parts do not share a header.
    Header,
    /// The result is not a valid message, for the stated reason.
    Invalid(Invalid),
}

/// The nodes of a message with their ids put behind `base` others and their names `names_at` places on.
pub fn rebase(m: &Message, base: u8, names_at: u8) -> Vec<Node> {
    rebase_by(m, base, &|k| Some(k + names_at)).expect("a shift maps every name")
}

/// As [`rebase`], each name placed by `place`; none when a name has no place.
fn rebase_by(m: &Message, base: u8, place: &dyn Fn(u8) -> Option<u8>) -> Option<Vec<Node>> {
    let sh = |id: NodeId| NodeId(id.0 + base);
    m.nodes
        .iter()
        .map(|n| {
            Some(match n {
                Node::Ev { concept, roles, attrs } => Node::Ev { concept: *concept, roles: roles.iter().map(|(r, id)| (*r, sh(*id))).collect(), attrs: *attrs },
                Node::Op { op, args } => Node::Op { op: *op, args: args.iter().map(|a| sh(*a)).collect() },
                Node::En(Ent::Desc { concept, count, qualities, of, given }) => {
                    Node::En(Ent::Desc { concept: *concept, count: *count, qualities: qualities.clone(), of: of.map(sh), given: *given })
                }
                Node::En(Ent::Name(k)) => Node::En(Ent::Name(place(*k)?)),
                other => other.clone(),
            })
        })
        .collect()
}

fn header_by(e: &Ent, place: &dyn Fn(u8) -> Option<u8>) -> Option<Ent> {
    match e {
        Ent::Name(k) => Some(Ent::Name(place(*k)?)),
        other => Some(other.clone()),
    }
}

/// The joined message, or why it is refused.
pub fn graft(spec: &Graft<'_>) -> Result<Message, Refused> {
    if spec.parts.is_empty() {
        return Err(Refused::NoParts);
    }
    // count before building: ids are bytes, and a refusal changes nothing
    let total = 1 + usize::from(spec.holder.is_some()) + spec.parts.iter().map(|p| p.nodes.len()).sum::<usize>();
    if total > MAX_NODES {
        return Err(Refused::Nodes);
    }
    let mut names: Vec<String> = spec.holder_names.clone();
    let mut maps: Vec<Vec<u8>> = Vec::with_capacity(spec.parts.len());
    for p in spec.parts {
        let mut map = Vec::with_capacity(p.names.len());
        for name in &p.names {
            let at = match spec.intern.then(|| names.iter().position(|n| n == name)).flatten() {
                Some(at) => at,
                None => {
                    names.push(name.clone());
                    names.len() - 1
                }
            };
            if at >= MAX_NAMES {
                return Err(Refused::Names);
            }
            map.push(at as u8);
        }
        maps.push(map);
    }
    if names.len() > MAX_NAMES {
        return Err(Refused::Names);
    }
    let mut nodes = vec![Node::Op { op: spec.op, args: Vec::new() }];
    let mut args = Vec::new();
    if let Some(h) = &spec.holder {
        nodes.push(h.clone());
        args.push(NodeId(1));
    }
    let mut heads: Vec<(Ent, Ent, Source)> = Vec::new();
    for (p, map) in spec.parts.iter().zip(&maps) {
        let at = nodes.len() as u8;
        args.push(NodeId(at));
        let place = |k: u8| map.get(usize::from(k)).copied();
        nodes.extend(rebase_by(p, at, &place).ok_or(Refused::Invalid(Invalid::NameMissing(0)))?);
        let source = match &p.source {
            Source::Told(e) => Source::Told(header_by(e, &place).ok_or(Refused::Header)?),
            other => other.clone(),
        };
        heads.push((header_by(&p.speaker, &place).ok_or(Refused::Header)?, header_by(&p.addressee, &place).ok_or(Refused::Header)?, source));
    }
    nodes[0] = Node::Op { op: spec.op, args };
    let base = match spec.header {
        Header::Like(like) => like.clone(),
        Header::Shared | Header::SharedActless => {
            let first = spec.parts[0];
            let acts = matches!(spec.header, Header::Shared);
            if spec.parts.iter().any(|p| (acts && p.act != first.act) || p.certainty != first.certainty) || heads.iter().any(|h| h != &heads[0]) {
                return Err(Refused::Header);
            }
            let (speaker, addressee, source) = heads[0].clone();
            Message { speaker, addressee, source, ..first.clone() }
        }
    };
    let joined = Message { nodes, names, ..base };
    let joined = if spec.one_speaker { one_speaker(joined) } else { joined.canonical() };
    match joined.validate() {
        Ok(()) => Ok(joined),
        Err(Invalid::TooMany) => Err(Refused::Nodes),
        Err(Invalid::TooDeep) => Err(Refused::Depth),
        Err(Invalid::BadName) => Err(Refused::Names),
        Err(other) => Err(Refused::Invalid(other)),
    }
}

/// The speaker and the addressee are one node each, however many clauses name them (a message that says "I" twice has
/// one speaker), so that two readings of the same words are the same message.
pub fn one_speaker(mut m: Message) -> Message {
    let mut first: [Option<u8>; 2] = [None, None];
    let mut to: Vec<u8> = (0..m.nodes.len() as u8).collect();
    for (i, n) in m.nodes.iter().enumerate() {
        let k = match n {
            Node::En(Ent::Speaker) => 0,
            Node::En(Ent::Addressee) => 1,
            _ => continue,
        };
        match first[k] {
            None => first[k] = Some(i as u8),
            Some(f) => to[i] = f,
        }
    }
    let at = |id: NodeId| NodeId(to[id.0 as usize]);
    for n in &mut m.nodes {
        match n {
            Node::Ev { roles, .. } => roles.iter_mut().for_each(|(_, id)| *id = at(*id)),
            Node::Op { args, .. } => args.iter_mut().for_each(|id| *id = at(*id)),
            Node::En(Ent::Desc { of: Some(id), .. }) => *id = at(*id),
            _ => {}
        }
    }
    m.canonical()
}

#[cfg(test)]
#[path = "../graft_tests.rs"]
mod graft_tests;
