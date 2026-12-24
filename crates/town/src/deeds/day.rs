//! The good turns of a calm meeting, and the mishaps of a day: a broken tool, an illness.

use kernel::{draw_below, stream, PersonId, Season, Unit};
use overmind::affect::Social;
use world::{Stance, Stuff, Who};

use super::tell::{self, Deeded, Parties};
use crate::ledger::Account;
use crate::report::{Cause, What};
use crate::{Ctx, Life};

/// The chance in percent that a calm meeting brings a good turn, and what a warm doer and a friend add.
/// One good turn a day in the whole town at most.
const GOOD_TURN: u32 = 4;
const GOOD_WARM: u32 = 3;
const GOOD_FRIEND: u32 = 3;
/// The liking from which the two count as friends.
const FRIEND: i8 = 30;
/// Percent intensity of the thanks for a good turn or a thing given back.
const THANKS: u8 = 50;
/// The chance in percent that a calm meeting of debtor and creditor sees the debt paid, and that a
/// creditor tells another of a debt the debtor cannot pay.
const PAYS: u32 = 10;
const TELLS_LATE: u32 = 5;
/// Coins a debtor keeps back after paying.
const KEEPS: u32 = 4;
/// The chance in percent, each morning, that some tool breaks.
const BREAKS: u32 = 11;
/// The chance in percent, each morning, that somebody falls ill, in winter and otherwise.
const FALLS_ILL_WINTER: u32 = 13;
const FALLS_ILL: u32 = 8;
/// An illness lasts this many days, and up to two more.
const ILL_DAYS: u32 = 3;

const TURN: u64 = 0x474F_4F44;
const BREAK: u64 = 0x4252_4B45;
const SICK: u64 = 0x5349_434B;
const DEBT: u64 = 0x4445_4254;

impl Life {
    /// What a calm meeting may bring beside itself: a thief's amends, or a good turn.
    pub(crate) fn good_turn(&mut self, a: PersonId, b: PersonId, cx: &mut Ctx) {
        if a == b || a.index() >= self.folk || b.index() >= self.folk {
            return;
        }
        for (thief, owner) in [(a, b), (b, a)] {
            if self.deeds.amends.remove(&(thief.0, owner.0)) {
                self.give_back(thief, owner, cx);
                return;
            }
        }
        if self.debts(a, b, cx) || self.debts(b, a, cx) {
            return;
        }
        let day = cx.sim.now().day() as u32;
        if self.deeds.good_day == day + 1 {
            return;
        }
        let key = u64::from(a.0.min(b.0)) << 32 | u64::from(a.0.max(b.0));
        let now = cx.sim.now().0;
        let roll = draw_below(self.seed, stream::TALK, key, now, TURN, 100);
        let (doer, other) = if draw_below(self.seed, stream::TALK, key, now, TURN + 1, 2) == 0 { (a, b) } else { (b, a) };
        let warm = cx.sim.world().person(doer).temperament.warmth > Unit::HALF;
        let friend = cx.soc.minds.relation(doer, other).liking >= FRIEND;
        if roll >= GOOD_TURN + if warm { GOOD_WARM } else { 0 } + if friend { GOOD_FRIEND } else { 0 } {
            return;
        }
        self.deeds.good_day = day + 1;
        let give = draw_below(self.seed, stream::TALK, key, now, TURN + 2, 2) == 0;
        let given = if give { self.living.as_mut().and_then(|l| l.hand_over(cx.sim.world(), doer, other, day)) } else { None };
        let (claim, text, social) = match given.and_then(|k| tell::gift(doer, other, k, day)) {
            Some(claim) => (claim, "gift", Social::Gift),
            None => (tell::aid(doer, other, day), "aid", Social::Help),
        };
        self.turn_done(doer, other, claim, text, social, cx);
    }

    /// What `creditor` holds as owed to them, met by `met`: the debtor pays at a meeting of the two
    /// when the purse allows; when it does not, the creditor may tell someone else of it.
    fn debts(&mut self, creditor: PersonId, met: PersonId, cx: &mut Ctx) -> bool {
        let owed = cx.soc.minds.held_of(creditor).iter().find_map(|h| {
            let gist = h.claim.gist();
            match (gist.agent, gist.patient, gist.thing) {
                (Who::Person(d), Who::Person(c), Stuff::Coins(n)) if gist.verb == "Owe" && gist.mode == Stance::Fact && c == creditor => Some((d, u32::from(n), h.claim.clone())),
                _ => None,
            }
        });
        let Some((debtor, coins, claim)) = owed else { return false };
        let now = cx.sim.now();
        let day = now.day() as u32;
        let key = u64::from(creditor.0) << 32 | u64::from(met.0);
        let roll = draw_below(self.seed, stream::TALK, key, now.0, DEBT, 100);
        let Some(l) = self.living.as_mut() else { return false };
        let able = l.ledger.coins(Account::Person(debtor)) >= coins + KEEPS;
        if met != debtor {
            if able || roll >= TELLS_LATE {
                return false;
            }
            self.told_by(creditor, met, &claim, cx);
            return true;
        }
        if !able || roll >= PAYS || l.ledger.pay(Account::Person(debtor), Account::Person(creditor), coins, day).is_err() {
            return false;
        }
        for who in [debtor, creditor] {
            cx.soc.minds.close_held(who, &claim);
        }
        let Some(paid) = tell::paid(debtor, creditor, coins, day) else { return true };
        self.turn_done(debtor, creditor, paid, "debt paid", Social::KeptPromise, cx);
        true
    }

