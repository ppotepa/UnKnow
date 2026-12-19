//! Comparing messages: covering, merging and contradicting (the frame's rules, over MCL).
//!
//! A message covers another when it says the same with equal or more detail: the more exact
//! message covers its blurrings. They must have the same act and certainty (a guess never
//! covers a fact). An exact id covers any description of its kind, as the kind of an id is not
//! known here. The ranks of the frame's times and places ride on descriptions (see
//! `frame_conv`); the role they sit in tells how to compare them.

use super::ladder::{cn, class, generalises, is_name, person_class, thing_class};
use super::legend::Class;
use super::*;

/// A frame's time as it rides in MCL: a day number, about a day, lately, long ago, unknown.
#[derive(Clone, Copy, PartialEq, Eq)]
enum T {
    Day(u32),
    About(u32),
    Lately,
    LongAgo,
    Unk,
}

impl T {
    fn rank(self) -> u8 {
        match self {
            T::Unk => 0,
            T::LongAgo => 1,
            T::Lately => 2,
            T::About(_) => 3,
            T::Day(_) => 4,
        }
    }
}

/// A frame's place as it rides in MCL.
#[derive(Clone, Copy)]
enum P {
    Unk,
    Outside,
    InTown,
    Wild(u16),
    Near(NodeId),
    At(NodeId),
}

struct Cx<'a> {
    a: &'a Message,
    b: &'a Message,
}

fn bare(concept: Concept, count: Option<u16>, q: &[Concept], of: Option<NodeId>, name: &str) -> bool {
    is_name(concept, name) && count.is_none() && q.is_empty() && of.is_none()
}

fn subset(small: &[Concept], big: &[Concept]) -> bool {
    small.iter().all(|c| big.contains(c))
}

fn attrs_cover(a: &Attrs, b: &Attrs) -> bool {
    let tense = match (a.tense, b.tense) {
        (_, None) => true,
        (Some((t, d)), Some((u, e))) => t == u && (e.is_none() || d == e),
        (None, Some(_)) => false,
    };
    tense
        && (b.aspect.is_none() || a.aspect == b.aspect)
        && a.negative == b.negative
        && a.modality == b.modality
}

fn source_covers(a: &Source, b: &Source) -> bool {
    match (a, b) {
        (_, Source::None) => true,
        (x, y) if x == y => true,
        (Source::None, _) => false,
        (_, Source::Rumour) => true,
        (_, Source::Told(Ent::Unknown)) => !matches!(a, Source::Rumour),
        _ => false,
    }
}

