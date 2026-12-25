//! One small recurrent mind per townsperson, standing beside the hand-written rules.
//!
//! The rules stay the default, the prior and the control. In `Rules` mode nothing here runs
//! and the town hashes as it always did. In `Compare` mode each weighing also goes through
//! the person's mind, which only records what it would have preferred. In `Net` mode the
//! mind's score, clamped to `net_max` points, is added to each option's rule score, and the
//! same selection as `Rules::choose` picks from the sums. A mind never writes the world; it
//! only moves scores. Learning happens only from outcomes the person itself observed: the
//! intent was carried out, or it was given up unfulfilled.
//!
//! Network input layout (`FEATURES` = 39; a profile with fewer inputs ignores the tail). The
//! affect features are zero unless the affect model is on, and with it on `Minds::enable_affect`
//! moves a profile too small to take them up to the next size, so they reach the net:
//!
//! | index | width | content                                           |
//! |-------|-------|---------------------------------------------------|
//! | 0     | 5     | how the frame presses on each drive (0..1)        |
//! | 5     | 5     | how hard each drive presses now (0..1)            |
//! | 10    | 5     | the person's own weight of each drive (0..1)      |
//! | 15    | 1     | the frame names the person or their own           |
//! | 16    | 8     | which intent kinds are among the options          |
//! | 24    | 5     | the frame's verb, as code bits (low bit first)    |
//! | 29    | 3     | three bits of the weighing's seeded roll          |
//! | 32    | 3     | affect: valence (-1..1), arousal (0..1), control (-1..1) |
//! | 35    | 4     | affect: the two strongest of the sixteen channels, each as its channel number over 16 and its strength (0..1) |
//!
//! Speech input layout (`SPEAK_FEATURES` = 12), used by `Minds::speak_score` when a resident is the
//! one who would answer a line; the same mind steps once on it, and outputs 8 and 9 (read from the
//! Executive module like the intent scores) are the willingness and the delay:
//!
//! | index | content                                                   |
//! |-------|-----------------------------------------------------------|
//! | 0     | the rules' own willingness to talk (0..1)                  |
//! | 1     | familiarity with the speaker (0..1)                        |
//! | 2     | the line is addressed to the person (bit)                  |
//! | 3     | the line is a greeting (bit)                               |
//! | 4     | the line is a question (bit)                               |
//! | 5     | the line is a request, offer or proposal (bit)             |
//! | 6     | arousal (0..1)                                             |
//! | 7     | hunger (0..1)                                              |
//! | 8     | the person has own work pressing: an open pledge (bit)     |
//! | 9     | seconds since the last turn with this person, over ten minutes (0..1) |
//! | 10    | no earlier turn with this person (bit)                     |
//! | 11    | constant 1                                                 |
//!
//! Output 8, bounded by `net_max`, is added to the willingness; output 9, at most 2 seconds either

use kernel::fx::Fx;
use kernel::hash::Hash64;
use kernel::{GameTime, PersonId};
use mind::heads::{self, Feats, Head, HEADS};
/// What a driver needs to read the predictions and the heads without a dependency of its own.
pub use mind::heads::{Head as HeadName, N as HEAD_FEATURES};
pub use mind::predict::Resolved;
use mind::predict::{self, Kind as PKind, Predictor};
pub use mind::predict::Resolution;
pub use mind::train::Weights;
use mind::{Explain, Learner, Mask, MindId, MindState, Module, Outcome, Prediction, Profile, Topology};

use crate::intent::{Choice, Intent, Kind, Rules, Weighing, Will, KINDS};
use crate::Life;
mod reward;
pub(crate) use reward::{outcome_id, credit_meals};
mod decision;
use decision::{frac, bit};
pub use decision::{features, features_with, feel_features};
#[cfg(test)] use decision::decide_among;
mod config;
pub use config::{Mode, Config};

