//! What binds two residents over the days: calm meetings and shared days warm them, a quarrel costs
//! them, and a later calm meeting gives half of the cost back (docs/overmind.md, "Numbers").

use std::collections::{BTreeMap, BTreeSet};

use kernel::{Hash64, PersonId, Unit};
use overmind::affect::Social;
use world::PlaceKind;

use crate::report::{Cause, What};
use crate::{Ctx, Life};

/// A calm talk, once a day for a pair: familiarity and liking on both sides.
const TALK_FAMILIARITY: i16 = 1;
const TALK_LIKING: i16 = 1;
/// The liking of a calm talk when both are warm.
const WARM_TALK_LIKING: i16 = 1;
/// A calm talk and a day's company add liking only on one day in so many; they make people familiar every time.
const TALK_EVERY: u32 = 3;
const COMPANY_EVERY: u32 = 5;
/// A shift or a meal together, once a day.
const COMPANY_FAMILIARITY: i16 = 1;
const COMPANY_LIKING: i16 = 1;
/// Meetings and company alone never raise liking past this.
const COMPANY_CEILING: i16 = 60;
/// Days after a quarrel from which a calm meeting makes it up: in one household or workplace, and for others.
const MAKE_UP_NEAR: u32 = 1;
const MAKE_UP_FAR: u32 = 2;
/// Days more that a cold and irritable person needs.
const MAKE_UP_SULKY: u32 = 2;
/// Percent irritability from which a person of less than half warmth sulks.
const SULKY_FROM: u8 = 50;
/// Percent intensity of the apology both feel when they make up.
const APOLOGY: u8 = 40;
/// Percent intensity of the insult in the mildest quarrel (two calm people) and in the strongest.
const QUARREL_MILD: u8 = 20;
const QUARREL_STRONG: u8 = 60;
/// Hostility (percent) toward the other from which a quarrel adds less, and the percent it keeps then.
const QUARREL_DAMPED_FROM: u8 = 50;
const QUARREL_DAMPED: u8 = 25;

/// What is kept of one pair, the smaller id first. Days are stored one up, so that 0 is never.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Pair {
    calm: u32,
    quarrel: u32,
    open: bool,
    /// Liking and trust the open quarrels took, from the first of the pair and from the second.
    took: [(i16, i16); 2],
}

/// The bonds of every pair that has met or quarrelled.
#[derive(Clone, Debug, Default)]
pub(crate) struct Bonds {
    pairs: BTreeMap<(u32, u32), Pair>,
}

impl Bonds {
    pub(crate) fn hash_into(&self, h: &mut Hash64) {
        if self.pairs.is_empty() {
            return;
        }
        h.u8(0xB0).u32(self.pairs.len() as u32);
        for (&(a, b), p) in &self.pairs {
            h.u32(a).u32(b).u32(p.calm).u32(p.quarrel).u8(p.open as u8);
            for (liking, trust) in p.took {
                h.u16(liking as u16).u16(trust as u16);
            }
        }
    }
}

fn key(a: PersonId, b: PersonId) -> (u32, u32) {
    (a.0.min(b.0), a.0.max(b.0))
}

/// One household, or one place of work away from home.
fn near(a: PersonId, b: PersonId, cx: &Ctx) -> bool {
    let people = &cx.sim.world().people;
    let (Some(x), Some(y)) = (people.get(a.index()), people.get(b.index())) else { return false };
    x.home == y.home || (x.work == y.work && x.work != x.home)
}

/// Familiarity and liking from each to the other, liking no higher than company can bring it.
fn warm(a: PersonId, b: PersonId, familiarity: i16, liking: i16, cx: &mut Ctx) {
    for (from, to) in [(a, b), (b, a)] {
        let room = (COMPANY_CEILING - i16::from(cx.soc.minds.relation(from, to).liking)).max(0);
        cx.soc.minds.adjust(from, to, familiarity, liking.min(room), 0);
    }
}

