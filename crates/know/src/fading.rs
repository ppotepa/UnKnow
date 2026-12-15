//! Knowing less: what is blurred by steps with distance, with wear in the telling and with
//! age (FOUNDATION 7.4).

use super::*;

impl Minds {
    // ---- knowing less ----

    /// The frame with one role one step less exact, the role taken from
    /// `order` from position `start` on: the first whose blurring changes the
    /// frame. The frame itself when no role can lose more.
    fn lower_one(&self, f: &Frame, start: usize, order: &[Role; 5], today: u32) -> Frame {
        let kind_of = |p: PersonId| self.kind_of(p);
        (0..5).map(|i| f.blur(order[(start + i) % 5], &kind_of, today)).find(|g| g != f).unwrap_or(*f)
    }

    /// The frame with `steps` single steps of detail lost, each on a role drawn by `d`.
    pub fn lower(&self, f: &Frame, steps: u32, d: Draw, today: u32) -> Frame {
        let mut g = *f;
        for k in 0..steps as u64 {
            let start = draw_below(d.seed, stream::TALK, d.who.0 as u64, BLUR + k, d.salt, 5) as usize;
            g = self.lower_one(&g, start, &Role::ALL, today);
        }
        g
    }

    /// What reaches a person `over` steps beyond the distance at which they
    /// catch everything: some roles lowered, how many by a draw that grows
    /// with the distance and shrinks with sharp senses. Nothing is lost at 0.
    pub fn muffled(&self, f: &Frame, over: u32, senses: u8, d: Draw, today: u32) -> Frame {
        if over == 0 {
            return *f;
        }
        let drawn = draw_below(d.seed, stream::TALK, d.who.0 as u64, BLUR, d.salt, over + 2);
        let steps = drawn.saturating_sub(senses as u32 / 4);
        self.lower(f, steps, d, today)
    }

    /// What a teller with these Wits passes on: now and then one step of one
    /// role lost, more often from a dull teller (from 40% at Wits 0 to 4% at 9).
    pub fn worn_in_telling(&self, f: &Frame, wits: u8, d: Draw, today: u32) -> Frame {
        let p = 40u8.saturating_sub(wits.min(9) * 4);
        if chance(d.seed, stream::TALK, d.who.0 as u64, BLUR + 0x10, d.salt, Unit::from_percent(p)) {
            self.lower(f, 1, d, today)
        } else {
            *f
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
        while b.worn < due {
            b.claim = self.lower_one(&b.claim, b.worn as usize % 5, &ORDER, now.day() as u32);
            b.worn += 1;
        }
        Some(b)
    }
}
