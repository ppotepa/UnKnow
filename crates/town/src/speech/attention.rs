//! Personal concerns available to a listener just before a player turn.

use super::{Chat, GroundMut, SpeechMode};
use crate::listening::{ListenTurn, Stakes};
use kernel::{GameTime, Hash64, PersonId, Unit};
use lingua::mcl::{Concept, Ent, Node};
use overmind::affect::{self, Extra, Social};
use std::collections::BTreeMap;
use world::things::At;

/// A reminder of how strongly an outcome was felt. It cannot answer a factual question.
#[derive(Clone)]
struct Impression {
    other: PersonId,
    item: Concept,
    at: GameTime,
    strength: u8,
}

#[derive(Default)]
#[derive(Clone)]
pub(super) struct Impressions(BTreeMap<PersonId, Vec<Impression>>);

impl Impressions {
    fn note(&mut self, who: PersonId, event: Impression) {
        let mine = self.0.entry(who).or_default();
        mine.retain(|e| (e.other, e.item) != (event.other, event.item));
        if mine.len() == 8 {
            mine.remove(0);
        }
        mine.push(event);
    }

    fn strength(&self, who: PersonId, other: PersonId, item: Concept, now: GameTime) -> u8 {
        let Some(e) = self.0.get(&who).and_then(|v| v.iter().find(|e| e.other == other && e.item == item && e.at <= now)) else {
            return 0;
        };
        let left = GameTime::DAY.saturating_sub(now.since(e.at));
        (u64::from(e.strength) * left / GameTime::DAY) as u8
    }

    pub(super) fn expire(&mut self, now: GameTime) {
        self.0.retain(|_, mine| {
            mine.retain(|e| now.since(e.at) < GameTime::DAY);
            !mine.is_empty()
        });
    }

    pub(super) fn hash_into(&self, h: &mut Hash64) {
        for (who, mine) in &self.0 {
            h.u8(0x49).u32(who.0).u8(mine.len() as u8);
            for e in mine {
                h.u32(e.other.0).u16(e.item.0).u64(e.at.0).u8(e.strength);
            }
        }
    }
}

impl Chat {
    pub(super) fn appraise_outcome(&mut self, who: PersonId, other: PersonId, item: Option<Concept>, kept: bool, now: GameTime, gm: &GroundMut) {
        let social = if kept { Social::KeptPromise } else { Social::BrokenPromise };
        if let Some(item) = item {
            self.impress((who, other), item, social, now, gm.sim, gm.soc);
        }
    }

    fn impress(&mut self, (who, other): (PersonId, PersonId), item: Concept, social: Social, now: GameTime, sim: &sim::Sim, soc: &overmind::Society) {
        if self.mode != SpeechMode::Organic || !self.organic.listening || !self.organic.memory || other.index() < sim.bodies().len() {
            return;
        }
        let Some(person) = sim.world().people.get(who.index()) else { return };
        let intensity = if social == Social::Gift { Unit::from_percent(50) } else { Unit::ONE };
        let event = affect::social_appraisal(social, Some(other), intensity);
        let view = soc.relation_view(who, other)
            .unwrap_or_else(|| affect::assemble_relation(soc.minds.relation(who, other), &Extra::NONE));
        // Read the intensity once. Settlement already handles learning and the relationship.
        let (delta, _) = affect::appraise(&event, Some(&view), &person.temperament);
        let peak = delta.channels.iter().map(|x| x.0.unsigned_abs()).max().unwrap_or(0);
        let full = kernel::Fx::ONE.0 as u32;
        let strength = 8 + (peak.min(full) * 6 / full) as u8;
        self.impressions.note(who, Impression { other, item, at: now, strength });
    }

    pub(super) fn stakes(&self, t: &ListenTurn, now: GameTime) -> Stakes {
        let mut stakes = Stakes::default();
        let Some(msg) = t.msg else { return stakes };
        let (who, other) = (t.listener, t.speaker);
        let today = now.day() as u32;
        for node in &msg.nodes {
            let Node::En(Ent::Desc { concept, .. }) = node else { continue };
            stakes.unfinished |= self.motives.awaiting(who, other, *concept, now).is_some();
            stakes.unfinished |= self.promised.iter().any(|p| p.me == who && p.speaker == other && p.specific() == Some(*concept)
                    && p.due_day >= today && !p.fulfilled(t.g.living))
                || self.loans.iter().any(|l| l.lender == who && l.borrower == other && l.item == *concept && l.due_day >= today
                    && t.g.living.and_then(|v| v.things.get(l.thing)).is_none_or(|x| x.at != At::Held(who)));
            if self.organic.memory {
                stakes.emotional = stakes.emotional.max(self.impressions.strength(who, other, *concept, now));
            }
        }
        stakes
    }
}

impl crate::Life {
    /// The caller distinguishes a gift from the goods leg of a sale.
    pub fn observe_gift(&mut self, d: &overmind::Done, sim: &sim::Sim, soc: &overmind::Society) {
        let overmind::Op::Give { from, to, item, n } = d.op else { return };
        if d.note != overmind::Note::Done || n == 0 { return }
        let item = crate::concepts::mcl_of_item(item);
        self.note_delivery(from, to, item, sim.now());
        self.chat.impress((to, from), item, Social::Gift, sim.now(), sim, soc);
    }

    /// An actual handover outside the sales ledger, including a handled object.
    pub fn note_delivery(&mut self, from: PersonId, to: PersonId, item: Concept, now: GameTime) {
        for p in &mut self.chat.promised {
            if p.speaker == from && p.me == to && p.accepts(item) && p.due_day >= now.day() as u32 {
                p.delivered = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn impressions_replace_a_repeat_age_and_expire_per_listener() {
        let digest = |v: &Impressions| {
            let mut h = Hash64::new();
            v.hash_into(&mut h);
            h.finish()
        };
        let mut v = Impressions::default();
        let empty = digest(&v);
        let (a, b) = (PersonId(1), PersonId(2));
        let item = lingua::concepts::Concept::Bread.mcl();
        let event = |other, at, strength| Impression { other: PersonId(other), item, at: GameTime(at), strength };
        v.note(a, event(10, 0, 10));
        let first = digest(&v);
        assert_ne!(first, empty);
        v.note(a, event(10, 1, 14));
        assert_ne!(first, digest(&v));
        assert_eq!(v.0[&a].len(), 1);
        v.note(b, event(10, 1, 11));
        for i in 11..=18 {
            v.note(a, event(i, 2, 10));
        }
        assert_eq!(v.0[&a].len(), 8);
        assert_eq!(v.strength(a, PersonId(10), item, GameTime(2)), 0);
        assert_eq!(v.strength(b, PersonId(10), item, GameTime(1)), 11);
        v.expire(GameTime(GameTime::DAY + 2));
        assert_eq!(digest(&v), empty);
    }
}
