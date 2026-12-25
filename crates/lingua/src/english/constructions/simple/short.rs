//! The short answer: a sure statement said by the part the question did not give.

use super::*;
use crate::english::order::{constituent_words, shared_subject_words, subject_agreement};

/// A node of the answer `m` and one of the question `q` are one: "I" answers "you".
fn same(m: &Message, n: &Node, q: &Message, k: &Node) -> bool {
    match (n, k) {
        (Node::En(Ent::Speaker), Node::En(Ent::Addressee)) | (Node::En(Ent::Addressee), Node::En(Ent::Speaker)) => true,
        (Node::En(Ent::Speaker | Ent::Addressee | Ent::Unknown | Ent::Asked), _) => false,
        (Node::En(Ent::Name(a)), Node::En(Ent::Name(b))) => m.names.get(usize::from(*a)).is_some_and(|x| q.names.get(usize::from(*b)) == Some(x)),
        (Node::En(Ent::Desc { concept: a, count: ca, qualities: qa, of: None, .. }), Node::En(Ent::Desc { concept: b, count: cb, qualities: qb, of: None, .. })) => a == b && ca == cb && qa == qb,
        (Node::En(Ent::Desc { .. }), _) => false,
        (Node::En(_) | Node::Nu { .. }, _) => n == k,
        _ => false,
    }
}

/// The word that says alone that nobody, nothing, nowhere or at no time fills what was asked: where the denial is of the
/// deed asked about, with all else as the question has it and in the asked role no one in particular, or nothing said.
fn none_word(b: &B, q: &Message, ids: &[NodeId]) -> Option<&'static str> {
    let (Some(Node::Ev { concept: asked_event, roles: asked_roles, .. }), [id]) = (q.nodes.first(), ids) else { return None };
    let Some(Node::Ev { concept, roles, .. }) = b.node(*id) else { return None };
    let (role, _) = asked_roles.iter().find(|(_, i)| q.nodes.get(usize::from(i.0)) == Some(&Node::En(Ent::Asked)))?;
    let rest_stands = asked_roles.iter().filter(|(r, _)| r != role).all(|(r, i)| {
        roles.iter().find(|(k, _)| k == r).and_then(|(_, n)| b.node(*n)).zip(q.nodes.get(usize::from(i.0))).is_some_and(|(x, k)| same(b.m, x, q, k))
    });
    if concept != asked_event || !rest_stands || roles.iter().any(|(r, _)| r != role && !asked_roles.iter().any(|(k, _)| k == r)) {
        return None;
    }
    let kind = match roles.iter().find(|(r, _)| r == role).and_then(|(_, n)| b.node(*n)) {
        Some(Node::En(Ent::Desc { concept, count: None, qualities, of: None, given: false })) if qualities.is_empty() => {
            match legend::name_of(*concept) {
                "Person" => "person",
                "Thing" => "thing",
                _ => return None,
            }
        }
        None if *role == Role::Time => "time",
        None if matches!(role, Role::Place | Role::Goal | Role::Source) => "place",
        _ => return None,
    };
    let rows = crate::english::graph::classes::rows();
    rows.iter().find(|r| r.feats.contains(&"none") && r.feats.contains(&kind)).map(|r| r.word)
}

