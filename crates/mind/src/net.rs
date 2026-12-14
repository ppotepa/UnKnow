//! The recurrence, the readout and its explanation.
//!
//! One sweep is `h' = sat((1 - leak) * h + leak * act(Wx*x + Wh*h + b))` with `leak = 1/4`,
//! `act` the clamp to -1..=1 and `sat` the same clamp. All pre-activations are computed from
//! the old `h`, then written (synchronous). A masked-off module is held at zero and neither
//! sends nor receives. Cost of one sweep: `Topology::edges()` multiply-adds plus the input edges.

use crate::mask::Mask;
use crate::state::MindState;
use crate::topo::{Module, Topology};
use kernel::Fx;

const LEAK: Fx = Fx(1 << 14);
const KEEP: Fx = Fx((1 << 16) - (1 << 14));

/// The top contributions to one output.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Explain {
    /// The output explained.
    pub output: u16,
    /// Up to 8 (unit, contribution) pairs, largest magnitude first.
    pub parts: Vec<(u32, Fx)>,
}

impl MindState {
    /// One synchronous sweep with input `x` (missing entries count as zero).
    pub fn step(&mut self, t: &Topology, x: &[Fx], mask: &Mask) {
        let n = t.units();
        let off: Vec<bool> = Module::ALL.iter().map(|m| mask.is_off(*m)).collect();
        let is_off = |u: usize| off[t.unit_mod[u] as usize];
        let mut pre = vec![Fx::ZERO; n];
        for (u, p) in pre.iter_mut().enumerate() {
            if is_off(u) {
                continue;
            }
            let mut acc = t.bias[u];
            for e in t.row[u] as usize..t.row[u + 1] as usize {
                let s = t.src[e] as usize;
                if is_off(s) {
                    continue;
                }
                let c = t.w[e] * self.h[s];
                acc = if t.inh[e] { acc - c } else { acc + c };
            }
            *p = acc;
        }
        for e in 0..t.in_src.len() {
            let d = t.in_dst[e] as usize;
            if let Some(xi) = x.get(t.in_src[e] as usize) {
                if !is_off(d) {
                    pre[d] = pre[d] + t.in_w[e] * *xi;
                }
            }
        }
        #[allow(clippy::needless_range_loop)]
        for u in 0..n {
            self.h[u] = if is_off(u) {
                Fx::ZERO
            } else {
                let a = pre[u].clamp(-Fx::ONE, Fx::ONE);
                (KEEP * self.h[u] + LEAK * a).clamp(-Fx::ONE, Fx::ONE)
            };
        }
        let att = t.range(Module::Attention);
        let mut best: Option<(usize, Fx)> = None;
        for u in att {
            if self.h[u] > Fx::ZERO && best.is_none_or(|(_, b)| self.h[u] > b) {
                best = Some((u, self.h[u]));
            }
        }
        self.focus = best.map(|(u, _)| u as u32);
    }

    /// The `outputs` scores: a linear readout of the Executive range, prior plus private delta.
    pub fn scores(&self, t: &Topology, mask: &Mask) -> Vec<Fx> {
        let ex = t.range(Module::Executive);
        let e = ex.len();
        let mut s = vec![Fx::ZERO; t.p.outputs as usize];
        if mask.is_off(Module::Executive) {
            return s;
        }
        for (k, sk) in s.iter_mut().enumerate() {
            for j in 0..e {
                *sk = *sk + t.prior[k * e + j] * self.h[ex.start + j];
            }
        }
        for (i, d) in &self.delta {
            let (k, j) = (*i as usize / e, *i as usize % e);
            if k < s.len() {
                s[k] = s[k] + *d * self.h[ex.start + j];
            }
        }
        s
    }

    /// The (at most 8) Executive units that contribute most to output `k`.
    pub fn explain(&self, t: &Topology, k: usize) -> Explain {
        let ex = t.range(Module::Executive);
        let e = ex.len();
        let mut parts = Vec::new();
        if k < t.p.outputs as usize {
            for j in 0..e {
                let idx = k * e + j;
                let d = self.delta.binary_search_by_key(&(idx as u32), |p| p.0).map_or(Fx::ZERO, |p| self.delta[p].1);
                parts.push(((ex.start + j) as u32, (t.prior[idx] + d) * self.h[ex.start + j]));
            }
            parts.sort_by(|a, b| b.1.abs().cmp(&a.1.abs()).then(a.0.cmp(&b.0)));
            parts.truncate(8);
        }
        Explain { output: k as u16, parts }
    }
}
