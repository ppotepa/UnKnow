//! What a person holds: a claim with how it was come by, and the functions that take and give
//! it (docs/lingua.md 13.9, step 4L1b). The store keeps `Held`; a read borrows it.
use crate::claim::Claim;
use crate::{role_is_stated, Heard, Learnt, Minds, Onlooker, Origin, Origins, Witnessed};
use kernel::{AccountId, GameTime, PersonId, SourceId, Unit};
use world::{Deed, Evidence, Facet};

/// One holder's copy of a claim. The holder is whoever's mind stores it.
#[derive(Clone, PartialEq, Eq)]
pub struct Held {
    /// What is held.
    pub claim: Claim,
    pub confidence: Unit,
    pub evidence: Evidence,
    /// Who told the holder, if anyone.
    pub teller: Option<PersonId>,
    /// Who the teller had it from, as far as the holder knows.
    pub via: Option<PersonId>,
    /// Tellings between the event and the holder: 0 for own and witnessed.
    pub hops: u8,
    pub acquired: GameTime,
    /// How many steps of detail the memory has lost with age.
    pub worn: u8,
}

/// Prints as the `Belief` it replaces, the claim as its frame, so that every record that holds
/// a `Debug` text of a report (the digests of `town`'s pins) reads as before; it changes at 4L1h
/// with the frame.
impl std::fmt::Debug for Held {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Belief")
            .field("claim", self.claim.gist())
            .field("confidence", &self.confidence)
            .field("evidence", &self.evidence)
            .field("teller", &self.teller)
            .field("via", &self.via)
            .field("hops", &self.hops)
            .field("acquired", &self.acquired)
            .field("worn", &self.worn)
            .finish()
    }
}

impl Held {
    /// A claim as the holder's own: no teller, no hops.
    pub fn own(claim: Claim, evidence: Evidence, confidence: Unit, acquired: GameTime) -> Held {
        Held { claim, confidence, evidence, teller: None, via: None, hops: 0, acquired, worn: 0 }
    }
}

impl Minds {
    /// Stores a held claim as it is, replacing the same source of the same claim.
    pub fn learn_held(&mut self, who: PersonId, h: Held) -> Learnt {
        self.store(who, h, false, None, None)
    }

    /// A matter that is closed, as a debt paid, is held no longer.
    pub fn close_held(&mut self, who: PersonId, c: &Claim) {
        let Some(memories) = self.memories.get_mut(who.index()) else { return };
        memories.retain(|m| m.view.claim != *c);
        self.refresh(who);
    }

    /// Stores a held claim alongside a compatible fragment already held, keeping each source
    /// while making a fuller claim available for questions.
    pub fn absorb_held(&mut self, who: PersonId, h: Held) -> Learnt {
        self.store(who, h, true, None, None)
    }

    /// Store one contribution for a known occurrence. Reuse an origin ID when the contribution
    /// comes from the same observation or account source.
    pub fn absorb_account_held(&mut self, who: PersonId, h: Held, account: AccountId, origin: SourceId) -> Learnt {
        self.store(who, h, true, Some(account), Some(Origins::one(Origin::External(origin))))
    }

    /// A teller is found to be a liar: everything `listener` holds on that teller's word (as the teller or the one it had it
    /// from, told or by hearsay) keeps `keep_permille` of a thousand of its confidence. What another independent origin also
    /// gives keeps half as much loss. Returns how many sources lost confidence. The trust is not touched here (`adjust`).
    pub fn discredit(&mut self, listener: PersonId, teller: PersonId, keep_permille: u16, _now: GameTime) -> u32 {
        let keep = u32::from(keep_permille.min(1000));
        if keep >= 1000 {
            return 0;
        }
        let Some(memories) = self.memories.get(listener.index()) else { return 0 };
        let mut hits: Vec<(usize, usize, u32)> = Vec::new();
        for (i, m) in memories.iter().enumerate() {
            for (j, b) in m.sources.iter().enumerate() {
                let on_word = (b.teller == Some(teller) || b.via == Some(teller)) && matches!(b.evidence, Evidence::Told | Evidence::Hearsay);
                // One finding costs a source once, however often it is reported (observer, source, outcome).
                if !on_word || b.discredited {
                    continue;
                }
                let independent = m.sources.iter().enumerate().any(|(k, o)| {
                    k != j
                        && o.teller != Some(teller)
                        && o.via != Some(teller)
                        && Facet::ALL.into_iter().any(|r| role_is_stated(&b.held.claim, r) && o.origins.adds_independent(&b.origins, r))
                });
                hits.push((i, j, if independent { 1000 - (1000 - keep) / 2 } else { keep }));
            }
        }
        let mut changed = 0;
        let memories = &mut self.memories[listener.index()];
        for (i, j, keep) in hits {
            let source = &mut memories[i].sources[j];
            let was = source.held.confidence;
            source.discredited = true;
            source.set_confidence(Unit((u32::from(was.0) * keep / 1000) as u16));
            source.recompute_confidence();
            changed += u32::from(source.held.confidence != was);
        }
        if changed > 0 {
            self.refresh(listener);
        }
        changed
    }

