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

/// A stable outcome id from what happened and to whom: the same event gives the same id in
/// any run, replay or resume, so it is credited once.
pub(crate) fn outcome_id(kind: u64, a: PersonId, b: PersonId, day: u32) -> u64 {
    let mut h = Hash64::new();
    h.u64(kind).u32(a.0).u32(b.0).u32(day);
    h.finish() | 1 << 63
}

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

/// Who chooses.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    /// The rules alone; no mind is stepped.
    Rules,
    /// The rules' score plus the net's.
    Net,
    /// The rules decide; the net's preference is only counted.
    Compare,
}

/// How the minds are made and used.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Config {
    pub mode: Mode,
    pub profile: Profile,
    pub learner: Learner,
    pub mask: Mask,
    /// The most score points the net may add or subtract, 0 to 40.
    pub net_max: u8,
    /// Trained readout weights (packet 7S8), or none for the untrained net. `Minds::try_new`
    /// refuses weights made for another profile or seed. Held for the whole run, so it is a
    /// leaked reference (`Config::trained`) and the config stays `Copy`.
    pub weights: Option<&'static Weights>,
}

impl Config {
    /// The rules alone.
    pub fn rules() -> Config {
        Config { mode: Mode::Rules, profile: Profile::P64, learner: Learner::Off, mask: Mask::none(), net_max: 0, weights: None }
    }

    /// The same configuration with trained weights (packet 7S8). The weights are leaked: one table per run.
    pub fn trained(self, w: Weights) -> Config {
        Config { weights: Some(Box::leak(Box::new(w))), ..self }
    }

    /// The configuration the headless options ask for: P64, nothing masked, `net_max` 20,
    /// and a bandit learner when `bandit` is set.
    pub fn with(mode: Mode, bandit: bool) -> Config {
        let learner = if bandit { Learner::Bandit { rate: Fx(1 << 14) } } else { Learner::Off };
        Config { mode, profile: Profile::P64, learner, mask: Mask::none(), net_max: 20, weights: None }
    }

    /// A stable identity of the configuration, such as `town-net-1/P64/bandit/max20/hash1a2b3c4d`.
    pub fn version(&self) -> String {
        self.version_with(false)
    }

    /// The identity with the affect features in use: the config version is 2 instead of 1.
    pub fn version_with(&self, affect: bool) -> String {
        let n = if affect { 2 } else { 1 };
        let mode = match self.mode {
            Mode::Rules => return "town-rules-1".to_string(),
            Mode::Net => "net",
            Mode::Compare => "compare",
        };
        let p = self.profile;
        let name = if p == Profile::P64 { "P64" } else if p == Profile::P128 { "P128" } else if p == Profile::P256 { "P256" } else { "custom" };
        let learn = match self.learner {
            Learner::Off => "off",
            Learner::Bandit { .. } => "bandit",
            Learner::Td { .. } => "td",
        };
        let mut h = Hash64::new();
        h.u16(p.units).u8(p.degree).u16(p.inputs).u16(p.outputs);
        let rest = format!("{:?}{:?}", self.mask, self.learner);
        h.bytes(rest.as_bytes());
        let w = self.weights.map_or(String::new(), |w| format!("/weights{:016x}", w.hash()));
        format!("town-{mode}-{n}/{name}/{learn}/max{}/hash{:08x}{w}", self.net_max, h.finish() >> 32)
    }
}

fn frac(percent: u8) -> Fx {
    Fx(percent as i32 * 65536 / 100)
}

fn bit(on: bool) -> Fx {
    if on {
        Fx::ONE
    } else {
        Fx::ZERO
    }
}

/// The network input of a weighing; see the table in the module documentation.
pub fn features(w: &Weighing) -> Vec<Fx> {
    features_with(w, None)
}

/// The network input of a weighing with the person's affect features, or zeros for them.
pub fn features_with(w: &Weighing, feel: Option<&[Fx; AFFECT_FEATURES]>) -> Vec<Fx> {
    let mut x = Vec::with_capacity(FEATURES);
    x.extend(w.press.iter().map(|&v| frac(v)));
    x.extend(w.pressure.iter().map(|&v| frac(v)));
    x.extend(w.vector.weight.iter().map(|&v| frac(v)));
    x.push(bit(w.own));
    for k in Kind::ALL {
        x.push(bit(w.options.iter().any(|i| i.kind() == k)));
    }
    let verb = w.claim.gist().verb_index();
    x.extend((0..5).map(|b| bit(verb >> b & 1 == 1)));
    x.extend((0..3).map(|b| bit(w.roll >> (56 + b) & 1 == 1)));
    debug_assert_eq!(x.len(), AFFECT_AT);
    match feel {
        Some(f) => x.extend_from_slice(f),
        None => x.extend([Fx::ZERO; AFFECT_FEATURES]),
    }
    debug_assert_eq!(x.len(), FEATURES);
    x
}

/// A person's affect as network input: mood, then the two strongest channels.
pub fn feel_features(a: &overmind::affect::Affect) -> [Fx; AFFECT_FEATURES] {
    let [(c1, v1), (c2, v2)] = a.top_two();
    let at = |c: overmind::affect::Channel| Fx((c as i32 + 1) * 65536 / 16);
    [a.valence, a.arousal, a.control, at(c1), v1.to_fx(), at(c2), v2.to_fx()]
}

/// The selection `Rules::choose` applies to scored options: the best, and at most one more
/// of another kind (two when the frame is the person's own) when it scores high enough.
fn select(w: &Weighing, mut scored: Vec<Choice>) -> Vec<Choice> {
    scored.sort_by(|a, b| b.score.cmp(&a.score).then(a.intent.kind().cmp(&b.intent.kind())));
    let Some(first) = scored.first().cloned() else { return Vec::new() };
    if first.intent == Intent::Nothing {
        return vec![first];
    }
    let most = if w.own { 3 } else { 2 };
    let mut out = vec![first];
    for c in scored.into_iter().skip(1) {
        let fresh = !out.iter().any(|o| o.intent.kind() == c.intent.kind());
        if out.len() < most && c.score >= SECOND && fresh && c.intent != Intent::Nothing {
            out.push(c);
        }
    }
    out
}

/// The net's own choice among the options the rules propose, and the choice taken after the
/// rules' check: `((what the net chose, what stands), fell back)`. The net ranks the options by
/// its score of their kind; the same selection as the rules applies (one more of another kind
/// when the rules rate it at `SECOND` or more). The check refuses a first choice the rules rate
/// under `CHECK_MIN`, and doing nothing where the rules' best option is rated `CHECK_STRONG` or
/// more; the rules' choice then stands.
fn decide_among(w: &Weighing, scores: &[Fx], base: &[Choice]) -> ((Vec<Choice>, Vec<Choice>), bool) {
    let mut ranked: Vec<(i32, Choice)> = w
        .options
        .iter()
        .enumerate()
        .map(|(k, i)| {
            let (rule, drive) = Rules::score(w, i, k);
            (scores[i.kind() as usize].0 >> 8, Choice { intent: i.clone(), score: rule, drive })
        })
        .collect();
    ranked.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.score.cmp(&a.1.score)).then(a.1.intent.kind().cmp(&b.1.intent.kind())));
    let mut it = ranked.into_iter().map(|(_, c)| c);
    let Some(first) = it.next() else { return ((Vec::new(), base.to_vec()), false) };
    let best_rule = base.first().map_or(0, |c| c.score);
    let refused = if first.intent == Intent::Nothing { best_rule >= CHECK_STRONG && base.first().is_some_and(|c| c.intent != Intent::Nothing) } else { first.score < CHECK_MIN };
    let mut out = vec![first];
    if out[0].intent != Intent::Nothing {
        let most = if w.own { 3 } else { 2 };
        for c in it {
            let fresh = !out.iter().any(|o| o.intent.kind() == c.intent.kind());
            if out.len() < most && c.score >= SECOND && fresh && c.intent != Intent::Nothing {
                out.push(c);
            }
        }
    }
    let stands = if refused { base.to_vec() } else { out.clone() };
    ((out, stands), refused)
}