    fn give_back(&mut self, thief: PersonId, owner: PersonId, cx: &mut Ctx) {
        let day = cx.sim.now().day() as u32;
        let given = self.living.as_mut().and_then(|l| l.hand_over(cx.sim.world(), thief, owner, day));
        let Some(claim) = given.and_then(|k| tell::gift(thief, owner, k, day)) else { return };
        self.turn_done(thief, owner, claim, "gives back", Social::Apology, cx);
    }

    fn turn_done(&mut self, doer: PersonId, other: PersonId, claim: know::claim::Claim, text: &str, social: Social, cx: &mut Ctx) {
        let Some(place) = self.place_of(other, cx.sim) else { return };
        let at = cx.sim.world().place(place).entry;
        let deed = Deeded { claim, at, place, event: None, text: text.into() };
        self.tell_deed(&deed, Parties { doer: Some(doer), wronged: Some(other), onlookers: Vec::new(), goods: None }, cx);
        if self.affect && cx.soc.affect_on() {
            cx.soc.set_clock(cx.sim.now());
            let before = cx.sim.tension(other);
            let after = cx.soc.feel_social(other, social, Some(doer), Unit::from_percent(THANKS), before);
            cx.sim.set_tension(other, after);
        } else {
            cx.soc.minds.adjust(other, doer, 0, 5, 3);
        }
    }

    /// Each morning: now and then a tool breaks, and now and then someone falls ill and stays home.
    pub(crate) fn mishaps(&mut self, cx: &mut Ctx) {
        let day = cx.sim.now().day() as u32;
        let folk = self.folk as u32;
        if folk == 0 {
            return;
        }
        self.deeds.ill.retain(|_, until| *until >= day);
        if draw_below(self.seed, stream::TALK, u64::from(day), 0, BREAK, 100) < BREAKS {
            let first = draw_below(self.seed, stream::TALK, u64::from(day), 1, BREAK, folk);
            // The first from a drawn one on who has a tool to break.
            for k in 0..folk {
                let who = PersonId((first + k) % folk);
                let Some(kind) = self.living.as_mut().filter(|l| !l.is_gone(who)).and_then(|l| l.breaks(who)) else { continue };
                let place = self.place_of(who, cx.sim);
                let claim = tell::broke(who, kind, day);
                if let Some(c) = &claim {
                    self.own_belief(who, c, cx);
                }
                self.note(place, What::Deed { who, claim, text: "tool broke".into() }, [Cause::None, Cause::None]);
                break;
            }
        }
        let chance = if cx.sim.now().season() == Season::Winter { FALLS_ILL_WINTER } else { FALLS_ILL };
        if draw_below(self.seed, stream::TALK, u64::from(day), 0, SICK, 100) < chance {
            let who = PersonId(draw_below(self.seed, stream::TALK, u64::from(day), 1, SICK, folk));
            if !self.deeds.ill.contains_key(&who.0) && !self.living.as_ref().is_some_and(|l| l.is_gone(who)) {
                self.falls_ill(who, day, cx);
            }
        }
    }

    /// Ill for some days: kept home from work, and the household and those at work know.
    fn falls_ill(&mut self, who: PersonId, day: u32, cx: &mut Ctx) {
        let until = day + ILL_DAYS - 1 + draw_below(self.seed, stream::TALK, u64::from(day), u64::from(who.0), SICK + 1, 3);
        self.deeds.ill.insert(who.0, until);
        let me = cx.sim.world().person(who);
        let (home, work) = (me.home, me.work);
        if work != home {
            cx.sim.avoid(who, work, u64::from(until));
        }
        let claim = tell::ill(who);
        let place = self.place_of(who, cx.sim);
        self.note(place, What::Deed { who, claim: claim.clone(), text: "ill".into() }, [Cause::None, Cause::None]);
        let Some(claim) = claim else { return };
        self.own_belief(who, &claim, cx);
        self.household_hears(who, &claim, cx);
        let mates: Vec<PersonId> = cx.sim.world().people.iter().filter(|p| p.work == work && p.home != home && p.id != who && p.id.index() < self.folk).map(|p| p.id).collect();
        for mate in mates {
            self.told_by(who, mate, &claim, cx);
        }
    }
}