/// The asked part of the sure answer `m` to the question `q`, or none where the whole sentence is to be said.
pub(in crate::english) fn short_answer(m: &Message, q: &Message, who: &Who) -> Option<String> {
    if m.act != Act::Assert || m.certainty != Certainty::Sure || m.source != Source::None || !matches!(q.act, Act::AskWh | Act::AskIf) {
        return None;
    }
    let Some(Node::Ev { concept: asked_event, roles: asked_roles, attrs: asked_attrs }) = q.nodes.first() else { return None };
    let ids: Vec<NodeId> = match m.nodes.first()? {
        Node::Ev { .. } => vec![NodeId(0)],
        Node::Op { op: Op::And, args } => args.clone(),
        _ => return None,
    };
    let b = B { m, who };
    let shape = assert_shape().ok()?;
    let asked_node = |r: Role| asked_roles.iter().find(|(k, _)| *k == r).and_then(|(_, i)| q.nodes.get(usize::from(i.0)));
    // The roles each event fills with something the question did not say.
    let mut fresh: Option<Vec<Role>> = None;
    for id in &ids {
        let Some(Node::Ev { roles, attrs, .. }) = b.node(*id) else { return None };
        if attrs.modality != Modality::None || attrs.tense.is_some_and(|t| asked_attrs.tense.is_some_and(|a| a.0 != t.0)) {
            return None;
        }
        let mut new = Vec::new();
        for (role, n) in roles {
            match b.node(*n)? {
                Node::Nu { coins: true, .. } | Node::Nx { .. } | Node::Ev { .. } | Node::Op { .. } | Node::En(Ent::Unknown | Ent::Asked) => return None,
                node if !q.nodes.iter().any(|k| same(m, node, q, k)) => new.push(*role),
                _ => {}
            }
        }
        if fresh.as_ref().is_some_and(|f| *f != new) {
            return None;
        }
        fresh = Some(new);
    }
    let fresh = fresh?;
    let Some(Node::Ev { concept, roles, attrs }) = b.node(ids[0]) else { return None };
    if q.act == Act::AskIf {
        let whole = ids.len() == 1 && concept == asked_event && !asked_attrs.negative && roles.len() == asked_roles.len()
            && roles.iter().all(|(r, n)| b.node(*n).zip(asked_node(*r)).is_some_and(|(x, k)| same(m, x, q, k)));
        let act = if attrs.negative { Act::Refuse } else { Act::Accept };
        return shapes().into_iter().find(|s| whole && s.act == act).map(|s| s.bare.to_string()).filter(|t| !t.is_empty());
    }
    if attrs.negative {
        return none_word(&b, q, &ids).map(|word| sentence_text(word, false));
    }
    let asks = |r: Role| matches!(asked_node(r), Some(Node::En(Ent::Asked)));
    if legend::name_of(*asked_event) == "Do" && asks(Role::Theme) && concept != asked_event {
        // The deed was asked: the predicate, without the doer and what the question named.
        if ids.len() != 1 || fresh.contains(&Role::Agent) || !roles.iter().any(|(r, _)| *r == Role::Agent) {
            return None;
        }
        let mut less = m.clone();
        if let Some(Node::Ev { roles, .. }) = less.nodes.first_mut() {
            roles.retain(|(r, _)| *r == Role::Agent || fresh.contains(r));
        }
        let mut c = B { m: &less, who }.clause(NodeId(0), false, &shape).ok()?;
        let (person, number) = subject_agreement(&c)?;
        if c.verb.lemma == "be" || c.verb.passive {
            return None;
        }
        c.args.retain(|(f, _)| *f != Function::Subject);
        return Some(sentence_text(&shared_subject_words(&c, &person, &number).ok()?.join(" "), false));
    }
    // One new part, in the role asked (the two sides of "be" may change places).
    let [role] = fresh.as_slice() else { return None };
    if concept != asked_event || !(asks(*role) || legend::name_of(*concept) == "Be") {
        return None;
    }
    let full = if ids.len() == 1 { b.clause(ids[0], false, &shape).ok()? } else { joined::merged(&b, Op::And, &ids, &shape, false).ok()?? };
    let mut less = m.clone();
    if let Some(Node::Ev { roles, .. }) = less.nodes.get_mut(usize::from(ids[0].0)) {
        roles.retain(|(r, _)| r != role);
    }
    let rest = B { m: &less, who }.clause(ids[0], false, &shape).ok()?;
    if rest.verb != full.verb || !rest.args.iter().all(|a| full.args.contains(a)) || !rest.adjuncts.iter().all(|a| full.adjuncts.contains(a)) {
        return None;
    }
    let mut args = full.args.iter().filter(|a| !rest.args.contains(a));
    let mut adjuncts = full.adjuncts.iter().filter(|a| !rest.adjuncts.contains(a));
    let words = match (args.next(), adjuncts.next(), args.next(), adjuncts.next()) {
        (Some((_, Arg::Clause(..) | Arg::Noun(NounGroup { head: NounHead::Pronoun(_), .. }))), ..) => return None,
        (Some((f, a)), None, None, None) => constituent_words(Some(f), a),
        (None, Some((_, a)), None, None) => constituent_words(None, a),
        _ => return None,
    };
    Some(sentence_text(&words.ok()?.join(" "), false))
}
