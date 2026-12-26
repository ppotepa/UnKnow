//! What an incident of the simulation was: a theft, an insult or a fright, each with a doer where the
//! town's state gives one, carried out on goods, feelings and memory (docs/overmind.md, "The town that lives").

mod day;
mod tell;

use std::collections::{BTreeMap, BTreeSet};

use kernel::{draw_below, stream, EventId, Hash64, PersonId, PlaceId, Unit};
use overmind::affect::Social;
use sim::ShockKind;
use world::{beast, Activity, PlaceKind, Pos, Site, Who};

use crate::ledger::Account;
use crate::motive::appraisal::{AppraisalTrace, Cause, Update};
use crate::living::Taken;
use crate::sight::Sight;
use crate::{nearest_place, Ctx, Life};
use tell::{Deeded, Parties};

/// Score from which someone present takes what lies there.
const THEFT_BAR: i32 = 45;
/// Coins under which a purse counts as empty, and what that adds to the score.
const EMPTY_PURSE: u32 = 4;
const PURSE_SCORE: i32 = 30;
/// Honesty from which a thief who was seen gives back.
const AMENDS_HONESTY: u8 = 60;
/// Percent intensity of what the wronged feel.
const THEFT_FELT: u8 = 60;
const INSULT_FELT: u8 = 50;
const FRIGHT_FELT: u8 = 40;
/// Health a fall or a burn costs.
const HURT: u8 = 8;
/// Places, nearest first, searched for something to take.
const SEARCHED: usize = 4;
/// How far, in steps, someone outdoors counts as there.
const THERE: u32 = 8;

const TEMPER: u64 = 0x544D_5052;

enum Source {
    Incident(Option<EventId>),
    Confession(Option<PersonId>),
}

/// What the town keeps about its deeds; in the hash once there is any.
#[derive(Clone, Debug, Default)]
pub(crate) struct Deeds {
    /// (thief, owner): a thief seen who means to give something back.
    amends: BTreeSet<(u32, u32)>,
    /// Who is ill, and the last day of it.
    ill: BTreeMap<u32, u32>,
    /// The day of the last good turn, one up.
    good_day: u32,
    /// A laboratory observer only. Never hashed or saved.
    pub(crate) appraisals: Option<Box<AppraisalTrace>>,
}

impl Deeds {
    pub(crate) fn hash_into(&self, h: &mut Hash64) {
        if self.amends.is_empty() && self.ill.is_empty() && self.good_day == 0 {
            return;
        }
        h.u8(0xDE).u32(self.good_day).u32(self.amends.len() as u32);
        for &(a, b) in &self.amends {
            h.u32(a).u32(b);
        }
        h.u32(self.ill.len() as u32);
        for (&who, &until) in &self.ill {
            h.u32(who).u32(until);
        }
    }
}

impl Life {
    /// What an incident of the simulation at `at` was. The tension of it is the simulation's own, so
    /// what the wronged feel here moves bonds and feelings but adds none.
    pub(crate) fn befall(&mut self, kind: ShockKind, at: Pos, event: Option<EventId>, cx: &mut Ctx) {
        match kind {
            ShockKind::Theft => self.theft(at, event, cx),
            ShockKind::Insult => self.insult(at, event, cx),
            ShockKind::Fright => self.fright(at, event, cx),
        }
    }

    /// A resident who is in the town.
    fn about(&self, p: PersonId) -> bool {
        p.index() < self.folk && !self.living.as_ref().is_some_and(|l| l.is_gone(p))
    }

    /// Those awake inside `place`, or outdoors within reach of the tile.
    fn there(&self, place: PlaceId, at: Pos, cx: &Ctx) -> Vec<PersonId> {
        (0..self.folk as u32)
            .map(PersonId)
            .filter(|&p| {
                let b = &cx.sim.bodies()[p.index()];
                let near = match b.inside() {
                    Some(inside) => inside == place,
                    None => world::built::tile_of(b.x, b.y).steps_to(at) <= THERE,
                };
                near && self.about(p) && !crate::asleep(cx.sim, p)
            })
            .collect()
    }

