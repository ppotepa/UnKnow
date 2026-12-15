//! News between townspeople: when two people talk, one passes on to the
//! other the freshest deed they learnt, worn down now and then in the telling.
//! One who means to warn their own people first keeps it from others until
//! they have.

use kernel::{EventId, GameTime, PersonId};
use world::{About, Attribute, Frame};

use crate::intent::Intent;
use crate::report::{Cause, What};
use crate::{Ctx, Life, Step};

/// Standing from which a person is heeded: their news travels further and is repeated aloud.
pub const HIGH: u8 = 60;
/// Points a telling adds to the strength of a frame in the town's talk.
const TOLD_STRENGTH: i8 = 3;

impl Life {
    /// True in `--speech organic`: the legacy talk paths do not run, and no fact passes between
    /// residents except through a delivered line (`Chat`), so none passes here.
    pub(crate) fn organic_speech(&self) -> bool {
        self.speech_mode() == crate::organic::SpeechMode::Organic
    }

    /// Called only after reach and availability have been checked. A remembered
    /// telling never enters the pool of witnessed deeds or fulfilled requests.
    pub fn recall(&mut self, from: PersonId, to: PersonId, cause: Cause, cx: &Ctx) -> bool {
        let place = self.place_of(from, cx.sim);
        let Some(story) = self.tales.meet(from, to, place, cx.sim.now(), &cx.soc.minds) else { return false };
        let words = story.words(cx.sim.world());
        self.note(place, What::Tale { from, to, origin: story.origin, words }, [cause, Cause::Snap]);
        true
    }

    /// `a` passes on to `b` the freshest deed `a` learned in the last day that
    /// `b` does not hold: how news of a deed spreads. A high-standing teller's
    /// news is passed on further. The telling may wear the news down by one
    /// step of one role, more often from a teller of low Wits. `talk` is the
    /// event of the talk. Gives the frame as told.
    pub fn pass_on(&mut self, a: PersonId, b: PersonId, talk: Option<EventId>, cx: &mut Ctx) -> Step {
        let told = self.pass_on_inner(a, b, talk, cx);
        self.review(cx);
        Step { reports: self.take(), speaker: told.map(|_| a), told }
    }

    pub(crate) fn pass_on_inner(&mut self, a: PersonId, b: PersonId, talk: Option<EventId>, cx: &mut Ctx) -> Option<Frame> {
        if self.organic_speech() { return None; }
        let held = self.tellable(a, b, cx)?;
        let (_, told) = self.tell(a, b, held, Cause::event(talk), cx);
        Some(told)
    }

    /// Eligibility is read before either participant's knowledge changes.
    pub(crate) fn tellable(&self, a: PersonId, b: PersonId, cx: &Ctx) -> Option<Frame> {
        self.tellable_with_rank(a, b, cx, || cx.soc.standing_of(a))
    }

    fn tellable_with_rank(&self, a: PersonId, b: PersonId, cx: &Ctx, rank: impl FnOnce() -> u8) -> Option<Frame> {
        if a.index() >= self.folk || b.index() >= self.folk || a == b {
            return None;
        }
        let now = cx.sim.now();
        let minds = &cx.soc.minds;
        let mut direct = None;
        let mut relayed = None;
        for bel in minds.beliefs(a) {
            if bel.hops >= 5 || !bel.claim.is_deed() || now.since(bel.acquired) > GameTime::DAY {
                continue;
            }
            let best = if bel.hops < 3 { &mut direct } else { &mut relayed };
            let key = (bel.acquired, bel.claim);
            if best.is_none_or(|old| key > old) && minds.holds(b, &bel.claim).is_none() && !self.keeps_for_own(a, b, &bel.claim, cx) {
                *best = Some(key);
            }
        }
        // Standing matters only when a rank-dependent claim could win.
        if let Some(key) = relayed.filter(|&key| direct.is_none_or(|other| key > other)) {
            if rank() >= HIGH {
                return Some(key.1);
            }
        }
        direct.map(|(_, claim)| claim)
    }

    /// True when `a` means to warn their own people of a frame and `b` is not
    /// one of them: they keep it for their own first.
    pub(crate) fn keeps_for_own(&self, a: PersonId, b: PersonId, f: &Frame, cx: &Ctx) -> bool {
        let warns = self.plans(a).iter().any(|p| matches!(p.intent, Intent::Warn { claim } if claim.covers(f) || f.covers(&claim)));
        warns && !cx.soc.minds.kin_of(a).contains(&b)
    }

