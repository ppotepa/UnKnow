//! An offline trainer for the shared readout (packet 7S4, owner decision OD3).
//!
//! Outside play: nothing in the game calls this module. It learns the readout prior, the
//! `outputs x executive-units` table of [`Topology`], from records of (input vector, option
//! chosen, reward) gathered from the chronicles of many runs. The recurrent wiring stays what
//! `Topology::build` made of the profile and the seed. Integer only, training included: every
//! number is a `kernel::Fx`, sums are `i64`, there is no floating point, no clock and no
//! random draw beyond the topology's own, so the same data, seed and settings give the same
//! weights bit for bit. What ships is the integer table in [`Weights`], a text file with a
//! checksum, and [`Topology::load_for`] installs it; the profile and the seed must match.
//!
//! The rule is the bandit rule of `learn.rs`, run over a whole data set and shared by everyone:
//! `prior[k][j] += rate * (reward - score[k]) * h[j]`, each step clamped to +-1/16 and each
//! weight to +-2, with `k` the option chosen and `h` the Executive activations after the mind
//! has read the record's input. Each sequence (one person's records in time order) starts from
//! the fresh state of that person, so the replay is the same on every machine.

use crate::mask::Mask;
use crate::state::{MindId, MindState};
use crate::topo::{Module, Profile, Topology};
use kernel::{Fx, Hash64};

const STEP_MAX: Fx = Fx(1 << 12);
/// The most weights a file may promise (256 outputs of 256 units).
const MAX_WEIGHTS: usize = 1 << 16;
const PRIOR_MAX: Fx = Fx(2 << 16);

/// One decision: what the mind read, which option was taken and how it turned out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    /// Non-zero inputs as (place, value), places below the profile's input count.
    pub x: Vec<(u16, Fx)>,
    /// The option (output) taken.
    pub kind: u16,
    /// How good it was, -1..1 (already centred by whoever made the data).
    pub reward: Fx,
}

/// One person's records in time order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sequence {
    pub who: u32,
    pub records: Vec<Record>,
}

/// A data set: sequences in a fixed order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dataset {
    pub sequences: Vec<Sequence>,
}

/// Settings of a training run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    pub profile: Profile,
    pub seed: u64,
    pub epochs: u32,
    pub rate: Fx,
}

/// How well a readout predicts the rewards of a data set (all integers).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Score {
    pub records: u64,
    /// Sum of the squared errors, raw units squared (`Fx` raw, so 2^32 is one).
    pub sq_err: u128,
    /// Sum of the squared rewards: the error of always predicting zero.
    pub sq_zero: u128,
}

impl Score {
    /// Mean squared error in millionths.
    pub fn mse_micro(&self) -> u64 {
        (self.sq_err * 1_000_000 / ((self.records.max(1) as u128) << 32)) as u64
    }
    /// The same for the zero predictor.
    pub fn zero_micro(&self) -> u64 {
        (self.sq_zero * 1_000_000 / ((self.records.max(1) as u128) << 32)) as u64
    }
}

/// The trained table, shippable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Weights {
    pub profile: Profile,
    pub seed: u64,
    pub prior: Vec<Fx>,
}

/// Why a weights file or data file was refused.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused(pub String);

fn refuse<T>(why: impl Into<String>) -> Result<T, Refused> {
    Err(Refused(why.into()))
}

impl Weights {
    /// The checksum of the table with its profile and seed.
    pub fn hash(&self) -> u64 {
        let p = self.profile;
        let mut h = Hash64::new();
        h.u16(p.units).u8(p.degree).u16(p.inputs).u16(p.outputs).u64(self.seed);
        for v in &self.prior {
            h.i32(v.0);
        }
        h.finish()
    }

    /// The text form: a header, the integers sixteen to a line, the checksum.
    pub fn encode(&self) -> String {
        let p = self.profile;
        let mut s = format!("UKW 1\nprofile {} {} {} {}\nseed {}\ncount {}\n", p.units, p.degree, p.inputs, p.outputs, self.seed, self.prior.len());
        for chunk in self.prior.chunks(16) {
            s += &chunk.iter().map(|v| v.0.to_string()).collect::<Vec<_>>().join(" ");
            s.push('\n');
        }
        s + &format!("hash {:016x}\n", self.hash())
    }

