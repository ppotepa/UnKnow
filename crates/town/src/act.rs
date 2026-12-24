//! Carrying out intents. Every five game minutes each person awake looks at
//! the first intent in hand and takes the next step of it: sets out for the
//! person or place it needs, or, once there, does it. An intent not done
//! within a day is given up.
//!
//! - tell: find the person, tell them;
//! - warn: find each of one's own who does not know yet, nearest first, tell them;
//! - ask: find the one who told it, ask; they tell the fuller frame they hold, if any;
//! - post, request: go to the board on the square, put the entry up;
//! - offer: find the person, offer; they warm to the one who offered.

use kernel::{GameTime, PersonId};
use know::claim::Claim;
use overmind::{Bond, Op};
use sim::Goal;
use world::{PlaceKind, Pos, Stuff};

use crate::intent::Intent;
use crate::report::{Act, Cause, What};
use crate::{asleep, Ctx, Life, Plan};

/// Game seconds between looks at the intents in hand.
const TICK: u64 = 5 * GameTime::MINUTE;
/// How long one walk of an errand may last before it is planned again.
const ERRAND: u64 = 3 * GameTime::HOUR;
/// How near the board, in steps, one must be to post on it.
const AT_BOARD: u32 = 3;
/// Points of liking an offer wins.
const OFFER_LIKING: i8 = 3;

impl Life {
    /// The people take the next step of their intents, every five game
    /// minutes; calls in between do nothing.
    pub fn tick(&mut self, cx: &mut Ctx) -> Vec<crate::Report> {
        self.one_purse(cx.soc);
        let reports = self.tick_inner(cx);
        self.one_purse(cx.soc);
        reports
    }

    fn tick_inner(&mut self, cx: &mut Ctx) -> Vec<crate::Report> {
        self.feel_hour(cx);
        let now = cx.sim.now();
        if now < self.next_tick {
            if self.tick_groups(cx) {
                self.review(cx);
                self.settle_inner(cx);
                return self.take();
            }
            return Vec::new();
        }
        // Keep the cadence anchored to the scheduled instant even after a late call.
        let due = 1 + now.since(self.next_tick) / TICK;
        self.next_tick = self.next_tick.plus(due * TICK);
        for i in 0..self.folk {
            self.pursue(PersonId(i as u32), cx);
        }
        self.hunts(cx);
        self.tick_groups(cx);
        self.review(cx);
        self.settle_inner(cx);
        self.check_board(cx);
        self.take()
    }

    /// One step of a person's first intent in hand.
    fn pursue(&mut self, who: PersonId, cx: &mut Ctx) {
        let i = who.index();
        let Some(plan) = self.plans[i].first().cloned() else { return };
        // A grave thing is carried two days past the usual limit.
        let grave = matches!(&plan.intent, Intent::Tell { claim, .. } | Intent::Warn { claim } if know::lore::claim_weight(claim) >= crate::talk::WEIGHTY);
        if cx.sim.now() >= if grave { plan.until.plus(2 * GameTime::DAY) } else { plan.until } {
            self.give_up(who, &plan, cx);
            return;
        }
        if asleep(cx.sim, who) {
            return;
        }
        // In organic speech a telling is a line: the teller goes to the listener; the line is the news candidate
        // (`Life::news_candidate`) and `Life::told_news` ends the intent once it was caught. In the unseen days
        // no line is worded and the telling is done here, by the same rules.
        if self.speech_mode() == crate::organic::SpeechMode::Organic {
            let to = match &plan.intent {
                Intent::Tell { to, claim } => Some((Some(*to).filter(|&t| cx.soc.minds.held(t, claim).is_none()), claim)),
                Intent::Warn { claim } => Some((cx.soc.minds.kin_of(who).iter().copied().filter(|&k| k.index() < self.folk && !plan.told.contains(&k) && cx.soc.minds.held(k, claim).is_none()).min_by_key(|&k| (steps(cx, who, k), k)), claim)),
                _ => None,
            };
            match to {
                Some((Some(t), claim)) => {
                    let lines = self.organic_speech();
                    // News that is not to be said (secret, too many mouths, too faint) is given up on meeting: nobody
                    // stands waiting beside a listener for a line that never comes.
                    let sayable = self.news_sayable(who, claim, cx);
                    if lines {
                        if self.meet(who, t, &plan, cx) && !sayable {
                            self.give_up(who, &plan, cx);
                        }
                        return;
                    }
                    if !sayable {
                        if self.meet(who, t, &plan, cx) {
                            self.give_up(who, &plan, cx);
                        }
                        return;
                    }
                    if !self.chat.tellings.may_tell(who, cx.sim.now()) {
                        return;
                    }
                }
                Some((None, _)) => {
                    self.credit(who, plan.mark, crate::minds::DONE, cx.sim.now().day() as u32);
                    self.plans[i].remove(0);
                    cx.sim.end_errand(who);
                    return;
                }
                None => {}
            }
        }
        let done = match &plan.intent {
            Intent::Tell { to, claim } => self.meet(who, *to, &plan, cx).then(|| self.tell(who, *to, claim, Cause::Mark(plan.mark), cx)).is_some(),
            Intent::Warn { claim } => self.warn(who, claim, &plan, cx),
            Intent::Ask { of, claim } => self.meet(who, *of, &plan, cx) && self.asked(who, *of, claim, plan.mark, cx),
            Intent::Post { claim } => self.at_board(who, &plan, cx) && self.posted_up(who, claim, None, plan.mark, cx),
            Intent::Request { want, reward } => self.at_board(who, &plan, cx) && self.posted_up(who, want, Some(*reward), plan.mark, cx),
            Intent::Offer { to, thing } => self.meet(who, *to, &plan, cx) && self.offered(who, *to, *thing, plan.mark, cx),
            Intent::Avoid { .. } | Intent::Nothing => true,
        };
        if done {
            self.credit(who, plan.mark, crate::minds::DONE, cx.sim.now().day() as u32);
            self.plans[i].remove(0);
            cx.sim.end_errand(who);
        }
    }

