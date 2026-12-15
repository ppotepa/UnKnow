//! Decision heads for organic speech (wave O03, packet M2).
//!
//! A head scores one candidate (a thing a resident could say or do now) from the resident's
//! shared recurrent state and the candidate's features. There is one scoring function per head,
//! applied to every candidate; there is no output neuron per person. A head reads the activations
//! of one module (`Head::module`): its gain is a bounded function of that module's mean activation
//! and each weight is a fixed prior nudged by one unit of the module. Switching the module off
//! with a [`Mask`] zeroes the head's contribution, so an ablation is a mask like any other.
//!
//! Heads rank; they never create a resource, a belief or a permission. Fixed point only.
//!
//! The feature registry names every input once: its range, who produces it and whether it can be
//! unknown. An unknown feature enters as zero with its bit set, so that "not known" is never read
//! as "known to be low".

use crate::mask::Mask;
use crate::state::MindState;
use crate::topo::{Module, Topology};
use kernel::Fx;

/// How many candidate features there are.
pub const N: usize = 18;
/// How many heads there are.
pub const HEADS: usize = 5;

/// One entry of the feature registry.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Feature {
    pub name: &'static str,
    /// The range of the value, whole units: -1..1 or 0..1.
    pub lo: i8,
    pub hi: i8,
    /// Who produces it.
    pub producer: &'static str,
    /// Whether the producer may not know it.
    pub can_be_unknown: bool,
}

/// Feature indices.
pub mod at {
    pub const KIND_NEED: usize = 0;
    pub const KIND_REPLY: usize = 1;
    pub const KIND_SOCIAL: usize = 2;
    pub const KIND_SILENT: usize = 3;
    pub const URGENCY: usize = 4;
    pub const RELEVANCE: usize = 5;
    pub const COST: usize = 6;
    pub const LIKING: usize = 7;
    pub const FAMILIAR: usize = 8;
    pub const TRUST: usize = 9;
    pub const COMPETENCE: usize = 10;
    pub const AVAILABLE: usize = 11;
    pub const HUNGER: usize = 12;
    pub const FATIGUE: usize = 13;
    pub const AFFECT: usize = 14;
    pub const SINCE_LAST: usize = 15;
    pub const COOLDOWN: usize = 16;
    pub const NEARNESS: usize = 17;
}

const fn feat(name: &'static str, lo: i8, producer: &'static str, can_be_unknown: bool) -> Feature {
    Feature { name, lo, hi: 1, producer, can_be_unknown }
}

/// The feature registry, in index order.
pub const REGISTRY: [Feature; N] = [
    feat("kind_need", 0, "motive: the candidate asks for or states a need", false),
    feat("kind_reply", 0, "motive: the candidate answers or volunteers", false),
    feat("kind_social", 0, "motive: the candidate greets or suggests", false),
    feat("kind_silent", 0, "motive: the candidate is silence or work", false),
    feat("urgency", 0, "motive: how much the candidate presses", false),
    feat("relevance", 0, "motive: how well it fits the people and the moment", false),
    feat("expected_cost", 0, "motive: what it costs the speaker to say", false),
    feat("liking", -1, "society: the resident's liking of the target", true),
    feat("familiarity", 0, "society: the resident's familiarity with the target", true),
    feat("trust", -1, "society: the resident's trust in the target", true),
    feat("competence", -1, "knowledge: 1 the resident believes the target holds the thing, -1 that it has none", true),
    feat("availability", 0, "world: the target is awake and not on an errand", true),
    feat("own_hunger", 0, "living: the resident's hunger", true),
    feat("own_fatigue", 0, "clock: hours awake since six, over sixteen", false),
    feat("affect", -1, "affect: the resident's valence, when the affect model is on", true),
    feat("since_last_line", 0, "chat: silence since the resident's last line, over an hour", false),
    feat("cooldown", 0, "motive: how much of the motive's cooldown is left", false),
    feat("nearness", 0, "stands: how close the target stands, within hearing", true),
];

/// The features of one candidate.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Feats {
    x: [Fx; N],
    unknown: u32,
}

impl Default for Feats {
    fn default() -> Self {
        Feats::new()
    }
}

impl Feats {
    pub fn new() -> Feats {
        Feats { x: [Fx::ZERO; N], unknown: 0 }
    }

