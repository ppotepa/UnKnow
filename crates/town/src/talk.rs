//! News between townspeople: when two people talk, one passes on to the
//! other the freshest deed they learnt, worn down now and then in the telling.
//! One who means to warn their own people first keeps it from others until
//! they have.

use kernel::{EventId, GameTime, PersonId};
use know::claim::Claim;
use world::{About, Attribute};

use crate::intent::Intent;
use crate::report::{Cause, What};
use crate::{Ctx, Life, Step};

/// Standing from which a person is heeded: their news travels further and is repeated aloud.
pub const HIGH: u8 = 60;
/// Points a telling adds to the strength of a frame in the town's talk.
const TOLD_STRENGTH: i8 = 3;
/// The weight from which a claim is grave (`know::lore::claim_weight`).
pub(crate) const WEIGHTY: u8 = 40;

impl Life {
    /// Whether facts pass between residents by lines only: organic speech that is not muted. In the unseen
    /// days no line is worded, and a calm meeting passes a claim here.
    pub(crate) fn organic_speech(&self) -> bool {
        self.speech_mode() == crate::organic::SpeechMode::Organic && !self.mute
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
        Step { reports: self.take(), speaker: told.as_ref().map(|_| a), told }
    }

    pub(crate) fn pass_on_inner(&mut self, a: PersonId, b: PersonId, talk: Option<EventId>, cx: &mut Ctx) -> Option<Claim> {
        if self.organic_speech() { return None; }
        let held = self.tellable(a, b, cx)?;
        let (_, told) = self.tell(a, b, &held, Cause::event(talk), cx);
        Some(told)
    }

    /// Eligibility is read before either participant's knowledge changes.
    pub(crate) fn tellable(&self, a: PersonId, b: PersonId, cx: &Ctx) -> Option<Claim> {
        self.tellable_with_rank(a, b, cx, || cx.soc.standing_of(a))
    }

    fn tellable_with_rank(&self, a: PersonId, b: PersonId, cx: &Ctx, rank: impl FnOnce() -> u8) -> Option<Claim> {
        if a.index() >= self.folk || b.index() >= self.folk || a == b {
            return None;
        }
        let now = cx.sim.now();
        let minds = &cx.soc.minds;
        let organic = self.speech_mode() == crate::organic::SpeechMode::Organic;
        if organic && !self.chat.tellings.may_tell(a, now) {
            return None;
        }
        let mut direct: Option<(GameTime, Claim)> = None;
        let mut relayed: Option<(GameTime, Claim)> = None;
        // The cheap tests run on the stored frame; a claim is made only for a candidate that passes them.
        for bel in minds.held_of(a) {
            // Its age first, which costs nothing: most of what is held is old. A grave thing stays news longer.
            let age = now.since(bel.acquired);
            if bel.hops >= 5 || age > 3 * GameTime::DAY || (age > GameTime::DAY && !(organic && know::lore::claim_weight(&bel.claim) >= WEIGHTY)) {
                continue;
            }
            // A feeling between two others and a need are passed on as deeds are.
            let state = organic && ((bel.claim.is_feeling() && !bel.claim.involves(a) && !bel.claim.involves(b)) || (bel.claim.gist().verb == "Need" && !bel.claim.involves(b)));
            if !(bel.claim.gist().is_deed() || state) {
                continue;
            }
            let best = if bel.hops < 3 { &mut direct } else { &mut relayed };
            if !best.as_ref().is_none_or(|old| (bel.acquired, &bel.claim) > (old.0, &old.1)) {
                continue;
            }
            let c = bel.claim.clone();
            if minds.held(b, &c).is_none() && !self.keeps_for_own_claim(a, b, &c, cx) && (!organic || (!self.chat.tellings.told(a, b, &c) && self.news_sayable(a, &c, cx))) {
                *best = Some((bel.acquired, c));
            }
        }
        // Standing matters only when a rank-dependent claim could win.
        let beats = |key: &(GameTime, Claim), other: &(GameTime, Claim)| (key.0, &key.1) > (other.0, &other.1);
        if let Some(key) = relayed.filter(|key| direct.as_ref().is_none_or(|other| beats(key, other))) {
            if rank() >= HIGH {
                return Some(key.1);
            }
        }
        direct.map(|(_, claim)| claim)
    }