/// How many network inputs a weighing gives.
pub const FEATURES: usize = 39;
/// How many of them are affect.
pub const AFFECT_FEATURES: usize = 7;
/// The first affect feature.
const AFFECT_AT: usize = FEATURES - AFFECT_FEATURES;
/// A second intent from the same frame is formed only from this score up (as `Rules`).
const SECOND: u8 = 45;
/// Explanations kept.
const EXPLAINS: usize = 32;
/// How many days after a decision its outcome still counts.
const OUTCOME_DAYS: u32 = 2;
/// Outcome kinds, mixed into the outcome id.
pub(crate) const DONE: u64 = 1;
pub(crate) const GAVE_UP: u64 = 2;
/// Kinds of town consequence a person observes: a promise to them, a loan of theirs, a meal.
pub(crate) const PROMISE_RESULT: u64 = 3;
pub(crate) const LOAN_RESULT: u64 = 4;
pub(crate) const MEAL: u64 = 5;
/// A reply that the speaker followed up (or whose speaker left), credited to the answer.
pub(crate) const SPEAK_RESULT: u64 = 6;
/// How many inputs a speak decision gives.
pub const SPEAK_FEATURES: usize = 12;
/// The outputs a speak decision reads: willingness, delay.
const SPEAK_OUT: usize = 8;
const DELAY_OUT: usize = 9;
/// The most the net shifts a reply's latency, in game seconds.
pub const DELAY_MAX: i8 = 2;

/// What kind of line a reply answers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LineKind {
    Greeting,
    Question,
    Request,
    Other,
}

/// What a speak decision is given; see the speech table in the module documentation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SpeakFeatures {
    /// The rules' own willingness to talk, 0..100.
    pub willing: u8,
    pub familiarity: u8,
    pub addressed: bool,
    pub kind: LineKind,
    /// 0..100.
    pub arousal: u8,
    /// 0..100.
    pub hunger: u8,
    pub work_pressing: bool,
    /// Game seconds since the last turn with this person; `None` when there was none.
    pub since_secs: Option<u32>,
}

/// What a speak decision adds to the rules: willingness points and latency seconds.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Speak {
    pub score: i8,
    pub delay_secs: i8,
}

/// The last speak decision, for the research view.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct SpeakNote {
    pub who: PersonId,
    /// The rules' willingness.
    pub rule: u8,
    /// What the net added (in `Compare` mode, what it would have added).
    pub net: i8,
    /// The willingness taken: the rule's plus the net's in `Net` mode, else the rule's.
    pub fin: u8,
    /// The latency shift the net asked for, in seconds (applied in `Net` mode only).
    pub delay: i8,
    pub applied: bool,
    /// The decision id the outcome of the reply is credited to.
    pub decision: u64,
}

fn speak_input(f: &SpeakFeatures) -> Vec<Fx> {
    let kind = |k| bit(f.kind == k);
    let since = f.since_secs.map_or(Fx::ZERO, |s| Fx(s.min(600) as i32 * 65536 / 600));
    vec![
        frac(f.willing.min(100)),
        frac(f.familiarity.min(100)),
        bit(f.addressed),
        kind(LineKind::Greeting),
        kind(LineKind::Question),
        kind(LineKind::Request),
        frac(f.arousal.min(100)),
        frac(f.hunger.min(100)),
        bit(f.work_pressing),
        since,
        bit(f.since_secs.is_none()),
        Fx::ONE,
    ]
}

/// What the decision heads have counted over organic decisions that had something to say.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct HeadTally {
    pub decisions: u32,
    /// By head: decisions whose chosen kind or listener changes when the head is left out.
    pub differs: [u32; HEADS],
    /// Decisions whose chosen kind or listener is not the one the rules alone would take.
    pub net_vs_rules: u32,
    /// Floor scores that held a line back for a recorded reason: the listener busy, or the motive
    /// cooling. A hold is at most one look (a game minute) and the line is revalidated then.
    pub floor_held_busy: u32,
    pub floor_held_cooling: u32,
    /// Floor scores below zero with no such reason, made zero: a line is not held for nothing.
    pub floor_freed: u32,
}

/// The longest the floor head may hold a line back: the scheduler looks again every minute, so a
/// held line is looked at again then (`motive` turns a score above -1/3 into one minute).
const FLOOR_HOLD: Fx = Fx(-(1 << 16) / 3);

