//! Bounded online learning of the readout deltas.
//!
//! The learnable parameters are the readout deltas: one per (output, Executive unit) pair, at
//! readout index `output * executive_units + j`. Recurrent weights never change.
//!
//! * `Off` never changes anything.
//! * `Bandit`: `error = value - expect`; for each feature `(index, activity)` of the matching
//!   prediction, `delta += rate * error * activity`, each step clamped to +-1/16, each delta
//!   clamped to +-1/2 (around the prior).
//! * `Td`: the outcome's arrival is terminal, so there is no bootstrapped next value; the target
//!   is `value`, and the baseline is `expect`, the readout score the caller took when it made the
//!   prediction. The eligibility trace decays by `gamma * lambda` at each arrival, the arriving
//!   features are added, and every trace entry then receives `rate * error * trace`, with the same
//!   clamps. Earlier decisions therefore share in later outcomes.
//!
//! A parameter whose module is frozen in the mask is never changed. An outcome with no live
//! pending prediction, or whose id was credited before, changes nothing.

use crate::mask::Mask;
use crate::state::{MindState, CREDITED_MAX, DELTA_MAX, FEATURES_MAX, PENDING_MAX, TRACE_MAX};
use crate::topo::{Module, Topology};
use kernel::Fx;

const STEP_MAX: Fx = Fx(1 << 12);
const TRACE_FLOOR: Fx = Fx(1 << 8);

/// What a mind expects of one decision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prediction {
    /// The decision this belongs to.
    pub decision: u64,
    /// The output (option) chosen.
    pub output: u16,
    /// The value the readout promised.
    pub expect: Fx,
    /// Eligible readout indices with their activity.
    pub features: Vec<(u32, Fx)>,
    /// The last time at which an outcome still counts.
    pub expires: u32,
}

/// What the person saw happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// Credited once.
    pub id: u64,
    /// The decision it answers.
    pub decision: u64,
    /// How good it was.
    pub value: Fx,
}

/// The learning rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Learner {
    /// Learns nothing.
    Off,
    /// Contextual bandit.
    Bandit {
        /// Step size.
        rate: Fx,
    },
    /// Temporal difference with eligibility traces.
    Td {
        /// Step size.
        rate: Fx,
        /// Discount.
        gamma: Fx,
        /// Trace decay.
        lambda: Fx,
    },
}

/// What one credited outcome changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Update {
    /// The outcome id credited.
    pub outcome: u64,
    /// `value - expect`.
    pub error: Fx,
    /// (readout index, change actually applied) for each changed delta.
    pub applied: Vec<(u32, Fx)>,
    /// The update counter after this update.
    pub version: u32,
}

impl MindState {
    /// Records a prediction; the oldest is dropped beyond the bound; a repeated decision replaces.
    pub fn expect(&mut self, mut p: Prediction) {
        p.features.truncate(FEATURES_MAX);
        self.pending.retain(|q| q.decision != p.decision);
        self.pending.push(p);
        if self.pending.len() > PENDING_MAX {
            self.pending.remove(0);
        }
    }

    /// Learns from an outcome with no frozen modules; see [`MindState::observe_masked`].
    pub fn observe(&mut self, t: &Topology, o: &Outcome, l: &Learner, now: u32) -> Option<Update> {
        self.observe_masked(t, o, l, now, &Mask::none())
    }