impl<'a> Cx<'a> {
    fn get(&self, side_a: bool, id: NodeId) -> Option<&'a Node> {
        let m = if side_a { self.a } else { self.b };
        m.nodes.get(id.0 as usize)
    }

    fn tclass(&self, side_a: bool, id: NodeId) -> Option<T> {
        match self.get(side_a, id)? {
            Node::Nu { n, coins: false } => Some(T::Day(*n)),
            Node::En(Ent::Unknown) => Some(T::Unk),
            Node::En(Ent::Desc { concept, count, qualities, of: None, .. }) if is_name(*concept, "Day") => {
                match (count, qualities.as_slice()) {
                    (Some(c), []) => Some(T::About(u32::from(*c))),
                    (None, [q]) if *q == cn("Near") => Some(T::Lately),
                    (None, [q]) if *q == cn("Far") => Some(T::LongAgo),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn pclass(&self, side_a: bool, id: NodeId) -> Option<P> {
        match self.get(side_a, id)? {
            Node::En(Ent::Unknown) => Some(P::Unk),
            Node::En(Ent::Place(_)) => Some(P::At(id)),
            Node::En(Ent::Desc { concept, count, qualities, of, .. }) => {
                if bare(*concept, *count, qualities, *of, "Town") {
                    Some(P::InTown)
                } else if is_name(*concept, "Place") {
                    match (count, qualities.as_slice(), of) {
                        (None, [q], None) if *q == cn("Far") => Some(P::Outside),
                        (Some(n), [q], None) if *q == cn("Far") => Some(P::Wild(*n)),
                        (None, [q], Some(x)) if *q == cn("Near") => Some(P::Near(*x)),
                        _ => None,
                    }
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Whether the node of `a` covers the node of `b`, held in this role of an event.
    fn node(&self, ia: NodeId, ib: NodeId, role: Option<Role>, d: u8) -> bool {
        if d > 8 {
            return false;
        }
        let (Some(na), Some(nb)) = (self.get(true, ia), self.get(false, ib)) else { return false };
        match role {
            Some(Role::Time) => {
                if let (Some(x), Some(y)) = (self.tclass(true, ia), self.tclass(false, ib)) {
                    return match (x, y) {
                        (_, T::Unk) => true,
                        (T::Day(d), T::About(c)) => d.abs_diff(c) <= 3,
                        (s, T::Lately | T::LongAgo) => s.rank() >= y.rank(),
                        (s, o) => s == o,
                    };
                }
            }
            Some(Role::Place) => {
                if let (Some(x), Some(y)) = (self.pclass(true, ia), self.pclass(false, ib)) {
                    return match (x, y) {
                        (_, P::Unk) => true,
                        (P::At(p), P::Near(q)) => self.node(p, q, None, d + 1),
                        (P::Near(p), P::Near(q)) => self.node(p, q, None, d + 1),
                        (P::At(_) | P::Near(_), P::InTown) => true,
                        (P::Wild(_), P::Outside) => true,
                        (P::At(p), P::At(q)) => self.node(p, q, None, d + 1),
                        (P::InTown, P::InTown) | (P::Outside, P::Outside) => true,
                        (P::Wild(n), P::Wild(m)) => n == m,
                        _ => false,
                    };
                }
            }
            _ => {}
        }
        match (na, nb) {
            (Node::En(a), Node::En(b)) => self.ent(ia, a, b, d),
            (_, Node::En(Ent::Unknown)) => true,
            (_, Node::Nx { .. }) => true,
            (Node::Nx { .. }, _) => false,
            (Node::Nu { n: x, coins: c }, Node::Nu { n: y, coins: e }) => x == y && c == e,
            (Node::Nu { n, coins: false }, Node::En(Ent::Desc { concept, count: Some(c), qualities, of: None, .. }))
                if is_name(*concept, "Day") && qualities.is_empty() =>
            {
                n.abs_diff(u32::from(*c)) <= 3
            }
            (Node::Ev { .. }, Node::Ev { .. }) => self.ev(na, nb, d),
            (Node::Op { op: oa, args: aa }, Node::Op { op: ob, args: ab }) => {
                if oa != ob || aa.len() != ab.len() {
                    return false;
                }
                if matches!(oa, Op::And | Op::Or) {
                    let mut used = vec![false; aa.len()];
                    self.matching(aa, ab, 0, &mut used, d)
                } else {
                    aa.iter().zip(ab).all(|(x, y)| self.node(*x, *y, None, d + 1))
                }
            }
            _ => false,
        }
    }

    fn matching(&self, aa: &[NodeId], ab: &[NodeId], k: usize, used: &mut Vec<bool>, d: u8) -> bool {
        if k == ab.len() {
            return true;
        }
        for i in 0..aa.len() {
            if !used[i] && self.node(aa[i], ab[k], None, d + 1) {
                used[i] = true;
                if self.matching(aa, ab, k + 1, used, d) {
                    return true;
                }
                used[i] = false;
            }
        }
        false
    }

    fn ev(&self, na: &Node, nb: &Node, d: u8) -> bool {
        let (Node::Ev { concept: ca, roles: ra, attrs: aa }, Node::Ev { concept: cb, roles: rb, attrs: ab }) = (na, nb)
        else {
            return false;
        };
        if ca != cb && !is_name(*cb, "Do") {
            return false;
        }
        if !attrs_cover(aa, ab) {
            return false;
        }
        rb.iter().all(|(r, ib)| match ra.iter().find(|(x, _)| x == r) {
            Some((_, ia)) => self.node(*ia, *ib, Some(*r), d + 1),
            None => matches!(self.b.nodes.get(ib.0 as usize), Some(Node::En(Ent::Unknown))),
        })
    }

    fn ent(&self, ia: NodeId, ea: &Ent, eb: &Ent, d: u8) -> bool {
        match (ea, eb) {
            (a, Ent::Unknown) => !matches!(a, Ent::Asked),
            (a, Ent::Asked) => matches!(a, Ent::Asked),
            (Ent::Asked | Ent::Unknown, _) => false,
            (_, Ent::Desc { concept, count, qualities, of, .. }) if bare(*concept, *count, qualities, *of, "Thing") => {
                true
            }
            (Ent::Record(x), Ent::Record(y)) => x == y,
            (Ent::Person(x), Ent::Person(y)) => x == y,
            (Ent::Place(x), Ent::Place(y)) | (Ent::Thing(x), Ent::Thing(y)) => x == y,
            (Ent::Speaker, Ent::Speaker) | (Ent::Addressee, Ent::Addressee) => true,
            (Ent::Kind(x), Ent::Kind(y)) => x == y,
            (Ent::Canon(x), Ent::Canon(y)) => x == y,
            (Ent::Entry(x), Ent::Entry(y)) => x == y,
            (Ent::Name(i), Ent::Name(j)) => {
                matches!((self.a.names.get(*i as usize), self.b.names.get(*j as usize)), (Some(x), Some(y)) if x == y)
            }
            (Ent::Desc { .. }, Ent::Desc { .. }) => self.desc(ea, eb, d),
            (_, Ent::Desc { concept, qualities, of, .. }) => {
                let kind_ok = match ea {
                    Ent::Person(_) | Ent::Speaker | Ent::Addressee | Ent::Name(_) => person_class(*concept),
                    Ent::Place(_) => class(*concept) == Some(Class::Place),
                    Ent::Thing(_) => thing_class(*concept),
                    Ent::Record(_) => !matches!(class(*concept), Some(Class::Event) | None),
                    _ => false,
                };
                if !kind_ok || qualities.contains(&cn("Far")) {
                    return false;
                }
                match of {
                    None => true,
                    Some(x) if qualities.contains(&cn("Near")) => self.node(ia, *x, None, d + 1),
                    Some(_) => true,
                }
            }
            _ => false,
        }
    }

    fn desc(&self, ea: &Ent, eb: &Ent, d: u8) -> bool {
        let (Ent::Desc { concept: ac, count: an, qualities: aq, of: ao, .. }, Ent::Desc { concept: bc, count: bn, qualities: bq, of: bo, .. }) =
            (ea, eb)
        else {
            return false;
        };
        if class(*ac) == Some(Class::Animal) && class(*bc) == Some(Class::Animal) {
            // The code of an animal rides in its count; a count of 0 is "some animal".
            return *bn == Some(0) || (ac == bc && an == bn && subset(bq, aq));
        }
        if is_name(*bc, "Town")
            && bn.is_none()
            && bq.is_empty()
            && bo.is_none()
            && is_name(*ac, "Place")
            && aq.contains(&cn("Near"))
            && ao.is_some()
        {
            return true;
        }
        generalises(*bc, *ac)
            && (bn.is_none() || an == bn)
            && subset(bq, aq)
            && match (bo, ao) {
                (None, _) => true,
                (Some(x), Some(y)) => self.node(*y, *x, None, d + 1),
                (Some(_), None) => false,
            }
    }

    fn header(&self) -> bool {
        let (a, b) = (self.a, self.b);
        let hdr = |x: &Ent, y: &Ent| matches!(y, Ent::Unknown) || self.ent_eq(x, y);
        a.act == b.act
            && a.certainty == b.certainty
            && hdr(&a.speaker, &b.speaker)
            && hdr(&a.addressee, &b.addressee)
            && source_covers(&a.source, &b.source)
    }

    fn ent_eq(&self, x: &Ent, y: &Ent) -> bool {
        match (x, y) {
            (Ent::Name(i), Ent::Name(j)) => {
                matches!((self.a.names.get(*i as usize), self.b.names.get(*j as usize)), (Some(p), Some(q)) if p == q)
            }
            _ => x == y,
        }
    }
}

// ----------------------------------------------------------------------------- merging

fn merge_attrs(a: &Attrs, b: &Attrs) -> Option<Attrs> {
    let tense = match (a.tense, b.tense) {
        (x, None) | (None, x) => x,
        (Some((t, d)), Some((u, e))) if t == u && (d.is_none() || e.is_none() || d == e) => Some((t, d.or(e))),
        _ => return None,
    };
    let aspect = match (a.aspect, b.aspect) {
        (x, None) | (None, x) => x,
        (x, y) if x == y => x,
        _ => return None,
    };
    if a.negative != b.negative || a.modality != b.modality {
        return None;
    }
    Some(Attrs { tense, aspect, negative: a.negative, modality: a.modality })
}

struct Merger<'a> {
    cx: Cx<'a>,
    out: Vec<Node>,
}

impl<'a> Merger<'a> {
    fn slot(&mut self) -> Option<usize> {
        if self.out.len() >= 64 {
            return None;
        }
        self.out.push(Node::Nx { start: 0, len: 0 });
        Some(self.out.len() - 1)
    }

    fn copy(&mut self, side_a: bool, id: NodeId, d: u8) -> Option<NodeId> {
        if d > 8 {
            return None;
        }
        let n = self.cx.get(side_a, id)?.clone();
        let at = self.slot()?;
        let new = match n {
            Node::Ev { concept, roles, attrs } => {
                let mut r = Vec::new();
                for (role, c) in roles {
                    r.push((role, self.copy(side_a, c, d + 1)?));
                }
                Node::Ev { concept, roles: r, attrs }
            }
            Node::Op { op, args } => {
                let mut r = Vec::new();
                for c in args {
                    r.push(self.copy(side_a, c, d + 1)?);
                }
                Node::Op { op, args: r }
            }
            Node::En(Ent::Desc { concept, count, qualities, of, given }) => {
                let of = match of {
                    Some(o) => Some(self.copy(side_a, o, d + 1)?),
                    None => None,
                };
                Node::En(Ent::Desc { concept, count, qualities, of, given })
            }
            other => other,
        };
        self.out[at] = new;
        Some(NodeId(at as u8))
    }

    fn merge(&mut self, ia: NodeId, ib: NodeId, role: Option<Role>, d: u8) -> Option<NodeId> {
        if d > 8 {
            return None;
        }
        if self.cx.node(ia, ib, role, 0) {
            return self.copy(true, ia, d);
        }
        let rev = Cx { a: self.cx.b, b: self.cx.a };
        if rev.node(ib, ia, role, 0) {
            return self.copy(false, ib, d);
        }
        let (na, nb) = (self.cx.get(true, ia)?.clone(), self.cx.get(false, ib)?.clone());
        let at = self.slot()?;
        let new = match (na, nb) {
            (Node::Ev { concept: ca, roles: ra, attrs: aa }, Node::Ev { concept: cb, roles: rb, attrs: ab }) if ca == cb => {
                let attrs = merge_attrs(&aa, &ab)?;
                let mut roles = Vec::new();
                for r in Role::ALL {
                    let x = ra.iter().find(|(k, _)| *k == r).map(|(_, i)| *i);
                    let y = rb.iter().find(|(k, _)| *k == r).map(|(_, i)| *i);
                    match (x, y) {
                        (Some(x), Some(y)) => roles.push((r, self.merge(x, y, Some(r), d + 1)?)),
                        (Some(x), None) => roles.push((r, self.copy(true, x, d + 1)?)),
                        (None, Some(y)) => roles.push((r, self.copy(false, y, d + 1)?)),
                        (None, None) => {}
                    }
                }
                Node::Ev { concept: ca, roles, attrs }
            }
            (Node::Op { op: oa, args: aa }, Node::Op { op: ob, args: ab }) if oa == ob && aa.len() == ab.len() => {
                let mut args = Vec::new();
                if matches!(oa, Op::And | Op::Or) {
                    let mut used = vec![false; ab.len()];
                    for x in &aa {
                        let mut found = None;
                        for (k, y) in ab.iter().enumerate() {
                            if used[k] {
                                continue;
                            }
                            let keep = self.out.len();
                            if let Some(n) = self.merge(*x, *y, None, d + 1) {
                                found = Some((k, n));
                                break;
                            }
                            self.out.truncate(keep);
                        }
                        let (k, n) = found?;
                        used[k] = true;
                        args.push(n);
                    }
                } else {
                    for (x, y) in aa.iter().zip(&ab) {
                        args.push(self.merge(*x, *y, None, d + 1)?);
                    }
                }
                Node::Op { op: oa, args }
            }
            _ => return None,
        };
        self.out[at] = new;
        Some(NodeId(at as u8))
    }
}

/// Both messages with their names in one table (the names of `a`, then those of `b` not in `a`).
fn unify(a: &Message, b: &Message) -> Option<(Message, Message)> {
    let mut names = a.names.clone();
    let mut map = Vec::new();
    for n in &b.names {
        let k = match names.iter().position(|x| x == n) {
            Some(k) => k,
            None => {
                names.push(n.clone());
                names.len() - 1
            }
        };
        map.push(u8::try_from(k).ok()?);
    }
    if names.len() > MAX_NAMES {
        return None;
    }
    let fix = |e: &mut Ent| {
        if let Ent::Name(k) = e {
            *k = map.get(*k as usize).copied().unwrap_or(*k);
        }
    };
    let (mut x, mut y) = (a.clone(), b.clone());
    x.names = names.clone();
    y.names = names;
    fix(&mut y.speaker);
    fix(&mut y.addressee);
    if let Source::Told(e) = &mut y.source {
        fix(e);
    }
    for n in &mut y.nodes {
        if let Node::En(e) = n {
            fix(e);
        }
    }
    Some((x, y))
}

// ----------------------------------------------------------------------------- contradicting

fn assertive(m: &Message) -> bool {
    matches!(m.act, Act::Assert | Act::Announce) && matches!(m.certainty, Certainty::Sure | Certainty::Think | Certainty::Heard)
}

/// The event the message asserts or denies at its root, with whether it is denied.
fn polarity(m: &Message) -> Option<(NodeId, bool)> {
    let attrs_of = |id: NodeId| match m.nodes.get(id.0 as usize) {
        Some(Node::Ev { attrs, .. }) => Some(*attrs),
        _ => None,
    };
    match m.nodes.first()? {
        Node::Ev { attrs, .. } if attrs.modality == Modality::None => Some((NodeId(0), attrs.negative)),
        Node::Op { op: Op::Not, args } if args.len() == 1 => {
            let a = attrs_of(args[0])?;
            (a.modality == Modality::None).then_some((args[0], !a.negative))
        }
        _ => None,
    }
}

fn exact(m: &Message, id: NodeId) -> bool {
    match m.nodes.get(id.0 as usize) {
        Some(Node::En(Ent::Person(_) | Ent::Place(_) | Ent::Thing(_) | Ent::Record(_))) => true,
        Some(Node::En(Ent::Desc { concept, count, .. })) => class(*concept) == Some(Class::Animal) && *count != Some(0),
        _ => false,
    }
}

fn role_of(m: &Message, ev: NodeId, r: Role) -> Option<NodeId> {
    match m.nodes.get(ev.0 as usize)? {
        Node::Ev { roles, .. } => roles.iter().find(|(k, _)| *k == r).map(|(_, i)| *i),
        _ => None,
    }
}

fn concept_of(m: &Message, ev: NodeId) -> Option<Concept> {
    match m.nodes.get(ev.0 as usize)? {
        Node::Ev { concept, .. } => Some(*concept),
        _ => None,
    }
}

/// (key role, the role that can have one exact value only) for the concepts that allow one.
fn rival_roles(c: Concept) -> Option<(Role, Role, bool)> {
    match legend::name_of(c) {
        "Kill" => Some((Role::Patient, Role::Agent, false)),
        "Be" => Some((Role::Theme, Role::Place, true)),
        "Live" | "Stay" => Some((Role::Agent, Role::Place, true)),
        "Cost" => Some((Role::Theme, Role::Amount, true)),
        _ => None,
    }
}

impl Message {
    /// True when this message says no more than `o` and agrees with it, that is, `o` is this
    /// message or says less of it: the more exact message covers its blurrings. The act and the
    /// certainty must be the same. (The packet words it the other way round; the frame's tests
    /// and `blur` have it this way.)
    pub fn covers(&self, o: &Message) -> bool {
        let cx = Cx { a: self, b: o };
        cx.header() && cx.node(NodeId(0), NodeId(0), None, 0)
    }

    /// The more exact of two compatible messages, part by part; none when they conflict (a
    /// different act, certainty or concept, two exact values that differ, opposite polarity).
    pub fn merge(&self, o: &Message) -> Option<Message> {
        if self.contradicts(o) || self.act != o.act || self.certainty != o.certainty {
            return None;
        }
        let (a, b) = unify(self, o)?;
        let cx = Cx { a: &a, b: &b };
        let pick = |x: &Ent, y: &Ent| -> Option<Ent> {
            if matches!(y, Ent::Unknown) || x == y {
                Some(x.clone())
            } else if matches!(x, Ent::Unknown) {
                Some(y.clone())
            } else {
                None
            }
        };
        let source = if source_covers(&a.source, &b.source) {
            a.source.clone()
        } else if source_covers(&b.source, &a.source) {
            b.source.clone()
        } else {
            return None;
        };
        let speaker = pick(&a.speaker, &b.speaker)?;
        let addressee = pick(&a.addressee, &b.addressee)?;
        let mut mg = Merger { cx, out: Vec::new() };
        mg.merge(NodeId(0), NodeId(0), None, 0)?;
        let m = Message {
            act: a.act,
            speaker,
            addressee,
            certainty: a.certainty,
            source,
            nodes: mg.out,
            names: a.names.clone(),
        }
        .canonical();
        m.validate().ok().map(|()| m)
    }

    /// True when the two cannot both be so. Only messages that assert (Assert or Announce, held
    /// as sure, thought or heard) contradict, and only two cases do: one denies the other's
    /// event and the denied event is no more exact than the asserted one; or both assert the
    /// same event and a role that has one exact value takes two (two killers of one victim, a
    /// person in two places, two prices) while the roles that key it are the same exact ones.
    pub fn contradicts(&self, o: &Message) -> bool {
        if !assertive(self) || !assertive(o) {
            return false;
        }
        let (Some((ea, na)), Some((eb, nb))) = (polarity(self), polarity(o)) else { return false };
        let (Some(ca), Some(cb)) = (concept_of(self, ea), concept_of(o, eb)) else { return false };
        if ca != cb {
            return false;
        }
        let Some((a, b)) = unify(self, o) else { return false };
        if na != nb {
            let (pos, pi, neg, ni) = if na { (&b, eb, &a, ea) } else { (&a, ea, &b, eb) };
            let mut neg = neg.clone();
            if let Some(Node::Ev { attrs, .. }) = neg.nodes.get_mut(ni.0 as usize) {
                attrs.negative = false;
            }
            let mut pos = pos.clone();
            if let Some(Node::Ev { attrs, .. }) = pos.nodes.get_mut(pi.0 as usize) {
                attrs.negative = false;
            }
            return Cx { a: &pos, b: &neg }.node(pi, ni, None, 0);
        }
        if na {
            return false;
        }
        let Some((key, uniq, timed)) = rival_roles(ca) else { return false };
        let (Some(ka), Some(kb)) = (role_of(&a, ea, key), role_of(&b, eb, key)) else { return false };
        let (Some(ua), Some(ub)) = (role_of(&a, ea, uniq), role_of(&b, eb, uniq)) else { return false };
        let value = |m: &Message, id: NodeId| exact(m, id) || matches!(m.nodes.get(id.0 as usize), Some(Node::Nu { .. }));
        if !exact(&a, ka) || !exact(&b, kb) || !value(&a, ua) || !value(&b, ub) {
            return false;
        }
        let same = |x: Option<&Node>, y: Option<&Node>| x == y;
        if !same(a.nodes.get(ka.0 as usize), b.nodes.get(kb.0 as usize)) {
            return false;
        }
        if same(a.nodes.get(ua.0 as usize), b.nodes.get(ub.0 as usize)) {
            return false;
        }
        if timed {
            let (xa, xb) = (&a.nodes[ea.0 as usize], &b.nodes[eb.0 as usize]);
            let (Node::Ev { attrs: pa, .. }, Node::Ev { attrs: pb, .. }) = (xa, xb) else { return false };
            if pa.tense != pb.tense {
                return false;
            }
            let ta = role_of(&a, ea, Role::Time).and_then(|i| a.nodes.get(i.0 as usize));
            let tb = role_of(&b, eb, Role::Time).and_then(|i| b.nodes.get(i.0 as usize));
            if ta != tb {
                return false;
            }
        }
        true
    }
}