    /// `a` tells `b` a frame, worn down now and then by the telling; the town
    /// talks of it a little more, and `b` weighs it if it is new to them.
    /// Hearsay wears more readily than what the teller saw: each hand the
    /// news passed through before counts as two points of Wits less.
    /// Gives the mark of the telling and the frame as told.
    pub(crate) fn tell(&mut self, a: PersonId, b: PersonId, f: Frame, cause: Cause, cx: &mut Ctx) -> (u32, Frame) {
        if self.organic_speech() {
            // No line was delivered, so nothing is learnt: the mark is that of no report.
            return (u32::MAX, f);
        }
        let now = cx.sim.now();
        let memory = cx.soc.minds.holds(a, &f);
        let first_hand = memory.is_some_and(|h| h.evidence >= world::Evidence::Witnessed);
        let source = memory.map_or(Cause::None, |h| Cause::Source(a, h.claim));
        let hops = memory.map_or(0, |h| h.hops);
        let wits = cx.soc.people[a.index()].sheet.attribute(Attribute::Wits).saturating_sub(hops.saturating_mul(2));
        let draw = know::Draw { seed: self.seed, who: a, salt: now.0 ^ (b.0 as u64) << 40 };
        let news = cx.soc.minds.worn_in_telling(&f, wits, draw, now.day() as u32);
        let account = cx.soc.minds.account_of(a, &f);
        let told = cx.soc.minds.retell_reported(a, b, f, news, now);
        let whole = match account {
            Some(id) => cx.soc.minds.holds_account(b, &news, id),
            None => cx.soc.minds.holds(b, &news),
        }.map(|h| h.claim).filter(|c| *c != news);
        let place = self.place_of(a, cx.sim);
        let mark = self.note(place, What::Told { from: a, to: b, claim: news, told, whole }, [cause, source]);
        let before = cx.soc.town.strength(&news);
        let after = cx.soc.town.add(news, TOLD_STRENGTH);
        self.note(None, What::Rumour { claim: news, by: TOLD_STRENGTH, before, after }, [Cause::Mark(mark), Cause::None]);
        if told.new_belief {
            self.weigh(b, whole.unwrap_or(news), cx);
        }
        if first_hand && news.patient == world::Ref::SomeBeast
            && matches!(f.patient, world::Ref::Beast(_)) && news.agent == world::Ref::Person(a)
            && f.verb == world::Verb::Kill && f.mode == world::Mode::Fact && told.new_belief
            && cx.sim.close(a, b)
        {
            // A backer can ask the contracted person once, while both are
            // present. Recognition still depends on what the backer retains.
            let agreement = self.requests.iter().filter(|r| r.open() && r.backs(b) && r.want.verb == f.verb && r.want.patient == f.patient)
                .filter_map(|r| r.terms_of(a)).find(|t| t.answer == crate::Answer::Agree && f.day().is_some_and(|d| d >= t.day));
            if let Some(terms) = agreement {
                let question = self.note(place, What::Act(crate::Act::Asked { who: b, of: a, got: Some(f) }),
                    [Cause::Mark(mark), Cause::Mark(terms.mark)]);
                let answer = cx.soc.minds.retell_reported(a, b, f, f, now);
                self.note(place, What::Told { from: a, to: b, claim: f, told: answer, whole: None },
                    [Cause::Mark(question), source]);
            }
        }
        (mark, news)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Board, Plan};
    use kernel::{PlaceId, Unit};
    use overmind::{Persona, Society};
    use sim::Sim;
    use std::cell::Cell;
    use world::{Belief, Evidence, Params, Ref, Thing, Verb};

    const A: PersonId = PersonId(0);
    const B: PersonId = PersonId(1);

    fn town() -> (Sim, Society, Board, Life) {
        let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
        let mut soc = Society::new(world.people.iter().map(|p| Persona { sheet: p.sheet, temperament: p.temperament }).collect());
        let board = Board::on_square(&world);
        let sim = Sim::new(world);
        let life = Life::new(&sim, &mut soc);
        (sim, soc, board, life)
    }

    fn learn(cx: &mut Ctx, who: PersonId, claim: Frame, hops: u8, age: u64) {
        let acquired = GameTime(cx.sim.now().0 - age);
        cx.soc.minds.learn(who, Belief { claim, confidence: Unit::ONE, evidence: Evidence::Told, teller: None, via: None, hops, acquired, worn: 0 });
    }