    /// Who answers for a place: the first who works there, else the first who lives there.
    fn keeper_of(&self, place: PlaceId, cx: &Ctx) -> Option<PersonId> {
        let people = &cx.sim.world().people;
        people
            .iter()
            .find(|p| p.work == place && p.home != place && self.about(p.id))
            .or_else(|| people.iter().find(|p| p.home == place && self.about(p.id)))
            .map(|p| p.id)
    }

    /// How much `who` wants what is `owner`'s: hunger, an empty purse, little honesty and a grudge.
    fn temptation(&self, who: PersonId, owner: Option<PersonId>, cx: &Ctx) -> (i32, &'static str) {
        let (hunger, coins) = self.living.as_ref().map_or((0, EMPTY_PURSE), |l| (i32::from(l.hunger(who)), l.ledger.coins(Account::Person(who))));
        let honesty = i32::from(cx.sim.world().person(who).character.honesty.min(100));
        let grudge = owner.map_or(0, |o| (-i32::from(cx.soc.minds.relation(who, o).liking)).max(0));
        let purse = if coins < EMPTY_PURSE { PURSE_SCORE } else { 0 };
        let score = hunger / 2 + purse + (100 - honesty) / 2 + grudge / 2;
        let why = if hunger >= 60 {
            "hunger"
        } else if purse > 0 {
            "want"
        } else if grudge > 0 {
            "grudge"
        } else {
            "greed"
        };
        (score, why)
    }

    /// Who might steal at a place: those there who are over the bar, the most tempted first.
    fn thieves_at(&self, place: PlaceId, at: Pos, owner: Option<PersonId>, cx: &Ctx) -> Vec<(PersonId, &'static str)> {
        let there = self.there(place, at, cx).into_iter().filter(|&p| Some(p) != owner && cx.sim.world().person(p).home != place);
        let mut tempted: Vec<_> = there.map(|p| (self.temptation(p, owner, cx), p)).filter(|((score, _), _)| *score >= THEFT_BAR).collect();
        tempted.sort_by_key(|&((score, _), p)| (std::cmp::Reverse(score), p.0));
        tempted.into_iter().map(|((_, why), p)| (p, why)).collect()
    }

