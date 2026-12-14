//! A townsperson who took up a request to kill a beast goes and does it.
//!
//! They walk to the farm nearest the lair and strike, one strike at a time
//! by the same rule as the player's: from their Body, the weapon in hand and
//! the armour worn, with chance from the seed. The beast keeps to cover by
//! day, so a hunter waits for dusk, finds it on one evening in four, and then
//! gets one strike: a beast
//! that runs is tried again the next evening; a hunter it wounds, or who
//! has not killed it in four days, gives the request up, and another may take it. A kill ends the town's trouble, is seen by whoever
//! is near, and the hunter sets out to tell the one they agreed with.

use kernel::rng::stream;
use kernel::{draw_below, GameTime, PersonId, Unit};
use know::Onlooker;
use overmind::{strike, Beast, Blow, Op};
use sim::Goal;
use world::{Attribute, Belief, Deed, Evidence, Frame, Pos, Ref, When, Where};

use crate::board::hunt_place;
use crate::intent::{Intent, Kind};
use crate::drive::Drive;
use crate::report::{Act, Cause, What};
use crate::{asleep, Ctx, Life, Plan};

/// The hour from which a hunter sets out: the beast comes out at dusk.
const DUSK: u32 = 17;
/// How long a hunt is kept up before it is given up.
const HUNT_DAYS: u64 = 4;
/// Separates the draws of finding the beast from every other use of the talk stream.
const FIND: u64 = 0x4649_4E44;
/// How far, in steps, people see a kill.
const SEEN_FROM: u32 = 8;

/// A request a townsperson agreed to do, being carried out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hunt {
    pub who: PersonId,
    pub request: u32,
    /// The one they agreed with, to be told when it is done.
    pub with: PersonId,
    /// The mark of the agreement.
    pub mark: u32,
    /// No strike before this time.
    pub next: GameTime,
    /// Given up at this time.
    pub until: GameTime,
    /// True once they have set out, so the walk is reported once.
    pub out: bool,
}

impl Life {
    /// A townsperson's agreement becomes a hunt to carry out.
    pub(crate) fn begin_hunt(&mut self, who: PersonId, request: u32, with: PersonId, mark: u32, cx: &Ctx) {
        if who.index() >= self.folk || self.hunts.iter().any(|h| h.who == who) {
            return;
        }
        let now = cx.sim.now();
        self.hunts.push(Hunt { who, request, with, mark, next: now, until: now.plus(HUNT_DAYS * GameTime::DAY), out: false });
    }

    /// Each hunter with nothing else in hand takes the next step of their hunt.
    pub(crate) fn hunts(&mut self, cx: &mut Ctx) {
        let mut k = 0;
        while k < self.hunts.len() {
            let h = self.hunts[k];
            let open = self.request(h.request).is_some_and(|r| r.open() && !r.beast_gone(cx.sim));
            if !open || cx.sim.now() >= h.until {
                if open {
                    self.give_up_hunt(h, cx);
                }
                self.hunts.remove(k);
                cx.sim.end_errand(h.who);
                continue;
            }
            k += 1;
            let dusk = (DUSK..21).contains(&cx.sim.now().hour());
            if self.plans[h.who.index()].is_empty() && !asleep(cx.sim, h.who) && cx.sim.now() >= h.next && dusk {
                self.hunt_step(k - 1, cx);
            }
        }
    }

    /// Walks to the farm nearest the lair, or strikes once there.
    fn hunt_step(&mut self, k: usize, cx: &mut Ctx) {
        let h = self.hunts[k];
        let place = hunt_place(cx.sim.world(), cx.board);
        let b = cx.sim.bodies()[h.who.index()];
        let arrived = !b.moving && cx.sim.bound_for(h.who) == Some(place);
        if !arrived {
            let walking = b.moving && cx.sim.errand(h.who).is_some_and(|e| e.goal == Goal::Place(place));
            if !walking {
                cx.sim.send(h.who, Goal::Place(place), cx.sim.now().plus(3 * GameTime::HOUR));
            }
            if !h.out {
                self.hunts[k].out = true;
                let at = self.place_of(h.who, cx.sim);
                self.note(at, What::Act(Act::Go { who: h.who, to: place }), [Cause::Mark(h.mark), Cause::None]);
            }
            return;
        }
        let evening = cx.sim.now().day();
        if draw_below(self.seed, stream::TALK, h.who.0 as u64, FIND, evening, 4) != 0 {
            self.hunts[k].next = cx.sim.now().plus(12 * GameTime::HOUR);
            cx.sim.end_errand(h.who);
            let at = self.place_of(h.who, cx.sim);
            self.note(at, What::Deed { who: h.who, claim: None, text: "seek boar unfound".to_string() }, [Cause::Mark(h.mark), Cause::None]);
            return;
        }
        self.strike_once(k, place, cx);
    }