impl Life {
    fn residents_pair(&self, a: PersonId, b: PersonId) -> bool {
        a != b && a.index() < self.folk && b.index() < self.folk
    }

    /// A calm meeting of two residents: counted once a day, and it makes up an old enough quarrel.
    pub(crate) fn feel_talk(&mut self, a: PersonId, b: PersonId, cx: &mut Ctx) {
        let day = cx.sim.now().day() as u32;
        self.talk_on(a, b, day, cx);
    }

    fn talk_on(&mut self, a: PersonId, b: PersonId, day: u32, cx: &mut Ctx) {
        if !self.residents_pair(a, b) {
            return;
        }
        let k = key(a, b);
        let pair = self.bonds.pairs.get(&k).copied().unwrap_or_default();
        if pair.quarrel == day + 1 || pair.calm == day + 1 {
            return;
        }
        self.bonds.pairs.entry(k).or_default().calm = day + 1;
        let people = &cx.sim.world().people;
        let both_warm = [a, b].iter().all(|p| people.get(p.index()).is_some_and(|x| x.temperament.warmth > Unit::HALF));
        warm(a, b, TALK_FAMILIARITY, if (day + a.0 + b.0) % TALK_EVERY != 0 { 0 } else if both_warm { WARM_TALK_LIKING } else { TALK_LIKING }, cx);
        if pair.open && day + 1 >= pair.quarrel + self.make_up_wait(a, b, cx) {
            self.make_up(k, cx);
        }
    }

    fn make_up_wait(&self, a: PersonId, b: PersonId, cx: &Ctx) -> u32 {
        let sulks = |p: PersonId| {
            cx.sim.world().people.get(p.index()).is_some_and(|x| x.temperament.warmth < Unit::HALF)
                && cx.sim.tension(p).irritability >= Unit::from_percent(SULKY_FROM)
        };
        let wait = if near(a, b, cx) { MAKE_UP_NEAR } else { MAKE_UP_FAR };
        if sulks(a) || sulks(b) { wait + MAKE_UP_SULKY } else { wait }
    }

    fn make_up(&mut self, k: (u32, u32), cx: &mut Ctx) {
        let (a, b) = (PersonId(k.0), PersonId(k.1));
        let Some(pair) = self.bonds.pairs.get_mut(&k) else { return };
        let took = std::mem::take(&mut pair.took);
        pair.open = false;
        for ((who, other), (liking, trust)) in [(a, b), (b, a)].into_iter().zip(took) {
            cx.soc.minds.adjust(who, other, 0, liking / 2, trust / 2);
            if self.affect && cx.soc.affect_on() {
                cx.soc.set_clock(cx.sim.now());
                let before = cx.sim.tension(who);
                let after = cx.soc.feel_social(who, Social::Apology, Some(other), Unit::from_percent(APOLOGY), before);
                cx.sim.set_tension(who, after);
            }
        }
        let name = cx.sim.world().people.get(b.index()).map_or(String::new(), |p| p.name.clone());
        let place = self.place_of(a, cx.sim);
        self.note(place, What::Deed { who: a, claim: None, text: format!("made up with {name}") }, [Cause::None, Cause::None]);
    }

    /// A heated talk is a quarrel: each of the two feels an insult by the other, as strong as
    /// the two are irritable, and less when already hostile. One quarrel a day of a pair costs
    /// liking and trust; what it took is noted, to be half given back on making up.
    pub(crate) fn feel_quarrel(&mut self, a: PersonId, b: PersonId, cx: &mut Ctx) {
        let day = cx.sim.now().day() as u32;
        self.quarrel_on(a, b, day, cx);
    }

