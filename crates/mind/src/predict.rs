//! Predictions of outcomes, and learning from the ones that were observed (wave O06, packet L1).
//!
//! A resident that says or chooses something opens a [`Prediction`]: which outcome it expects of
//! it, and with what probability (`p`, taken from the head that made it). The prediction is
//! resolved only from what the resident itself perceived: a reply it heard, a sale it was party
//! to. The four resolutions are:
//!
//! * `ObservedSuccess` and `ObservedFailure` are labels, and the only ones that train;
//! * `Censored`: the deadline passed (or the resident had too many open) and nothing was
//!   observed; no label, no training;
//! * `Cancelled`: the prediction no longer applies; no label, no training.
//!
//! Training moves the head that made the prediction: per resident, a bounded additive weight on
//! each feature the prediction saw (the shared priors of [`crate::heads`] are never written). The
//! squared error of the prediction (its Brier term) is recorded before the weights move, and an
//! outcome id trains at most once. At most [`OPEN_MAX`] predictions are open at a time; the oldest
//! is censored on overflow. Fixed point only.

use crate::heads::{Feats, Head, HEADS, N};
use kernel::{Fx, Hash64};

/// Open predictions kept per resident.
pub const OPEN_MAX: usize = 8;
/// Outcome ids remembered per resident; the oldest is forgotten first.
pub const CREDITED_MAX: usize = 64;
/// Resolutions kept in the log, for the research view and the tests.
pub const LOG_MAX: usize = 32;
/// The learning rate.
const RATE: Fx = Fx(1 << 14);
/// The largest change of one weight by one outcome.
const STEP_MAX: Fx = Fx(1 << 13);
/// The largest magnitude of a learned weight.
pub const WEIGHT_MAX: Fx = Fx(1 << 16);
/// The probability a prediction may state lies within these bounds.
const HALF: Fx = Fx(1 << 15);
const P_MIN: Fx = Fx(1 << 12);
const P_MAX: Fx = Fx((1 << 16) - (1 << 12));

/// Identifies one prediction (per resident, counted from one).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct PredictionId(pub u64);

/// The decision a prediction belongs to.
pub type DecisionId = u64;

/// What is predicted.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Kind {
    /// The one asked answers the request with stock or a price.
    RequestAnswered,
    /// The request ends in a sale.
    SaleMade,
    /// The offer of stock is taken up.
    OfferTaken,
    /// A promise said (to bring, to give) is kept by its deadline.
    PromiseKept,
    /// A tool lent is back in the lender's hands by the agreed day.
    LoanReturned,
}

impl Kind {
    /// The head that makes a prediction of this kind, and so the head it trains.
    pub fn head(self) -> Head {
        match self {
            Kind::RequestAnswered => Head::Recipient,
            Kind::SaleMade => Head::SpeechMotive,
            Kind::OfferTaken => Head::Topic,
            Kind::PromiseKept => Head::Topic,
            Kind::LoanReturned => Head::Recipient,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::RequestAnswered => "request_answered",
            Kind::SaleMade => "sale_made",
            Kind::OfferTaken => "offer_taken",
            Kind::PromiseKept => "promise_kept",
            Kind::LoanReturned => "loan_returned",
        }
    }
}

/// What the resident expects to happen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Success,
    Failure,
}

/// How a prediction ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Resolution {
    ObservedSuccess,
    ObservedFailure,
    /// Never observed before the deadline, or pushed out by newer predictions.
    Censored,
    /// No longer applies.
    Cancelled,
}

impl Resolution {
    /// Only the observed ones are labels.
    pub fn is_label(self) -> bool {
        matches!(self, Resolution::ObservedSuccess | Resolution::ObservedFailure)
    }
}

/// One open prediction.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Prediction {
    pub id: PredictionId,
    pub who: u32,
    pub decision: DecisionId,
    pub kind: Kind,
    pub expected: Outcome,
    /// The head's probability that `expected` happens.
    pub p: Fx,
    pub opened_at: u64,
    pub deadline: u64,
    /// Whom the line was for, and what it was about (opaque to this crate).
    pub target: u32,
    pub tag: u16,
    /// What the head saw.
    pub feats: Feats,
}