    /// The intent could not be carried out in time.
    pub(crate) fn give_up(&mut self, who: PersonId, plan: &Plan, cx: &mut Ctx) {
        self.credit(who, plan.mark, crate::minds::GAVE_UP, cx.sim.now().day() as u32);
        self.plans[who.index()].remove(0);
        cx.sim.end_errand(who);
        let place = self.place_of(who, cx.sim);
        self.note(place, What::Act(Act::GaveUp { who, what: plan.intent.kind().word() }), [Cause::Mark(plan.mark), Cause::None]);
    }

    /// True when `who` is with `to`; otherwise sets out for them, reporting
    /// the first setting out for each person sought.
    fn meet(&mut self, who: PersonId, to: PersonId, plan: &Plan, cx: &mut Ctx) -> bool {
        if cx.sim.close(who, to) {
            return true;
        }
        self.set_out(who, Goal::Person(to), plan, cx);
        false
    }

    /// Sends a person toward a goal unless they are already walking to it,
    /// and reports it the first time.
    fn set_out(&mut self, who: PersonId, goal: Goal, plan: &Plan, cx: &mut Ctx) {
        let walking = cx.sim.bodies()[who.index()].moving && cx.sim.errand(who).is_some_and(|e| e.goal == goal);
        if !walking {
            cx.sim.send(who, goal, cx.sim.now().plus(ERRAND));
        }
        if plan.sought != Some(goal) {
            if let Some(p) = self.plans[who.index()].first_mut() {
                p.sought = Some(goal);
            }
            let act = match goal {
                Goal::Person(to) => Act::Seek { who, to },
                Goal::Place(to) => Act::Go { who, to },
            };
            let place = self.place_of(who, cx.sim);
            self.note(place, What::Act(act), [Cause::Mark(plan.mark), Cause::None]);
        }
    }

    /// One step of a warning: each of one's own near now is told; else the
    /// nearest who does not know is sought. Done when none is left to tell.
    fn warn(&mut self, who: PersonId, claim: &Claim, plan: &Plan, cx: &mut Ctx) -> bool {
        let left: Vec<PersonId> = cx.soc.minds.kin_of(who).iter().copied().filter(|&k| k.index() < self.folk && !plan.told.contains(&k) && cx.soc.minds.held(k, claim).is_none()).collect();
        let Some(&nearest) = left.iter().min_by_key(|&&k| (steps(cx, who, k), k)) else { return true };
        let near: Vec<PersonId> = left.iter().copied().filter(|&k| cx.sim.close(who, k)).collect();
        if near.is_empty() {
            self.set_out(who, Goal::Person(nearest), plan, cx);
            return false;
        }
        for k in near {
            self.tell(who, k, claim, Cause::Mark(plan.mark), cx);
            if let Some(p) = self.plans[who.index()].first_mut() {
                p.told.push(k);
            }
        }
        false
    }