/// Every townsperson's mind.
#[derive(Clone)]
pub struct Minds {
    cfg: Config,
    topo: Topology,
    states: Vec<MindState>,
    decisions: u64,
    explains: Vec<(u64, Explain)>,
    agreed: u32,
    total: u32,
    /// Each person's affect features, set before a weighing when the affect model is on.
    feel: Vec<[Fx; AFFECT_FEATURES]>,
    affect: bool,
    last_speak: Option<SpeakNote>,
    head_tally: HeadTally,
    /// Each resident's open predictions and what they taught (organic speech only).
    preds: Vec<Predictor>,
    /// The candidates of each resident's latest organic decision, with what the heads saw.
    seen: Vec<Vec<Seen>>,
    /// The nets read the whole input vector of `inputs` (packet 5S2); off unless asked for.
    wide: bool,
    /// The net chooses among the options the rules propose, the rules checking (OD2); off unless asked for.
    intents: bool,
    intent_tally: IntentTally,
    last_intent: Option<IntentNote>,
    /// The heads point over the context of each organic decision (packet 5S3); off unless asked for.
    pointing: bool,
    pick_tally: speech::PickTally,
    last_pick: Option<speech::PickNote>,
    /// Tapped decision vectors for the trainer (packet 7S4); off unless asked for, in no hash.
    tap: bool,
    tapped: Vec<Tapped>,
}

/// One weighing as the net read it: who, the day, the kind of the first option taken, the whole input vector.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Tapped {
    pub who: PersonId,
    pub day: u32,
    pub kind: u16,
    pub x: Vec<Fx>,
}

/// The rules' score under which the net's first choice is not taken: the net may not do what the rules rate as nearly worthless.
const CHECK_MIN: u8 = 20;
/// The rules' score of their best option from which the net may not put doing nothing in its place.
const CHECK_STRONG: u8 = 70;

/// What the net's decisions among the rules' options came to (packet 5S2).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct IntentTally {
    pub decisions: u32,
    /// Decisions whose net choice differs from the rules' (in intents, in order).
    pub differs: u32,
    /// Decisions where the rules' check refused the net's choice and the rules' choice stood.
    pub fell_back: u32,
}

/// The last weighing decided by the net: both choices, and which stood.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct IntentNote {
    pub who: PersonId,
    pub rules: Vec<Choice>,
    pub net: Vec<Choice>,
    /// True when the check refused the net's choice.
    pub fell_back: bool,
    /// The choice taken: the net's in `Net` mode unless refused, else the rules'.
    pub taken: Vec<Choice>,
}

/// One scored candidate, remembered until a line is said: its key, features, head scores, decision.
const SEEN_MAX: usize = 24;
type Seen = (u64, Feats, [Fx; HEADS], u64);

impl Minds {
    /// Makes the minds; panics when `cfg.weights` do not fit (use [`Minds::try_new`] to get the error).
    pub fn new(cfg: Config, seed: u64, folk: usize) -> Minds {
        Minds::try_new(cfg, seed, folk).unwrap_or_else(|e| panic!("{e}"))
    }

    /// Makes the minds. With trained weights (packet 7S8) the net is the weights' own profile
    /// (the 138-long vector, as `read_vector` makes it) with the trained readout, and the
    /// weights must be for this `seed`; otherwise an error says which does not match.
    /// Without weights this is exactly what `new` always did.
    pub fn try_new(mut cfg: Config, seed: u64, folk: usize) -> Result<Minds, String> {
        let mut wide = false;
        let topo = match cfg.weights {
            Some(w) if cfg.mode != Mode::Rules => {
                cfg.profile = w.profile;
                wide = true;
                Topology::load_for(cfg.profile, seed, w).map_err(|e| format!("weights refused: {} (the weights are for seed {}, the run is seed {seed})", e.0, w.seed))?
            }
            _ => Topology::build(cfg.profile, seed),
        };
        let n = if cfg.mode == Mode::Rules { 0 } else { folk };
        let states = (0..n).map(|i| MindState::new(&topo, seed, MindId(i as u32))).collect();
        Ok(Minds { cfg, topo, states, decisions: 0, explains: Vec::new(), agreed: 0, total: 0, feel: vec![[Fx::ZERO; AFFECT_FEATURES]; folk], affect: false, last_speak: None, head_tally: HeadTally::default(), preds: (0..n).map(|_| Predictor::new()).collect(), seen: vec![Vec::new(); n], wide, intents: false, intent_tally: IntentTally::default(), last_intent: None, pointing: false, pick_tally: speech::PickTally::default(), last_pick: None, tap: false, tapped: Vec::new() })
    }