    fn deed(place: u32) -> Frame {
        world::social::deed(Verb::Attack, PersonId(2), Ref::Person(PersonId(3)), Thing::None, PlaceId(place), 60)
    }

    #[test]
    fn hop_limits_depend_on_rank_only_at_three_and_four() {
        for hops in [2, 3, 4, 5] {
            let (mut sim, mut soc, mut board, life) = town();
            let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
            let claim = deed(0);
            learn(&mut cx, A, claim, hops, GameTime::DAY);
            for rank in [HIGH - 1, HIGH] {
                let called = Cell::new(0);
                let selected = life.tellable_with_rank(A, B, &cx, || {
                    called.set(called.get() + 1);
                    rank
                });
                let expected = hops < 3 || (hops < 5 && rank >= HIGH);
                assert_eq!(selected, expected.then_some(claim), "hops {hops} and rank {rank}");
                assert_eq!(called.get(), u32::from(matches!(hops, 3 | 4)));
            }
        }
    }

    #[test]
    fn rank_is_skipped_when_relayed_candidates_cannot_win() {
        let (mut sim, mut soc, mut board, life) = town();
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        let (direct, same_time_lower, older, same_time_higher) = (deed(1), deed(0), deed(5), deed(2));
        assert!(same_time_lower < direct && direct < same_time_higher);
        learn(&mut cx, A, direct, 2, 0);
        learn(&mut cx, A, same_time_lower, 3, 0);
        learn(&mut cx, A, older, 4, 1);
        assert_eq!(life.tellable_with_rank(A, B, &cx, || panic!("a direct claim wins")), Some(direct));

        learn(&mut cx, A, same_time_higher, 4, 0);
        assert_eq!(life.tellable_with_rank(A, B, &cx, || HIGH), Some(same_time_higher));
        assert_eq!(life.tellable_with_rank(A, B, &cx, || HIGH - 1), Some(direct));
    }

    #[test]
    fn no_eligible_claim_skips_rank_and_later_telling_uses_current_rank() {
        let (mut sim, mut soc, mut board, mut life) = town();
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        let no_rank = || panic!("there is no eligible claim");
        assert_eq!(life.tellable_with_rank(A, B, &cx, no_rank), None);

        let (known, stale, unshared) = (deed(0), deed(1), deed(2));
        learn(&mut cx, A, known, 3, 0);
        learn(&mut cx, B, known, 2, 0);
        learn(&mut cx, A, stale, 4, GameTime::DAY + 1);
        learn(&mut cx, A, unshared, 4, 0);
        cx.soc.minds.set_kin(A, Vec::new());
        life.plans[A.index()].push(Plan { intent: Intent::Warn { claim: unshared }, mark: 0, until: cx.sim.now().plus(GameTime::DAY), told: Vec::new(), sought: None });
        assert_eq!(life.tellable_with_rank(A, B, &cx, no_rank), None);

        cx.soc.minds.set_kin(A, vec![B]);
        assert_eq!(life.tellable(A, B, &cx), None);
        cx.soc.minds.adjust(PersonId(2), A, 1, 0, 100);
        assert_eq!(life.tellable(A, B, &cx), Some(unshared));
    }

    #[test]
    fn organic_mode_no_fact_without_delivery() {
        use crate::organic::SpeechMode;
        for mode in [SpeechMode::Old, SpeechMode::Organic] {
            let (mut sim, mut soc, mut board, mut life) = town();
            life.set_speech_mode(mode);
            let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
            let claim = deed(0);
            learn(&mut cx, A, claim, 0, 0);
            let talk = sim::Timed { at: cx.sim.now(), what: sim::Happening::Talk { a: A, b: B, heated: false } };
            let step = life.happening(&talk, None, &mut cx);
            if mode == SpeechMode::Old {
                assert!(cx.soc.minds.holds(B, &claim).is_some() && step.told.is_some(), "the old talk passes the news");
            } else {
                let direct = life.tell(A, B, claim, Cause::None, &mut cx).1;
                let passed = life.pass_on(A, B, None, &mut cx);
                let learnt = cx.soc.minds.holds(B, &claim).is_some();
                assert!(!learnt, "no line was delivered, so B learns nothing");
                assert!(step.told.is_none() && step.speaker.is_none() && passed.told.is_none());
                assert_eq!(direct, claim);
                assert!(step.reports.iter().chain(&passed.reports).all(|r| !matches!(r.what, What::Told { .. } | What::Tale { .. })));
            }
        }
    }
}