    /// Reads the text form; refuses a wrong header, count or checksum.
    pub fn decode(text: &str) -> Result<Weights, Refused> {
        let mut lines = text.lines();
        if lines.next() != Some("UKW 1") {
            return refuse("not a UKW 1 weights file");
        }
        let nums = |l: Option<&str>, key: &str, n: usize| -> Result<Vec<u64>, Refused> {
            let l = l.unwrap_or("");
            let mut it = l.split_whitespace();
            if it.next() != Some(key) {
                return refuse(format!("expected `{key}`"));
            }
            let v: Vec<u64> = it.filter_map(|w| w.parse().ok()).collect();
            if v.len() != n {
                return refuse(format!("`{key}` wants {n} numbers"));
            }
            Ok(v)
        };
        let p = nums(lines.next(), "profile", 4)?;
        let seed = nums(lines.next(), "seed", 1)?[0];
        let count = nums(lines.next(), "count", 1)?[0] as usize;
        let (Ok(units), Ok(degree), Ok(inputs), Ok(outputs)) = (u16::try_from(p[0]), u8::try_from(p[1]), u16::try_from(p[2]), u16::try_from(p[3])) else {
            return refuse("profile number out of range");
        };
        let profile = Profile { units, degree, inputs, outputs };
        // Every weight takes at least two bytes of text; refuse a count the file cannot hold.
        if count > MAX_WEIGHTS || count > text.len() / 2 {
            return refuse(format!("count {count} is more than the file can hold"));
        }
        let mut prior = Vec::with_capacity(count);
        let mut sum = None;
        for l in lines {
            if let Some(h) = l.strip_prefix("hash ") {
                sum = u64::from_str_radix(h.trim(), 16).ok();
                break;
            }
            for w in l.split_whitespace() {
                match w.parse::<i32>() {
                    Ok(v) => prior.push(Fx(v)),
                    Err(_) => return refuse(format!("`{w}` is not an integer")),
                }
            }
        }
        if prior.len() != count {
            return refuse(format!("{} weights, {count} promised", prior.len()));
        }
        let w = Weights { profile, seed, prior };
        if sum != Some(w.hash()) {
            return refuse("checksum does not match");
        }
        Ok(w)
    }
}

impl Topology {
    /// The topology the game asks for (`profile`, `seed`) with the trained table; refuses weights
    /// made for another profile or seed, then the same checks as [`Topology::with_weights`].
    pub fn load_for(profile: Profile, seed: u64, w: &Weights) -> Result<Topology, Refused> {
        if w.profile != profile || w.seed != seed {
            return refuse("weights were trained for another profile or seed");
        }
        Topology::with_weights(w)
    }

    /// The topology of the weights' own profile and seed with a trained readout table in place of the prior.
    /// Refuses a table of the wrong readout size; use [`Topology::load_for`] to also check that
    /// the weights belong to the profile and seed the game asks for.
    pub fn with_weights(w: &Weights) -> Result<Topology, Refused> {
        let mut t = Topology::build(w.profile, w.seed);
        if t.prior.len() != w.prior.len() {
            return refuse(format!("readout has {} places, weights {}", t.prior.len(), w.prior.len()));
        }
        t.prior = w.prior.clone();
        Ok(t)
    }

    /// The readout table as it stands (for training and for tests).
    pub fn readout(&self) -> &[Fx] {
        &self.prior
    }
}

impl Dataset {
    /// The text form: `S who` opens a sequence, `R kind reward place:value ...` is a record.
    pub fn encode(&self) -> String {
        let mut s = String::new();
        for q in &self.sequences {
            s += &format!("S {}\n", q.who);
            for r in &q.records {
                s += &format!("R {} {}", r.kind, r.reward.0);
                for (i, v) in &r.x {
                    s += &format!(" {i}:{}", v.0);
                }
                s.push('\n');
            }
        }
        s
    }

    /// Reads the text form.
    pub fn decode(text: &str) -> Result<Dataset, Refused> {
        let mut d = Dataset::default();
        for (n, l) in text.lines().enumerate() {
            let mut it = l.split_whitespace();
            match it.next() {
                None => {}
                Some("S") => {
                    let who = it.next().and_then(|w| w.parse().ok());
                    let Some(who) = who else { return refuse(format!("line {}: bad sequence", n + 1)) };
                    d.sequences.push(Sequence { who, records: Vec::new() });
                }
                Some("R") => {
                    let (kind, reward) = (it.next().and_then(|w| w.parse().ok()), it.next().and_then(|w| w.parse().ok()));
                    let (Some(kind), Some(reward)) = (kind, reward) else { return refuse(format!("line {}: bad record", n + 1)) };
                    let mut x = Vec::new();
                    for w in it {
                        let Some((i, v)) = w.split_once(':') else { return refuse(format!("line {}: bad input `{w}`", n + 1)) };
                        let (Ok(i), Ok(v)) = (i.parse(), v.parse()) else { return refuse(format!("line {}: bad input `{w}`", n + 1)) };
                        x.push((i, Fx(v)));
                    }
                    let Some(q) = d.sequences.last_mut() else { return refuse(format!("line {}: record before a sequence", n + 1)) };
                    q.records.push(Record { x, kind, reward: Fx(reward) });
                }
                Some(other) => return refuse(format!("line {}: unknown `{other}`", n + 1)),
            }
        }
        Ok(d)
    }