    /// Something that lies nearby is taken, by the most tempted of those who see something to take from where they are;
    /// with no one tempted or nothing to take, a thing is mislaid.
    fn theft(&mut self, at: Pos, event: Option<EventId>, cx: &mut Ctx) {
        let mut places: Vec<(u32, PlaceId)> = cx.sim.world().places.iter().filter(|p| !matches!(p.kind, PlaceKind::Square | PlaceKind::Well)).map(|p| (p.entry.steps_to(at), p.id)).collect();
        places.sort_by_key(|&(far, id)| (far, id.0));
        for &(_, place) in places.iter().take(SEARCHED) {
            let keeper = self.keeper_of(place, cx);
            let thieves = self.thieves_at(place, at, keeper, cx);
            let stands = self.chat_stands(cx.sim);
            let Some(l) = self.living.as_mut() else { break };
            let sight = Sight::in_town(cx.sim, &stands);
            let theft = thieves.into_iter().find_map(|(p, why)| Some((p, why, l.taken(cx.sim.world(), place, &stands[p.index()], &sight)?)));
            let Some((thief, why, taken)) = theft else { continue };
            let owner = match taken.owner {
                world::things::Owner::Person(p) => Some(p),
                _ => keeper,
            };
            let Some(owner) = owner.filter(|&o| o != thief && self.about(o)) else { return };
            self.stolen(thief, owner, taken, place, at, why, event, cx);
            return;
        }
        if let Some((owner, place)) = places.iter().find_map(|&(_, place)| Some((self.keeper_of(place, cx)?, place))) {
            self.mislaid(owner, place, event, cx);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn stolen(&mut self, thief: PersonId, owner: PersonId, taken: Taken, place: PlaceId, at: Pos, why: &str, event: Option<EventId>, cx: &mut Ctx) {
        let day = cx.sim.now().day() as u32;
        let kind = taken.kind;
        let Some(full) = tell::theft(Who::Person(thief), owner, kind, place, day) else { return };
        let mut onlookers = self.there(place, at, cx);
        let stands = self.chat_stands(cx.sim);
        let sight = Sight::in_town(cx.sim, &stands);
        // who has an eye on the goods sees them go, as who sees the thief does
        let goods = crate::handle::stand_at(thief, taken.lay);
        onlookers.retain(|&p| p != thief && [&stands[thief.index()], &goods].into_iter().any(|spot| sight.sees(&stands[p.index()], spot)));
        let deed = Deeded { claim: full, at, place, event, text: format!("theft {why}") };
        let seen = self.tell_deed(&deed, Parties { doer: Some(thief), wronged: None, onlookers, goods: Some(goods) }, cx);
        let saw = seen.contains(&owner);
        self.usage.tally(format!("theft {}", if seen.is_empty() { "unseen" } else { "seen" }));
        // Unseen, the owner knows only that it is gone.
        if !saw {
            if let Some(blind) = tell::theft(Who::Someone, owner, kind, place, day) {
                self.own_belief(owner, &blind, cx);
                self.weigh(owner, &blind, cx);
            }
        }
        self.wrong_felt(owner, saw.then_some(thief), Social::Theft, THEFT_FELT, Source::Incident(event), cx);
        if !seen.is_empty() && cx.sim.world().person(thief).character.honesty >= AMENDS_HONESTY {
            self.deeds.amends.insert((thief.0, owner.0));
        }
    }

    fn mislaid(&mut self, owner: PersonId, place: PlaceId, event: Option<EventId>, cx: &mut Ctx) {
        let day = cx.sim.now().day() as u32;
        let Some(claim) = tell::lost(owner, place, day) else { return };
        let at = cx.sim.world().place(place).entry;
        let deed = Deeded { claim, at, place, event, text: "mislaid".into() };
        self.tell_deed(&deed, Parties { doer: Some(owner), wronged: None, onlookers: Vec::new(), goods: None }, cx);
    }

    /// Where two who see each other are at hand nearest the tile, one loses their temper, the more likely the more irritable,
    /// at the one of the others they like least.
    fn insult(&mut self, at: Pos, event: Option<EventId>, cx: &mut Ctx) {
        let mut places: Vec<(u32, PlaceId)> = cx.sim.world().places.iter().map(|p| (p.entry.steps_to(at), p.id)).collect();
        places.sort_by_key(|&(far, id)| (far, id.0));
        let stands = self.chat_stands(cx.sim);
        let sight = Sight::in_town(cx.sim, &stands);
        let sees = |a: PersonId, b: PersonId| a != b && sight.sees(&stands[a.index()], &stands[b.index()]);
        // Of those there, the ones who have somebody in front of them.
        let company = |place: PlaceId| -> Vec<PersonId> {
            let there = self.there(place, at, cx);
            there.iter().copied().filter(|&a| there.iter().any(|&b| sees(a, b))).collect()
        };
        let Some((place, there)) = places.iter().map(|&(_, place)| (place, company(place))).find(|(_, there)| !there.is_empty()) else { return };
        let weight = |p: PersonId| 1 + u32::from(cx.sim.tension(p).irritability.0 >> 8);
        let total: u32 = there.iter().map(|&p| weight(p)).sum();
        let mut roll = draw_below(self.seed, stream::TALK, u64::from(place.0), cx.sim.now().0, TEMPER, total);
        let Some(&doer) = there.iter().find(|&&p| {
            let lost = roll < weight(p);
            roll = roll.saturating_sub(weight(p));
            lost
        }) else { return };
        let Some(&victim) = there.iter().filter(|&&p| sees(doer, p)).min_by_key(|&&p| (cx.soc.minds.relation(doer, p).liking, p.0)) else { return };
        let day = cx.sim.now().day() as u32;
        let claim = tell::insult(doer, victim, place, day);
        let onlookers: Vec<PersonId> = there.iter().copied().filter(|&p| p != victim && sees(p, doer)).collect();
        let deed = Deeded { claim, at, place, event, text: "insult temper".into() };
        self.tell_deed(&deed, Parties { doer: Some(doer), wronged: Some(victim), onlookers, goods: None }, cx);
        if !cx.soc.affect_on() {
            cx.soc.minds.adjust(victim, doer, 0, -8, 0);
        }
        self.wrong_felt(victim, Some(doer), Social::Insult, INSULT_FELT, Source::Incident(event), cx);
    }

    /// The beast while the trouble lasts, else a fall or a burn at work, else a noise at night.
    fn fright(&mut self, at: Pos, event: Option<EventId>, cx: &mut Ctx) {
        let victim = (0..self.folk as u32).map(PersonId).filter(|&p| self.about(p)).min_by_key(|&p| {
            let b = &cx.sim.bodies()[p.index()];
            (world::built::tile_of(b.x, b.y).steps_to(at), p.0)
        });
        let Some(victim) = victim else { return };
        let now = cx.sim.now();
        let day = now.day() as u32;
        let place = nearest_place(cx.sim.world(), at, None);
        let working = cx.sim.bodies()[victim.index()].activity == Activity::Work;
        let (claim, text, social) = if cx.sim.trouble().is_some() {
            (Some(tell::fright(Who::Beast(beast::BOAR), victim, Site::Near(place), day)), "fright beast", None)
        } else if working {
            let hot = matches!(cx.sim.world().place(cx.sim.world().person(victim).work).kind, PlaceKind::Workshop | PlaceKind::Tavern);
            cx.soc.hurt(victim, HURT, now, self.seed);
            (tell::mishap(if hot { "Burn" } else { "Fall" }, victim, place, day), "fright mishap", Some(Social::Loss))
        } else {
            (Some(tell::fright(Who::Someone, victim, Site::At(place), day)), "fright noise", None)
        };
        let Some(claim) = claim else { return };
        let deed = Deeded { claim: claim.clone(), at, place, event, text: text.into() };
        self.tell_deed(&deed, Parties { doer: None, wronged: Some(victim), onlookers: Vec::new(), goods: None }, cx);
        self.household_hears(victim, &claim, cx);
        if let Some(social) = social {
            self.wrong_felt(victim, None, social, FRIGHT_FELT, Source::Incident(event), cx);
        }
    }

    /// A wrong owned up to by the one who did it moves the hearer as a wrong seen does, at half the weight of a theft
    /// felt by the one wronged, and at a quarter for one it was not done to: the word of the doer is less than a sight of
    /// the deed, and owning up to it is worth something. Called before the claim is learnt, so it is felt once.
    pub(crate) fn owned_up(&mut self, hearer: PersonId, held: &know::Held, cx: &mut Ctx) {
        let claim = &held.claim;
        let Some(doer) = claim.doer().filter(|&d| held.teller == Some(d)) else { return };
        if hearer.index() >= self.folk || !claim.wrong() || !claim.is_fact() || cx.soc.minds.held(hearer, claim).is_some() {
            return;
        }
        let social = match claim.gist().verb {
            "Steal" | "Take" => Social::Theft,
            "Attack" | "Hit" | "Kill" => Social::Attack,
            "Lie" => Social::Lie,
            _ => Social::Insult,
        };
        let percent = if claim.done_to() == Some(hearer) { THEFT_FELT / 2 } else { THEFT_FELT / 4 };
        self.wrong_felt(hearer, Some(doer), social, percent, Source::Confession(claim.done_to()), cx);
    }

    /// The incident's shock already changed tension. The store receives the current axes,
    /// but its returned axes are deliberately not applied to the simulation again.
    fn wrong_felt(&mut self, who: PersonId, by: Option<PersonId>, social: Social, percent: u8, source: Source, cx: &mut Ctx) {
        let now = cx.sim.now();
        let update = if !self.affect {
            Update::Disabled
        } else if !cx.soc.affect_on() {
            Update::Missing
        } else {
            cx.soc.set_clock(now);
            let tension = cx.sim.tension(who);
            let before = self.deeds.appraisals.as_ref().and_then(|_| cx.soc.affect_of(who, tension));
            let input = overmind::affect::social_appraisal(social, by, Unit::from_percent(percent));
            cx.soc.feel(who, &input, by, tension);
            if self.deeds.appraisals.is_none() {
                return;
            }
            match (before, cx.soc.affect_of(who, tension)) {
                (Some(before), Some(after)) => Update::Applied { input, before, after },
                _ => Update::Missing,
            }
        };
        if let Some(trace) = self.deeds.appraisals.as_mut() {
            let (event, target) = match source {
                Source::Incident(event) => (event, Some(who)),
                Source::Confession(target) => (None, target),
            };
            let hunger = self.living.as_ref().map(|l| l.hunger(who));
            trace.push(Cause { at: now, event, who, target, by, social, hunger, update });
        }
    }
}

#[cfg(test)]
#[path = "deeds_tests.rs"]
mod tests;
