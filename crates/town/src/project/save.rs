//! The saved form of the projects: digest, encode and decode.

use super::*;

impl Projects {
    pub fn digest(&self, h: &mut Hash64) {
        let mut b = Vec::new();
        self.encode(&mut b);
        h.bytes(b"projects").u64(b.len() as u64).bytes(&b);
    }

    pub fn encode(&self, out: &mut Vec<u8>) {
        put32(out, self.next);
        out.push(self.last.is_some() as u8);
        put32(out, self.last.unwrap_or(0));
        put32(out, self.declined.len() as u32);
        for &(a, b) in &self.declined {
            put32(out, a);
            put32(out, b);
        }
        put32(out, self.strain.len() as u32);
        for &(a, s) in &self.strain {
            put32(out, a);
            out.push(s);
        }
        put32(out, self.ties.len() as u32);
        for &(a, b, l) in &self.ties {
            put32(out, a.0);
            put32(out, b.0);
            out.push(l as u8);
        }
        put32(out, self.list.len() as u32);
        for p in &self.list {
            put32(out, p.id.0);
            let Kind::Road { from, to } = p.kind;
            out.push(0);
            for q in [from, to] {
                put32(out, q.x as u32);
                put32(out, q.y as u32);
            }
            put32(out, p.proposer.0);
            put32(out, p.plan.len() as u32);
            for q in &p.plan {
                put32(out, q.x as u32);
                put32(out, q.y as u32);
            }
            put32(out, p.done as u32);
            put32(out, p.pledges.len() as u32);
            for pl in &p.pledges {
                put32(out, pl.who.0);
                out.push(pl.labour_days);
                out.push(pl.tool.is_some() as u8);
                put32(out, pl.tool.map_or(0, |t| t.0));
                put32(out, pl.until_day);
                out.push(pl.kept_days);
            }
            match p.state {
                State::Proposed => out.push(0),
                State::Gathering => out.push(1),
                State::Working => out.push(2),
                State::Stalled(s) => {
                    out.push(3);
                    match s {
                        Stall::NoTool(k) => out.extend_from_slice(&[0, (k == Tool::Axe) as u8]),
                        Stall::NoWorkers => out.push(1),
                        Stall::Hungry => out.push(2),
                        Stall::Blocked => out.push(3),
                    }
                }
                State::Done => out.push(4),
                State::Abandoned(w) => out.extend_from_slice(&[5, w as u8]),
            }
            put32(out, p.since_day);
            put32(out, p.causes.len() as u32);
            for &c in &p.causes {
                out.extend_from_slice(&c.to_le_bytes());
            }
            put32(out, p.loans.len() as u32);
            for l in &p.loans {
                put32(out, l.thing.0);
                put32(out, l.owner.0);
                put32(out, l.borrower.0);
            }
        }
    }

    /// Reads what `encode` wrote. Anything malformed gives `None`.
    pub fn decode(b: &[u8]) -> Option<Projects> {
        let mut r = Rd { b, at: 0 };
        let next = r.u32()?;
        let has_last = r.u8()? != 0;
        let last = r.u32()?;
        let mut declined = Vec::new();
        for _ in 0..r.u32()? {
            declined.push((r.u32()?, r.u32()?));
        }
        let mut strain = Vec::new();
        for _ in 0..r.u32()? {
            strain.push((r.u32()?, r.u8()?));
        }
        let mut ties = Vec::new();
        for _ in 0..r.u32()? {
            ties.push((PersonId(r.u32()?), PersonId(r.u32()?), r.u8()? as i8));
        }
        let mut list = Vec::new();
        for _ in 0..r.u32()? {
            let id = ProjectId(r.u32()?);
            if r.u8()? != 0 {
                return None;
            }
            let (from, to) = (r.pos()?, r.pos()?);
            let proposer = PersonId(r.u32()?);
            let mut plan = Vec::new();
            for _ in 0..r.u32()? {
                plan.push(r.pos()?);
            }
            let done = r.u32()? as usize;
            if done > plan.len() {
                return None;
            }
            let mut pledges = Vec::new();
            for _ in 0..r.u32()? {
                let who = PersonId(r.u32()?);
                let labour_days = r.u8()?;
                let has = r.u8()? != 0;
                let t = r.u32()?;
                pledges.push(Pledge { who, labour_days, tool: has.then_some(ThingId(t)), until_day: r.u32()?, kept_days: r.u8()? });
            }
            let state = match r.u8()? {
                0 => State::Proposed,
                1 => State::Gathering,
                2 => State::Working,
                3 => State::Stalled(match r.u8()? {
                    0 => Stall::NoTool(if r.u8()? == 1 { Tool::Axe } else { Tool::Spade }),
                    1 => Stall::NoWorkers,
                    2 => Stall::Hungry,
                    3 => Stall::Blocked,
                    _ => return None,
                }),
                4 => State::Done,
                5 => State::Abandoned(match r.u8()? {
                    0 => Why::NoSupport,
                    1 => Why::StalledTooLong,
                    2 => Why::NotNeeded,
                    _ => return None,
                }),
                _ => return None,
            };
            let since_day = r.u32()?;
            let mut causes = Vec::new();
            for _ in 0..r.u32()? {
                causes.push(u64::from_le_bytes(r.take(8)?.try_into().ok()?));
            }
            let mut loans = Vec::new();
            for _ in 0..r.u32()? {
                loans.push(Loan { thing: ThingId(r.u32()?), owner: PersonId(r.u32()?), borrower: PersonId(r.u32()?) });
            }
            list.push(Project { id, kind: Kind::Road { from, to }, proposer, plan, done, pledges, loans, state, since_day, causes });
        }
        if r.at != b.len() {
            return None;
        }
        Some(Projects { list, next, last: has_last.then_some(last), declined, strain, ties, norms: Default::default() })
    }
}

pub(super) fn put32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

pub(super) struct Rd<'a> {
    b: &'a [u8],
    at: usize,
}

impl Rd<'_> {
    pub(super) fn take(&mut self, n: usize) -> Option<&[u8]> {
        let s = self.b.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(s)
    }

    pub(super) fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }

    pub(super) fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }

    pub(super) fn pos(&mut self) -> Option<Pos> {
        Some(Pos::new(self.u32()? as i32, self.u32()? as i32))
    }
}