    /// Sets a feature, held to its registry range.
    pub fn set(mut self, i: usize, v: Fx) -> Feats {
        let r = &REGISTRY[i];
        self.x[i] = v.clamp(Fx::from_int(r.lo as i32), Fx::from_int(r.hi as i32));
        self.unknown &= !(1 << i);
        self
    }

    /// Marks a feature unknown: zero, with its bit.
    pub fn unknown(mut self, i: usize) -> Feats {
        self.x[i] = Fx::ZERO;
        self.unknown |= 1 << i;
        self
    }

    pub fn get(&self, i: usize) -> Fx {
        self.x[i]
    }

    pub fn is_unknown(&self, i: usize) -> bool {
        self.unknown & (1 << i) != 0
    }

    /// The unknown bits, one per feature.
    pub fn unknown_bits(&self) -> u32 {
        self.unknown
    }
}

/// The five heads.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Head {
    /// Speak, or wait.
    SpeechMotive,
    /// Which content.
    Topic,
    /// To whom: open, a person, oneself.
    Recipient,
    /// Now, or later.
    Floor,
    /// The gate against repetition and fatigue.
    Inhibit,
}

impl Head {
    pub const ALL: [Head; HEADS] = [Head::SpeechMotive, Head::Topic, Head::Recipient, Head::Floor, Head::Inhibit];

    pub fn name(self) -> &'static str {
        match self {
            Head::SpeechMotive => "speech_motive",
            Head::Topic => "topic",
            Head::Recipient => "recipient",
            Head::Floor => "floor",
            Head::Inhibit => "inhibit",
        }
    }

    /// The module whose activations the head reads; masking it off silences the head.
    pub fn module(self) -> Module {
        match self {
            Head::SpeechMotive => Module::Motivation,
            Head::Topic => Module::Language,
            Head::Recipient => Module::Social,
            Head::Floor => Module::Attention,
            Head::Inhibit => Module::Emotion,
        }
    }
}

/// Prior weights in eighths, by head then feature (index order of [`at`]).
///
/// Columns: need reply social silent | urgency relevance cost | liking familiar trust competence
/// available | hunger fatigue affect since cooldown nearness.
#[rustfmt::skip]
const W: [[i8; N]; HEADS] = [
    // speech_motive: whether the resident has something it wants to say more than to keep quiet
    [2, 2, 0, 4,  6, 3, -4,  0, 0, 0, 0, 0,  2, -2, 1, 1, 0, 0],
    // topic: which content, by kind and how well it fits
    [3, 3, -1, 0,  3, 6, 0,  0, 0, 0, 0, 0,  2, 0, 0, 0, 0, 0],
    // recipient: whom, by liking, trust, what the resident believes the person can give, nearness
    [0, 0, 0, 0,  0, 0, 0,  4, 3, 3, 8, 3,  0, 0, 0, 0, 0, 2],
    // floor: now or later, by the other's availability and the line's urgency
    [0, 0, 0, 0,  3, 0, -1,  0, 0, 0, 0, 4,  0, -1, 0, 1, -2, 2],
    // inhibit: against a line that repeats a motive still cooling, or that tires or costs
    [0, 0, 0, 0,  0, 0, -2,  0, 0, 0, 0, 0,  0, -3, 0, 3, -10, 0],
];

/// The gain of a head: half plus the mean activation of its module, held between a quarter and
/// one; zero while the module is masked off.
pub fn gain(t: &Topology, st: &MindState, mask: &Mask, head: Head) -> Fx {
    let m = head.module();
    if mask.is_off(m) {
        return Fx::ZERO;
    }
    let r = t.range(m);
    let len = r.len().max(1) as i64;
    let sum: i64 = st.h[r.clone()].iter().map(|v| i64::from(v.0)).sum();
    Fx(((1 << 15) + (sum / len) as i32).clamp(1 << 14, 1 << 16))
}

/// One head's score of one candidate: about -2 to 2 in the extreme, mostly within -1..1.
pub fn score(t: &Topology, st: &MindState, mask: &Mask, head: Head, f: &Feats) -> Fx {
    let g = gain(t, st, mask, head);
    if g == Fx::ZERO {
        return Fx::ZERO;
    }
    let r = t.range(head.module());
    let len = r.len().max(1);
    let w = &W[head as usize];
    let mut acc = Fx::ZERO;
    for (i, (&wi, &xi)) in w.iter().zip(&f.x).enumerate() {
        if wi == 0 || xi == Fx::ZERO {
            continue;
        }
        let weight = Fx(i32::from(wi) * 8192 + (st.h[r.start + i % len].0 >> 4));
        acc = acc + weight * xi;
    }
    g * acc
}