/// What became of one prediction.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Resolved {
    pub id: PredictionId,
    /// Which resident made it, what it stated (the probability of success) and when it ended
    /// (game seconds); `seq` counts the resident's resolutions from one, so a reader can tell what
    /// is new even after the bounded log dropped the oldest.
    pub who: u32,
    pub p: Fx,
    pub at: u64,
    pub seq: u64,
    pub kind: Kind,
    pub resolution: Resolution,
    /// The outcome id the label came from, 0 for an unobserved resolution.
    pub outcome: u64,
    /// The Brier term `(p - label)^2`, recorded before any update; only for a new label.
    pub brier: Option<Fx>,
    /// Whether the weights moved.
    pub trained: bool,
}

/// Counts of what happened to predictions; in no hash.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Stats {
    pub opened: u32,
    pub success: u32,
    pub failure: u32,
    pub censored: u32,
    pub cancelled: u32,
    /// Labels whose outcome id had trained before.
    pub duplicates: u32,
    pub trained: u32,
    /// The sum of Brier terms of the new labels, and how many.
    pub brier_sum: i64,
    pub brier_n: u32,
}

/// One resident's predictions and what they taught.
#[derive(Clone, Debug)]
pub struct Predictor {
    next: u64,
    open: Vec<Prediction>,
    credited: Vec<u64>,
    /// Learned weight by head and feature, added to the shared prior.
    w: [[Fx; N]; HEADS],
    log: Vec<Resolved>,
    stats: Stats,
    /// The moment the predictor was last told (game seconds); stamps a resolution. In no hash.
    now: u64,
    seq: u64,
}

impl Default for Predictor {
    fn default() -> Self {
        Predictor::new()
    }
}

/// The probability a head's score states: one half plus half the score, held within bounds.
pub fn probability(score: Fx) -> Fx {
    (HALF + score * HALF).clamp(P_MIN, P_MAX)
}

impl Predictor {
    pub fn new() -> Predictor {
        Predictor { next: 1, open: Vec::new(), credited: Vec::new(), w: [[Fx::ZERO; N]; HEADS], log: Vec::new(), stats: Stats::default(), now: 0, seq: 0 }
    }

    /// Opens a prediction; with `OPEN_MAX` already open, the oldest is censored first. The second
    /// value is what that pushed out, if anything.
    #[allow(clippy::too_many_arguments)]
    pub fn open(&mut self, who: u32, decision: DecisionId, kind: Kind, p: Fx, feats: Feats, now: u64, deadline: u64, target: u32, tag: u16) -> (PredictionId, Option<Resolved>) {
        let pushed = if self.open.len() >= OPEN_MAX { self.settle(0, Resolution::Censored, 0, false) } else { None };
        let id = PredictionId(self.next);
        self.next += 1;
        self.stats.opened += 1;
        let p = p.clamp(P_MIN, P_MAX);
        self.open.push(Prediction { id, who, decision, kind, expected: Outcome::Success, p, opened_at: now, deadline, target, tag, feats });
        (id, pushed)
    }

    /// Tells the predictor the moment, in game seconds, to stamp resolutions with.
    pub fn set_now(&mut self, now: u64) {
        self.now = self.now.max(now);
    }

    pub fn open_predictions(&self) -> &[Prediction] {
        &self.open
    }

    pub fn log(&self) -> &[Resolved] {
        &self.log
    }

    pub fn stats(&self) -> Stats {
        self.stats
    }

    /// The weight learned for a head and feature.
    pub fn weight(&self, head: Head, feature: usize) -> Fx {
        self.w[head as usize][feature]
    }

    /// True once any weight has moved.
    pub fn learned(&self) -> bool {
        self.stats.trained > 0
    }

    /// What learning adds to a head's score of a candidate; zero until something is learned.
    pub fn bonus(&self, head: Head, f: &Feats) -> Fx {
        if self.stats.trained == 0 {
            return Fx::ZERO;
        }
        let mut acc = Fx::ZERO;
        for (i, w) in self.w[head as usize].iter().enumerate() {
            if *w != Fx::ZERO {
                acc = acc + *w * f.get(i);
            }
        }
        acc
    }

    /// Resolves an open prediction. `outcome` is the id of the event the label came from; `learn`
    /// is whether the head may be trained (the mode, the mask). Returns nothing for an id that is
    /// not open.
    pub fn resolve(&mut self, id: PredictionId, resolution: Resolution, outcome: u64, learn: bool) -> Option<Resolved> {
        let at = self.open.iter().position(|p| p.id == id)?;
        self.settle(at, resolution, outcome, learn)
    }

