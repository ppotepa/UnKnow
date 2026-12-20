//! What a living town hashes and saves, and reads back.

use super::*;

impl Living {
    pub fn digest(&self, h: &mut Hash64) {
        h.bytes(b"living").u8(self.adopted as u8).u8(self.last.is_some() as u8).u32(self.last.unwrap_or(0)).u32(self.seen_rev).u32(self.wage_mark as u32);
        h.u32(self.hunger.len() as u32).bytes(&self.hunger);
        for j in &self.job {
            h.u32(j.0);
        }
        h.u32(self.ovens.len() as u32);
        for o in &self.ovens {
            h.u32(o.0);
        }
        h.u32(self.seen.len() as u32);
        for &c in &self.seen {
            h.u32(c);
        }
        h.u32(self.start.len() as u32);
        for &(k, n) in &self.start {
            h.u8(k as u8).u32(n);
        }
        self.things.digest(h);
        self.terrain.digest(h);
        self.ledger.digest(h);
    }

    pub fn encode(&self, out: &mut Vec<u8>) {
        out.push(3);
        out.push(self.last.is_some() as u8);
        out.extend_from_slice(&self.last.unwrap_or(0).to_le_bytes());
        out.extend_from_slice(&self.seen_rev.to_le_bytes());
        out.extend_from_slice(&(self.hunger.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.hunger);
        for j in &self.job {
            out.extend_from_slice(&j.0.to_le_bytes());
        }
        out.extend_from_slice(&(self.ovens.len() as u32).to_le_bytes());
        for o in &self.ovens {
            out.extend_from_slice(&o.0.to_le_bytes());
        }
        out.extend_from_slice(&(self.start.len() as u32).to_le_bytes());
        for &(k, n) in &self.start {
            out.push(k as u8);
            out.extend_from_slice(&n.to_le_bytes());
        }
        out.extend_from_slice(&(self.wage_mark as u32).to_le_bytes());
        out.push(self.adopted as u8);
        out.extend_from_slice(&(self.seen.len() as u32).to_le_bytes());
        for c in &self.seen {
            out.extend_from_slice(&c.to_le_bytes());
        }
        for blob in [blob(|o| self.things.encode(o)), blob(|o| self.terrain.encode(o)), blob(|o| self.ledger.encode(o))] {
            out.extend_from_slice(&(blob.len() as u32).to_le_bytes());
            out.extend_from_slice(&blob);
        }
    }

    pub fn decode(b: &[u8]) -> Option<Living> {
        let mut r = Rd { b, i: 0 };
        // Version 1 had no wage mark: wages then count from the end of the loaded ledger.
        let version = r.u8()?;
        if !(1..=3).contains(&version) {
            return None;
        }
        let has_last = match r.u8()? {
            0 => false,
            1 => true,
            _ => return None,
        };
        let last = r.u32()?;
        let seen_rev = r.u32()?;
        let n = r.u32()? as usize;
        let hunger = r.take(n)?.to_vec();
        let mut job = Vec::new();
        for _ in 0..n {
            job.push(PlaceId(r.u32()?));
        }
        let mut ovens = Vec::new();
        for _ in 0..r.u32()? {
            ovens.push(PlaceId(r.u32()?));
        }
        let mut start = Vec::new();
        for _ in 0..r.u32()? {
            let k = *KINDS.get(r.u8()? as usize)?;
            start.push((k, r.u32()?));
        }
        let mark = if version >= 2 { Some(r.u32()? as usize) } else { None };
        // Before version 3 the society's coins were a second purse: they are taken in at the first settling.
        let (adopted, seen) = if version >= 3 {
            let adopted = match r.u8()? {
                0 => false,
                1 => true,
                _ => return None,
            };
            let mut seen = Vec::new();
            for _ in 0..r.u32()? {
                seen.push(r.u32()?);
            }
            (adopted, seen)
        } else {
            (false, Vec::new())
        };
        let len = r.u32()? as usize;
        let things = Things::decode(r.take(len)?)?;
        let len = r.u32()? as usize;
        let terrain = Terrain::decode(r.take(len)?)?;
        let len = r.u32()? as usize;
        let ledger = Ledger::decode(r.take(len)?)?;
        if r.i != b.len() {
            return None;
        }
        let wage_mark = match mark {
            Some(m) if m <= ledger.entries().len() => m,
            Some(_) => return None,
            None => ledger.entries().len(),
        };
        let l = Living { things, terrain, ledger, last: has_last.then_some(last), hunger, job, ovens, seen_rev, start, wage_mark, adopted, seen, last_report: LivingReport::default(), gone: Vec::new() };
        l.reconcile().ok()?;
        Some(l)
    }
}

pub(super) fn blob(f: impl Fn(&mut Vec<u8>)) -> Vec<u8> {
    let mut v = Vec::new();
    f(&mut v);
    v
}

pub(super) struct Rd<'a> {
    pub(super) b: &'a [u8],
    pub(super) i: usize,
}

impl<'a> Rd<'a> {
    pub(super) fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let s = self.b.get(self.i..self.i.checked_add(n)?)?;
        self.i += n;
        Some(s)
    }
    pub(super) fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    pub(super) fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
}
