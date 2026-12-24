//! Knowing less: what is blurred by steps with distance, with wear in the telling and with
//! age (FOUNDATION 7.4).

use super::*;
use crate::claim::Claim;
use crate::held::Held;
use crate::lore::{claim_weight, stays, HEAVY_FROM, NEAR_WEIGHT};

impl Minds {
    // ---- knowing less ----

    /// The frame with one role one step less exact, the role taken from
    /// `order` from position `start` on: the first whose blurring changes the
    /// frame. The frame itself when no role can lose more.
    fn lower_one(&self, c: &Claim, start: usize, order: &[Facet; 5], today: u32) -> Claim {
        let kind_of = |p: PersonId| self.kind_of(p);
        (0..5).map(|i| c.blur(order[(start + i) % 5], &kind_of, today)).find(|g| g != c).unwrap_or_else(|| c.clone())
    }

    /// The claim with `steps` single steps of detail lost, each on a role drawn by `d`.
    pub fn lower_claim(&self, c: &Claim, steps: u32, d: Draw, today: u32) -> Claim {
        let mut g = c.clone();
        for k in 0..steps as u64 {
            let start = draw_below(d.seed, stream::TALK, d.who.0 as u64, BLUR + k, d.salt, 5) as usize;
            g = self.lower_one(&g, start, &Facet::ALL, today);
        }
        g
    }

    /// What reaches a person `over` steps beyond the distance at which they
    /// catch everything: some roles lowered, how many by a draw that grows
    /// with the distance and shrinks with sharp senses. Nothing is lost at 0.
    pub fn muffled_claim(&self, c: &Claim, over: u32, senses: u8, d: Draw, today: u32) -> Claim {
        if over == 0 {
            return c.clone();
        }
        let drawn = draw_below(d.seed, stream::TALK, d.who.0 as u64, BLUR, d.salt, over + 2);
        let steps = drawn.saturating_sub(senses as u32 / 4);
        self.lower_claim(c, steps, d, today)
    }

    /// What a teller with these Wits passes on: now and then one step of one
    /// role lost, more often from a dull teller (from 40% at Wits 0 to 4% at 9).
    pub fn worn_in_telling_claim(&self, c: &Claim, wits: u8, d: Draw, today: u32) -> Claim {
        let p = 40u8.saturating_sub(wits.min(9) * 4);
        if chance(d.seed, stream::TALK, d.who.0 as u64, BLUR + 0x10, d.salt, Unit::from_percent(p)) {
            self.lower_claim(c, 1, d, today)
        } else {
            c.clone()
        }
    }

    // ---- forgetting ----

    /// Forgetting by weight (`stays`): a light matter blurs and goes within days, even when seen;
    /// a heavy one stays for weeks or for good, and what concerns oneself or one's kin weighs more.
    /// A townsman's public facts and what lies beyond the town are not worn. Calling it twice at
    /// the same `now` changes nothing more. Returns every memory that changed.
    pub fn fade(&mut self, now: GameTime) -> Vec<Faded> {
        let mut out = Vec::new();
        let mut lore = self.lore.take();
        for i in 0..self.memories.len() {
            let who = PersonId(i as u32);
            let mut kept = Vec::new();
            for mut m in std::mem::take(&mut self.memories[i]) {
                let before = out.len();
                let mid = m.id.0;
                m.sources.retain_mut(|b| {
                    let felt = lore.as_ref().map_or(0, |l| l.trace(who, mid).feeling);
                    let mut aged = self.aged(who, &b.held, felt, now);
                    let mut rescued = false;
                    if let (None, Some(l)) = (&aged, lore.as_mut()) {
                        aged = l.rescue(who, mid, &b.held, now);
                        rescued = aged.is_some();
                    }
                    let next = aged.as_ref().map(|n| &n.claim);
                    if next != Some(&b.held.claim) {
                        out.push(Faded { who, was: b.held.claim.clone(), now: next.cloned() });
                    }
                    let kept = aged.is_some();
                    if let Some(aged) = aged {
                        b.replace(aged);
                        b.recompute_confidence();
                        if rescued && b.held.teller.is_none() && b.held.via.is_none() {
                            b.origins = crate::lore::unattributed();
                            b.credited = Default::default();
                        }
                    }
                    kept
                });
                if m.sources.is_empty() {
                    continue;
                }
                if out.len() == before {
                    kept.push(m);
                    continue;
                }
                let mut groups: Vec<Memory> = Vec::new();
                for b in m.sources {
                    let group = groups.iter_mut().find_map(|g| {
                        if !self.kinds_agree(&g.view.claim, &b.held.claim) { return None; }
                        g.view.claim.merge(&b.held.claim).map(|combined| (g, combined))
                    });
                    if let Some((group, combined)) = group {
                        group.sources.push(b);
                        group.view.claim = combined;
                    } else {
                        let id = if groups.is_empty() { m.id } else { new_memory_id(&mut self.next_memory) };
                        groups.push(Memory::new(id, m.account, b));
                    }
                }
                kept.append(&mut groups);
            }
            self.memories[i] = kept;
            self.refresh(who);
        }
        self.lore = lore;
        out
    }

