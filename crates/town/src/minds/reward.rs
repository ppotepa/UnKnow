//! The outcome record and the reward: predictions opened for a decision, outcomes observed by the one who had it, and the credit given.

use super::*;

/// A stable outcome id from what happened and to whom: the same event gives the same id in
/// any run, replay or resume, so it is credited once.
pub(crate) fn outcome_id(kind: u64, a: PersonId, b: PersonId, day: u32) -> u64 {
    let mut h = Hash64::new();
    h.u64(kind).u32(a.0).u32(b.0).u32(day);
    h.finish() | 1 << 63
}

impl Minds {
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
pub(super) const PREDICT_FOR: u64 = 2 * kernel::GameTime::HOUR;

/// What names a candidate among those of one decision: its kind, target and motive.
pub(super) fn candidate_key(c: &crate::motive::Candidate) -> u64 {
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
pub(super) fn outcome_key(parts: &[u64]) -> u64 {
    let mut h = Hash64::new();
    for p in parts {
        h.u64(*p);
    }
    h.finish()
}

/// What `who` perceived that settles prediction `p`, with the id of the event: the answer it heard
/// to its request, or how the sale it was party to ended.
pub(super) fn observed(mo: &crate::motive::Motives, who: PersonId, p: &predict::Prediction) -> Option<(Resolution, u64)> {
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
pub(super) const ASKED: [world::things::Kind; 22] = {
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
