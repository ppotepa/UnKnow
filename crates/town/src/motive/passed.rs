//! Who has been told what, and how often lately: a thing is told once to a person, only so many an hour,
//! and small talk of weather, sleep and stock is kept rare.

use std::collections::{BTreeMap, BTreeSet};

use kernel::{GameTime, Hash64, PersonId};
use know::claim::Claim;

use lingua::concepts::Concept;
use lingua::speech_plan::SpeechPlan;
use super::{CandKind, Candidate, Intent, Life, Motive};

/// Claims one resident passes on in an hour.
pub(crate) const AN_HOUR: u8 = 3;
/// How long after one remark of weather, sleep or stock a resident makes no other.
const SMALL_GAP: u64 = 3 * GameTime::HOUR;
/// Most tellings kept.
const KEEP_TOLD: usize = 4096;

/// The claims passed on in the town; in the chat's hash, silent while empty.
#[derive(Clone, Debug, Default)]
pub(crate) struct Tellings {
    told: BTreeSet<(u32, u32, Claim)>,
    /// Teller to the hour last told in and the claims told in it.
    hour: BTreeMap<u32, (u64, u8)>,
}

impl Tellings {
    pub(crate) fn may_tell(&self, who: PersonId, now: GameTime) -> bool {
        self.hour.get(&who.0).is_none_or(|&(h, n)| h != now.0 / GameTime::HOUR || n < AN_HOUR)
    }

    pub(crate) fn told(&self, who: PersonId, to: PersonId, claim: &Claim) -> bool {
        self.told.contains(&(who.0, to.0, claim.clone()))
    }

    pub(crate) fn note(&mut self, who: PersonId, to: PersonId, claim: &Claim, now: GameTime) {
        let hour = now.0 / GameTime::HOUR;
        let e = self.hour.entry(who.0).or_insert((hour, 0));
        if e.0 != hour {
            *e = (hour, 0);
        }
        e.1 = e.1.saturating_add(1);
        self.told.insert((who.0, to.0, claim.clone()));
        while self.told.len() > KEEP_TOLD {
            self.told.pop_first();
        }
    }

    pub(crate) fn hash_into(&self, h: &mut Hash64) {
        if self.told.is_empty() {
            return;
        }
        h.u8(0x5F).u64(self.told.len() as u64);
        for (a, b, claim) in &self.told {
            h.u32(*a).u32(*b);
            claim.hash_into(h);
        }
        for (&who, &(hour, n)) in &self.hour {
            h.u32(who).u64(hour).u8(n);
        }
    }
}

/// The lines worded today, by teller, listener, claim and intent: a line that could not be worded is kept as none,
/// so neither is made twice in a day. A cache, not state.
#[derive(Clone, Debug, Default)]
pub(crate) struct Wordings {
    day: u64,
    lines: BTreeMap<(u32, u32, u32, Claim), Option<SpeechPlan>>,
    /// The asking after somebody, none when it cannot be said and caught, by speaker, listener and the one asked after.
    asks: BTreeMap<(u32, u32, u32), Option<SpeechPlan>>,
    /// The thing a line is about and whether the line asks for it, by its words: a reading does not change.
    about: BTreeMap<String, Option<(Concept, bool)>>,
}

impl Wordings {
    pub(super) fn get(&self, key: &(u32, u32, u32, Claim), day: u64) -> Option<Option<SpeechPlan>> {
        (self.day == day).then(|| self.lines.get(key).cloned()).flatten()
    }

    pub(super) fn put(&mut self, key: (u32, u32, u32, Claim), day: u64, line: Option<SpeechPlan>) {
        if self.day != day {
            self.day = day;
            self.lines.clear();
            self.asks.clear();
        }
        self.lines.insert(key, line);
    }

    /// The thing a heard line is about, and whether the line asks for it. Reading is the dearest thing a look does and
    /// every look goes over the same lines again, for each who heard them, so a line is read once.
    pub(super) fn about(&mut self, text: &str) -> Option<(Concept, bool)> {
        if let Some(&kept) = self.about.get(text) {
            return kept;
        }
        if self.about.len() >= KEEP_TOLD {
            self.about.clear();
        }
        let found = super::candidates::about(text);
        self.about.insert(text.to_string(), found);
        found
    }

    pub(super) fn follow(&mut self, key: (u32, u32, u32), day: u64, ask: impl FnOnce() -> Option<SpeechPlan>) -> Option<SpeechPlan> {
        if self.day != day {
            self.day = day;
            self.lines.clear();
            self.asks.clear();
        }
        self.asks.entry(key).or_insert_with(ask).clone()
    }
}

impl Life {
    /// Whether a line of this sort was said too lately to be said again.
    pub(super) fn cooling(&self, who: PersonId, tag: u8, cooldown: u64, now: GameTime) -> bool {
        self.chat.motives().by_motive.get(&(who.0, tag)).is_some_and(|&t| now.since(t) < cooldown)
    }

    /// Both sorts of telling (seen and heard) are cooling.
    pub(super) fn telling_cools(&self, who: PersonId, now: GameTime) -> bool {
        self.cooling(who, 0x30, GameTime::HOUR, now) && self.cooling(who, 0x31, GameTime::HOUR, now)
    }
}