    /// The number of records.
    pub fn records(&self) -> usize {
        self.sequences.iter().map(|q| q.records.len()).sum()
    }

    /// Splits by person: every fourth person (`who % 4 == 3`) is held out. Sequences keep their order.
    pub fn split(&self) -> (Dataset, Dataset) {
        let (mut train, mut held) = (Dataset::default(), Dataset::default());
        for q in &self.sequences {
            if q.who % 4 == 3 { held.sequences.push(q.clone()) } else { train.sequences.push(q.clone()) }
        }
        (train, held)
    }
}

/// Replays the data with the readout `prior`, calling `visit` with the Executive activations,
/// the record and the score of the option it took.
fn replay(t: &Topology, seed: u64, data: &Dataset, prior: &[Fx], mut visit: impl FnMut(&[Fx], &Record, Fx)) {
    let ex = t.range(Module::Executive);
    let e = ex.len();
    let inputs = t.profile().inputs as usize;
    let mask = Mask::none();
    let mut x = vec![Fx::ZERO; inputs];
    for q in &data.sequences {
        let mut st = MindState::new(t, seed, MindId(q.who));
        for r in &q.records {
            x.iter_mut().for_each(|v| *v = Fx::ZERO);
            for (i, v) in &r.x {
                if let Some(slot) = x.get_mut(*i as usize) {
                    *slot = *v;
                }
            }
            st.step(t, &x, &mask);
            let k = r.kind as usize;
            if (k + 1) * e > prior.len() {
                continue;
            }
            let h = &st.h[ex.start..ex.end];
            let mut s = Fx::ZERO;
            for j in 0..e {
                s = s + prior[k * e + j] * h[j];
            }
            visit(h, r, s);
        }
    }
}

/// Scores a readout table on a data set without changing it.
pub fn evaluate(t: &Topology, seed: u64, data: &Dataset, prior: &[Fx]) -> Score {
    let mut sc = Score::default();
    replay(t, seed, data, prior, |_, r, s| {
        let err = (r.reward - s).0 as i64;
        sc.records += 1;
        sc.sq_err += (err * err) as u128;
        sc.sq_zero += (r.reward.0 as i64 * r.reward.0 as i64) as u128;
    });
    sc
}

/// `rate * err * h` in 16.16, rounded to nearest with halves away from zero, then clamped. A plain
/// fixed-point product floors, which pulls every small step the same way (a bias the first
/// run of this trainer showed); the symmetric rounding keeps small steps unbiased.
fn step_of(rate: Fx, err: Fx, h: Fx) -> Fx {
    let p = rate.0 as i64 * err.0 as i64 * h.0 as i64;
    let half = 1i64 << 31;
    let r = if p >= 0 { (p + half) >> 32 } else { -((-p + half) >> 32) };
    Fx(r.clamp(-(STEP_MAX.0 as i64), STEP_MAX.0 as i64) as i32)
}

/// Trains: returns the table after `epochs` passes over `data`, and the score of the table
/// on `data` before training and after each pass. Within a pass the table moves after every
/// record, in data order.
pub fn train(s: &Settings, data: &Dataset) -> (Weights, Vec<Score>) {
    let t = Topology::build(s.profile, s.seed);
    let ex = t.range(Module::Executive);
    let e = ex.len();
    let mut prior = t.readout().to_vec();
    let mut curve = vec![evaluate(&t, s.seed, data, &prior)];
    let mask = Mask::none();
    let mut x = vec![Fx::ZERO; s.profile.inputs as usize];
    for _ in 0..s.epochs {
        for q in &data.sequences {
            let mut st = MindState::new(&t, s.seed, MindId(q.who));
            for r in &q.records {
                x.iter_mut().for_each(|v| *v = Fx::ZERO);
                for (i, v) in &r.x {
                    if let Some(slot) = x.get_mut(*i as usize) {
                        *slot = *v;
                    }
                }
                st.step(&t, &x, &mask);
                let k = r.kind as usize;
                if (k + 1) * e > prior.len() {
                    continue;
                }
                let h = &st.h[ex.start..ex.end];
                let mut score = Fx::ZERO;
                for j in 0..e {
                    score = score + prior[k * e + j] * h[j];
                }
                let err = r.reward - score;
                for j in 0..e {
                    let step = step_of(s.rate, err, h[j]);
                    prior[k * e + j] = (prior[k * e + j] + step).clamp(-PRIOR_MAX, PRIOR_MAX);
                }
            }
        }
        curve.push(evaluate(&t, s.seed, data, &prior));
    }
    (Weights { profile: s.profile, seed: s.seed, prior }, curve)
}

#[cfg(test)]
pub(crate) fn step_of_for_tests(rate: Fx, err: Fx, h: Fx) -> Fx {
    step_of(rate, err, h)
}