    /// `of` is asked about a vague frame: they tell the fuller frame of it
    /// they hold, if any.
    fn asked(&mut self, who: PersonId, of: PersonId, claim: &Claim, mark: u32, cx: &mut Ctx) -> bool {
        // The views are read first; only a belief that is fuller than the question is converted.
        let fuller = cx.soc.minds.held_of(of).iter()
            .filter(|b| b.claim.specificity() > claim.specificity())
            .map(|b| b.claim.clone())
            .filter(|c| c.merge(claim).is_some())
            .max_by_key(|c| (c.specificity(), c.clone()));
        let place = self.place_of(who, cx.sim);
        let act = self.note(place, What::Act(Act::Asked { who, of, got: fuller.clone() }), [Cause::Mark(mark), Cause::None]);
        if let Some(f) = fuller {
            self.tell(of, who, &f, Cause::Mark(act), cx);
        }
        true
    }

    /// True when the person stands by the board, or has arrived on the
    /// square it stands on; otherwise sets out for the square.
    fn at_board(&mut self, who: PersonId, plan: &Plan, cx: &mut Ctx) -> bool {
        let b = cx.sim.bodies()[who.index()];
        let here = Pos::new(b.x.div_euclid(256), b.y.div_euclid(256));
        let square = cx.sim.world().places.iter().find(|p| p.kind == PlaceKind::Square).map(|p| p.id);
        let Some(square) = square else { return true };
        let arrived = !b.moving && cx.sim.bound_for(who) == Some(square);
        if b.inside().is_none() && (here.steps_to(cx.board.at) <= AT_BOARD || arrived) {
            return true;
        }
        self.set_out(who, Goal::Place(square), plan, cx);
        false
    }

    /// At the board: a warning goes up, or a wish with coins is posted or backs the same wish.
    /// One who comes to the board with a request after being attacked today
    /// puts up the warning of it as well, unless they have already.
    fn posted_up(&mut self, who: PersonId, claim: &Claim, reward: Option<u16>, mark: u32, cx: &mut Ctx) -> bool {
        match reward {
            Some(coins) => {
                self.post_request(who, claim.clone(), coins, mark, cx);
                if let Some(attack) = self.own_attack_today(who, cx).filter(|a| !self.posted().iter().any(|p| p.author == who && p.claim == *a)) {
                    self.post(who, &attack, mark, cx);
                }
            }
            None => self.post(who, claim, mark, cx),
        }
        true
    }

    /// The attack on `who` today, with the place, as they hold it.
    fn own_attack_today(&self, who: PersonId, cx: &Ctx) -> Option<Claim> {
        let today = cx.sim.now().day() as u32;
        cx.soc.minds.held_of(who).iter().map(|b| &b.claim).find(|c| {
            let c = c.gist();
            c.verb == "Attack" && c.patient == world::Who::Person(who) && matches!(c.place, world::Site::Near(_)) && c.time == world::Moment::Day(today)
        }).cloned()
    }

    /// An offer made: reported, and the one offered to warms to the one who
    /// offered. An offer of help to one who backs an open request is an offer
    /// to take it up at its reward; once agreed, the hunt begins.
    fn offered(&mut self, who: PersonId, to: PersonId, thing: Stuff, mark: u32, cx: &mut Ctx) -> bool {
        let place = self.place_of(who, cx.sim);
        let act = self.note(place, What::Act(Act::Offered { who, to, thing }), [Cause::Mark(mark), Cause::None]);
        let today = cx.sim.now().day() as u32;
        let wanted = self.requests_of(to).into_iter().find(|&id| self.request(id).is_some_and(|r| matches!(r.want.gist().verb, "Kill") && r.may_offer(who, today)));
        if let Some(id) = wanted.filter(|_| thing == Stuff::Help) {
            let ask = self.request(id).map_or(0, |r| r.reward());
            let (answer, _) = self.take_up(who, to, id, ask, Cause::Mark(act), cx);
            if answer == crate::report::Answer::Agree {
                let agreed = self.request(id).and_then(|r| r.terms_of(who)).map_or(act, |t| t.mark);
                self.begin_hunt(who, id, to, agreed, cx);
            }
        }
        let before = cx.soc.minds.relation(to, who).liking as i32;
        cx.soc.minds.adjust(to, who, 2, OFFER_LIKING as i16, 2);
        let after = cx.soc.minds.relation(to, who).liking as i32;
        let op = Op::Relate { from: to, to: who, bond: Bond::Liking, by: OFFER_LIKING };
        self.note(place, What::Op { op, before, after }, [Cause::Mark(act), Cause::None]);
        true
    }
}

