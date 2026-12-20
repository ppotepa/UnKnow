//! The canonical form: nodes numbered by a walk from the root (lingua.md 7.4).
//!
//! An event's roles go in the order of the role list, an operator's arguments
//! in their order; for And and Or the arguments are first sorted by their own
//! shape, the text of the subtree without numbers, and arguments of an equal
//! shape by how they share nodes with the rest (`sharing`). A node reached
//! twice keeps its first number.

use super::text::{attr_tokens, ent_text, op_name};
use super::legend::name_of;
use super::*;

/// The nodes a node refers to, in the order they are written.
pub(super) fn children(n: &Node) -> Vec<NodeId> {
    match n {
        Node::Ev { roles, .. } => roles.iter().map(|(_, id)| *id).collect(),
        Node::Op { args, .. } => args.clone(),
        Node::En(Ent::Desc { of: Some(o), .. }) => vec![*o],
        _ => Vec::new(),
    }
}

/// Checks that the table is a rooted graph without cycles. Gives the longest
/// path from the root in nodes and which nodes are reached.
pub(super) fn analyse(m: &Message) -> Result<(usize, Vec<bool>), Invalid> {
    if m.nodes.is_empty() {
        return Err(Invalid::Missing(NodeId(0)));
    }
    for n in &m.nodes {
        for c in children(n) {
            if c.0 as usize >= m.nodes.len() {
                return Err(Invalid::Missing(c));
            }
        }
    }
    let mut colour = vec![0u8; m.nodes.len()];
    let mut depth = vec![0usize; m.nodes.len()];
    let d = dfs(m, 0, &mut colour, &mut depth)?;
    Ok((d, colour.iter().map(|c| *c != 0).collect()))
}

fn dfs(m: &Message, k: usize, colour: &mut [u8], depth: &mut [usize]) -> Result<usize, Invalid> {
    match colour[k] {
        1 => return Err(Invalid::Cycle(NodeId(k as u8))),
        2 => return Ok(depth[k]),
        _ => {}
    }
    colour[k] = 1;
    let mut longest = 0;
    for c in children(&m.nodes[k]) {
        longest = longest.max(dfs(m, c.0 as usize, colour, depth)?);
    }
    colour[k] = 2;
    depth[k] = longest + 1;
    Ok(depth[k])
}

fn shape_of(m: &Message, k: usize, memo: &mut Vec<Option<String>>) -> String {
    if let Some(s) = &memo[k] {
        return s.clone();
    }
    let own = match &m.nodes[k] {
        Node::Ev { concept, attrs, .. } => {
            let mut a = attr_tokens(attrs);
            a.sort();
            format!("Ev {} {}", name_of(*concept), a.join(" "))
        }
        Node::Op { op, .. } => format!("Op {}", op_name(*op)),
        Node::En(e) => format!("En {}", ent_text(e, false)),
        Node::Nu { n, coins } => format!("Nu {}{}", n, if *coins { "c" } else { "" }),
        Node::Nx { start, len } => format!("Nx {start}+{len}"),
    };
    let kids: Vec<String> = order(m, k, memo).iter().map(|c| shape_of(m, c.0 as usize, memo)).collect();
    let s = format!("{own}({})", kids.join(","));
    memo[k] = Some(s.clone());
    s
}

/// What a node reaches that is shared: the shape and the reference count of each such node, sorted.
type Sharing = Vec<(String, usize)>;