/// All five heads' scores of a candidate.
pub fn scores(t: &Topology, st: &MindState, mask: &Mask, f: &Feats) -> [Fx; HEADS] {
    let mut out = [Fx::ZERO; HEADS];
    for h in Head::ALL {
        out[h as usize] = score(t, st, mask, h, f);
    }
    out
}

/// The input the mind steps on before the candidates are scored: for each feature the value of
/// largest magnitude among the candidates.
pub fn context(all: &[Feats]) -> [Fx; N] {
    let mut c = [Fx::ZERO; N];
    for f in all {
        for (slot, v) in c.iter_mut().zip(f.x) {
            if v.abs() > slot.abs() {
                *slot = v;
            }
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::MindId;
    use crate::topo::Profile;

    fn mind(seed: u64) -> (Topology, MindState) {
        let t = Topology::build(Profile::P64, seed);
        let mut st = MindState::new(&t, seed, MindId(3));
        st.step(&t, &[Fx::ONE; N], &Mask::none());
        (t, st)
    }

    fn need(competence: Option<Fx>) -> Feats {
        let f = Feats::new().set(at::KIND_NEED, Fx::ONE).set(at::URGENCY, Fx::from_ratio(7, 10)).set(at::RELEVANCE, Fx::from_ratio(8, 10));
        match competence {
            Some(c) => f.set(at::COMPETENCE, c),
            None => f.unknown(at::COMPETENCE),
        }
    }

    #[test]
    fn registry_and_weights_agree() {
        assert_eq!(REGISTRY.len(), N);
        assert!(REGISTRY.iter().all(|f| f.hi == 1 && (f.lo == 0 || f.lo == -1)));
        assert_eq!(REGISTRY[at::COMPETENCE].name, "competence");
        assert!(REGISTRY[at::COMPETENCE].can_be_unknown && !REGISTRY[at::URGENCY].can_be_unknown);
    }

    #[test]
    fn unknown_enters_as_zero_with_its_bit() {
        let f = need(None);
        assert!(f.is_unknown(at::COMPETENCE) && f.get(at::COMPETENCE) == Fx::ZERO);
        let g = f.set(at::COMPETENCE, Fx::ONE);
        assert!(!g.is_unknown(at::COMPETENCE));
        // Out of range is held to the range.
        assert_eq!(Feats::new().set(at::URGENCY, Fx::from_int(5)).get(at::URGENCY), Fx::ONE);
    }

    #[test]
    fn a_masked_module_silences_its_head_only() {
        let (t, st) = mind(7);
        let f = need(Some(Fx::ONE)).set(at::AVAILABLE, Fx::ONE);
        let full = scores(&t, &st, &Mask::none(), &f);
        let masked = scores(&t, &st, &Mask::none().off(Head::Recipient.module()), &f);
        assert_ne!(full[Head::Recipient as usize], Fx::ZERO);
        assert_eq!(masked[Head::Recipient as usize], Fx::ZERO);
        for h in [Head::SpeechMotive, Head::Topic, Head::Floor, Head::Inhibit] {
            assert_eq!(full[h as usize], masked[h as usize], "{}", h.name());
        }
    }

    #[test]
    fn the_recipient_head_prefers_a_person_believed_to_hold_the_thing() {
        for seed in 1..=8 {
            let (t, st) = mind(seed);
            let near = need(None).set(at::NEARNESS, Fx::ONE);
            let knows = need(Some(Fx::ONE)).set(at::NEARNESS, Fx::from_ratio(6, 10)).set(at::LIKING, Fx::from_ratio(4, 10)).set(at::FAMILIAR, Fx::from_ratio(5, 10));
            let a = score(&t, &st, &Mask::none(), Head::Recipient, &near);
            let b = score(&t, &st, &Mask::none(), Head::Recipient, &knows);
            assert!(b > a, "seed {seed}: {b:?} vs {a:?}");
        }
    }

    #[test]
    fn scores_are_a_pure_function_of_state_and_features() {
        let (t, st) = mind(5);
        let f = need(Some(Fx::ONE));
        assert_eq!(scores(&t, &st, &Mask::none(), &f), scores(&t, &st, &Mask::none(), &f));
        assert!(context(&[f, Feats::new()])[at::URGENCY] == Fx::from_ratio(7, 10));
    }
}