    /// Lets the minds read affect features. A profile with too few inputs is replaced by the
    /// next size up, and the states are made again, so call it before any decision.
    pub fn enable_affect(&mut self, seed: u64, folk: usize) {
        if self.affect {
            return;
        }
        self.affect = true;
        if self.cfg.mode == Mode::Rules || self.cfg.profile.inputs as usize >= FEATURES {
            return;
        }
        self.cfg.profile = if Profile::P128.inputs as usize >= FEATURES { Profile::P128 } else { Profile::P256 };
        self.topo = Topology::build(self.cfg.profile, seed);
        self.states = (0..folk).map(|i| MindState::new(&self.topo, seed, MindId(i as u32))).collect();
    }

    /// Sets the affect features of a person for their next weighings.
    pub fn set_feel(&mut self, who: PersonId, f: [Fx; AFFECT_FEATURES]) {
        if let Some(slot) = self.feel.get_mut(who.index()) {
            *slot = f;
        }
    }

    /// Takes the rules' choices for a weighing and returns the final choices and the id of
    /// the decision made for the first of them. Rules mode returns the rules' choices
    /// unchanged and no decision. Net mode rescores each option as the rules' score
    /// (`Rules::score`) plus the net's. Compare mode returns the rules' choices unchanged.
    pub fn weigh(&mut self, w: &Weighing, rules: &mut dyn Will, now_day: u32) -> (Vec<Choice>, Option<u64>) {
        self.weigh_in(w, rules, now_day, None)
    }

    /// Lets the nets read the whole input vector of `inputs` (the context's summary after the
    /// old blocks): the profile's input count is raised to its length and the states are made
    /// again, so call it before any decision. A weighing given no context reads the old block
    /// and zeros.
    pub fn read_vector(&mut self, seed: u64, folk: usize) {
        if self.wide {
            return;
        }
        self.wide = true;
        if self.cfg.mode == Mode::Rules {
            return;
        }
        self.cfg.profile.inputs = self.cfg.profile.inputs.max(inputs::LEN as u16);
        self.topo = Topology::build(self.cfg.profile, seed);
        self.states = (0..folk).map(|i| MindState::new(&self.topo, seed, MindId(i as u32))).collect();
    }

    /// True when the nets read the whole vector, so a weighing wants its context.
    pub fn reads_vector(&self) -> bool {
        self.wide && self.cfg.mode != Mode::Rules
    }

    /// Makes the net choose among the options the rules propose (in `Net` mode taken, in
    /// `Compare` mode only counted); the rules check the choice and fall back. Off by default.
    pub fn decide_intents(&mut self, on: bool) {
        self.intents = on;
    }

    /// Keeps the input vector of each weighing for the trainer (packet 7S4); read-only, off by default.
    pub fn tap_vectors(&mut self, on: bool) {
        self.tap = on;
    }

    /// The vectors tapped since the last call, oldest first.
    pub fn take_tapped(&mut self) -> Vec<Tapped> {
        std::mem::take(&mut self.tapped)
    }

    pub fn intents_decide(&self) -> bool {
        self.intents && self.cfg.mode != Mode::Rules
    }

    pub fn intent_tally(&self) -> IntentTally {
        self.intent_tally
    }

    pub fn last_intent(&self) -> Option<&IntentNote> {
        self.last_intent.as_ref()
    }

