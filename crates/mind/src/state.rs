//! Private per-person state and its byte format.

use crate::learn::Prediction;
use crate::topo::{Module, Topology, STREAM};
use kernel::{draw, Fx, Hash64};

/// Identifies one mind.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct MindId(pub u32);

/// Why decoding failed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bad {
    /// The input ended early.
    Short,
    /// The format version is not this one.
    Version,
    /// A value is out of range, unsorted, or bytes remain.
    Corrupt,
}

/// The current byte-format version.
pub const VERSION: u16 = 1;
/// Credited outcome ids kept; the oldest is evicted first.
pub const CREDITED_MAX: usize = 64;
/// Pending predictions kept; the oldest is evicted first.
pub const PENDING_MAX: usize = 32;
/// Features kept per prediction.
pub const FEATURES_MAX: usize = 32;
/// Entries kept in the eligibility trace.
pub const TRACE_MAX: usize = 64;
/// Largest magnitude of a readout delta.
pub const DELTA_MAX: Fx = Fx(1 << 15);

/// One person's mind: activations plus learned readout deltas and learning bookkeeping.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MindState {
    /// Activations, one per unit, within -1..=1.
    pub h: Vec<Fx>,
    /// The most active Attention unit, if any is positive.
    pub focus: Option<u32>,
    /// Byte-format version.
    pub version: u16,
    pub(crate) delta: Vec<(u32, Fx)>,
    pub(crate) trace: Vec<(u32, Fx)>,
    pub(crate) pending: Vec<Prediction>,
    pub(crate) credited: Vec<u64>,
    pub(crate) evicted: u32,
    pub(crate) updates: u32,
}

impl MindState {
    /// A fresh mind: small activations that differ per person, no learning yet.
    pub fn new(t: &Topology, seed: u64, who: MindId) -> MindState {
        let h = (0..t.units())
            .map(|u| Fx(((draw(seed, STREAM, 10, who.0 as u64, u as u64) >> 48) as i32 - 32768) >> 4))
            .collect();
        MindState {
            h,
            focus: None,
            version: VERSION,
            delta: Vec::new(),
            trace: Vec::new(),
            pending: Vec::new(),
            credited: Vec::new(),
            evicted: 0,
            updates: 0,
        }
    }

    /// Readout deltas, sorted by readout index.
    pub fn deltas(&self) -> &[(u32, Fx)] {
        &self.delta
    }

    /// The eligibility trace, sorted by readout index.
    pub fn trace(&self) -> &[(u32, Fx)] {
        &self.trace
    }

