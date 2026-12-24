//! A townsperson who took up a request to kill a beast goes and does it.
//!
//! They walk to the farm nearest the lair and strike, one strike at a time
//! by the same rule as the player's: from their Body, the weapon in hand and
//! the armour worn, with chance from the seed. The beast keeps to cover by
//! day, so a hunter waits for dusk. Each evening is surer to find it than the one before (one in
//! four, then two, three, four), and a found beast gets one strike. A beast that runs has shown
//! where it lies: the next evening is sure. A first wound puts the hunt off until the hunter is well;
//! a second, or eight days, ends it. A second taker of the request, or a friend with the nerve,
//! goes along. A kill ends the town's trouble, is seen by whoever is near, and the hunter sets out
//! to tell the one they agreed with.

use kernel::rng::stream;
use kernel::{draw_below, GameTime, PersonId, Unit};
use know::claim::Claim;
use know::{Held, Onlooker};
use overmind::{strike_together, Beast, Blow, Op};
use sim::Goal;
use world::{Attribute, Deed, Evidence, Pos};

use crate::board::hunt_place;
use crate::claims::kills;
use crate::intent::{Intent, Kind};
use crate::drive::Drive;
use crate::report::{Act, Answer, Cause, What};
use crate::request::Terms;
use crate::{asleep, Ctx, Life, Plan};

/// The hour from which a hunter sets out: the beast comes out at dusk.
const DUSK: u32 = 17;
/// How long a hunt is kept up before it is given up.
const HUNT_DAYS: u64 = 8;
/// What a tool of one's trade adds to a strike, when no weapon is in hand.
const TOOL_ATTACK: u8 = 4;
/// Days a wounded hunter rests, and the health they wait for.
const REST_DAYS: u64 = 3;
const FIT: u8 = 60;
/// What a friend must feel and dare to come along.
const FRIEND_LIKING: i32 = 30;
const FRIEND_RISK: u8 = 50;
/// Parts of `Hunt::out`: set out, wounded once, and four times the evenings searched.
const OUT: u8 = 1;
const HURT: u8 = 2;
const EVENING: u8 = 4;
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
    /// How far the hunt has got: `OUT`, `HURT` and the evenings searched.
    pub out: u8,
}

/// Whether the beast is found on this evening, after `tries` evenings without it.
fn found(seed: u64, who: PersonId, tries: u8, evening: u64) -> bool {
    draw_below(seed, stream::TALK, who.0 as u64, FIND, evening, 4) <= u32::from(tries)
}

/// The hunt after a wound: put off while the hunter mends, or given up (`None`) at the second.
fn after_wound(mut h: Hunt, now: GameTime) -> Option<Hunt> {
    if h.out & HURT != 0 {
        return None;
    }
    h.out |= HURT;
    h.next = now.plus(REST_DAYS * GameTime::DAY);
    h.until = h.until.max(now.plus(HUNT_DAYS * GameTime::DAY));
    Some(h)
}

impl Life {
    /// A townsperson's agreement becomes a hunt to carry out.
    pub(crate) fn begin_hunt(&mut self, who: PersonId, request: u32, with: PersonId, mark: u32, cx: &Ctx) {
        if who.index() >= self.folk || self.hunts.iter().any(|h| h.who == who) {
            return;
        }
        let now = cx.sim.now();
        self.hunts.push(Hunt { who, request, with, mark, next: now, until: now.plus(HUNT_DAYS * GameTime::DAY), out: 0 });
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
        if h.out & HURT != 0 && cx.soc.health[h.who.index()] < FIT {
            return;
        }
        let place = hunt_place(cx.sim.world(), cx.board);
        let b = cx.sim.bodies()[h.who.index()];
        let arrived = !b.moving && cx.sim.bound_for(h.who) == Some(place);
        if !arrived {
            let walking = b.moving && cx.sim.errand(h.who).is_some_and(|e| e.goal == Goal::Place(place));
            if !walking {
                cx.sim.send(h.who, Goal::Place(place), cx.sim.now().plus(3 * GameTime::HOUR));
            }
            if let Some(mate) = self.mate_of(&h, cx) {
                let coming = cx.sim.bound_for(mate) == Some(place);
                if !coming {
                    cx.sim.send(mate, Goal::Place(place), cx.sim.now().plus(3 * GameTime::HOUR));
                }
            }
            if h.out & OUT == 0 {
                self.hunts[k].out |= OUT;
                let at = self.place_of(h.who, cx.sim);
                self.note(at, What::Act(Act::Go { who: h.who, to: place }), [Cause::Mark(h.mark), Cause::None]);
            }
            return;
        }
        let evening = cx.sim.now().day();
        if !found(self.seed, h.who, h.out / EVENING, evening) {
            self.hunts[k].out = self.hunts[k].out.saturating_add(EVENING);
            self.hunts[k].next = cx.sim.now().plus(12 * GameTime::HOUR);
            cx.sim.end_errand(h.who);
            let at = self.place_of(h.who, cx.sim);
            self.note(at, What::Deed { who: h.who, claim: None, text: "seek boar unfound".to_string() }, [Cause::Mark(h.mark), Cause::None]);
            return;
        }
        self.strike_once(k, place, cx);
    }

