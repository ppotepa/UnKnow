//! Knowing less: what is blurred by steps with distance, with wear in the telling and with
//! age (FOUNDATION 7.4).

use super::*;
use crate::claim::Claim;

impl Minds {
    // ---- knowing less ----

    /// The frame with one role one step less exact, the role taken from
    /// `order` from position `start` on: the first whose blurring changes the
    /// frame. The frame itself when no role can lose more.
    fn lower_one(&self, c: &Claim, start: usize, order: &[Role; 5], today: u32) -> Claim {
        let kind_of = |p: PersonId| self.kind_of(p);
        (0..5).map(|i| c.blur(order[(start + i) % 5], &kind_of, today)).find(|g| g != c).unwrap_or_else(|| c.clone())
    }

    /// The claim with `steps` single steps of detail lost, each on a role drawn by `d`.
    pub fn lower_claim(&self, c: &Claim, steps: u32, d: Draw, today: u32) -> Claim {
        let mut g = c.clone();
        for k in 0..steps as u64 {
            let start = draw_below(d.seed, stream::TALK, d.who.0 as u64, BLUR + k, d.salt, 5) as usize;
            g = self.lower_one(&g, start, &Role::ALL, today);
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

    /// The frame with `steps` single steps of detail lost (the frame form of `lower_claim`).
    pub fn lower(&self, f: &Frame, steps: u32, d: Draw, today: u32) -> Frame {
        *self.lower_claim(&Claim::from_frame(f), steps, d, today).view()
    }

    pub fn muffled(&self, f: &Frame, over: u32, senses: u8, d: Draw, today: u32) -> Frame {
        *self.muffled_claim(&Claim::from_frame(f), over, senses, d, today).view()
    }

    pub fn worn_in_telling(&self, f: &Frame, wits: u8, d: Draw, today: u32) -> Frame {
        *self.worn_in_telling_claim(&Claim::from_frame(f), wits, d, today).view()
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
        for i in 0..self.memories.len() {
            let who = PersonId(i as u32);
            let mut kept = Vec::new();
            for mut m in std::mem::take(&mut self.memories[i]) {
                let before = out.len();
                m.sources.retain_mut(|b| {
                    let aged = self.aged(who, b.belief, now);
                    let next = aged.map(|n| n.claim);
                    if next != Some(b.belief.claim) {
                        out.push(Faded { who, was: b.belief.claim, now: next });
                    }
                    if let Some(aged) = aged {
                        b.replace(aged);
                        b.recompute_confidence();
                    }
                    aged.is_some()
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
                        if !self.kinds_agree(&g.claim, &b.claim) { return None; }
                        g.claim.merge(&b.claim).map(|combined| (g, combined))
                    });
                    if let Some((group, combined)) = group {
                        group.sources.push(b);
                        group.view.claim = *combined.view();
                        group.claim = combined;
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
        out
    }

    /// A belief as it stands at `now`: worn down to its age, or none when forgotten.
    fn aged(&self, who: PersonId, mut b: Belief, now: GameTime) -> Option<Belief> {
        const DAY: u64 = GameTime::DAY;
        if b.evidence >= Evidence::Witnessed {
            return Some(b);
        }
        let near = self.concerns(who, &b.claim);
        let (from, every, drop) = if near { (NEAR_FROM, NEAR_EVERY, NEAR_DROP) } else { (FADE_FROM, FADE_EVERY, DROP_AFTER) };
        let age = now.since(b.acquired);
        let weak = !near && age > WEAK_DAYS * DAY && (b.confidence.0 as i32) < pct(30);
        if age > drop * DAY || weak {
            return None;
        }
        let due = if age > from * DAY { ((age - from * DAY) / (every * DAY) + 1) as u8 } else { 0 };
        const ORDER: [Role; 5] = [Role::Time, Role::Place, Role::Agent, Role::Patient, Role::Thing];
        let mut c = Claim::from_frame(&b.claim);
        while b.worn < due {
            c = self.lower_one(&c, b.worn as usize % 5, &ORDER, now.day() as u32);
            b.worn += 1;
        }
        b.claim = *c.view();
        Some(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::PlaceId;
    use world::social::{deed, incident};
    use world::{Thing, Verb};

    /// `lower` as it was before claims: the frame's own blur, role by role.
    fn old_lower(m: &Minds, f: &Frame, steps: u32, d: Draw, today: u32) -> Frame {
        let kind_of = |p: PersonId| m.kind_of(p);
        let mut g = *f;
        for k in 0..steps as u64 {
            let start = draw_below(d.seed, stream::TALK, d.who.0 as u64, BLUR + k, d.salt, 5) as usize;
            g = (0..5).map(|i| g.blur(Role::ALL[(start + i) % 5], &kind_of, today)).find(|h| *h != g).unwrap_or(g);
        }
        g
    }

    #[test]
    fn lower_on_claims_gives_the_frame_the_old_code_gave() {
        let m = Minds::new(8);
        let p = PersonId;
        let frames = [
            deed(Verb::Attack, p(0), world::Ref::Person(p(1)), Thing::None, PlaceId(2), 5),
            deed(Verb::Steal, p(2), world::Ref::Person(p(3)), Thing::Coins(7), PlaceId(1), 9),
            deed(Verb::Insult, p(4), world::Ref::Person(p(5)), Thing::None, PlaceId(3), 0),
            world::social::feels(p(1), world::social::Feeling::from_code(1), p(2)),
            incident(2, PlaceId(4), 6),
        ];
        let mut n = 0;
        for f in &frames {
            for seed in 0..12u64 {
                for steps in 0..8 {
                    for today in [0u32, 6, 20, 40, 1_000] {
                        let d = Draw { seed, who: p(seed as u32 % 6), salt: u64::from(today) };
                        assert_eq!(m.lower(f, steps, d, today), old_lower(&m, f, steps, d, today), "{}", f.spell());
                        n += 1;
                    }
                }
            }
        }
        assert!(n > 2000);
    }
}