/// When each resident last made small talk, and to whom it said what today.
#[derive(Clone, Debug, Default)]
pub(super) struct SmallTalk {
    last: BTreeMap<u32, GameTime>,
    said: BTreeSet<(u64, u32, u32, String)>,
}

/// A line of the weather, the body or the stores: nothing of people or deeds.
fn small(c: &Candidate) -> bool {
    match c.kind {
        CandKind::Mutter => c.motive != Motive::Hunger,
        CandKind::Remark => c.motive == Motive::Greeting,
        CandKind::Tell => !matches!(c.intent, Intent::Held(_)),
        _ => false,
    }
}

fn what(c: &Candidate) -> String {
    format!("{:?}", c.plan.as_ref().and_then(|p| p.utt.content.as_ref()).map(|k| (k.pred, &k.agent, &k.thing)))
}

impl SmallTalk {
    /// Whether `c` is small talk said too soon, or said to the same person today.
    pub(super) fn held_back(&self, who: PersonId, c: &Candidate, now: GameTime) -> bool {
        if !small(c) {
            return false;
        }
        let again = match c.target {
            crate::organic::SpeechTarget::Person(o) => self.said.contains(&(now.day(), who.0, o.0, what(c))),
            _ => false,
        };
        again || self.last.get(&who.0).is_some_and(|&t| now.since(t) < SMALL_GAP)
    }

    pub(super) fn note(&mut self, who: PersonId, c: &Candidate, now: GameTime) {
        if !small(c) {
            return;
        }
        self.last.insert(who.0, now);
        if let crate::organic::SpeechTarget::Person(o) = c.target {
            let today = now.day();
            self.said.retain(|k| k.0 == today);
            self.said.insert((today, who.0, o.0, what(c)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Board, Ctx, Life};
    use kernel::{PlaceId, Unit};
    use know::fx::{Belief, GistForms};
    use overmind::{Persona, Society};
    use world::{Evidence, Params, Stuff, Who};

    const A: PersonId = PersonId(0);
    const B: PersonId = PersonId(1);

    #[test]
    fn hearsay_is_worded_as_heard_and_learnt_once_with_one_more_mouth() {
        let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
        let mut soc = Society::new(world.people.iter().map(|p| Persona { sheet: p.sheet, temperament: p.temperament }).collect());
        let mut board = Board::on_square(&world);
        let mut sim = sim::Sim::new(world);
        let mut life = Life::new(&sim, &mut soc);
        life.set_speech_mode(crate::organic::SpeechMode::Organic);
        let cx = &mut Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        let gist = world::social::deed("Steal", PersonId(2), Who::Person(PersonId(3)), Stuff::None, PlaceId(0), 0);
        let claim = Claim::from_gist(&gist);
        cx.soc.minds.learn(A, Belief { claim: gist, confidence: Unit::ONE, evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: cx.sim.now(), worn: 0 });
        assert!(life.news_sayable(A, &claim, cx), "hearsay goes on");
        let line = life.news_line(A, B, &claim, None, cx).expect("a line");
        assert_eq!(line.plan.map(|p| p.certainty), Some(lingua::marks::Certainty::Heard));
        life.tell_as(A, B, &claim, claim.clone(), crate::report::Cause::None, cx);
        assert_eq!(cx.soc.minds.held(B, &claim).map(|h| h.hops), Some(2));
        assert!(life.chat.tellings.told(A, B, &claim));
        assert_eq!(life.tellable(A, B, cx), None, "not told twice");
    }

    #[test]
    fn a_muted_meeting_passes_a_claim_without_a_line() {
        let world = genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() });
        let mut soc = Society::new(world.people.iter().map(|p| Persona { sheet: p.sheet, temperament: p.temperament }).collect());
        let mut board = Board::on_square(&world);
        let mut sim = sim::Sim::new(world);
        let mut life = Life::new(&sim, &mut soc);
        life.set_speech_mode(crate::organic::SpeechMode::Organic);
        life.set_mute(true);
        let cx = &mut Ctx { sim: &mut sim, soc: &mut soc, board: &mut board };
        let gist = world::social::deed("Attack", PersonId(2), Who::Person(PersonId(3)), Stuff::None, PlaceId(0), 0);
        cx.soc.minds.learn(A, Belief { claim: gist, confidence: Unit::ONE, evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: cx.sim.now(), worn: 0 });
        let talk = sim::Timed { at: cx.sim.now(), what: sim::Happening::Talk { a: A, b: B, heated: false } };
        life.happening(&talk, None, cx);
        assert!(cx.soc.minds.holds(B, &gist).is_some());
        assert!(life.chat.tellings.told(A, B, &Claim::from_gist(&gist)));
    }

    #[test]
    fn three_tellings_fill_an_hour() {
        let mut t = Tellings::default();
        let claim = Claim::from_gist(&world::social::deed("Attack", PersonId(2), Who::Person(PersonId(3)), Stuff::None, PlaceId(0), 0));
        let now = GameTime(10 * GameTime::HOUR);
        for i in 0..u32::from(AN_HOUR) {
            assert!(t.may_tell(A, now));
            t.note(A, PersonId(1 + i), &claim, now);
        }
        assert!(!t.may_tell(A, now));
        assert!(t.may_tell(A, now.plus(GameTime::HOUR)));
    }
}