    /// Who goes with a hunter: another who took up the same request, else the best-liking friend with the nerve.
    fn mate_of(&self, h: &Hunt, cx: &Ctx) -> Option<PersonId> {
        let free = |p: PersonId| !asleep(cx.sim, p) && self.plans[p.index()].is_empty();
        if let Some(other) = self.hunts.iter().find(|o| o.who != h.who && o.request == h.request) {
            return Some(other.who).filter(|&p| free(p));
        }
        let world = cx.sim.world();
        (0..self.folk as u32)
            .map(PersonId)
            .filter(|&p| p != h.who && free(p) && cx.soc.health[p.index()] >= FIT && !self.hunts.iter().any(|o| o.who == p))
            .filter(|&p| world.people.get(p.index()).is_some_and(|q| q.character.risk >= FRIEND_RISK))
            .map(|p| (cx.soc.minds.relation(p, h.who).liking as i32, p))
            .filter(|&(liking, _)| liking >= FRIEND_LIKING)
            .max_by_key(|&(liking, p)| (liking, std::cmp::Reverse(p.0)))
            .map(|(_, p)| p)
    }

    /// Body and reach of a townsperson for a strike: a weapon in hand, else a tool of their trade.
    fn arm_of(&self, who: PersonId, cx: &Ctx) -> (u8, u8) {
        let weapon = cx.soc.goods[who.index()].wielded.map_or(0, |w| w.effect().attack);
        let tool = self.living.as_ref().is_some_and(|l| {
            l.things.held_by(who).into_iter().any(|i| l.things.get(i).is_some_and(|t| t.kind.info().tool && t.condition > 0))
        });
        (cx.soc.people[who.index()].sheet.attribute(Attribute::Body), if tool { weapon.max(TOOL_ATTACK) } else { weapon })
    }