    /// Censors every open prediction whose deadline has passed.
    pub fn expire(&mut self, now: u64) -> Vec<Resolved> {
        self.set_now(now);
        let mut out = Vec::new();
        while let Some(at) = self.open.iter().position(|p| now > p.deadline) {
            out.extend(self.settle(at, Resolution::Censored, 0, false));
        }
        out
    }

    fn settle(&mut self, at: usize, resolution: Resolution, outcome: u64, learn: bool) -> Option<Resolved> {
        if at >= self.open.len() {
            return None;
        }
        let p = self.open.remove(at);
        self.seq += 1;
        let mut r = Resolved { id: p.id, who: p.who, p: p.p, at: self.now, seq: self.seq, kind: p.kind, resolution, outcome, brier: None, trained: false };
        match resolution {
            Resolution::Censored => self.stats.censored += 1,
            Resolution::Cancelled => self.stats.cancelled += 1,
            Resolution::ObservedSuccess | Resolution::ObservedFailure => {
                let hit = (resolution == Resolution::ObservedSuccess) == (p.expected == Outcome::Success);
                if resolution == Resolution::ObservedSuccess {
                    self.stats.success += 1;
                } else {
                    self.stats.failure += 1;
                }
                if self.credited.contains(&outcome) {
                    self.stats.duplicates += 1;
                } else {
                    self.credited.push(outcome);
                    if self.credited.len() > CREDITED_MAX {
                        self.credited.remove(0);
                    }
                    let label = if hit { Fx::ONE } else { Fx::ZERO };
                    let err = label - p.p;
                    // Prequential: scored before the weights move.
                    let brier = err * err;
                    r.brier = Some(brier);
                    self.stats.brier_sum += i64::from(brier.0);
                    self.stats.brier_n += 1;
                    if learn {
                        r.trained = self.train(&p, err);
                    }
                }
            }
        }
        self.log.push(r);
        if self.log.len() > LOG_MAX {
            self.log.remove(0);
        }
        Some(r)
    }

    /// Moves the weights of the head that made `p`, feature by feature, each step and each weight
    /// bounded. Returns whether anything changed.
    fn train(&mut self, p: &Prediction, err: Fx) -> bool {
        let h = p.kind.head() as usize;
        let mut changed = false;
        for i in 0..N {
            let x = p.feats.get(i);
            if x == Fx::ZERO {
                continue;
            }
            let step = (RATE * err * x).clamp(-STEP_MAX, STEP_MAX);
            let old = self.w[h][i];
            let new = (old + step).clamp(-WEIGHT_MAX, WEIGHT_MAX);
            if new != old {
                self.w[h][i] = new;
                changed = true;
            }
        }
        if changed {
            self.stats.trained += 1;
        }
        changed
    }