    fn quarrel_on(&mut self, a: PersonId, b: PersonId, day: u32, cx: &mut Ctx) {
        if !self.residents_pair(a, b) {
            return;
        }
        let (a, b) = if a < b { (a, b) } else { (b, a) };
        let again = self.bonds.pairs.get(&key(a, b)).is_some_and(|p| p.quarrel == day + 1);
        let mut took = [(0, 0); 2];
        if self.affect && cx.soc.affect_on() {
            cx.soc.set_clock(cx.sim.now());
            let heat = u32::from(cx.sim.tension(a).irritability.0) + u32::from(cx.sim.tension(b).irritability.0);
            let span = u32::from(QUARREL_STRONG - QUARREL_MILD);
            let strong = u32::from(QUARREL_MILD) + span * heat / (2 * u32::from(u16::MAX));
            for (side, (who, by)) in [(a, b), (b, a)].into_iter().enumerate() {
                let holds = cx.soc.relation_view(who, by).is_some_and(|r| r.hostility >= Unit::from_percent(QUARREL_DAMPED_FROM));
                let percent = if holds { strong * u32::from(QUARREL_DAMPED) / 100 } else { strong };
                let was = cx.soc.minds.relation(who, by);
                // The tension the insult would add is left out: the quarrel already raised irritability in
                // `sim`, and counting it twice makes quarrels breed quarrels.
                let before = cx.sim.tension(who);
                cx.soc.feel_social(who, Social::Insult, Some(by), Unit::from_percent(percent as u8), before);
                let is = cx.soc.minds.relation(who, by);
                let lost = (i16::from(was.liking) - i16::from(is.liking), i16::from(was.trust) - i16::from(is.trust));
                if again {
                    cx.soc.minds.adjust(who, by, 0, lost.0, lost.1);
                } else {
                    took[side] = lost;
                }
            }
        }
        let pair = self.bonds.pairs.entry(key(a, b)).or_default();
        pair.quarrel = day + 1;
        pair.open = true;
        for (sum, (liking, trust)) in pair.took.iter_mut().zip(took) {
            sum.0 = sum.0.saturating_add(liking);
            sum.1 = sum.1.saturating_add(trust);
        }
    }

    /// Yesterday's shifts and meals: two who worked at one place, lived under one roof or bought
    /// a meal at one inn grow a little closer.
    pub(crate) fn bonds_of_day(&mut self, cx: &mut Ctx) {
        let today = cx.sim.now().day() as u32;
        let Some(yesterday) = today.checked_sub(1) else { return };
        let world = cx.sim.world();
        let here = |p: PersonId| p.index() < self.folk && !self.living.as_ref().is_some_and(|l| l.is_gone(p));
        let mut together = BTreeSet::new();
        for x in world.people.iter().filter(|p| here(p.id)) {
            for y in world.people.iter().filter(|p| p.id > x.id && here(p.id)) {
                if near(x.id, y.id, cx) {
                    together.insert(key(x.id, y.id));
                }
            }
        }
        // The guests of one innkeeper on one day sat at one table.
        let mut tables: BTreeMap<u32, BTreeSet<PersonId>> = BTreeMap::new();
        if let Some(l) = self.living.as_ref() {
            let inn = |p: PersonId| world.people.get(p.index()).is_some_and(|x| world.places.get(x.work.index()).is_some_and(|w| w.kind == PlaceKind::Tavern));
            for e in l.ledger.entries() {
                let crate::ledger::Entry::Pay { from: crate::ledger::Account::Person(guest), to: crate::ledger::Account::Person(host), why, .. } = e else { continue };
                if *why == yesterday && inn(*host) && !inn(*guest) && here(*guest) {
                    tables.entry(host.0).or_default().insert(*guest);
                }
            }
        }
        for guests in tables.values() {
            for &a in guests {
                together.extend(guests.iter().filter(|&&b| b > a).map(|&b| key(a, b)));
            }
        }
        for (a, b) in together {
            if self.bonds.pairs.get(&(a, b)).is_some_and(|p| p.quarrel == yesterday + 1) {
                continue;
            }
            let liking = if (today + a + b) % COMPANY_EVERY == 0 { COMPANY_LIKING } else { 0 };
            warm(PersonId(a), PersonId(b), COMPANY_FAMILIARITY, liking, cx);
        }
    }
}

#[cfg(test)]
#[path = "bonds_tests.rs"]
mod tests;