    /// One strike at the beast, and what follows from it.
    fn strike_once(&mut self, k: usize, place: kernel::PlaceId, cx: &mut Ctx) {
        let h = self.hunts[k];
        let who = h.who;
        let mate = self.mate_of(&h, cx).filter(|&m| cx.sim.bound_for(m) == Some(place) && !cx.sim.bodies()[m.index()].moving);
        let (body, attack) = self.arm_of(who, cx);
        let help = mate.map_or(0, |m| {
            let (body, attack) = self.arm_of(m, cx);
            body.saturating_add(attack)
        });
        let guard = cx.soc.goods[who.index()].worn.map_or(0, |a| a.effect().guard);
        let now = cx.sim.now();
        let salt = now.0 ^ (who.0 as u64 + 1) << 40;
        let blow = strike_together(Beast::Boar, body, attack, guard, help, self.seed, salt);
        let at = self.place_of(who, cx.sim);
        let word = match blow {
            Blow::Killed => "killed".to_string(),
            Blow::Fled => "fled".to_string(),
            Blow::Wounded(by) => format!("wounded:{by}"),
        };
        let with = mate.and_then(|m| cx.sim.world().people.get(m.index())).map_or_else(String::new, |p| format!(" with {}", p.name));
        let beast = self.request(h.request).map_or(world::beast::BOAR, crate::request::beast);
        let claim = kills(who, beast, place, now.day() as u32);
        let done = (blow == Blow::Killed).then(|| claim.clone());
        let deed = self.note(at, What::Deed { who, claim: done, text: format!("strike boar {word}{with}") }, [Cause::Mark(h.mark), Cause::None]);
        match blow {
            Blow::Killed => {
                if let Some(m) = mate {
                    cx.sim.end_errand(m);
                    for held in [claim.clone(), kills(m, beast, place, now.day() as u32)] {
                        cx.soc.minds.learn_held(m, Held { claim: held, confidence: Unit::from_percent(95), evidence: Evidence::Own, teller: None, via: None, hops: 0, acquired: now, worn: 0 });
                    }
                    // A part of the reward is theirs: the terms carry the hunter's mark.
                    if let Some(r) = self.requests.iter_mut().find(|r| r.id == h.request) {
                        r.terms.push(Terms { taker: m, with: h.with, reward: 0, day: now.day() as u32, mark: h.mark, answer: Answer::Agree });
                    }
                }
                self.killed(k, &claim, deed, cx);
            }
            Blow::Fled => {
                // Where it ran to is known now.
                self.hunts[k].out = (self.hunts[k].out % EVENING) + 3 * EVENING;
                self.hunts[k].next = now.plus(12 * GameTime::HOUR);
                cx.sim.end_errand(who);
            }
            Blow::Wounded(by) => {
                // Two together: the beast turns on one of them.
                let hurt = mate.filter(|_| draw_below(self.seed, stream::TALK, who.0 as u64, FIND ^ 1, salt, 2) == 1).unwrap_or(who);
                let before = cx.soc.health[hurt.index()];
                cx.soc.hurt(hurt, by, now, self.seed);
                let after = cx.soc.health[hurt.index()];
                self.note(at, What::Op { op: Op::Wound { who: hurt, by }, before: before as i32, after: after as i32 }, [Cause::Mark(deed), Cause::None]);
                cx.sim.end_errand(who);
                if let Some(m) = mate {
                    cx.sim.end_errand(m);
                }
                match after_wound(h, now) {
                    Some(put_off) => self.hunts[k] = put_off,
                    None => {
                        self.hunts.remove(k);
                        self.give_up_hunt(h, cx);
                    }
                }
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
    fn killed(&mut self, k: usize, claim: &Claim, deed: u32, cx: &mut Ctx) {
        let h = self.hunts.remove(k);
        let now = cx.sim.now();
        cx.sim.end_trouble();
        cx.sim.end_errand(h.who);
        cx.soc.minds.learn_held(h.who, Held { claim: claim.clone(), confidence: Unit::from_percent(95), evidence: Evidence::Own, teller: None, via: None, hops: 0, acquired: now, worn: 0 });
        let b = cx.sim.bodies()[h.who.index()];
        let at = Pos::new(b.x.div_euclid(256), b.y.div_euclid(256));
        let onlookers = self.near(h.who, at, cx);
        let dark = !(6..21).contains(&now.hour());
        let w = cx.soc.minds.witness_held(&Deed::new(claim.message().clone(), at), &onlookers, dark, self.seed, now);
        for (i, &p) in w.seen.iter().enumerate() {
            let place = self.place_of(p, cx.sim);
            self.note(place, What::Seen { who: p, took: w.took[i].clone(), new: w.newly.contains(&p) }, [Cause::Mark(deed), Cause::None]);
        }
        let intent = Intent::tell(h.with, &claim);
        let place = self.place_of(h.who, cx.sim);
        let mark = self.note(place, What::Intent { who: h.who, intent: intent.clone(), score: 100, drive: Drive::Regard }, [Cause::Mark(deed), Cause::None]);
        let plans = &mut self.plans[h.who.index()];
        if !plans.iter().any(|p| p.intent.kind() == Kind::Tell && p.intent == intent) {
            plans.insert(0, Plan { intent, mark, until: now.plus(GameTime::DAY), told: Vec::new(), sought: None });
        }
    }

    /// The townsfolk outdoors and awake within sight of a tile, other than `who`.
    fn near(&self, who: PersonId, at: Pos, cx: &Ctx) -> Vec<Onlooker> {
        (0..self.folk as u32)
            .map(PersonId)
            .filter(|&p| p != who && cx.sim.bodies()[p.index()].inside().is_none() && !asleep(cx.sim, p))
            .filter_map(|p| {
                let b = cx.sim.bodies()[p.index()];
                let steps = Pos::new(b.x.div_euclid(256), b.y.div_euclid(256)).steps_to(at);
                let senses = cx.soc.people[p.index()].sheet.attribute(Attribute::Senses);
                (steps <= SEEN_FROM).then_some(Onlooker { who: p, steps, senses, busy: b.moving })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fourth_evening_is_sure() {
        for evening in 0..200 {
            assert!(found(1, PersonId(3), 3, evening));
        }
        assert!((0..200).any(|e| !found(1, PersonId(3), 0, e)));
    }

    #[test]
    fn a_wound_puts_the_hunt_off_and_a_second_ends_it() {
        let h = Hunt { who: PersonId(1), request: 1, with: PersonId(2), mark: 3, next: GameTime(0), until: GameTime(0), out: OUT };
        let later = after_wound(h, GameTime(0)).expect("the hunt is kept");
        assert_eq!(later.next, GameTime(0).plus(REST_DAYS * GameTime::DAY));
        assert!(later.until > later.next);
        assert!(after_wound(later, later.next).is_none());
    }
}