fn same(a: &[Choice], b: &[Choice]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.intent == y.intent)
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

    /// `weigh` with the context of the decision, which the nets read when they read the vector.
    pub fn weigh_in(&mut self, w: &Weighing, rules: &mut dyn Will, now_day: u32, ctx: Option<&lingua::mcl::Context>) -> (Vec<Choice>, Option<u64>) {
        let base = rules.choose(w);
        let who = w.who.index();
        if self.cfg.mode == Mode::Rules || who >= self.states.len() {
            return (base, None);
        }
        let st = &mut self.states[who];
        st.expire(now_day);
        let own = features_with(w, self.affect.then(|| self.feel.get(who)).flatten());
        let x = match (self.wide, ctx) {
            (true, Some(c)) => inputs::inputs(c, inputs::Old { weighing: Some(&own), ..Default::default() }),
            _ => own,
        };
        st.step(&self.topo, &x, &self.cfg.mask);
        let scores = st.scores(&self.topo, &self.cfg.mask);
        let m = self.cfg.net_max.min(40) as i64;
        let scored: Vec<Choice> = w
            .options
            .iter()
            .enumerate()
            .map(|(k, i)| {
                let (rule, drive) = Rules::score(w, i, k);
                let pts = ((scores[i.kind() as usize].0 as i64 * 4 * m) >> 16).clamp(-m, m) as i32;
                Choice { intent: i.clone(), score: (rule as i32 + pts).clamp(0, 100) as u8, drive }
            })
            .collect();
        let net = if self.intents {
            let (chosen, fell_back) = decide_among(w, &scores, &base);
            self.intent_tally.decisions += 1;
            self.intent_tally.differs += !same(&chosen.0, &base) as u32;
            self.intent_tally.fell_back += fell_back as u32;
            let taken = if self.cfg.mode == Mode::Net { chosen.1.clone() } else { base.clone() };
            self.last_intent = Some(IntentNote { who: w.who, rules: base.clone(), net: chosen.0.clone(), fell_back, taken });
            chosen.1
        } else {
            select(w, scored)
        };
        self.total += 1;
        self.agreed += same(&net, &base) as u32;
        let out = if self.cfg.mode == Mode::Net { net } else { base };
        let Some(first) = out.first() else { return (out, None) };
        let k = first.intent.kind() as usize;
        if self.tap && self.wide && ctx.is_some() {
            self.tapped.push(Tapped { who: w.who, day: now_day, kind: k as u16, x });
        }
        let ex = self.topo.range(Module::Executive);
        let e = ex.len();
        let features = (0..e).filter(|&j| st.h[ex.start + j] != Fx::ZERO).map(|j| ((k * e + j) as u32, st.h[ex.start + j])).collect();
        self.decisions += 1;
        let id = self.decisions;
        st.expect(Prediction { decision: id, output: k as u16, expect: scores[k], features, expires: now_day + OUTCOME_DAYS });
        self.explains.push((id, st.explain(&self.topo, k)));
        if self.explains.len() > EXPLAINS {
            self.explains.remove(0);
        }
        (out, Some(id))
    }

    /// Opens a pending prediction for a choice the rules made without `weigh` (accepting a
    /// promise, lending, a meal), so that an outcome the person will observe has something to
    /// attach to. `score` is the rule's own score (0..100), taken as what is expected; the
    /// features are the person's executive state as it is now, as in `weigh`. Returns the
    /// decision id, or nothing when the person has no mind.
    pub fn predict(&mut self, who: PersonId, kind: Kind, score: u8, now_day: u32, expires: u32) -> Option<u64> {
        if self.cfg.mode == Mode::Rules {
            return None;
        }
        let st = self.states.get_mut(who.index())?;
        st.expire(now_day);
        let k = kind as usize;
        let ex = self.topo.range(Module::Executive);
        let e = ex.len();
        let features = (0..e).filter(|&j| st.h[ex.start + j] != Fx::ZERO).map(|j| ((k * e + j) as u32, st.h[ex.start + j])).collect();
        self.decisions += 1;
        let id = self.decisions;
        st.expect(Prediction { decision: id, output: k as u16, expect: frac(score.min(100)), features, expires });
        Some(id)
    }

    /// An outcome the person observed for a decision of theirs. Returns whether any
    /// parameter changed. An outcome id is credited once.
    pub fn observe(&mut self, who: PersonId, decision: u64, outcome_id: u64, value: Fx, now_day: u32) -> bool {
        let Some(st) = self.states.get_mut(who.index()) else { return false };
        let o = Outcome { id: outcome_id, decision, value };
        st.observe_masked(&self.topo, &o, &self.cfg.learner, now_day, &self.cfg.mask).is_some_and(|u| !u.applied.is_empty())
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

    /// The mind of `who` steps once on the inputs of a speak decision (the table in the module
    /// documentation). Returns what is applied to the rules' willingness and latency: in `Net`
    /// mode the net's willingness points (at most `net_max`) and delay (at most `DELAY_MAX`
    /// seconds), else nothing; the decision, with what the net would have done, is kept in
    /// `last_speak`. With no mind for `who` (Rules mode, a visitor) nothing is done.
    pub fn speak_score(&mut self, who: PersonId, f: &SpeakFeatures, now_day: u32) -> Speak {
        self.speak_decision(who, f, now_day).0
    }

    /// As `speak_score`, with the id of the decision opened for the reply's outcome.
    pub(crate) fn speak_decision(&mut self, who: PersonId, f: &SpeakFeatures, now_day: u32) -> (Speak, Option<u64>) {
        if self.cfg.mode == Mode::Rules {
            return (Speak::default(), None);
        }
        let Some(st) = self.states.get_mut(who.index()) else { return (Speak::default(), None) };
        st.expire(now_day);
        st.step(&self.topo, &speak_input(f), &self.cfg.mask);
        let scores = st.scores(&self.topo, &self.cfg.mask);
        let at = |k: usize| scores.get(k).map_or(0, |s| i64::from(s.0));
        let m = i64::from(self.cfg.net_max.min(40));
        let net = ((at(SPEAK_OUT) * 4 * m) >> 16).clamp(-m, m) as i8;
        let d = i64::from(DELAY_MAX);
        let delay = ((at(DELAY_OUT) * 4 * d) >> 16).clamp(-d, d) as i8;
        let applied = self.cfg.mode == Mode::Net;
        let fin = if applied { (i16::from(f.willing) + i16::from(net)).clamp(0, 100) as u8 } else { f.willing };
        let ex = self.topo.range(Module::Executive);
        let e = ex.len();
        let features = (0..e).filter(|&j| st.h[ex.start + j] != Fx::ZERO).map(|j| ((SPEAK_OUT * e + j) as u32, st.h[ex.start + j])).collect();
        self.decisions += 1;
        let id = self.decisions;
        st.expect(Prediction { decision: id, output: SPEAK_OUT as u16, expect: scores.get(SPEAK_OUT).copied().unwrap_or(Fx::ZERO), features, expires: now_day + OUTCOME_DAYS });
        self.last_speak = Some(SpeakNote { who, rule: f.willing, net, fin, delay, applied, decision: id });
        let out = if applied { Speak { score: net, delay_secs: delay } } else { Speak::default() };
        (out, Some(id))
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

    /// The five heads' scores of each candidate's features, from `who`'s own state. The mind
    /// steps once on the candidates' context first, so that the scores come from its present
    /// state. Nothing is written to the world; in no mode do the heads create anything.
    pub fn head_scores(&mut self, who: PersonId, feats: &[Feats], now_day: u32) -> Vec<[Fx; HEADS]> {
        let Some(st) = self.states.get_mut(who.index()) else { return vec![[Fx::ZERO; HEADS]; feats.len()] };
        st.expire(now_day);
        st.step(&self.topo, &heads::context(feats), &self.cfg.mask);
        let learned = self.preds.get(who.index()).filter(|p| p.learned());
        let tally = &mut self.head_tally;
        feats
            .iter()
            .map(|f| {
                let mut s = heads::scores(&self.topo, st, &self.cfg.mask, f);
                // What this resident has learned from its own observed outcomes, on top of the prior.
                if let Some(p) = learned {
                    for h in Head::ALL {
                        if !self.cfg.mask.is_off(h.module()) {
                            s[h as usize] = s[h as usize] + p.bonus(h, f);
                        }
                    }
                }
                // The floor head may put a line off only for a reason the features show: the one
                // spoken to is busy or away, or the motive has just been spoken. Otherwise the
                // floor is free and the line goes at the next look; a hold lasts one look.
                let fl = Head::Floor as usize;
                if s[fl] < Fx::ZERO {
                    let busy = !f.is_unknown(heads::at::AVAILABLE) && f.get(heads::at::AVAILABLE) < Fx::from_ratio(1, 2);
                    let cooling = f.get(heads::at::COOLDOWN) > Fx::ZERO;
                    if busy || cooling {
                        tally.floor_held_busy += u32::from(busy);
                        tally.floor_held_cooling += u32::from(!busy && cooling);
                        s[fl] = s[fl].max(FLOOR_HOLD);
                    } else {
                        tally.floor_freed += 1;
                        s[fl] = Fx::ZERO;
                    }
                }
                s
            })
            .collect()
    }

    /// True when outcomes the resident observes move its heads: the net decides and a learner is set.
    pub fn learns(&self) -> bool {
        self.cfg.mode == Mode::Net && self.cfg.learner != Learner::Off
    }

    /// Keeps what the heads saw of each candidate (by key) until one is said.
    pub fn remember_scores(&mut self, who: PersonId, seen: Vec<(u64, Feats, [Fx; HEADS])>) {
        let decision = self.head_tally.decisions as u64;
        if let Some(slot) = self.seen.get_mut(who.index()) {
            // Scheduled lines are said a little after the decision: the latest of each key is kept.
            slot.retain(|o| !seen.iter().any(|n| n.0 == o.0));
            slot.extend(seen.into_iter().map(|(k, f, p)| (k, f, p, decision)));
            if slot.len() > SEEN_MAX {
                slot.drain(..slot.len() - SEEN_MAX);
            }
        }
    }

    /// Opens a prediction for a line just said: the head of `kind` stated how likely it is that
    /// the outcome follows, from what it saw of the candidate `key`. Nothing when the heads did not
    /// score that candidate (Rules mode, a visitor, a line from before the decision).
    #[allow(clippy::too_many_arguments)]
    pub fn open_prediction(&mut self, who: PersonId, key: u64, kind: PKind, now: u64, deadline: u64, target: u32, tag: u16) -> Option<predict::PredictionId> {
        if self.cfg.mode == Mode::Rules {
            return None;
        }
        let &(_, f, per, decision) = self.seen.get(who.index())?.iter().find(|s| s.0 == key)?;
        let p = predict::probability(per[kind.head() as usize]);
        let pr = self.preds.get_mut(who.index())?;
        pr.set_now(now);
        // A repeated line makes the earlier prediction of the same thing moot.
        let stale: Vec<_> = pr.open_predictions().iter().filter(|q| q.kind == kind && q.target == target && q.tag == tag).map(|q| q.id).collect();
        for id in stale {
            pr.resolve(id, Resolution::Cancelled, 0, false);
        }
        Some(pr.open(who.0, decision, kind, p, f, now, deadline, target, tag).0)
    }

    /// Opens a prediction that a promise or a loan said will be kept: the head of `kind` states how
    /// likely, from the resident's own trust in the other and what the head learnt. `id` is the
    /// commitment, kept in the tag. Nothing in Rules mode or for one with no mind.
    #[allow(clippy::too_many_arguments)]
    pub fn open_commitment_prediction(&mut self, who: PersonId, kind: PKind, id: u32, with: PersonId, trust: i8, liking: i8, now: u64, deadline: u64) -> Option<predict::PredictionId> {
        if self.cfg.mode == Mode::Rules {
            return None;
        }
        let pct = |v: i8| Fx::from_ratio(i32::from(v), 100);
        let f = Feats::new().set(heads::at::KIND_REPLY, Fx::ONE).set(heads::at::TRUST, pct(trust)).set(heads::at::LIKING, pct(liking));
        let pr = self.preds.get_mut(who.index())?;
        pr.set_now(now);
        let p = predict::probability(pr.bonus(kind.head(), &f));
        let decision = u64::from(id);
        Some(pr.open(who.0, decision, kind, p, f, now, deadline, with.0, id as u16).0)
    }

    /// The resident's open predictions.
    pub fn open_predictions(&self, who: PersonId) -> Vec<predict::Prediction> {
        self.preds.get(who.index()).map_or_else(Vec::new, |p| p.open_predictions().to_vec())
    }

    /// Resolves one of the resident's predictions from what it perceived. Only observed labels
    /// train, and only when `learns`; the head's module being masked off freezes it.
    pub fn resolve_prediction(&mut self, who: PersonId, id: predict::PredictionId, res: Resolution, outcome: u64) -> Option<predict::Resolved> {
        let kind = self.preds.get(who.index())?.open_predictions().iter().find(|q| q.id == id)?.kind;
        let learn = self.learns() && !self.cfg.mask.is_off(kind.head().module());
        self.preds.get_mut(who.index())?.resolve(id, res, outcome, learn)
    }

    /// Tells the resident's predictor the moment (game seconds), to stamp what it resolves.
    pub fn tell_now(&mut self, who: PersonId, now: u64) {
        if let Some(p) = self.preds.get_mut(who.index()) {
            p.set_now(now);
        }
    }

    /// Censors the resident's predictions whose deadline has passed.
    pub fn expire_predictions(&mut self, who: PersonId, now: u64) {
        if let Some(p) = self.preds.get_mut(who.index()) {
            p.expire(now);
        }
    }

    /// The resident's predictor, for the research view and the tests.
    pub fn predictor(&self, who: PersonId) -> Option<&Predictor> {
        self.preds.get(who.index())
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

/// The meals a resident ate (`entries` start at ledger index `first`): eating lowered their
/// hunger, which only they feel. The choice was the rules' own, so a prediction is opened at
/// the moment of choosing (expect: the rule's score for a meal, 70) and the outcome, +1, is
/// credited at once. The id is (meal, who, ledger index): a replay credits it once.
pub(crate) fn credit_meals(m: &mut Minds, entries: &[crate::ledger::Entry], first: usize, today: u32) {
    for (i, e) in entries.iter().enumerate() {
        if let crate::ledger::Entry::Eaten { by, .. } = e {
            if let Some(d) = m.predict(*by, Kind::Request, 70, today, today + OUTCOME_DAYS) {
                m.observe(*by, d, outcome_id(MEAL, *by, *by, (first + i) as u32), Fx::ONE, today);
            }
        }
    }
}

/// How long after a line its outcome still counts: two game hours.
const PREDICT_FOR: u64 = 2 * kernel::GameTime::HOUR;

/// What names a candidate among those of one decision: its kind, target and motive.
fn candidate_key(c: &crate::motive::Candidate) -> u64 {
    use crate::motive::Motive;
    use crate::organic::SpeechTarget;
    let motive = match c.motive {
        Motive::Shortage(k) => 0x100 | k as u64,
        Motive::Hunger => 1,
        Motive::Body => 1,
        Motive::HeardNeed => 2,
        Motive::Question => 3,
        Motive::Greeting => 4,
    };
    let to = match c.target {
        SpeechTarget::Person(p) => u64::from(p.0) + 2,
        SpeechTarget::SelfTalk => 1,
        _ => 0,
    };
    (c.kind as u64) << 48 | to << 16 | motive
}

/// An outcome id from the parts of the event it came from.
fn outcome_key(parts: &[u64]) -> u64 {
    let mut h = Hash64::new();
    for p in parts {
        h.u64(*p);
    }
    h.finish()
}

/// What `who` perceived that settles prediction `p`, with the id of the event: the answer it heard
/// to its request, or how the sale it was party to ended.
fn observed(mo: &crate::motive::Motives, who: PersonId, p: &predict::Prediction) -> Option<(Resolution, u64)> {
    use crate::motive::{Answer, Ending};
    let to = PersonId(p.target);
    let opened = kernel::GameTime(p.opened_at);
    let sale = |buyer: PersonId, seller: PersonId, any_kind: bool| {
        mo.outcomes().iter().find(|o| o.who == buyer && o.to == seller && o.at >= opened && (any_kind || o.kind as u16 == p.tag)).map(|o| {
            let res = if matches!(o.ending, Ending::Bought { .. }) { Resolution::ObservedSuccess } else { Resolution::ObservedFailure };
            (res, outcome_key(&[2, u64::from(buyer.0), u64::from(seller.0), o.kind as u64, o.at.0, matches!(o.ending, Ending::Bought { .. }) as u64]))
        })
    };
    match p.kind {
        PKind::RequestAnswered => {
            let thing = ASKED.iter().copied().find(|&t| t as u16 == p.tag)?;
            let a = mo.asked(who, to, thing).filter(|a| a.at >= opened)?;
            let res = match a.answer? {
                Answer::Has(n) if n > 0 => Resolution::ObservedSuccess,
                Answer::Quoted { .. } => Resolution::ObservedSuccess,
                Answer::Has(_) | Answer::NoStock | Answer::Refused => Resolution::ObservedFailure,
            };
            Some((res, outcome_key(&[1, u64::from(who.0), u64::from(to.0), u64::from(p.tag), p.opened_at])))
        }
        PKind::SaleMade => sale(who, to, false),
        PKind::OfferTaken => sale(to, who, true),
        // A promise or a loan said: resolved only for one who saw how it ended.
        PKind::PromiseKept | PKind::LoanReturned => {
            let c = mo.spoken().all().iter().find(|c| c.id as u16 == p.tag && c.made_at.0 <= p.opened_at && ((c.promiser == who && c.promisee == to) || (c.promisee == who && c.promiser == to)))?;
            if !c.seen_by.contains(&who) {
                return None;
            }
            let res = match c.fate {
                crate::commitment::Fate::Kept(_) => Resolution::ObservedSuccess,
                crate::commitment::Fate::Broken(_) => Resolution::ObservedFailure,
                crate::commitment::Fate::Open => return None,
            };
            Some((res, outcome_key(&[5, u64::from(c.id), u64::from(who.0), u64::from(c.promiser.0), c.made_at.0])))
        }
    }
}

/// The things a request may be about.
const ASKED: [world::things::Kind; 22] = {
    use world::things::Kind::*;
    [Table, Shelf, Counter, Barrel, Chest, Basket, Bowl, Cup, Loaf, Stew, Grain, Flour, Seed, Wood, Plank, Axe, Saw, Hammer, Spade, Notebook, Key, Lamp]
};

impl Life {
    /// Keeps what the heads saw of each candidate of `who`'s decision, so that a line said from one
    /// of them can state what it expects (organic speech; a no-op without minds).
    pub(crate) fn remember_candidates(&mut self, who: PersonId, cands: &[crate::motive::Candidate], feats: &[Feats], per: &[[Fx; HEADS]]) {
        if let Some(m) = self.minds.as_mut() {
            m.remember_scores(who, cands.iter().zip(feats).zip(per).map(|((c, f), p)| (candidate_key(c), *f, *p)).collect());
        }
    }

    /// A line was said from `c`: the resident states what it expects of it. A request for a thing
    /// expects an answer and a sale; an offer of stock expects to be taken up.
    pub(crate) fn open_predictions_for(&mut self, who: PersonId, c: &crate::motive::Candidate, now: GameTime) {
        use crate::motive::{CandKind, Motive};
        use crate::organic::SpeechTarget;
        let Some(m) = self.minds.as_mut() else { return };
        let SpeechTarget::Person(to) = c.target else { return };
        let key = candidate_key(c);
        let deadline = now.0 + PREDICT_FOR;
        match (c.kind, c.motive) {
            (CandKind::ExpressNeed, Motive::Shortage(k)) => {
                for kind in [PKind::RequestAnswered, PKind::SaleMade] {
                    m.open_prediction(who, key, kind, now.0, deadline, to.0, k as u16);
                }
            }
            (CandKind::Volunteer, Motive::HeardNeed) => {
                m.open_prediction(who, key, PKind::OfferTaken, now.0, deadline, to.0, 0);
            }
            _ => {}
        }
    }

    /// Both who took part in a commitment said in speech state whether they expect it kept.
    pub(crate) fn open_commitment_predictions(&mut self, c: &crate::commitment::Spoken, soc: &overmind::Society) {
        use crate::commitment::SpokenKind;
        let Some(m) = self.minds.as_mut() else { return };
        let deadline = c.deadline.0 + crate::commitment::GRACE + kernel::GameTime::HOUR;
        // The one who owes expects to keep its word; the one owed, that it will be kept.
        let owed = if matches!(c.kind, SpokenKind::Loan(_)) { PKind::LoanReturned } else { PKind::PromiseKept };
        for (who, with, kind) in [(c.promiser, c.promisee, PKind::PromiseKept), (c.promisee, c.promiser, owed)] {
            if who.index() >= self.folk {
                continue;
            }
            let r = soc.minds.relation(who, with);
            m.open_commitment_prediction(who, kind, c.id, with, r.trust, r.liking, c.made_at.0, deadline);
        }
    }

    /// The resident looks at what it perceived since it spoke: a reply it heard, a sale it was party
    /// to. Each open prediction that those settle is resolved, and the ones past their deadline are
    /// censored. Nothing the resident did not perceive is read.
    pub(crate) fn resolve_predictions(&mut self, who: PersonId, now: GameTime) {
        let Some(m) = self.minds.as_mut() else { return };
        m.tell_now(who, now.0);
        let open = m.open_predictions(who);
        if open.is_empty() {
            return;
        }
        let mo = self.chat.motives();
        let settled: Vec<_> = open.iter().filter_map(|p| observed(mo, who, p).map(|(r, o)| (p.id, r, o))).collect();
        for (id, r, o) in settled {
            m.resolve_prediction(who, id, r, o);
        }
        m.expire_predictions(who, now.0);
    }

    /// Gives each townsperson a mind; the rules remain behind them.
    pub fn set_minds(&mut self, mut m: Minds) {
        if self.affect {
            m.enable_affect(self.seed, self.folk);
        }
        self.minds = Some(m);
    }

    /// Remembers which decision a plan came from.
    pub(crate) fn tag_decision(&mut self, who: PersonId, mark: u32, decision: u64) {
        if self.plans[who.index()].iter().any(|p| p.mark == mark) {
            self.decisions.push((who, mark, decision));
        }
    }

    /// The person observes how a plan ended: carried out, or given up unfulfilled.
    pub(crate) fn credit(&mut self, who: PersonId, mark: u32, ending: u64, now_day: u32) {
        let Some(at) = self.decisions.iter().position(|&(p, m, _)| p == who && m == mark) else { return };
        let (_, _, decision) = self.decisions.remove(at);
        let value = if ending == DONE { Fx::ONE } else { -Fx::ONE };
        if let Some(m) = &mut self.minds {
            m.observe(who, decision, decision << 2 | ending, value, now_day);
        }
    }

    /// An intent carried out at once, as a place avoided: observed as done.
    pub(crate) fn credit_now(&mut self, who: PersonId, decision: u64, now_day: u32) {
        if let Some(m) = &mut self.minds {
            m.observe(who, decision, decision << 2 | DONE, Fx::ONE, now_day);
        }
    }
}

const _: () = assert!(KINDS == 8);

pub mod inputs;
pub mod speech;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{Board, Ctx, Life};
    use kernel::Unit;
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::{Gist, Params, Who, Sheet, Skill, Temperament};

    fn persona() -> Persona {
        let h = Unit::HALF;
        Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } }
    }

    fn net(max: u8, mask: Mask, learner: Learner, mode: Mode) -> Config {
        Config { mode, profile: Profile::P64, learner, mask, net_max: max, weights: None }
    }

    const BANDIT: Learner = Learner::Bandit { rate: Fx(1 << 14) };

    /// Runs a town of 16 for whole days as the binaries do.
    fn go(seed: u64, cfg: Option<Config>, days: u32) -> (u64, Vec<String>, Life) {
        let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
        let mut board = Board::on_square(&world);
        let mut sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        if let Some(c) = cfg {
            life.set_minds(Minds::new(c, seed, sim.world().people.len()));
        }
        life.record_choices(true);
        for _ in 0..days * 24 * 60 {
            sim.advance(60);
            let mut timed = Vec::new();
            sim.drain_timed(&mut timed);
            let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
            for t in &timed {
                life.happening(t, None, &mut cx);
            }
            life.tick(&mut cx);
            if cx.sim.now().day() > cx.board.day && cx.sim.now().hour() >= 6 {
                life.morning(&mut cx);
            }
            life.take();
        }
        let hash = crate::domain_hash(&sim, &soc, &life, &board);
        let records = life.take_records();
        (hash, records, life)
    }

    #[test]
    fn rules_config_changes_nothing() {
        for seed in 1..=3 {
            let (a, ra, _) = go(seed, None, 3);
            let (b, rb, _) = go(seed, Some(Config::rules()), 3);
            assert_eq!(a, b);
            assert_eq!(ra, rb);
            assert!(!ra.is_empty());
        }
    }

    /// The records without their policy field.
    fn bare(records: &[String]) -> Vec<String> {
        records.iter().map(|r| r.split('|').enumerate().filter(|(i, _)| *i != 1).map(|(_, f)| f).collect::<Vec<_>>().join("|")).collect()
    }

    #[test]
    fn zero_net_equals_rules_and_compare_never_changes() {
        for seed in 1..=3 {
            let (a, ra, _) = go(seed, None, 3);
            let (_, rz, lz) = go(seed, Some(net(0, Mask::none(), Learner::Off, Mode::Net)), 3);
            assert_eq!(bare(&ra), bare(&rz));
            let (agreed, total) = lz.minds.as_ref().unwrap().compare_agreement();
            assert!(total > 0 && agreed == total);
            let (_, rc, lc) = go(seed, Some(net(20, Mask::none(), Learner::Off, Mode::Compare)), 3);
            assert_eq!(ra, rc);
            let (agreed, total) = lc.minds.as_ref().unwrap().compare_agreement();
            assert!(total > 0 && agreed < total, "{agreed}/{total}");
            let _ = a;
        }
    }

    /// (changed, total) of weighings over seeds 1 to 3, three days each.
    fn share(mask: Mask, learner: Learner) -> (u32, u32) {
        let (mut agreed, mut total) = (0, 0);
        for seed in 1..=3 {
            let (_, _, l) = go(seed, Some(net(20, mask, learner, Mode::Net)), 3);
            let (a, t) = l.minds.as_ref().unwrap().compare_agreement();
            agreed += a;
            total += t;
        }
        (total - agreed, total)
    }

    #[test]
    fn net_changes_some_choices_and_the_executive_mask_changes_the_share() {
        let (changed, total) = share(Mask::none(), Learner::Off);
        let (masked, total_masked) = share(Mask::none().off(Module::Executive), Learner::Off);
        eprintln!("changed {changed}/{total}; with the Executive off {masked}/{total_masked}");
        assert!(changed > 0, "{changed}/{total}");
        assert_ne!(changed, masked);
    }

    #[test]
    fn learning_runs_in_a_town_and_is_deterministic() {
        let cfg = net(20, Mask::none(), BANDIT, Mode::Net);
        let (a, ra, la) = go(2, Some(cfg), 3);
        let (b, rb, _) = go(2, Some(cfg), 3);
        assert_eq!((a, &ra), (b, &rb));
        let m = la.minds.as_ref().unwrap();
        let updates: u32 = (0..16).map(|i| m.state(PersonId(i)).unwrap().updates()).sum();
        assert!(updates > 0);
        let (c, _, _) = go(2, Some(net(20, Mask::none(), Learner::Off, Mode::Net)), 3);
        assert_ne!(a, c);
    }

    pub(crate) fn weighing(who: u32) -> Weighing {
        let claim = know::claim::Claim::from_gist(&Gist::new("Attack").agent(Who::Someone).patient(Who::Person(PersonId(who))));
        Weighing {
            who: PersonId(who),
            claim: claim.clone(),
            press: [90, 0, 20, 30, 40],
            pressure: [50, 20, 30, 10, 60],
            vector: crate::Vector { weight: [60, 40, 50, 30, 70], bias: [0; KINDS] },
            options: vec![Intent::Warn { claim: claim.clone() }, Intent::Post { claim }, Intent::Nothing],
            own: true,
            roll: 0x1234_5678_9abc_def0,
        }
    }

    /// The check of the rules: the net's choice is among the options, and a refused one is the rules' own.
    #[test]
    fn the_net_chooses_among_the_options_and_the_rules_check_it() {
        let (mut tried, mut refused, mut differs) = (0, 0, 0);
        for seed in 1..=8u64 {
            let mut m = Minds::new(net(20, Mask::none(), Learner::Off, Mode::Net), seed, 3);
            m.decide_intents(true);
            for who in 0..3u32 {
                for roll in 0..12u64 {
                    let mut w = weighing(who);
                    w.roll = w.roll.wrapping_mul(roll + 1).wrapping_add(roll);
                    w.press[1] = (roll * 9) as u8;
                    let (out, _) = m.weigh(&w, &mut Rules, 1);
                    let note = m.last_intent().unwrap().clone();
                    assert!(!out.is_empty());
                    assert!(out.iter().chain(&note.net).all(|c| w.options.contains(&c.intent)), "an answer the rules did not propose");
                    assert_eq!(out, note.taken);
                    if note.fell_back {
                        refused += 1;
                        assert_eq!(out, note.rules, "a refused choice is the rules'");
                    } else {
                        assert_eq!(out, note.net);
                    }
                    differs += (note.net != note.rules) as u32;
                    tried += 1;
                }
            }
            let t = m.intent_tally();
            assert_eq!(t.decisions, 36);
        }
        assert!(differs > 0 && differs < tried, "the net should differ sometimes: {differs}/{tried}");
        assert!(refused < tried, "{refused}/{tried}");
        // Off by default: the same weighings change nothing and count nothing.
        let mut m = Minds::new(net(20, Mask::none(), Learner::Off, Mode::Net), 1, 3);
        m.weigh(&weighing(1), &mut Rules, 1);
        assert_eq!(m.intent_tally(), IntentTally::default());
        assert!(m.last_intent().is_none());
    }

    #[test]
    fn the_check_refuses_idleness_against_a_strong_rule_and_a_worthless_choice() {
        let mut w = weighing(1);
        w.options = vec![Intent::Nothing, Intent::Post { claim: w.claim.clone() }];
        w.press = [100; 5];
        w.pressure = [100; 5];
        w.vector.weight = [100; 5];
        let base = Rules.choose(&w);
        let best = base[0].score;
        assert!(best >= CHECK_STRONG, "{best}");
        let mut scores = vec![Fx::ZERO; 16];
        scores[Kind::Nothing as usize] = Fx::ONE;
        let ((net, stands), refused) = decide_among(&w, &scores, &base);
        assert_eq!(net[0].intent, Intent::Nothing);
        assert!(refused && stands == base);
        // A worthless first choice is refused as well.
        w.press = [0; 5];
        w.pressure = [0; 5];
        let base = Rules.choose(&w);
        let mut scores = vec![Fx::ZERO; 16];
        scores[Kind::Post as usize] = Fx::ONE;
        let ((net, stands), refused) = decide_among(&w, &scores, &base);
        assert!(net[0].intent != Intent::Nothing && net[0].score < CHECK_MIN);
        assert!(refused && stands == base);
    }

    #[test]
    fn compare_mode_with_the_net_deciding_changes_no_choice() {
        let mut m = Minds::new(net(20, Mask::none(), Learner::Off, Mode::Compare), 3, 3);
        m.decide_intents(true);
        for roll in 0..20u64 {
            let mut w = weighing(1);
            w.roll ^= roll * 0x9e37;
            let (out, _) = m.weigh(&w, &mut Rules, 1);
            assert_eq!(out, Rules.choose(&w));
        }
        assert_eq!(m.intent_tally().decisions, 20);
    }

    #[test]
    fn reading_the_vector_raises_the_inputs_and_is_off_by_default() {
        let mut m = Minds::new(net(20, Mask::none(), Learner::Off, Mode::Net), 3, 3);
        assert!(!m.reads_vector() && !m.intents_decide());
        assert_eq!(m.cfg.profile.inputs, 32);
        m.read_vector(3, 3);
        assert!(m.reads_vector());
        assert_eq!(m.cfg.profile.inputs as usize, inputs::LEN);
        assert_eq!(m.cfg.profile.units, 64);
    }

    #[test]
    fn bandit_changes_only_the_person_who_observed() {
        let mut m = Minds::new(net(20, Mask::none(), BANDIT, Mode::Net), 5, 3);
        let (_, d1) = m.weigh(&weighing(1), &mut Rules, 1);
        let (_, d0) = m.weigh(&weighing(0), &mut Rules, 1);
        let (d1, d0) = (d1.unwrap(), d0.unwrap());
        let (before0, before2) = (m.state(PersonId(0)).unwrap().clone(), m.state(PersonId(2)).unwrap().clone());
        assert!(m.state(PersonId(1)).unwrap().deltas().is_empty());
        assert!(m.observe(PersonId(1), d1, 100, Fx::ONE, 1));
        assert!(!m.state(PersonId(1)).unwrap().deltas().is_empty());
        assert_eq!(m.state(PersonId(0)).unwrap(), &before0);
        assert_eq!(m.state(PersonId(2)).unwrap(), &before2);
        // Person 0 observing someone else's decision changes nothing.
        assert!(!m.observe(PersonId(0), d1, 101, Fx::ONE, 1));
        assert_eq!(m.state(PersonId(0)).unwrap(), &before0);
        // The same outcome id twice changes parameters once.
        let (_, e1) = m.weigh(&weighing(1), &mut Rules, 1);
        let once = m.state(PersonId(1)).unwrap().clone();
        assert!(!m.observe(PersonId(1), e1.unwrap(), 100, Fx::ONE, 1));
        assert_eq!(m.state(PersonId(1)).unwrap().deltas(), once.deltas());
        assert!(m.observe(PersonId(0), d0, 102, -Fx::ONE, 1));
    }

    #[test]
    fn a_predicted_outcome_is_credited_once_and_only_to_its_person() {
        let mut m = Minds::new(net(20, Mask::none(), BANDIT, Mode::Net), 5, 3);
        m.stir(PersonId(1));
        let id = outcome_id(PROMISE_RESULT, PersonId(1), PersonId(9), 4);
        assert_eq!(id, outcome_id(PROMISE_RESULT, PersonId(1), PersonId(9), 4));
        assert_ne!(id, outcome_id(PROMISE_RESULT, PersonId(1), PersonId(9), 5));
        let d = m.predict(PersonId(1), Kind::Request, 60, 1, 6).unwrap();
        assert!(m.predict(PersonId(7), Kind::Request, 60, 1, 6).is_none(), "no mind, no prediction");
        let other = m.state(PersonId(2)).unwrap().clone();
        assert!(m.observe(PersonId(1), d, id, Fx::ONE, 5));
        let once = m.state(PersonId(1)).unwrap().clone();
        // A replay: the same outcome, with a fresh prediction behind it, changes nothing.
        let d2 = m.predict(PersonId(1), Kind::Request, 60, 1, 6).unwrap();
        assert!(!m.observe(PersonId(1), d2, id, Fx::ONE, 5));
        assert_eq!(m.state(PersonId(1)).unwrap().deltas(), once.deltas());
        assert_eq!(m.state(PersonId(2)).unwrap(), &other);
        // Meals: credited once per ledger entry, on the eater.
        let e = [crate::ledger::Entry::Eaten { by: PersonId(2), kind: world::things::Kind::Loaf, qty: 1 }];
        m.stir(PersonId(2));
        credit_meals(&mut m, &e, 10, 3);
        let after = m.state(PersonId(2)).unwrap().updates();
        assert_eq!(after, 1);
        credit_meals(&mut m, &e, 10, 3);
        assert_eq!(m.state(PersonId(2)).unwrap().updates(), after);
    }

    #[test]
    fn learner_off_changes_nothing() {
        let mut m = Minds::new(net(20, Mask::none(), Learner::Off, Mode::Net), 5, 2);
        let (_, d) = m.weigh(&weighing(1), &mut Rules, 1);
        let before = m.state(PersonId(1)).unwrap().clone();
        assert!(!m.observe(PersonId(1), d.unwrap(), 7, Fx::ONE, 1));
        assert_eq!(m.state(PersonId(1)).unwrap(), &before);
    }

    #[test]
    fn features_fill_the_layout() {
        let x = features(&weighing(1));
        assert_eq!(x.len(), FEATURES);
        assert_eq!(x[0], frac(90));
        assert_eq!(x[15], Fx::ONE);
        assert_eq!(x[16], Fx::ZERO);
        assert_eq!(x[17], Fx::ONE);
    }

    #[test]
    fn version_names_the_configuration() {
        assert_eq!(Config::rules().version(), "town-rules-1");
        let v = net(20, Mask::none(), BANDIT, Mode::Net).version();
        assert!(v.starts_with("town-net-1/P64/bandit/max20/hash"), "{v}");
    }

    /// What `go` gave before the affect model existed, taken before that change: for seeds 1
    /// to 3 over three days, the domain hash and a hash of the decision records. They are in
    /// golden/town-minds.txt.
    fn records_hash(r: &[String]) -> u64 {
        let mut x = Hash64::new();
        for l in r {
            x.bytes(l.as_bytes());
        }
        x.finish()
    }

    #[test]
    fn affect_off_is_the_code_before_the_change() {
        let mut seen = String::new();
        for seed in 1..=3u64 {
            let (h, r, life) = go(seed, None, 3);
            assert!(!life.affect_on());
            let records = records_hash(&r);
            seen.push_str(&format!("seed {seed} domain {h:#018x} records {records:#018x} decisions {}\n", r.len()));
            // The same with the option set off explicitly, and with a rules config.
            let (h2, r2, _, _) = run_town(seed, Some(Config::rules()), 3, Feel::Off, false);
            assert_eq!((h2, records_hash(&r2)), (h, records), "seed {seed}");
        }
        golden::check("town-minds", &seen);
    }

    /// How the affect model is set in a run.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Feel {
        /// `set_affect(false)` called explicitly.
        Off,
        On,
        /// On, and everyone is held afraid and low: Fear and Sadness full, valence at the floor.
        Afraid,
    }

    fn afraid(soc: &Society, who: PersonId) -> overmind::affect::Feelings {
        let mut f = overmind::affect::Feelings::rest(&soc.people[who.index()].temperament);
        f.set(overmind::affect::Channel::Fear, Unit::ONE);
        f.set(overmind::affect::Channel::Sadness, Unit::ONE);
        f.valence = -Fx::ONE;
        f
    }

    /// Like `go`, with the affect model set, group conversations on or off, and a count of the
    /// conversations each person started.
    fn run_town(seed: u64, cfg: Option<Config>, days: u32, feel: Feel, groups: bool) -> (u64, Vec<String>, Life, Vec<u32>) {
        let world = genesis::generate(&Params { seed, size: 44, people: 16, ..Params::default() });
        let mut board = Board::on_square(&world);
        let mut sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        if groups {
            life.enable_group_conversations();
        }
        if let Some(c) = cfg {
            life.set_minds(Minds::new(c, seed, sim.world().people.len()));
        }
        life.set_affect(feel != Feel::Off, &mut soc);
        life.record_choices(true);
        let mut starts = vec![0u32; 16];
        let mut count = |reports: &[crate::Report]| {
            for r in reports {
                if let crate::What::Group(crate::conversation::GroupEvent::Start { first, .. }) = r.what {
                    starts[first.index()] += 1;
                }
            }
        };
        for _ in 0..days * 24 * 60 {
            sim.advance(60);
            if feel == Feel::Afraid {
                for i in 0..16 {
                    let who = PersonId(i);
                    let f = afraid(&soc, who);
                    soc.set_feelings(who, f);
                }
            }
            let mut timed = Vec::new();
            sim.drain_timed(&mut timed);
            let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
            for t in &timed {
                let step = life.happening(t, None, &mut cx);
                count(&step.reports);
            }
            count(&life.tick(&mut cx));
            if cx.sim.now().day() > cx.board.day && cx.sim.now().hour() >= 6 {
                count(&life.morning(&mut cx));
            }
            life.take();
        }
        let hash = crate::domain_hash(&sim, &soc, &life, &board);
        let records = life.take_records();
        (hash, records, life, starts)
    }

    #[test]
    fn affect_on_is_deterministic_and_changes_the_digest() {
        let cfg = net(20, Mask::none(), Learner::Off, Mode::Net);
        for c in [None, Some(cfg)] {
            let (a, ra, la, _) = run_town(2, c, 3, Feel::On, true);
            let (b, rb, _, _) = run_town(2, c, 3, Feel::On, true);
            assert_eq!((a, &ra), (b, &rb));
            assert!(la.affect_on());
            let (off, _, _, _) = run_town(2, c, 3, Feel::Off, true);
            assert_ne!(a, off, "the feelings are in the digest when on");
        }
    }

    #[test]
    fn affect_on_enables_the_features_and_bumps_the_version() {
        let cfg = net(20, Mask::none(), Learner::Off, Mode::Net);
        let mut m = Minds::new(cfg, 5, 3);
        assert!(m.version().starts_with("town-net-1/P64/"));
        m.enable_affect(5, 3);
        assert!(m.version().starts_with("town-net-2/P128/"), "{}", m.version());
        let w = weighing(1);
        let a = overmind::affect::Affect::from_tension(world::Tension::ZERO);
        let x = features_with(&w, Some(&feel_features(&a)));
        assert_eq!(x.len(), FEATURES);
        assert_eq!(&x[..32], &features(&w)[..32]);
        assert!(features(&w)[32..].iter().all(|v| *v == Fx::ZERO));
        // A person's affect is what the net sees.
        let mut soc = Society::new(vec![persona(); 2]);
        soc.enable_affect();
        let mut f = afraid(&soc, PersonId(0));
        f.arousal = Fx::ONE;
        soc.set_feelings(PersonId(0), f);
        let a = soc.affect_of(PersonId(0), world::Tension::ZERO).unwrap();
        let v = feel_features(&a);
        assert_eq!((v[0], v[1]), (-Fx::ONE, Fx::ONE));
        assert!(v[4] == Fx::ONE && v[6] == Fx::ONE && v[3] != v[5], "Fear and Sadness are the top two: {v:?}");
    }

    #[test]
    fn a_frightened_town_starts_fewer_conversations_than_the_paired_run() {
        let (mut normal, mut scared) = (0u32, 0u32);
        for seed in 1..=3 {
            let (_, _, _, a) = run_town(seed, None, 2, Feel::On, true);
            let (_, _, _, b) = run_town(seed, None, 2, Feel::Afraid, true);
            normal += a.iter().sum::<u32>();
            scared += b.iter().sum::<u32>();
        }
        eprintln!("conversations started over seeds 1-3, two days: at rest {normal}, held afraid {scared}");
        assert!(normal > 0, "the paired run has conversations to lose");
        assert!(scared < normal);
    }

    #[test]
    fn affect_on_starts_a_few_fewer_conversations_than_off_since_quarrels_count() {
        // A person at rest is always in the mood, so the gate costs nothing until feelings move. Since W10
        // quarrels move them (an insult each), so the town with affect starts a few fewer, never more,
        // and not much fewer.
        let (_, _, _, off) = run_town(1, None, 2, Feel::Off, true);
        let (_, _, _, on) = run_town(1, None, 2, Feel::On, true);
        let (off, on) = (off.iter().sum::<u32>(), on.iter().sum::<u32>());
        assert!(on <= off && on * 4 >= off * 3, "off {off}, on {on}");
    }

    /// One organic town for `days` days with the given minds; the domain hash and the totals of
    /// what the residents predicted and learned.
    fn organic(seed: u64, cfg: Config, days: u32) -> (u64, predict::Stats, u32) {
        let world = genesis::generate(&Params { seed, ..Params::default() });
        let mut board = Board::on_square(&world);
        let mut sim = Sim::new(world);
        let mut soc = Society::from_world(sim.world(), persona(), sim.now());
        let mut life = Life::new(&sim, &mut soc);
        life.set_minds(Minds::new(cfg, seed, sim.world().people.len()));
        life.set_living(&sim);
        life.set_speech_mode(crate::organic::SpeechMode::Organic);
        for _ in 0..days * 24 * 60 {
            sim.advance(60);
            let mut timed = Vec::new();
            sim.drain_timed(&mut timed);
            let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
            for t in &timed {
                life.happening(t, None, &mut cx);
            }
            life.tick(&mut cx);
            if cx.sim.now().day() > cx.board.day && cx.sim.now().hour() >= 6 {
                life.morning(&mut cx);
            }
            life.take();
        }
        let hash = crate::domain_hash(&sim, &soc, &life, &board);
        let m = life.minds().expect("minds");
        let mut total = predict::Stats::default();
        let mut learned = 0;
        for i in 0..sim.world().people.len() {
            let p = m.predictor(PersonId(i as u32)).expect("predictor");
            let s = p.stats();
            total.opened += s.opened;
            total.success += s.success;
            total.failure += s.failure;
            total.censored += s.censored;
            total.cancelled += s.cancelled;
            total.duplicates += s.duplicates;
            total.trained += s.trained;
            total.brier_n += s.brier_n;
            learned += u32::from(p.learned());
        }
        (hash, total, learned)
    }

    #[test]
    fn organic_net_with_learning_is_deterministic_and_learns_from_observed_outcomes() {
        let cfg = || Config::with(Mode::Net, true);
        let (h1, s1, l1) = organic(201, cfg(), 4);
        let (h2, s2, _) = organic(201, cfg(), 4);
        assert_eq!(h1, h2);
        assert_eq!(s1, s2);
        eprintln!("opened {} success {} failure {} censored {} cancelled {} duplicates {} trained {} residents learned {l1}", s1.opened, s1.success, s1.failure, s1.censored, s1.cancelled, s1.duplicates, s1.trained);
        assert!(s1.opened > 0, "lines were said with predictions");
        // Nothing trains that was not observed, and an outcome trains once.
        assert!(s1.trained <= s1.success + s1.failure - s1.duplicates);
        assert!(s1.trained > 0 && l1 > 0, "something was observed and learned");
    }

    #[test]
    fn organic_compare_records_predictions_and_learns_nothing() {
        let (_, s, learned) = organic(201, Config::with(Mode::Compare, true), 4);
        assert!(s.opened > 0);
        assert_eq!((s.trained, learned), (0, 0));
        // Net with no learner records too and does not learn.
        let (_, s, learned) = organic(201, Config::with(Mode::Net, false), 4);
        assert!(s.opened > 0);
        assert_eq!((s.trained, learned), (0, 0));
    }


    /// Seeds 201 to 203: after a warm-up of three days (with learning on or off), three days in
    /// which each head is left out in turn; the share of decisions it changes. Run with
    /// `--ignored --nocapture`.
    #[test]
    #[ignore = "a measurement: prints the per-head ablation shares with and without learning"]
    fn ablation_share_with_learning() {
        for learning in [false, true] {
            let (mut total, mut differs, mut net_vs_rules) = (0u32, [0u32; HEADS], 0u32);
            let (mut opened, mut labels, mut trained, mut brier, mut brier_n, mut wins) = (0u32, 0u32, 0u32, 0i64, 0u32, 0u32);
            for seed in 201..=203u64 {
                let world = genesis::generate(&Params { seed, ..Params::default() });
                let mut board = Board::on_square(&world);
                let mut sim = Sim::new(world);
                let mut soc = Society::from_world(sim.world(), persona(), sim.now());
                let mut life = Life::new(&sim, &mut soc);
                life.set_minds(Minds::new(Config::with(Mode::Net, learning), seed, sim.world().people.len()));
                life.set_living(&sim);
                life.set_speech_mode(crate::organic::SpeechMode::Organic);
                let mut warm = HeadTally::default();
                for step in 0..6 * 24 * 60 {
                    if step == 3 * 24 * 60 {
                        warm = life.minds().expect("minds").head_tally();
                    }
                    sim.advance(60);
                    let mut timed = Vec::new();
                    sim.drain_timed(&mut timed);
                    let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
                    for t in &timed {
                        life.happening(t, None, &mut cx);
                    }
                    life.tick(&mut cx);
                    if cx.sim.now().day() > cx.board.day && cx.sim.now().hour() >= 6 {
                        life.morning(&mut cx);
                    }
                    life.take();
                }
                let m = life.minds().expect("minds");
                let t = m.head_tally();
                total += t.decisions - warm.decisions;
                net_vs_rules += t.net_vs_rules - warm.net_vs_rules;
                for h in 0..HEADS {
                    differs[h] += t.differs[h] - warm.differs[h];
                }
                for i in 0..sim.world().people.len() {
                    let s = m.predictor(PersonId(i as u32)).expect("predictor").stats();
                    opened += s.opened;
                    labels += s.success + s.failure;
                    wins += s.success;
                    trained += s.trained;
                    brier += s.brier_sum;
                    brier_n += s.brier_n;
                }
            }
            eprintln!("learning {learning}: decisions {total} net!=rules {net_vs_rules} | predictions opened {opened} labels {labels} (successes {wins}) trained {trained} brier mean {}/65536 over {brier_n}", brier / i64::from(brier_n.max(1)));
            for h in Head::ALL {
                eprintln!("  {:14} differs {:5} = {} per 10000 decisions", h.name(), differs[h as usize], differs[h as usize] * 10000 / total.max(1));
            }
        }
    }

}