    /// Learns from an outcome, honouring the frozen modules of `mask`.
    pub fn observe_masked(&mut self, t: &Topology, o: &Outcome, l: &Learner, now: u32, mask: &Mask) -> Option<Update> {
        if matches!(l, Learner::Off) || self.credited.contains(&o.id) {
            return None;
        }
        let pos = self.pending.iter().position(|p| p.decision == o.decision && now <= p.expires)?;
        let p = self.pending.remove(pos);
        let error = o.value - p.expect;
        let ex = t.range(Module::Executive);
        let e = ex.len() as u32;
        let size = t.p.outputs as u32 * e;
        let learnable = |i: u32| i < size && !mask.is_frozen(t.module_of(ex.start + (i % e) as usize));
        let mut applied = Vec::new();
        match *l {
            Learner::Off => {}
            Learner::Bandit { rate } => {
                for (i, a) in &p.features {
                    if learnable(*i) {
                        let step = (rate * error * *a).clamp(-STEP_MAX, STEP_MAX);
                        if let Some(d) = self.bump(*i, step) {
                            applied.push((*i, d));
                        }
                    }
                }
            }
            Learner::Td { rate, gamma, lambda } => {
                let decay = gamma * lambda;
                for (_, v) in self.trace.iter_mut() {
                    *v = *v * decay;
                }
                self.trace.retain(|(_, v)| v.abs() >= TRACE_FLOOR);
                for (i, a) in &p.features {
                    if !learnable(*i) {
                        continue;
                    }
                    match self.trace.binary_search_by_key(i, |q| q.0) {
                        Ok(k) => self.trace[k].1 = (self.trace[k].1 + *a).clamp(-Fx::ONE, Fx::ONE),
                        Err(k) => self.trace.insert(k, (*i, (*a).clamp(-Fx::ONE, Fx::ONE))),
                    }
                }
                self.trace.retain(|(_, v)| *v != Fx::ZERO);
                if self.trace.len() > TRACE_MAX {
                    let mut by: Vec<(u32, Fx)> = self.trace.clone();
                    by.sort_by(|a, b| b.1.abs().cmp(&a.1.abs()).then(a.0.cmp(&b.0)));
                    by.truncate(TRACE_MAX);
                    by.sort_by_key(|q| q.0);
                    self.trace = by;
                }
                for k in 0..self.trace.len() {
                    let (i, v) = self.trace[k];
                    let step = (rate * error * v).clamp(-STEP_MAX, STEP_MAX);
                    if let Some(d) = self.bump(i, step) {
                        applied.push((i, d));
                    }
                }
            }
        }
        self.credited.push(o.id);
        if self.credited.len() > CREDITED_MAX {
            self.credited.remove(0);
            self.evicted += 1;
        }
        if !applied.is_empty() {
            self.updates += 1;
        }
        Some(Update { outcome: o.id, error, applied, version: self.updates })
    }

    /// Drops predictions whose time has passed (`expires < now`); returns how many.
    pub fn expire(&mut self, now: u32) -> usize {
        let before = self.pending.len();
        self.pending.retain(|p| p.expires >= now);
        before - self.pending.len()
    }

    /// Moves every delta toward the prior (zero) by the fraction `rate`, at least one raw unit.
    pub fn relax(&mut self, rate: Fx) {
        let rate = rate.clamp(Fx::ZERO, Fx::ONE);
        for (_, d) in self.delta.iter_mut() {
            let cut = (*d * rate).abs().max(Fx(1));
            *d = if d.0 > 0 { Fx((d.0 - cut.0).max(0)) } else { Fx((d.0 + cut.0).min(0)) };
        }
        self.delta.retain(|(_, d)| *d != Fx::ZERO);
    }

    /// Adds `step` to one delta within its clamp; returns the change actually made.
    fn bump(&mut self, i: u32, step: Fx) -> Option<Fx> {
        let pos = self.delta.binary_search_by_key(&i, |q| q.0);
        let old = pos.map_or(Fx::ZERO, |k| self.delta[k].1);
        let new = (old + step).clamp(-DELTA_MAX, DELTA_MAX);
        if new == old {
            return None;
        }
        match (pos, new == Fx::ZERO) {
            (Ok(k), true) => {
                self.delta.remove(k);
            }
            (Ok(k), false) => self.delta[k].1 = new,
            (Err(k), _) => self.delta.insert(k, (i, new)),
        }
        Some(new - old)
    }
}
