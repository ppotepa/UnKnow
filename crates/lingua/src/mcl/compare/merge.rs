//! The merger of two messages.

use super::*;

/// Both messages with their names in one table (the names of `a`, then those of `b` not in `a`).
pub(super) fn unify(a: &Message, b: &Message) -> Option<(Message, Message)> {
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

impl<'a> Merger<'a> {
    pub(super) fn slot(&mut self) -> Option<usize> {
        if self.out.len() >= 64 {
            return None;
        }
        self.out.push(Node::Nx { start: 0, len: 0 });
        Some(self.out.len() - 1)
    }

    pub(super) fn copy(&mut self, side_a: bool, id: NodeId, d: u8) -> Option<NodeId> {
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

    pub(super) fn merge(&mut self, ia: NodeId, ib: NodeId, role: Option<Role>, d: u8) -> Option<NodeId> {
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