    /// Gives a person's state some activity, as a weighing would (tests).
    #[cfg(test)]
    pub(crate) fn stir(&mut self, who: PersonId) {
        if let Some(st) = self.states.get_mut(who.index()) {
            st.step(&self.topo, &vec![Fx::ONE; FEATURES], &self.cfg.mask);
        }
    }

    /// Feeds every mind state and the configuration; nothing in Rules mode.
    pub fn hash_into(&self, h: &mut Hash64) {
        if self.cfg.mode == Mode::Rules {
            return;
        }
        let v = self.version();
        h.u64(v.len() as u64).bytes(v.as_bytes());
        h.u64(self.topo.hash()).u64(self.decisions).u64(self.states.len() as u64);
        for s in &self.states {
            s.digest(h);
        }
        // Only what learning changed: a run that learns nothing hashes as it did.
        for (i, p) in self.preds.iter().enumerate().filter(|(_, p)| p.learned()) {
            h.u32(i as u32);
            p.digest(h);
        }
    }

    /// True when the net's choices, not the rules', are the ones taken.
    pub fn net_decides(&self) -> bool {
        self.cfg.mode == Mode::Net
    }

    /// The configuration's identity.
    pub fn version(&self) -> String {
        self.cfg.version_with(self.affect)
    }

    pub fn state(&self, who: PersonId) -> Option<&MindState> {
        self.states.get(who.index())
    }

    /// (agreed, total): in Compare and Net mode, how often the net's own choices, with the
    /// same intents in the same order, are the rules'.
    pub fn compare_agreement(&self) -> (u32, u32) {
        (self.agreed, self.total)
    }

    /// True when the decision heads score a resident's candidates: a mind exists for them and the
    /// mode is not `Rules`.
    pub fn heads_on(&self, who: PersonId) -> bool {
        self.cfg.mode != Mode::Rules && who.index() < self.states.len()
    }

    /// True when the heads' scores, not only their record, decide organic speech.
    pub fn heads_decide(&self) -> bool {
        self.cfg.mode == Mode::Net
    }

    /// True when outcomes the resident observes move its heads: the net decides and a learner is set.
    pub fn learns(&self) -> bool {
        self.cfg.mode == Mode::Net && self.cfg.learner != Learner::Off
    }

    /// What the heads add to a candidate's rule score, in points: their sum, held within
    /// `net_max` as `weigh` holds the net's. `without` leaves one head out (an ablation).
    pub fn head_points(&self, per: &[Fx; HEADS], without: Option<usize>) -> Fx {
        let m = i32::from(self.cfg.net_max.min(40));
        let sum = per.iter().enumerate().filter(|(i, _)| Some(*i) != without).fold(Fx::ZERO, |a, (_, v)| a + *v);
        // Five heads' sums reach about two in the extreme; `net_max` is met there.
        Fx(((i64::from(sum.0) * i64::from(m)) >> 1).clamp(i64::from(-m) << 16, i64::from(m) << 16) as i32)
    }

    /// Counts one organic decision: for each head whether leaving it out would have changed what
    /// was chosen (its kind or its listener), and whether the heads' choice is not the rules'.
    pub fn note_heads(&mut self, differs: [bool; HEADS], net_vs_rules: bool) {
        let t = &mut self.head_tally;
        t.decisions += 1;
        t.net_vs_rules += u32::from(net_vs_rules);
        for (n, d) in t.differs.iter_mut().zip(differs) {
            *n += u32::from(d);
        }
    }

    /// What the heads have counted. In no hash.
    pub fn head_tally(&self) -> HeadTally {
        self.head_tally
    }

    /// The last speak decision (rule willingness, net contribution, final, delay), if any.
    pub fn last_speak(&self) -> Option<&SpeakNote> {
        self.last_speak.as_ref()
    }

    /// The latest explanations, each with its decision id.
    pub fn explains(&self) -> &[(u64, Explain)] {
        &self.explains
    }
}

const _: () = assert!(KINDS == 8);

pub mod inputs;
pub mod speech;

#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod outcome_tests;