/// Steps between two people now, by their tiles.
fn steps(cx: &Ctx, a: PersonId, b: PersonId) -> u32 {
    let tile = |p: PersonId| {
        let b = cx.sim.bodies()[p.index()];
        Pos::new(b.x.div_euclid(256), b.y.div_euclid(256))
    };
    tile(a).steps_to(tile(b))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Board;
    use kernel::{PlaceId, Unit};
    use know::fx::{Belief, GistForms};
    use overmind::{claim_of, Persona, Society};
    use sim::Sim;
    use world::{Evidence, Params, Stuff, Who};

    struct Fix { sim: Sim, soc: Society, board: Board, life: Life, gist: world::Gist, a: PersonId, b: PersonId }

    /// An organic town with a pair `a`, `b` of kin, `a` holding a deed that `b` does not; `near`
    /// asks for a pair standing together and awake, otherwise a pair far apart.
    fn fix(near: bool) -> Fix {
        let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
        let mut soc = Society::new(world.people.iter().map(|p| Persona { sheet: p.sheet, temperament: p.temperament }).collect());
        let board = Board::on_square(&world);
        let mut sim = Sim::new(world);
        let mut life = Life::new(&sim, &mut soc);
        life.set_speech_mode(crate::organic::SpeechMode::Organic);
        let n = life.folk as u32;
        let pair = |sim: &Sim| (0..n).flat_map(|i| (0..n).map(move |j| (PersonId(i), PersonId(j)))).find(|&(a, b)| a != b && !asleep(sim, a) && !asleep(sim, b) && sim.close(a, b) == near);
        let mut found = pair(&sim);
        for _ in 0..288 {
            if found.is_some() { break; }
            sim.advance(300);
            found = pair(&sim);
        }
        let (a, b) = found.expect("a suitable pair of awake people");
        let gist = world::social::deed("Attack", PersonId(2), Who::Person(PersonId(3)), Stuff::None, PlaceId(0), 60);
        soc.minds.learn(a, Belief { claim: gist, confidence: Unit::ONE, evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: sim.now(), worn: 0 });
        soc.minds.set_kin(a, vec![b]);
        let until = sim.now().plus(GameTime::DAY);
        life.plans[a.index()].push(Plan { intent: Intent::Warn { claim: claim_of(&gist) }, mark: 0, until, told: Vec::new(), sought: None });
        Fix { sim, soc, board, life, gist, a, b }
    }

    fn gave_up(reports: &[crate::Report], a: PersonId) -> usize {
        reports.iter().filter(|r| matches!(r.what, What::Act(Act::GaveUp { who, what: "warn" }) if who == a)).count()
    }

    /// A warner who met kin waits to say the news as a line.
    #[test]
    fn organic_warning_met_waits_for_the_line() {
        let mut f = fix(true);
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.pursue(f.a, &mut cx);
        assert!(cx.soc.minds.held(f.b, &claim_of(&f.gist)).is_none(), "nothing is told before the line");
        assert_eq!(f.life.plans(f.a).len(), 1, "the warner waits for the line");
        assert_eq!(gave_up(&f.life.take(), f.a), 0);
    }

    #[test]
    fn a_news_line_that_is_missed_is_not_put_to_that_listener_again() {
        let mut f = fix(true);
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.news_missed(f.a, f.b, &mut cx);
        assert_eq!(f.life.plans(f.a)[0].told, vec![f.b]);
        assert!(cx.soc.minds.held(f.b, &claim_of(&f.gist)).is_none(), "a missed line teaches nothing");
        f.life.pursue(f.a, &mut cx);
        assert!(f.life.plans(f.a).is_empty(), "no kin is left to tell");
    }

    /// When every kin holds the claim already, the warning is done and not given up.
    #[test]
    fn organic_warning_is_done_when_all_kin_know() {
        let mut f = fix(true);
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        cx.soc.minds.learn(f.b, Belief { claim: f.gist, confidence: Unit::ONE, evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: cx.sim.now(), worn: 0 });
        f.life.pursue(f.a, &mut cx);
        assert!(f.life.plans(f.a).is_empty());
        assert_eq!(gave_up(&f.life.take(), f.a), 0);
    }

    /// A warning whose kin are never met is given up once, at its time limit.
    #[test]
    fn organic_warning_unmet_is_given_up_once_at_its_limit() {
        let mut f = fix(false);
        let mut cx = Ctx { sim: &mut f.sim, soc: &mut f.soc, board: &mut f.board };
        f.life.pursue(f.a, &mut cx);
        assert_eq!(f.life.plans(f.a).len(), 1, "still on its way");
        assert_eq!(gave_up(&f.life.take(), f.a), 0);
        let until = f.life.plans(f.a)[0].until;
        // The claim is grave: two more days are allowed it.
        cx.sim.advance(((until.0 + 2 * GameTime::DAY - cx.sim.now().0) + 1) as u32);
        f.life.pursue(f.a, &mut cx);
        f.life.pursue(f.a, &mut cx);
        assert!(f.life.plans(f.a).is_empty());
        assert_eq!(gave_up(&f.life.take(), f.a), 1);
    }
}
