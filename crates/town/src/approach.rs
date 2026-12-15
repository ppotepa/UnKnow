//! A resident may ask an available player for a hearing. This controller
//! proposes a subject, never a route or an outcome. The caller supplies only
//! residents who can presently reach, see and speak to the player.

use kernel::{GameTime, Hash64, PersonId, Unit};
use know::claim::Claim;
use know::Held;
use overmind::Society;
use sim::{Sim, STORES_FULL};
use world::{About, Activity, Mode, Ref, Thing, Verb};
use world::items::Item;

const PROMPT_SECONDS: u64 = 2 * GameTime::MINUTE;
const BETWEEN: u64 = 30 * GameTime::MINUTE;
const REFUSED: u64 = 4 * GameTime::HOUR;
const ACCEPTED: u64 = GameTime::DAY;
const CANCELLED: u64 = GameTime::HOUR;
const MAX_COOLDOWNS: usize = 16;
/// With the affect model on, a resident less willing to talk than this does not come over.
const MIN_WILLING: u8 = 35;

fn in_mood(who: PersonId, sim: &Sim, soc: &Society) -> bool {
    soc.willing_to_talk(who, sim.tension(who)).is_none_or(|w| w >= MIN_WILLING)
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Appeal {
    pub who: PersonId,
    pub subject: Claim,
    pub until: GameTime,
}

#[derive(Clone, Debug)]
struct Pending {
    appeal: Appeal,
    listener: PersonId,
    belief: Held,
}

/// One outstanding prompt, a global quiet interval, and at most sixteen
/// resident cooldowns. All values are domain state and participate in hashing.
#[derive(Clone, Debug, Default)]
pub struct Approaches {
    pending: Option<Pending>,
    next: GameTime,
    cooldowns: Vec<(PersonId, GameTime)>,
}

fn need_remains(who: PersonId, claim: &Claim, sim: &Sim, soc: &Society) -> bool {
    let Some(goods) = soc.goods.get(who.index()) else { return false };
    let claim = claim.view();
    match (claim.verb, claim.thing) {
        (Verb::Kill | Verb::Hunt, _) => matches!(claim.patient, Ref::Beast(world::beast::BOAR) | Ref::SomeBeast) && sim.trouble().is_some(),
        (Verb::Need | Verb::Seek, Thing::Item(code)) => Item::ALL.get(usize::from(code)).is_some_and(|&item| goods.count(item) == 0),
        (Verb::Need | Verb::Seek, Thing::Coins(amount)) => goods.coins < u32::from(amount),
        (Verb::Need | Verb::Seek, Thing::Stores) => sim.stores() < STORES_FULL,
        (Verb::Need | Verb::Seek, Thing::Fields) => sim.trouble().is_some(),
        (Verb::Need | Verb::Seek, Thing::Help | Thing::Work) => true,
        _ => false,
    }
}

fn subject(who: PersonId, player: PersonId, sim: &Sim, soc: &Society) -> Option<Held> {
    let now = sim.now();
    soc.minds.held_of(who).iter().filter(|belief| {
        if belief.confidence < Unit::from_percent(60) || belief.acquired > now { return false; }
        let frame = *belief.claim.view();
        let own_need = (frame.mode == Mode::Fact && frame.doer() == Some(who))
            || frame.mode == Mode::Wants(Ref::Person(who));
        let need = own_need && need_remains(who, &belief.claim, sim, soc);
        let warning = now.since(belief.acquired) <= GameTime::DAY
            && crate::threat_claim(&belief.claim) >= 50 && !frame.is_hunt()
            && frame.spot().is_some_and(|place| place.index() < sim.world().places.len())
            && soc.minds.held(player, &belief.claim).is_none();
        need || warning
    }).max_by_key(|belief| (belief.evidence, belief.confidence, belief.acquired, belief.claim.clone())).cloned()
}

impl Approaches {
    /// The prompt most recently offered, until resolved or revalidated by
    /// `offer`. Call `offer` with current presence before displaying it.
    pub fn pending(&self) -> Option<Appeal> { self.pending.as_ref().map(|pending| pending.appeal.clone()) }

    /// Offers a new prompt once. Repeated polls do not repeat it. Supplying
    /// an empty `near` list also cancels a resident's outstanding approach.
    pub fn offer(&mut self, sim: &Sim, soc: &Society, player: PersonId, near: &[PersonId]) -> Option<Appeal> {
        let now = sim.now();
        self.cooldowns.retain(|(_, until)| *until > now);
        if let Some(pending) = self.pending.clone() {
            let who = pending.appeal.who;
            let still_here = pending.listener == player && near.contains(&who)
                && who.index() < sim.bodies().len() && who.index() < soc.people.len()
                && sim.bodies()[who.index()].activity != Activity::Sleep;
            let unchanged = still_here && player.index() < soc.people.len()
                && subject(who, player, sim, soc).as_ref() == Some(&pending.belief);
            if now < pending.appeal.until && unchanged { return None; }
            self.pending = None;
            self.cool_down(who, now.plus(CANCELLED));
        }
        if player.index() >= soc.people.len() || now < self.next { return None; }
        let until = now.plus(PROMPT_SECONDS);
        if until <= now { return None; }
        let who = near.iter().copied().filter(|&who| {
            who != player && who.index() < sim.bodies().len() && who.index() < soc.people.len()
                && sim.bodies()[who.index()].activity != Activity::Sleep
                && !self.cooldowns.iter().any(|&(p, until)| p == who && until > now)
                && in_mood(who, sim, soc)
                && subject(who, player, sim, soc).is_some()
        }).min()?;
        let belief = subject(who, player, sim, soc)?;
        let appeal = Appeal { who, subject: belief.claim.clone(), until };
        self.pending = Some(Pending { appeal: appeal.clone(), listener: player, belief });
        self.next = now.plus(BETWEEN);
        Some(appeal)
    }

    /// Records a response only to the outstanding speaker. Expired prompts
    /// cannot be accepted by a late response. A refusal buys four quiet hours.
    pub fn resolve(&mut self, who: PersonId, now: GameTime, accepted: bool) {
        let Some(pending) = self.pending.take_if(|pending| pending.appeal.who == who) else { return };
        self.pending = None;
        let delay = if now >= pending.appeal.until { CANCELLED } else if accepted { ACCEPTED } else { REFUSED };
        self.cool_down(who, now.plus(delay));
        self.next = self.next.max(now.plus(BETWEEN));
    }

    fn cool_down(&mut self, who: PersonId, until: GameTime) {
        if let Some((_, previous)) = self.cooldowns.iter_mut().find(|(p, _)| *p == who) {
            *previous = (*previous).max(until);
            return;
        }
        if self.cooldowns.len() == MAX_COOLDOWNS {
            let oldest = self.cooldowns.iter().enumerate().min_by_key(|(_, (who, until))| (*until, *who)).map(|(i, _)| i).unwrap();
            self.cooldowns.remove(oldest);
        }
        self.cooldowns.push((who, until));
        self.cooldowns.sort_by_key(|(who, _)| *who);
    }

    pub fn hash_into(&self, h: &mut Hash64) {
        h.u32(1).u64(self.next.0).u8(self.pending.is_some() as u8);
        if let Some(pending) = &self.pending {
            let belief = &pending.belief;
            h.u32(pending.appeal.who.0).u32(pending.listener.0).u64(pending.appeal.until.0);
            belief.claim.view().hash_into(h);
            h.u16(belief.confidence.0).u8(belief.evidence as u8).u8(belief.hops).u64(belief.acquired.0).u8(belief.worn);
            for person in [belief.teller, belief.via] { h.u8(person.is_some() as u8).u32(person.map_or(0, |p| p.0)); }
        }
        h.u64(self.cooldowns.len() as u64);
        for &(who, until) in &self.cooldowns { h.u32(who.0).u64(until.0); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use know::Held;
    use overmind::Persona;
    use world::{Evidence, Params, Slot};

    fn setup() -> (Sim, Society, PersonId) {
        let mut world = genesis::generate(&Params { seed: 1, size: 44, people: 4, ..Params::default() });
        for person in &mut world.people {
            person.routine = vec![Slot { minute: 0, activity: Activity::Work, place: person.home }];
        }
        let sim = Sim::new(world);
        let mut people: Vec<_> = sim.world().people.iter().map(|p| Persona { sheet: p.sheet, temperament: p.temperament }).collect();
        people.push(people[0]);
        let player = PersonId(sim.bodies().len() as u32);
        (sim, Society::new(people), player)
    }

    fn need(soc: &mut Society, who: PersonId, now: GameTime) -> Held {
        let belief = Held { claim: Claim::from_frame(&world::Frame::new(Verb::Need).agent(Ref::Person(who)).thing(Thing::Coins(5))),
            confidence: Unit::from_percent(95), evidence: Evidence::Own, teller: None, via: None, hops: 0, acquired: now, worn: 0 };
        soc.minds.learn_held(who, belief.clone());
        belief
    }

    #[test]
    fn need_remains_reads_the_view_of_a_claim() {
        let (sim, mut soc, _) = setup();
        let who = PersonId(1);
        let coins = Claim::from_frame(&world::Frame::new(Verb::Need).agent(Ref::Person(who)).thing(Thing::Coins(5)));
        soc.goods[who.index()].coins = 4;
        assert!(need_remains(who, &coins, &sim, &soc));
        soc.goods[who.index()].coins = 5;
        assert!(!need_remains(who, &coins, &sim, &soc));
        let kill = Claim::from_frame(&world::Frame::new(Verb::Kill).patient(Ref::Beast(world::beast::BOAR)));
        assert_eq!(need_remains(who, &kill, &sim, &soc), sim.trouble().is_some());
    }

    fn hash(approaches: &Approaches) -> u64 {
        let mut h = Hash64::new(); approaches.hash_into(&mut h); h.finish()
    }

    #[test]
    fn supplied_candidates_are_sorted_and_a_player_without_a_body_is_safe() {
        let (sim, mut soc, player) = setup();
        let now = sim.now();
        need(&mut soc, PersonId(1), now);
        need(&mut soc, PersonId(2), now);
        let mut a = Approaches::default();
        let mut b = Approaches::default();
        let first = a.offer(&sim, &soc, player, &[PersonId(2), player, PersonId(u32::MAX), PersonId(1), PersonId(1)]).unwrap();
        assert_eq!(first.who, PersonId(1));
        assert_eq!(Some(first), b.offer(&sim, &soc, player, &[PersonId(1), PersonId(2)]));
        assert_eq!(hash(&a), hash(&b));
        assert!(a.offer(&sim, &soc, player, &[PersonId(1)]).is_none(), "do not repeat an unresolved prompt");
        let before = hash(&a);
        a.resolve(PersonId(2), now, true);
        assert_eq!(hash(&a), before, "another resident cannot resolve this prompt");
        assert!(Approaches::default().offer(&sim, &soc, PersonId(u32::MAX), &[PersonId(1)]).is_none());
    }

    #[test]
    fn refusal_and_acceptance_have_distinct_cooldowns() {
        let (mut sim, mut soc, player) = setup();
        let who = PersonId(1);
        need(&mut soc, who, sim.now());
        let mut refused = Approaches::default();
        let mut accepted = Approaches::default();
        for approaches in [&mut refused, &mut accepted] { approaches.offer(&sim, &soc, player, &[who]).unwrap(); }
        refused.resolve(who, sim.now(), false);
        accepted.resolve(who, sim.now(), true);
        sim.advance((REFUSED - 1) as u32);
        assert!(refused.offer(&sim, &soc, player, &[who]).is_none());
        sim.advance(1);
        assert!(refused.offer(&sim, &soc, player, &[who]).is_some());
        assert!(accepted.offer(&sim, &soc, player, &[who]).is_none());
        sim.advance((ACCEPTED - REFUSED) as u32);
        assert!(accepted.offer(&sim, &soc, player, &[who]).is_some());
    }

    #[test]
    fn vanished_needs_changed_beliefs_and_absence_cancel_pending_appeals() {
        for change in 0..3 {
            let (sim, mut soc, player) = setup();
            let who = PersonId(1);
            let belief = need(&mut soc, who, sim.now());
            let mut approaches = Approaches::default();
            approaches.offer(&sim, &soc, player, &[who]).unwrap();
            if change == 0 { soc.goods[who.index()].coins = 5; }
            if change == 1 { soc.minds.learn_held(who, Held { confidence: Unit::from_percent(70), ..belief.clone() }); }
            let near: &[PersonId] = if change == 2 { &[] } else { &[who] };
            assert!(approaches.offer(&sim, &soc, player, near).is_none());
            assert!(approaches.pending.is_none());
            assert!(approaches.cooldowns.iter().any(|&(p, until)| p == who && until > sim.now()));
        }
    }

    #[test]
    fn expiry_and_local_warning_knowledge_are_checked_without_inventing_subjects() {
        let (mut sim, mut soc, player) = setup();
        let who = PersonId(1);
        let claim = world::social::incident(world::social::incident::FRIGHT, sim.world().people[1].work, sim.now().day() as u32);
        let warning = Held { claim: Claim::from_frame(&claim), confidence: Unit::from_percent(80), evidence: Evidence::Told,
            teller: Some(PersonId(0)), via: None, hops: 1, acquired: sim.now(), worn: 0 };
        soc.minds.learn_held(who, warning.clone());
        let mut approaches = Approaches::default();
        let appeal = approaches.offer(&sim, &soc, player, &[who]).unwrap();
        assert_eq!(appeal.subject, Claim::from_frame(&claim));
        sim.advance(PROMPT_SECONDS as u32);
        approaches.resolve(who, sim.now(), true);
        assert_eq!(approaches.cooldowns[0].1, sim.now().plus(CANCELLED), "late acceptance is expiry");
        let mut fresh = Approaches::default();
        soc.minds.learn_held(player, warning);
        assert!(fresh.offer(&sim, &soc, player, &[who]).is_none(), "a warning adds no information the player already has");
    }

    #[test]
    fn weak_future_and_nonlocal_claims_do_not_interrupt_and_state_is_bounded() {
        let (sim, mut soc, player) = setup();
        let who = PersonId(1);
        let belief = need(&mut soc, who, sim.now());
        for altered in [Held { confidence: Unit::from_percent(59), ..belief.clone() }, Held { acquired: sim.now().plus(1), ..belief.clone() }] {
            soc.minds.learn_held(who, altered);
            assert!(Approaches::default().offer(&sim, &soc, player, &[who]).is_none());
        }
        soc.minds.learn_held(who, Held { claim: Claim::from_frame(&world::Frame::new(Verb::Attack).agent(Ref::SomeBeast).patient(Ref::Person(who))),
            confidence: Unit::from_percent(80), evidence: Evidence::Told, acquired: sim.now(), ..belief.clone() });
        assert!(Approaches::default().offer(&sim, &soc, player, &[who]).is_none(), "a warning must name a local place");
        let mut approaches = Approaches::default();
        for who in 0..100 { approaches.cool_down(PersonId(who), sim.now().plus(u64::from(who) + 1)); }
        assert_eq!(approaches.cooldowns.len(), MAX_COOLDOWNS);
        assert!(approaches.cooldowns.windows(2).all(|pair| pair[0].0 < pair[1].0));
        assert_eq!(hash(&approaches), hash(&approaches.clone()));
        assert_ne!(hash(&approaches), hash(&Approaches::default()));
    }
}