    /// `keeps_for_own` for a claim: the code lives here. A warning is turned into a claim only
    /// when its verb and mode are the claim's, which `covers` asks first.
    pub(crate) fn keeps_for_own_claim(&self, a: PersonId, b: PersonId, c: &Claim, cx: &Ctx) -> bool {
        let v = c.gist();
        let warns = self.plans(a).iter().any(|p| match &p.intent {
            Intent::Warn { claim } => claim.gist().verb == v.verb && claim.gist().mode == v.mode && (claim.covers(c) || c.covers(claim)),
            _ => false,
        });
        warns && !cx.soc.minds.kin_of(a).contains(&b)
    }

    /// `a` tells `b` a frame, worn down now and then by the telling; the town
    /// talks of it a little more, and `b` weighs it if it is new to them.
    /// Hearsay wears more readily than what the teller saw: each hand the
    /// news passed through before counts as two points of Wits less.
    /// Gives the mark of the telling and the frame as told.
    pub(crate) fn tell(&mut self, a: PersonId, b: PersonId, f: &Claim, cause: Cause, cx: &mut Ctx) -> (u32, Claim) {
        if self.organic_speech() {
            // No line was delivered, so nothing is learnt: the mark is that of no report.
            return (u32::MAX, f.clone());
        }
        let now = cx.sim.now();
        let news = self.worn_for(a, f, now.0 ^ (b.0 as u64) << 40, now.day() as u32, cx);
        self.tell_as(a, b, f, news, cause, cx)
    }

    /// What `a` passes on of `f`: worn by the telling, hearsay more readily.
    pub(crate) fn worn_for(&self, a: PersonId, f: &Claim, salt: u64, today: u32, cx: &Ctx) -> Claim {
        let hops = cx.soc.minds.held(a, f).map_or(0, |h| h.hops);
        let wits = cx.soc.people[a.index()].sheet.attribute(Attribute::Wits).saturating_sub(hops.saturating_mul(2));
        cx.soc.minds.worn_in_telling_claim(f, wits, know::Draw { seed: self.seed, who: a, salt }, today)
    }

    /// The telling itself, of `news` as `a` words `f`.
    pub(crate) fn tell_as(&mut self, a: PersonId, b: PersonId, f: &Claim, news: Claim, cause: Cause, cx: &mut Ctx) -> (u32, Claim) {
        let now = cx.sim.now();
        let fv = *f.gist();
        let memory = cx.soc.minds.held(a, f);
        let first_hand = memory.as_ref().is_some_and(|h| h.evidence >= world::Evidence::Witnessed);
        let source = memory.as_ref().map_or(Cause::None, |h| Cause::Source(a, Box::new(h.claim.clone())));
        let account = cx.soc.minds.account_of_claim(a, f);
        let told = cx.soc.minds.retell_held(a, b, f, &news, now);
        let whole = match account {
            Some(id) => cx.soc.minds.held_account(b, &news, id),
            None => cx.soc.minds.held(b, &news),
        }.map(|h| h.claim.clone()).filter(|c| *c != news);
        let place = self.place_of(a, cx.sim);
        let mark = self.note(place, What::Told { from: a, to: b, claim: news.clone(), told: told.clone(), whole: whole.clone() }, [cause, source.clone()]);
        let before = cx.soc.town.strength_of(&news);
        let after = cx.soc.town.add_claim(&news, TOLD_STRENGTH);
        self.note(None, What::Rumour { claim: news.clone(), by: TOLD_STRENGTH, before, after }, [Cause::Mark(mark), Cause::None]);
        if told.new_belief {
            self.weigh(b, whole.as_ref().unwrap_or(&news), cx);
        }
        let nv = news.gist();
        if first_hand && nv.patient == world::Who::SomeBeast
            && matches!(fv.patient, world::Who::Beast(_)) && nv.agent == world::Who::Person(a)
            && fv.verb == "Kill" && fv.mode == world::Stance::Fact && told.new_belief
            && cx.sim.close(a, b)
        {
            // A backer can ask the contracted person once, while both are
            // present. Recognition still depends on what the backer retains.
            let agreement = self.requests.iter().filter(|r| r.open() && r.backs(b) && r.want.gist().verb == fv.verb && r.want.gist().patient == fv.patient)
                .filter_map(|r| r.terms_of(a)).find(|t| t.answer == crate::Answer::Agree && fv.day().is_some_and(|d| d >= t.day));
            if let Some(terms) = agreement {
                let question = self.note(place, What::Act(crate::Act::Asked { who: b, of: a, got: Some(f.clone()) }),
                    [Cause::Mark(mark), Cause::Mark(terms.mark)]);
                let answer = cx.soc.minds.tell_held(a, b, f, now);
                self.note(place, What::Told { from: a, to: b, claim: f.clone(), told: answer, whole: None },
                    [Cause::Mark(question), source]);
            }
        }
        if self.speech_mode() == crate::organic::SpeechMode::Organic {
            self.chat.tellings.note(a, b, f, now);
        }
        (mark, news)
    }
}