    /// A belief as it stands at `now`: worn down to its age, or none when forgotten. `felt` is
    /// the weight the town has given it beside its own.
    fn aged(&self, who: PersonId, b: &Held, felt: u8, now: GameTime) -> Option<Held> {
        const DAY: u64 = GameTime::DAY;
        let mut b = b.clone();
        // The canon and a townsman's public facts are not worn away.
        if b.claim.lasting() {
            return Some(b);
        }
        let near = self.concerns_claim(who, &b.claim);
        let own = claim_weight(&b.claim).max(felt);
        let weight = if near { own.saturating_add(NEAR_WEIGHT) } else { own };
        if b.evidence >= Evidence::Witnessed && weight >= HEAVY_FROM {
            return Some(b);
        }
        let s = stays(weight);
        let age = now.since(b.acquired);
        let weak = !near && weight < HEAVY_FROM && age > WEAK_DAYS * DAY && (b.confidence.0 as i32) < pct(30);
        if s.drop_after.is_some_and(|drop| age > drop * DAY) || weak {
            return None;
        }
        let due = if age > s.fade_from * DAY { ((age - s.fade_from * DAY) / (s.every * DAY) + 1).min(200) as u8 } else { 0 };
        const ORDER: [Facet; 5] = [Facet::Time, Facet::Place, Facet::Agent, Facet::Patient, Facet::Thing];
        // What is never forgotten still says who did what to whom.
        const KEPT: [Facet; 5] = [Facet::Time, Facet::Place, Facet::Time, Facet::Place, Facet::Time];
        let order = if s.drop_after.is_some() { &ORDER } else { &KEPT };
        let mut c = b.claim.clone();
        while b.worn < due {
            c = self.lower_one(&c, b.worn as usize % 5, order, now.day() as u32);
            b.worn += 1;
        }
        b.claim = c;
        Some(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claim::build::{deed, feels, incident};
    use kernel::PlaceId;
    use world::{Feeling, Who, Stuff};

    /// `lower` over a deed, a feeling and an incident: the text of each step is the golden
    /// `golden/know-fading-lower.txt`, written from the frame's own blur before claims.
    #[test]
    fn lower_on_claims_is_the_golden_of_the_frame_blur() {
        let m = Minds::new(8);
        let p = PersonId;
        let claims = [
            deed("Attack", p(0), Who::Person(p(1)), Stuff::None, PlaceId(2), 5),
            deed("Steal", p(2), Who::Person(p(3)), Stuff::Coins(7), PlaceId(1), 9),
            deed("Insult", p(4), Who::Person(p(5)), Stuff::None, PlaceId(3), 0),
            feels(p(1), Feeling::from_code(1), p(2)),
            incident(2, PlaceId(4), 6),
        ];
        let mut lines = Vec::new();
        for (i, c) in claims.iter().enumerate() {
            for seed in 0..12u64 {
                for steps in 0..8 {
                    for today in [0u32, 6, 20, 40, 1_000] {
                        let d = Draw { seed, who: p(seed as u32 % 6), salt: u64::from(today) };
                        lines.push(format!("{i} seed {seed} steps {steps} today {today} {}", m.lower_claim(c, steps, d, today).spell_view()));
                    }
                }
            }
        }
        assert!(lines.len() > 2000);
        golden::check("know-fading-lower", &lines.join("\n"));
    }
}

/// The edges of forgetting: before, at and after the day a belief is dropped (card B04B).
#[cfg(test)]
mod boundary {
    use super::*;
    use crate::claim::Claim;
    use kernel::PlaceId;
    use world::{beast, Moment, Site, Who};

    const NOW: GameTime = GameTime(9 * GameTime::DAY);

    fn attack() -> Claim {
        Claim::event("Attack").agent(Who::Beast(beast::BOAR)).patient(Who::Person(PersonId(2))).at(Site::At(PlaceId(4))).on(Moment::Day(9))
    }

    fn insult() -> Claim {
        Claim::event("Insult").agent(Who::Beast(beast::BOAR)).patient(Who::Person(PersonId(2))).at(Site::At(PlaceId(4))).on(Moment::Day(9))
    }

    fn heard(confidence: u8) -> Held {
        Held { claim: insult(), confidence: Unit::from_percent(confidence), evidence: Evidence::Told, teller: None, via: None, hops: 0, acquired: NOW, worn: 0 }
    }

    /// What a holder of one told belief has `after` seconds on, and what that run reported.
    fn after(held: Held, who: u32, after: u64) -> (Vec<Held>, Vec<Faded>) {
        let mut m = Minds::new(4);
        m.learn_held(PersonId(who), held);
        let gone = m.fade(NOW.plus(after));
        (m.held_of(PersonId(who)).into_iter().cloned().collect(), gone)
    }

    #[test]
    fn heard_news_is_blurred_but_kept_on_the_last_day_and_gone_one_second_later() {
        let edge = stays(20).drop_after.unwrap() * GameTime::DAY;
        let (before, _) = after(heard(70), 1, edge - 1);
        let (at, _) = after(heard(70), 1, edge);
        let (past, gone) = after(heard(70), 1, edge + 1);
        for held in [&before, &at] {
            assert_eq!(held.len(), 1);
            // Old evidence supports only a qualified account: less exact than the original, never the original.
            assert!(held[0].claim != insult() && insult().covers(&held[0].claim));
            assert!(held[0].confidence.0 <= Unit::from_percent(70).0, "age never makes a belief surer");
        }
        assert!(past.is_empty());
        assert!(gone.iter().any(|f| f.who == PersonId(1) && f.now.is_none()), "the loss is reported");
    }

    #[test]
    fn weakly_held_news_goes_after_the_weak_days_and_a_firm_one_does_not() {
        let edge = WEAK_DAYS * GameTime::DAY;
        assert_eq!(after(heard(25), 1, edge).0.len(), 1, "on the last weak day it is still held");
        assert!(after(heard(25), 1, edge + 1).0.is_empty());
        assert_eq!(after(heard(70), 1, edge + 1).0.len(), 1, "a firm belief outlives the weak days");
    }

    #[test]
    fn what_was_witnessed_is_not_aged_away_and_the_same_second_changes_nothing() {
        let mut seen = heard(95);
        seen.evidence = Evidence::Witnessed;
        seen.claim = attack();
        let (held, gone) = after(seen, 1, 400 * GameTime::DAY);
        assert_eq!((held.len(), held[0].claim.clone(), gone.len()), (1, attack(), 0));
        let mut m = Minds::new(4);
        m.learn_held(PersonId(1), heard(70));
        m.fade(NOW.plus(6 * GameTime::DAY));
        let once = m.hash();
        assert!(m.fade(NOW.plus(6 * GameTime::DAY)).is_empty());
        assert_eq!(m.hash(), once);
    }

    #[test]
    fn nobody_and_an_empty_memory_fade_to_nothing() {
        let mut m = Minds::new(3);
        assert!(m.fade(NOW.plus(50 * GameTime::DAY)).is_empty());
        assert!((0..3).all(|who| m.held_of(PersonId(who)).is_empty()));
    }
}