    /// One strike at the beast, and what follows from it.
    fn strike_once(&mut self, k: usize, place: kernel::PlaceId, cx: &mut Ctx) {
        let h = self.hunts[k];
        let who = h.who;
        let held = cx.soc.goods[who.index()];
        let attack = held.wielded.map_or(0, |w| w.effect().attack);
        let guard = held.worn.map_or(0, |a| a.effect().guard);
        let body = cx.soc.people[who.index()].sheet.attribute(Attribute::Body);
        let now = cx.sim.now();
        let blow = strike(Beast::Boar, body, attack, guard, self.seed, now.0 ^ (who.0 as u64 + 1) << 40);
        let at = self.place_of(who, cx.sim);
        let word = match blow {
            Blow::Killed => "killed".to_string(),
            Blow::Fled => "fled".to_string(),
            Blow::Wounded(by) => format!("wounded:{by}"),
        };
        let beast = self.request(h.request).map_or(world::beast::BOAR, crate::request::beast);
        let claim = Frame::new(world::Verb::Kill).agent(Ref::Person(who)).patient(Ref::Beast(beast)).at(Where::At(place)).on(When::Day(now.day() as u32));
        let done = (blow == Blow::Killed).then_some(claim);
        let deed = self.note(at, What::Deed { who, claim: done, text: format!("strike boar {word}") }, [Cause::Mark(h.mark), Cause::None]);
        match blow {
            Blow::Killed => self.killed(k, claim, deed, cx),
            Blow::Fled => {
                self.hunts[k].next = now.plus(12 * GameTime::HOUR);
                cx.sim.end_errand(who);
            }
            Blow::Wounded(by) => {
                let before = cx.soc.health[who.index()];
                let after = before.saturating_sub(by);
                cx.soc.health[who.index()] = after;
                self.note(at, What::Op { op: Op::Wound { who, by }, before: before as i32, after: after as i32 }, [Cause::Mark(deed), Cause::None]);
                self.hunts.remove(k);
                cx.sim.end_errand(who);
                self.give_up_hunt(h, cx);
            }
        }
    }

    /// A hunter gives the request up: reported, and their terms lapse.
    fn give_up_hunt(&mut self, h: Hunt, cx: &Ctx) {
        let place = self.place_of(h.who, cx.sim);
        self.note(place, What::Act(Act::GaveUp { who: h.who, what: "hunt" }), [Cause::Mark(h.mark), Cause::None]);
        self.void_terms(h.request, h.who);
    }

    /// The beast is dead: the trouble ends, the hunter holds the deed, those
    /// near see it, and the hunter sets out to tell the one they agreed with.
    fn killed(&mut self, k: usize, claim: Frame, deed: u32, cx: &mut Ctx) {
        let h = self.hunts.remove(k);
        let now = cx.sim.now();
        cx.sim.end_trouble();
        cx.sim.end_errand(h.who);
        cx.soc.minds.learn(h.who, Belief { claim, confidence: Unit::from_percent(95), evidence: Evidence::Own, teller: None, via: None, hops: 0, acquired: now, worn: 0 });
        let b = cx.sim.bodies()[h.who.index()];
        let at = Pos::new(b.x.div_euclid(256), b.y.div_euclid(256));
        let onlookers = self.near(h.who, at, cx);
        let dark = !(6..21).contains(&now.hour());
        let w = cx.soc.minds.witness_reported(&Deed { frame: claim, at }, &onlookers, dark, self.seed, now);
        for (i, &p) in w.seen.iter().enumerate() {
            let place = self.place_of(p, cx.sim);
            self.note(place, What::Seen { who: p, took: w.took[i], new: w.newly.contains(&p) }, [Cause::Mark(deed), Cause::None]);
        }
        let intent = Intent::Tell { to: h.with, claim };
        let place = self.place_of(h.who, cx.sim);
        let mark = self.note(place, What::Intent { who: h.who, intent, score: 100, drive: Drive::Regard }, [Cause::Mark(deed), Cause::None]);
        let plans = &mut self.plans[h.who.index()];
        if !plans.iter().any(|p| p.intent.kind() == Kind::Tell && p.intent == intent) {
            plans.insert(0, Plan { intent, mark, until: now.plus(GameTime::DAY), told: Vec::new(), sought: None });
        }
    }

    /// The townsfolk outdoors and awake within sight of a tile, other than `who`.
    fn near(&self, who: PersonId, at: Pos, cx: &Ctx) -> Vec<Onlooker> {
        (0..self.folk as u32)
            .map(PersonId)
            .filter(|&p| p != who && cx.sim.bodies()[p.index()].inside.is_none() && !asleep(cx.sim, p))
            .filter_map(|p| {
                let b = cx.sim.bodies()[p.index()];
                let steps = Pos::new(b.x.div_euclid(256), b.y.div_euclid(256)).steps_to(at);
                let senses = cx.soc.people[p.index()].sheet.attribute(Attribute::Senses);
                (steps <= SEEN_FROM).then_some(Onlooker { who: p, steps, senses, busy: b.moving })
            })
            .collect()
    }
}