/// How what a node reaches is shared with the rest of the message: the shape and the number of references of each
/// reached node that is referred to more than once, sorted. A shape cannot tell a node that two arguments share from
/// a lookalike of their own, so arguments of an equal shape are told apart by this and not by the order they were
/// written in. Nothing in it depends on the numbers of the nodes.
fn sharing(m: &Message, k: usize, memo: &mut Vec<Option<String>>) -> Sharing {
    // only what the root reaches counts: a node nothing reaches is dropped by `canonical` and must not move the order
    let mut reached = vec![false; m.nodes.len()];
    let mut walk = vec![0usize];
    while let Some(x) = walk.pop() {
        if std::mem::replace(&mut reached[x], true) {
            continue;
        }
        walk.extend(children(&m.nodes[x]).into_iter().map(|c| c.0 as usize));
    }
    let mut refs = vec![0usize; m.nodes.len()];
    for (i, n) in m.nodes.iter().enumerate() {
        if reached[i] {
            for c in children(n) {
                refs[c.0 as usize] += 1;
            }
        }
    }
    let mut seen = vec![false; m.nodes.len()];
    let mut stack = vec![k];
    let mut out = Vec::new();
    while let Some(x) = stack.pop() {
        if std::mem::replace(&mut seen[x], true) {
            continue;
        }
        if refs[x] > 1 {
            out.push((shape_of(m, x, memo), refs[x]));
        }
        stack.extend(children(&m.nodes[x]).into_iter().map(|c| c.0 as usize));
    }
    out.sort();
    out
}

/// The children of a node in canonical order.
fn order(m: &Message, k: usize, memo: &mut Vec<Option<String>>) -> Vec<NodeId> {
    match &m.nodes[k] {
        Node::Ev { roles, .. } => {
            let mut r = roles.clone();
            r.sort_by_key(|(role, _)| *role);
            r.into_iter().map(|(_, id)| id).collect()
        }
        Node::Op { op: Op::And | Op::Or, args } => {
            let mut keyed: Vec<((String, Sharing), NodeId)> = args
                .iter()
                .map(|a| ((shape_of(m, a.0 as usize, memo), sharing(m, a.0 as usize, memo)), *a))
                .collect();
            keyed.sort_by(|a, b| a.0.cmp(&b.0));
            keyed.into_iter().map(|(_, id)| id).collect()
        }
        other => children(other),
    }
}

pub(super) fn canonical(m: &Message) -> Message {
    let Ok((depth, _)) = analyse(m) else { return m.clone() };
    if m.nodes.len() > MAX_NODES || depth > MAX_DEPTH {
        return m.clone();
    }
    let mut memo: Vec<Option<String>> = vec![None; m.nodes.len()];
    let mut num: Vec<Option<u8>> = vec![None; m.nodes.len()];
    let mut seq: Vec<usize> = Vec::new();
    let mut stack = vec![0usize];
    // Preorder walk with an explicit stack: children are pushed in reverse.
    while let Some(k) = stack.pop() {
        if num[k].is_some() {
            continue;
        }
        num[k] = Some(seq.len() as u8);
        seq.push(k);
        for c in order(m, k, &mut memo).into_iter().rev() {
            stack.push(c.0 as usize);
        }
    }
    let map = |id: NodeId| NodeId(num[id.0 as usize].unwrap_or(0));
    let nodes = seq
        .iter()
        .map(|&k| match &m.nodes[k] {
            Node::Ev { concept, roles, attrs } => Node::Ev {
                concept: *concept,
                roles: {
                    let mut r = roles.clone();
                    r.sort_by_key(|(role, _)| *role);
                    r.into_iter().map(|(role, id)| (role, map(id))).collect()
                },
                attrs: *attrs,
            },
            Node::Op { op, args } => {
                let ids = if matches!(op, Op::And | Op::Or) { order(m, k, &mut memo) } else { args.clone() };
                Node::Op { op: *op, args: ids.into_iter().map(map).collect() }
            }
            Node::En(Ent::Desc { concept, count, qualities, of, given }) => Node::En(Ent::Desc {
                concept: *concept,
                count: *count,
                qualities: qualities.clone(),
                of: of.map(map),
                given: *given,
            }),
            other => other.clone(),
        })
        .collect();
    Message {
        act: m.act,
        speaker: m.speaker.clone(),
        addressee: m.addressee.clone(),
        certainty: m.certainty,
        source: m.source.clone(),
        nodes,
        names: m.names.clone(),
    }
}