#[cfg(test)]
mod tests {
    use know::fx::GistForms;
    use super::*;
    use crate::{Board, Plan};
    use kernel::{PlaceId, Unit};
    use overmind::{Persona, Society};
    use sim::Sim;
    use std::cell::Cell;
    use know::fx::Belief;
    use overmind::claim_of;
    use world::{Evidence, Gist, Params, Who, Stuff};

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

    fn learn(cx: &mut Ctx, who: PersonId, claim: Gist, hops: u8, age: u64) {
        let acquired = GameTime(cx.sim.now().0 - age);
        cx.soc.minds.learn(who, Belief { claim, confidence: Unit::ONE, evidence: Evidence::Told, teller: None, via: None, hops, acquired, worn: 0 });
    }

    fn deed(place: u32) -> Gist {
        world::social::deed("Attack", PersonId(2), Who::Person(PersonId(3)), Stuff::None, PlaceId(place), 60)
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
                assert_eq!(selected.map(|c| *c.gist()), expected.then_some(claim), "hops {hops} and rank {rank}");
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
        let view = |c: Option<Claim>| c.map(|c| *c.gist());
        assert_eq!(view(life.tellable_with_rank(A, B, &cx, || panic!("a direct claim wins"))), Some(direct));

        learn(&mut cx, A, same_time_higher, 4, 0);
        assert_eq!(view(life.tellable_with_rank(A, B, &cx, || HIGH)), Some(same_time_higher));
        assert_eq!(view(life.tellable_with_rank(A, B, &cx, || HIGH - 1)), Some(direct));
    }

