//! Knowing less: what is blurred by steps with distance, with wear in the telling and with
//! age (FOUNDATION 7.4).

use super::*;
use crate::claim::Claim;
use crate::held::Held;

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

    /// Forgetting. What was only heard blurs by steps as it ages, from the
    /// fourth day one step every two days (the day first, then the place, then
    /// who), and is dropped after twelve days, or after three when held
    /// weakly. What was heard of oneself or one's own people wears far more
    /// slowly: from the twelfth day one step every six, dropped after forty.
    /// What was seen or done stays. Calling it twice at the same `now`
    /// changes nothing more. Returns every memory that changed.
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
                    let mut aged = self.aged(who, &b.held, now);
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
                        if rescued {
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

    /// A belief as it stands at `now`: worn down to its age, or none when forgotten.
    fn aged(&self, who: PersonId, b: &Held, now: GameTime) -> Option<Held> {
        const DAY: u64 = GameTime::DAY;
        let mut b = b.clone();
        // What is known of the canon is not worn away: it is old, and told by no one in particular.
        if b.evidence >= Evidence::Witnessed || b.claim.beyond() {
            return Some(b);
        }
        let near = self.concerns_claim(who, &b.claim);
        let (from, every, drop) = if near { (NEAR_FROM, NEAR_EVERY, NEAR_DROP) } else { (FADE_FROM, FADE_EVERY, DROP_AFTER) };
        let age = now.since(b.acquired);
        let weak = !near && age > WEAK_DAYS * DAY && (b.confidence.0 as i32) < pct(30);
        if age > drop * DAY || weak {
            return None;
        }
        let due = if age > from * DAY { ((age - from * DAY) / (every * DAY) + 1) as u8 } else { 0 };
        const ORDER: [Facet; 5] = [Facet::Time, Facet::Place, Facet::Agent, Facet::Patient, Facet::Thing];
        let mut c = b.claim.clone();
        while b.worn < due {
            c = self.lower_one(&c, b.worn as usize % 5, &ORDER, now.day() as u32);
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