    /// A telling by a reader of a line that was said: the belief is `h` as it was read (its
    /// confidence, evidence, teller, via and hops), stored at `now`. The teller need not hold
    /// the claim and need not be one of the town's folk: the teller's memory is never read. It
    /// goes through the same clash, corroboration and found-out path as a telling by a resident
    /// (`take_in`). A `Held` without a teller is taken as told by the listener.
    pub fn hear_held(&mut self, listener: PersonId, mut h: Held, now: GameTime) -> Heard {
        let teller = h.teller.unwrap_or(listener);
        h.acquired = now;
        let claim = h.claim.clone();
        self.take_in(teller, listener, &claim, now, None, None, Origins::one(Origin::Asserted(teller)), h)
    }

    /// Step 2 of the chain: who noticed a deed, which of them gained a belief and what each
    /// took in. An onlooker within their reach sees the deed whole; one at the edge, who
    /// notices only by chance, takes in a blurred claim.
    pub fn witness_held(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime) -> Witnessed {
        self.witness_inner(deed, onlookers, dark, seed, now, None)
    }

    /// Record one identified occurrence, with a separate root per witness.
    pub fn witness_account_held(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime, account: AccountId) -> Witnessed {
        self.witness_inner(deed, onlookers, dark, seed, now, Some(account))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::claim::build::{deed, feels};
    use crate::Draw;
    use golden::check;
    use kernel::{draw_below, stream, Hash64, PlaceId};
    use world::{Deed, Feeling, Pos, Who, Stuff};

    fn p(n: u32) -> PersonId {
        PersonId(n)
    }
    fn pick(seed: u64, a: u64, b: u64, n: u32) -> u32 {
        draw_below(seed, stream::TALK, a, b, 0x4845_4C44, n)
    }
    fn random_claim(seed: u64, call: u32, day: u32) -> Claim {
        let s = |slot: u64, n: u32| pick(seed, 1000 + u64::from(call), slot, n);
        let actor = s(1, 6);
        let victim = (actor + 1 + s(2, 5)) % 6;
        let place = PlaceId(1 + s(3, 4));
        let (a, v) = (p(actor), Who::Person(p(victim)));
        match s(4, 4) {
            0 => deed("Attack", a, v, Stuff::None, place, day),
            1 => deed("Steal", a, v, Stuff::Coins(1 + s(5, 20) as u16), place, day),
            2 => deed("Insult", a, v, Stuff::None, place, day),
            _ => feels(a, Feeling::from_code(s(5, 4) as u8), p(victim)),
        }
    }

    /// The account's absorb over 120 calls, and what each holder knows of the account: the
    /// golden `golden/know-held-absorb.txt`, written from the frame's forms before claims.
    #[test]
    fn absorb_account_held_is_the_golden_of_the_frame_forms() {
        let mut lines = Vec::new();
        for seed in 1..=3u64 {
            let mut m = Minds::new(6);
            for n in 0..120u32 {
                let f = random_claim(seed, n, n / 6);
                let who = p(pick(seed, 7000 + u64::from(n), 1, 6));
                let account = AccountId(pick(seed, 7000 + u64::from(n), 2, 4));
                let origin = SourceId(pick(seed, 7000 + u64::from(n), 3, 5));
                let bel = Held { claim: f.clone(), confidence: Unit::from_percent(50 + pick(seed, 7000 + u64::from(n), 4, 40) as u8), evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: GameTime(u64::from(n)), worn: 0 };
                let got = m.absorb_account_held(who, bel, account, origin);
                let mut line = format!("A {seed} {n} {got:?} hash {:016x}", m.hash());
                for w in 0..6 {
                    line += &format!(" {:?}/{}", m.account_of_claim(p(w), &f), m.has_seen_claim(p(w), &f));
                }
                lines.push(line);
            }
        }
        check("know-held-absorb", &lines.join("\n"));
    }

    /// The lowering, muffling and wearing of one claim, and what the holders know of it: the
    /// golden `golden/know-held-lower.txt`.
    #[test]
    fn claim_twins_are_the_golden_of_the_frame_forms() {
        let mut m = Minds::new(6);
        m.set_kinds(&[0, 1, 0, 1, 2, 2]);
        let mut lines = Vec::new();
        for n in 0..90u32 {
            let f = random_claim(2, n, n / 5);
            let who = p(pick(2, 8000 + u64::from(n), 1, 6));
            let bel = Held { claim: f.clone(), confidence: Unit::from_percent(80), evidence: if n % 3 == 0 { Evidence::Witnessed } else { Evidence::Told }, teller: None, via: None, hops: 0, acquired: GameTime(u64::from(n)), worn: 0 };
            m.learn_held(who, bel);
            let d = Draw { seed: u64::from(n), who, salt: u64::from(n / 3) };
            for steps in 0..4 {
                lines.push(format!("B {n} lower {steps} {}", m.lower_claim(&f, steps, d, n / 5).spell_view()));
            }
            let mut line = format!(
                "B {n} muffled {} worn {}",
                m.muffled_claim(&f, n % 4, (n % 9) as u8, d, n / 5).spell_view(),
                m.worn_in_telling_claim(&f, (n % 10) as u8, d, n / 5).spell_view()
            );
            for w in 0..6 {
                line += &format!(" {:?}/{}/{}", m.account_of_claim(p(w), &f), m.has_seen_claim(p(w), &f), m.concerns_claim(p(w), &f));
            }
            lines.push(line);
        }
        check("know-held-lower", &lines.join("\n"));
    }

    #[test]
    fn held_keeps_its_claim_and_its_history() {
        let f = deed("Attack", p(1), Who::Person(p(2)), Stuff::None, PlaceId(1), 3);
        let h = Held { claim: f.clone(), confidence: Unit::from_percent(70), evidence: Evidence::Witnessed, teller: Some(p(3)), via: None, hops: 2, acquired: GameTime(4 * GameTime::DAY), worn: 1 };
        assert_eq!(h.clone(), h);
        assert_eq!(h.claim, f);
        assert_eq!((h.teller, h.hops, h.worn), (Some(p(3)), 2, 1));
        assert_eq!(Held::own(f.clone(), Evidence::Witnessed, Unit::from_percent(70), GameTime(4 * GameTime::DAY)).claim, f);
    }

    /// The witnessing, the learning and the telling over 900 calls, with the holders' beliefs
    /// after each: the golden `golden/know-held-calls.txt`.
    #[test]
    fn twins_are_the_golden_of_the_frame_functions() {
        let mut lines = Vec::new();
        for seed in 1..=3u64 {
            let mut m = Minds::new(6);
            for day in 0..30u32 {
                let now = GameTime(u64::from(day) * GameTime::DAY);
                for call in 0..10u32 {
                    let n = day * 10 + call;
                    let f = random_claim(seed, n, day);
                    let (x, y) = (p(pick(seed, 5000 + u64::from(n), 1, 6)), p(pick(seed, 5000 + u64::from(n), 2, 6)));
                    let outcome = match call % 5 {
                        0 | 1 => {
                            let d = Deed::new(f.message().clone(), Pos::new(0, 0));
                            let ons: Vec<Onlooker> = (0..6).filter(|i| p(*i) != x).map(|i| Onlooker { who: p(i), steps: i * 2, senses: 5, busy: i == 3 }).collect();
                            format!("{:?}", m.witness_held(&d, &ons, call % 2 == 0, seed, now))
                        }
                        2 => {
                            let bel = Held { claim: f.clone(), confidence: Unit::from_percent(80), evidence: Evidence::Told, teller: Some(y), via: None, hops: 1, acquired: now, worn: 0 };
                            format!("{:?} {:?}", m.learn_held(x, bel.clone()), m.absorb_held(y, bel))
                        }
                        _ => {
                            if x != y {
                                let held = m.held_of(x).first().map(|h| h.claim.clone()).unwrap_or_else(|| f.clone());
                                format!("{:?}", m.tell_held(x, y, &held, now))
                            } else {
                                String::from("-")
                            }
                        }
                    };
                    let mut holds = Hash64::new();
                    let mut all = Hash64::new();
                    for w in 0..6 {
                        holds.bytes(format!("{:?}", m.held(p(w), &f).cloned()).as_bytes());
                        all.bytes(format!("{:?}", m.held_of(p(w)).iter().collect::<Vec<_>>()).as_bytes());
                    }
                    lines.push(format!("C {seed} {n} {outcome} hash {:016x} holds {:016x} all {:016x}", m.hash(), holds.finish(), all.finish()));
                }
            }
        }
        check("know-held-calls", &lines.join("\n"));
    }
}