    /// Feeds what learning left, if anything, to a hasher.
    pub fn digest(&self, h: &mut Hash64) {
        for row in &self.w {
            for w in row {
                h.u32(w.0 as u32);
            }
        }
        h.u32(self.credited.len() as u32);
        for c in &self.credited {
            h.u64(*c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heads::at;

    fn feats() -> Feats {
        Feats::new().set(at::KIND_NEED, Fx::ONE).set(at::URGENCY, Fx::from_ratio(7, 10)).unknown(at::COMPETENCE)
    }

    fn open(p: &mut Predictor, kind: Kind, now: u64) -> PredictionId {
        p.open(1, 1, kind, HALF, feats(), now, now + 100, 2, 0).0
    }

    fn sum(p: &Predictor) -> i64 {
        (0..N).map(|i| i64::from(p.weight(Head::Recipient, i).0).abs()).sum()
    }

    #[test]
    fn t26_only_observed_outcomes_train() {
        let mut p = Predictor::new();
        let kept = open(&mut p, Kind::RequestAnswered, 0);
        let broken = open(&mut p, Kind::RequestAnswered, 0);
        let unseen = open(&mut p, Kind::RequestAnswered, 0);
        assert_eq!(sum(&p), 0);
        let a = p.resolve(kept, Resolution::ObservedSuccess, 10, true).unwrap();
        assert!(a.trained);
        let after_kept = sum(&p);
        assert!(after_kept > 0);
        // A promise broken is a label too, and moves the weights the other way.
        let b = p.resolve(broken, Resolution::ObservedFailure, 11, true).unwrap();
        assert!(b.trained);
        // One not observed does not.
        let before = (0..N).map(|i| p.weight(Head::Recipient, i)).collect::<Vec<_>>();
        assert!(p.expire(1000).iter().all(|r| r.resolution == Resolution::Censored));
        assert!(p.open_predictions().is_empty());
        let _ = unseen;
        assert_eq!(before, (0..N).map(|i| p.weight(Head::Recipient, i)).collect::<Vec<_>>());
        // Only the head that made the prediction moved.
        assert!((0..N).all(|i| p.weight(Head::Topic, i) == Fx::ZERO && p.weight(Head::Floor, i) == Fx::ZERO));
    }

    #[test]
    fn t27_same_outcome_trains_once() {
        let mut p = Predictor::new();
        let ids: Vec<_> = (0..20).map(|_| open(&mut p, Kind::SaleMade, 0)).collect();
        // Only OPEN_MAX stay open; resolve those, all from the same event.
        let open_ids: Vec<_> = p.open_predictions().iter().map(|q| q.id).collect();
        assert_eq!(open_ids.len(), OPEN_MAX);
        assert!(ids.len() > open_ids.len());
        let mut trained = 0;
        for id in open_ids {
            trained += p.resolve(id, Resolution::ObservedSuccess, 77, true).unwrap().trained as u32;
        }
        assert_eq!(trained, 1);
        assert_eq!(p.stats().duplicates, OPEN_MAX as u32 - 1);
        assert_eq!(p.stats().brier_n, 1);
    }

    #[test]
    fn t28_censored_and_cancelled_do_not_train() {
        let mut p = Predictor::new();
        let a = open(&mut p, Kind::OfferTaken, 0);
        let b = open(&mut p, Kind::OfferTaken, 0);
        let r = p.resolve(a, Resolution::Cancelled, 5, true).unwrap();
        assert!(!r.trained && r.brier.is_none());
        let r = p.resolve(b, Resolution::Censored, 6, true).unwrap();
        assert!(!r.trained && r.brier.is_none());
        assert!(!p.learned());
        assert_eq!(p.bonus(Head::Topic, &feats()), Fx::ZERO);
        // Not learning (Compare): a label is scored but changes nothing.
        let c = open(&mut p, Kind::OfferTaken, 0);
        let r = p.resolve(c, Resolution::ObservedSuccess, 7, false).unwrap();
        assert!(!r.trained && r.brier.is_some());
        assert!(!p.learned());
    }

    #[test]
    fn prequential_brier_recorded_before_update() {
        let mut p = Predictor::new();
        let id = open(&mut p, Kind::RequestAnswered, 0);
        let r = p.resolve(id, Resolution::ObservedSuccess, 1, true).unwrap();
        // p was one half, label one: (1/2)^2 = 1/4, whatever the update then did.
        assert_eq!(r.brier, Some(Fx::from_ratio(1, 4)));
        assert!(r.trained);
        // The same prediction made again now is scored with the same p it was made with; the
        // weights having moved shows in the bonus, not in the term already recorded.
        assert!(p.bonus(Head::Recipient, &feats()) > Fx::ZERO);
        assert_eq!(p.log().last().unwrap().brier, Some(Fx::from_ratio(1, 4)));
    }

    #[test]
    fn open_predictions_are_bounded() {
        let mut p = Predictor::new();
        let mut pushed = 0;
        for i in 0..30 {
            let (_, out) = p.open(1, i, Kind::SaleMade, HALF, feats(), i, i + 1000, 2, 0);
            if let Some(r) = out {
                assert_eq!(r.resolution, Resolution::Censored);
                pushed += 1;
            }
            assert!(p.open_predictions().len() <= OPEN_MAX);
        }
        assert_eq!(pushed, 30 - OPEN_MAX);
        // The oldest went first.
        assert_eq!(p.open_predictions()[0].decision, 22);
        assert!(!p.learned());
    }

    #[test]
    fn weights_stay_within_bounds() {
        let mut p = Predictor::new();
        for k in 0..400u64 {
            let id = open(&mut p, Kind::RequestAnswered, 0);
            p.resolve(id, Resolution::ObservedSuccess, 1000 + k, true);
        }
        assert!((0..N).all(|i| p.weight(Head::Recipient, i).abs() <= WEIGHT_MAX));
        assert!(p.weight(Head::Recipient, at::KIND_NEED) > Fx::ZERO);
    }

    #[test]
    fn the_stated_probability_is_held_within_bounds() {
        assert_eq!(probability(Fx::ZERO), HALF);
        assert_eq!(probability(Fx::from_int(5)), P_MAX);
        assert_eq!(probability(Fx::from_int(-5)), P_MIN);
    }
}