    /// Number of predictions waiting for an outcome.
    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }

    /// Outcome ids credited, oldest first (bounded).
    pub fn credited(&self) -> &[u64] {
        &self.credited
    }

    /// How many credited ids were evicted to stay within the bound.
    pub fn credited_evicted(&self) -> u32 {
        self.evicted
    }

    /// How many updates changed parameters.
    pub fn updates(&self) -> u32 {
        self.updates
    }

    /// Appends the state in a fixed little-endian format.
    pub fn encode(&self, out: &mut Vec<u8>) {
        out.extend(self.version.to_le_bytes());
        out.extend((self.h.len() as u16).to_le_bytes());
        for v in &self.h {
            out.extend(v.0.to_le_bytes());
        }
        match self.focus {
            Some(f) => {
                out.push(1);
                out.extend(f.to_le_bytes());
            }
            None => out.push(0),
        }
        for list in [&self.delta, &self.trace] {
            out.extend((list.len() as u32).to_le_bytes());
            for (i, v) in list.iter() {
                out.extend(i.to_le_bytes());
                out.extend(v.0.to_le_bytes());
            }
        }
        out.extend((self.pending.len() as u16).to_le_bytes());
        for p in &self.pending {
            out.extend(p.decision.to_le_bytes());
            out.extend(p.output.to_le_bytes());
            out.extend(p.expect.0.to_le_bytes());
            out.extend(p.expires.to_le_bytes());
            out.extend((p.features.len() as u16).to_le_bytes());
            for (i, v) in &p.features {
                out.extend(i.to_le_bytes());
                out.extend(v.0.to_le_bytes());
            }
        }
        out.extend((self.credited.len() as u16).to_le_bytes());
        for c in &self.credited {
            out.extend(c.to_le_bytes());
        }
        out.extend(self.evicted.to_le_bytes());
        out.extend(self.updates.to_le_bytes());
    }

    /// Reads a state written by `encode`.
    pub fn decode(b: &[u8]) -> Result<MindState, Bad> {
        let mut r = Reader { b };
        if r.u16()? != VERSION {
            return Err(Bad::Version);
        }
        let n = r.u16()? as usize;
        r.need(n, 4)?;
        let mut h = Vec::with_capacity(n);
        for _ in 0..n {
            let v = Fx(r.i32()?);
            if v.abs() > Fx::ONE {
                return Err(Bad::Corrupt);
            }
            h.push(v);
        }
        let focus = match r.u8()? {
            0 => None,
            1 => {
                let f = r.u32()?;
                if f as usize >= n {
                    return Err(Bad::Corrupt);
                }
                Some(f)
            }
            _ => return Err(Bad::Corrupt),
        };
        let delta = r.pairs(DELTA_MAX, usize::MAX)?;
        let trace = r.pairs(Fx::ONE, TRACE_MAX)?;
        let np = r.u16()? as usize;
        if np > PENDING_MAX {
            return Err(Bad::Corrupt);
        }
        r.need(np, 22)?;
        let mut pending = Vec::with_capacity(np);
        for _ in 0..np {
            let decision = r.u64()?;
            let output = r.u16()?;
            let expect = Fx(r.i32()?);
            let expires = r.u32()?;
            let nf = r.u16()? as usize;
            if nf > FEATURES_MAX {
                return Err(Bad::Corrupt);
            }
            r.need(nf, 8)?;
            let mut features = Vec::with_capacity(nf);
            for _ in 0..nf {
                features.push((r.u32()?, Fx(r.i32()?)));
            }
            pending.push(Prediction { decision, output, expect, features, expires });
        }
        let nc = r.u16()? as usize;
        if nc > CREDITED_MAX {
            return Err(Bad::Corrupt);
        }
        r.need(nc, 8)?;
        let mut credited = Vec::with_capacity(nc);
        for _ in 0..nc {
            credited.push(r.u64()?);
        }
        let evicted = r.u32()?;
        let updates = r.u32()?;
        if !r.b.is_empty() {
            return Err(Bad::Corrupt);
        }
        Ok(MindState { h, focus, version: VERSION, delta, trace, pending, credited, evicted, updates })
    }

    /// Reads a stored mind and checks that its indices belong to this topology.
    pub fn decode_for(b: &[u8], topology: &Topology) -> Result<MindState, Bad> {
        let state = Self::decode(b)?;
        let outputs = usize::from(topology.profile().outputs);
        let weights = outputs * topology.range(Module::Executive).len();
        let fits = |(index, _): &(u32, Fx)| (*index as usize) < weights;
        if state.h.len() != topology.units()
            || !state.delta.iter().all(fits)
            || !state.trace.iter().all(fits)
            || state.pending.iter().any(|p| usize::from(p.output) >= outputs || !p.features.iter().all(fits))
        {
            return Err(Bad::Corrupt);
        }
        Ok(state)
    }

    /// Feeds the whole state, in its encoded form, to a hasher.
    pub fn digest(&self, h: &mut Hash64) {
        let mut v = Vec::new();
        self.encode(&mut v);
        h.u32(v.len() as u32).bytes(&v);
    }
}

struct Reader<'a> {
    b: &'a [u8],
}

impl Reader<'_> {
    fn take(&mut self, n: usize) -> Result<&[u8], Bad> {
        if self.b.len() < n {
            return Err(Bad::Short);
        }
        let (a, rest) = self.b.split_at(n);
        self.b = rest;
        Ok(a)
    }

    /// Fails with `Short` if `count` items of `size` bytes cannot fit in what is left.
    fn need(&self, count: usize, size: usize) -> Result<(), Bad> {
        if count.saturating_mul(size) > self.b.len() {
            Err(Bad::Short)
        } else {
            Ok(())
        }
    }

    fn u8(&mut self) -> Result<u8, Bad> {
        Ok(self.take(1)?[0])
    }

    fn u16(&mut self) -> Result<u16, Bad> {
        Ok(u16::from_le_bytes(self.take(2)?.try_into().unwrap()))
    }

    fn u32(&mut self) -> Result<u32, Bad> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn i32(&mut self) -> Result<i32, Bad> {
        Ok(i32::from_le_bytes(self.take(4)?.try_into().unwrap()))
    }

    fn u64(&mut self) -> Result<u64, Bad> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }

    /// A strictly ascending list of (index, nonzero value within `bound`).
    fn pairs(&mut self, bound: Fx, max: usize) -> Result<Vec<(u32, Fx)>, Bad> {
        let n = self.u32()? as usize;
        if n > max {
            return Err(Bad::Corrupt);
        }
        self.need(n, 8)?;
        let mut v: Vec<(u32, Fx)> = Vec::with_capacity(n);
        for _ in 0..n {
            let i = self.u32()?;
            let x = Fx(self.i32()?);
            if x == Fx::ZERO || x.abs() > bound || v.last().is_some_and(|l| l.0 >= i) {
                return Err(Bad::Corrupt);
            }
            v.push((i, x));
        }
        Ok(v)
    }
}
