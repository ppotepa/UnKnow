//! News between townspeople: when two people talk, one passes on to the
//! other the freshest deed they learnt, worn down now and then in the telling.
//! One who means to warn their own people first keeps it from others until
//! they have.

use kernel::{EventId, GameTime, PersonId};
use world::{About, Attribute, Belief, Frame};

use crate::intent::Intent;
use crate::report::{Cause, What};
use crate::{Ctx, Life, Step};

/// Standing from which a person is heeded: their news travels further and is repeated aloud.
pub const HIGH: u8 = 60;
/// Points a telling adds to the strength of a frame in the town's talk.
const TOLD_STRENGTH: i8 = 3;

impl Life {
    /// `a` passes on to `b` the freshest deed `a` learned in the last day that
    /// `b` does not hold: how news of a deed spreads. A high-standing teller's
    /// news is passed on further. The telling may wear the news down by one
    /// step of one role, more often from a teller of low Wits. `talk` is the
    /// event of the talk. Gives the frame as told.
    pub fn pass_on(&mut self, a: PersonId, b: PersonId, talk: Option<EventId>, cx: &mut Ctx) -> Step {
        let told = self.pass_on_inner(a, b, talk, cx);
        Step { reports: self.take(), told }
    }

    pub(crate) fn pass_on_inner(&mut self, a: PersonId, b: PersonId, talk: Option<EventId>, cx: &mut Ctx) -> Option<Frame> {
        let now = cx.sim.now();
        let hops = 3 + (cx.soc.standing_of(a) >= HIGH) as u8 * 2;
        let minds = &cx.soc.minds;
        let fresh = |bel: &Belief| bel.claim.is_deed() && now.since(bel.acquired) <= GameTime::DAY && bel.hops < hops;
        let held = minds
            .beliefs(a)
            .iter()
            .filter(|bel| fresh(bel) && minds.holds(b, &bel.claim).is_none() && !self.keeps_for_own(a, b, &bel.claim, cx))
            .max_by_key(|bel| (bel.acquired, bel.claim))
            .map(|bel| bel.claim)?;
        let (_, told) = self.tell(a, b, held, Cause::event(talk), cx);
        Some(told)
    }

    /// True when `a` means to warn their own people of a frame and `b` is not
    /// one of them: they keep it for their own first.
    fn keeps_for_own(&self, a: PersonId, b: PersonId, f: &Frame, cx: &Ctx) -> bool {
        let warns = self.plans(a).iter().any(|p| matches!(p.intent, Intent::Warn { claim } if claim.covers(f) || f.covers(&claim)));
        warns && !cx.soc.minds.kin_of(a).contains(&b)
    }

    /// `a` tells `b` a frame, worn down now and then by the telling; the town
    /// talks of it a little more, and `b` weighs it if it is new to them.
    /// Hearsay wears more readily than what the teller saw: each hand the
    /// news passed through before counts as two points of Wits less.
    /// Gives the mark of the telling and the frame as told.
    pub(crate) fn tell(&mut self, a: PersonId, b: PersonId, f: Frame, cause: Cause, cx: &mut Ctx) -> (u32, Frame) {
        let now = cx.sim.now();
        let hops = cx.soc.minds.holds(a, &f).map_or(0, |h| h.hops);
        let wits = cx.soc.people[a.index()].sheet.attribute(Attribute::Wits).saturating_sub(hops.saturating_mul(2));
        let draw = know::Draw { seed: self.seed, who: a, salt: now.0 ^ (b.0 as u64) << 40 };
        let news = cx.soc.minds.worn_in_telling(&f, wits, draw, now.day() as u32);
        let told = cx.soc.minds.tell_reported(a, b, news, now);
        let whole = cx.soc.minds.holds(b, &news).map(|h| h.claim).filter(|c| *c != news);
        let place = self.place_of(a, cx.sim);
        let mark = self.note(place, What::Told { from: a, to: b, claim: news, told, whole }, [cause, Cause::None]);
        let before = cx.soc.town.strength(&news);
        let after = cx.soc.town.add(news, TOLD_STRENGTH);
        self.note(None, What::Rumour { claim: news, by: TOLD_STRENGTH, before, after }, [Cause::Mark(mark), Cause::None]);
        if told.new_belief {
            self.weigh(b, whole.unwrap_or(news), cx);
        }
        (mark, news)
    }
}