    #[test]
    fn no_eligible_claim_skips_rank_and_later_telling_uses_current_rank() {
        let (mut sim, mut soc, mut board, mut life) = town();
        let mut cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        let no_rank = || panic!("there is no eligible claim");
        assert!(life.tellable_with_rank(A, B, &cx, no_rank).is_none());

        let (known, stale, unshared) = (deed(0), deed(1), deed(2));
        learn(&mut cx, A, known, 3, 0);
        learn(&mut cx, B, known, 2, 0);
        learn(&mut cx, A, stale, 4, GameTime::DAY + 1);
        learn(&mut cx, A, unshared, 4, 0);
        cx.soc.minds.set_kin(A, Vec::new());
        life.plans[A.index()].push(Plan { intent: Intent::Warn { claim: claim_of(&unshared) }, mark: 0, until: cx.sim.now().plus(GameTime::DAY), told: Vec::new(), sought: None });
        assert!(life.tellable_with_rank(A, B, &cx, no_rank).is_none());

        cx.soc.minds.set_kin(A, vec![B]);
        assert_eq!(life.tellable(A, B, &cx), None);
        cx.soc.minds.adjust(PersonId(2), A, 1, 0, 100);
        assert_eq!(life.tellable(A, B, &cx).map(|c| *c.gist()), Some(unshared));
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
                let direct = life.tell(A, B, &claim_of(&claim), Cause::None, &mut cx).1;
                let passed = life.pass_on(A, B, None, &mut cx);
                let learnt = cx.soc.minds.holds(B, &claim).is_some();
                assert!(!learnt, "no line was delivered, so B learns nothing");
                assert!(step.told.is_none() && step.speaker.is_none() && passed.told.is_none());
                assert_eq!(*direct.gist(), claim);
                assert!(step.reports.iter().chain(&passed.reports).all(|r| !matches!(r.what, What::Told { .. } | What::Tale { .. })));
            }
        }
    }

    /// The frame forms as they were before 3S4d: the oracle the twins are tested against.
    impl Life {
        fn tellable_old(&self, a: PersonId, b: PersonId, cx: &Ctx) -> Option<Gist> {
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
                let warns = self.plans(a).iter().any(|p| matches!(&p.intent, Intent::Warn { claim } if claim.gist().covers(&bel.claim) || bel.claim.covers(claim.gist())))
                    && !minds.kin_of(a).contains(&b);
                if best.is_none_or(|old| key > old) && minds.holds(b, &bel.claim).is_none() && !warns {
                    *best = Some(key);
                }
            }
            if let Some(key) = relayed.filter(|&key| direct.is_none_or(|other| key > other)) {
                if cx.soc.standing_of(a) >= HIGH {
                    return Some(key.1);
                }
            }
            direct.map(|(_, claim)| claim)
        }

        fn tell_old(&mut self, a: PersonId, b: PersonId, f: Gist, cause: Cause, cx: &mut Ctx) -> (u32, Gist) {
            if self.organic_speech() {
                // No line was delivered, so nothing is learnt: the mark is that of no report.
                return (u32::MAX, f);
            }
            let now = cx.sim.now();
            let memory = cx.soc.minds.holds(a, &f);
            let first_hand = memory.is_some_and(|h| h.evidence >= world::Evidence::Witnessed);
            let source = memory.map_or(Cause::None, |h| Cause::Source(a, Box::new(claim_of(&h.claim))));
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
            let mark = self.note(place, What::Told { from: a, to: b, claim: claim_of(&news), told: told.clone(), whole: whole.as_ref().map(claim_of) }, [cause, source.clone()]);
            let before = cx.soc.town.strength(&news);
            let after = cx.soc.town.add(news, TOLD_STRENGTH);
            self.note(None, What::Rumour { claim: claim_of(&news), by: TOLD_STRENGTH, before, after }, [Cause::Mark(mark), Cause::None]);
            if told.new_belief {
                self.weigh(b, &claim_of(&whole.unwrap_or(news)), cx);
            }
            if first_hand && news.patient == world::Who::SomeBeast
                && matches!(f.patient, world::Who::Beast(_)) && news.agent == world::Who::Person(a)
                && f.verb == "Kill" && f.mode == world::Stance::Fact && told.new_belief
                && cx.sim.close(a, b)
            {
                // A backer can ask the contracted person once, while both are
                // present. Recognition still depends on what the backer retains.
                let agreement = self.requests.iter().filter(|r| r.open() && r.backs(b) && r.want.gist().verb == f.verb && r.want.gist().patient == f.patient)
                    .filter_map(|r| r.terms_of(a)).find(|t| t.answer == crate::Answer::Agree && f.day().is_some_and(|d| d >= t.day));
                if let Some(terms) = agreement {
                    let question = self.note(place, What::Act(crate::Act::Asked { who: b, of: a, got: Some(claim_of(&f)) }),
                        [Cause::Mark(mark), Cause::Mark(terms.mark)]);
                    let answer = cx.soc.minds.retell_reported(a, b, f, f, now);
                    self.note(place, What::Told { from: a, to: b, claim: claim_of(&f), told: answer, whole: None },
                        [Cause::Mark(question), source]);
                }
            }
            (mark, news)
        }
    }

    /// Two identical towns, the old forms on one and the twins on the other, over a scripted
    /// scenario: the same choice of what to tell, the same telling, the same reports and the
    /// same state hash.
    #[test]
    fn tellable_and_tell_equal_the_old_forms_over_a_scenario() {
        let mut told = 0;
        for seed_shift in 0..6u32 {
            let (mut sim1, mut soc1, mut board1, mut life1) = town();
            let (mut sim2, mut soc2, mut board2, mut life2) = town();
            let mut c1 = Ctx { sim: &mut sim1, soc: &mut soc1, board: &mut board1 };
            let mut c2 = Ctx { sim: &mut sim2, soc: &mut soc2, board: &mut board2 };
            for k in 0..8u32 {
                let f = world::social::deed("Attack", PersonId(2 + (k + seed_shift) % 4), Who::Person(PersonId(7)), Stuff::None, PlaceId(k % 3), 60 + k % 2);
                let who = PersonId((k + seed_shift) % 3);
                learn(&mut c1, who, f, (k % 5) as u8, u64::from(k) * 1000);
                learn(&mut c2, who, f, (k % 5) as u8, u64::from(k) * 1000);
            }
            if seed_shift % 2 == 1 {
                let w = deed(1);
                c1.soc.minds.set_kin(A, Vec::new());
                c2.soc.minds.set_kin(A, Vec::new());
                life1.plans[A.index()].push(Plan { intent: Intent::Warn { claim: claim_of(&w) }, mark: 0, until: c1.sim.now().plus(GameTime::DAY), told: Vec::new(), sought: None });
                life2.plans[A.index()].push(Plan { intent: Intent::Warn { claim: claim_of(&w) }, mark: 0, until: c2.sim.now().plus(GameTime::DAY), told: Vec::new(), sought: None });
            }
            for (a, b) in [(0u32, 1u32), (1, 0), (0, 2), (2, 1), (1, 2)] {
                let (a, b) = (PersonId(a), PersonId(b));
                let old = life1.tellable_old(a, b, &c1);
                assert_eq!(old, life2.tellable(a, b, &c2).map(|c| *c.gist()), "tellable {a:?} {b:?}");
                let Some(f) = old else { continue };
                told += 1;
                                let r1 = life1.tell_old(a, b, f, Cause::None, &mut c1);
                let r2 = life2.tell(a, b, &claim_of(&f), Cause::None, &mut c2);
                assert_eq!((r1.0, r1.1), (r2.0, *r2.1.gist()));
                assert_eq!(life1.take(), life2.take());
                assert_eq!(c1.soc.hash(), c2.soc.hash());
                assert_eq!(life1.hash(), life2.hash());
            }
        }
        assert!(told > 10, "the scenario tells something: {told}");
    }

    #[test]
    fn keeps_for_own_claim_is_the_frame_form_over_the_set() {
        let (mut sim, mut soc, mut board, mut life) = town();
        let cx = Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        cx.soc.minds.set_kin(A, Vec::new());
        life.plans[A.index()].push(Plan { intent: Intent::Warn { claim: claim_of(&deed(1)) }, mark: 0, until: cx.sim.now().plus(GameTime::DAY), told: Vec::new(), sought: None });
        for place in 0..4 {
            let f = deed(place);
            let want = life.plans(A).iter().any(|p| matches!(&p.intent, Intent::Warn { claim } if claim.gist().covers(&f) || f.covers(claim.gist())));
            assert_eq!(life.keeps_for_own_claim(A, B, &claim_of(&f), &cx), want);
        }
    }
}
