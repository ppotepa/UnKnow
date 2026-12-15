//! A belief that holds a claim, and the twins of the frame functions that take and give it
//! (docs/lingua.md 13.1 section 2, step 3S1m). Each twin is its frame function with the
//! conversion removed; `tests` below prove them equal over a scripted run.
use crate::claim::Claim;
use crate::{Heard, Minds, Onlooker, Origin, Origins, Told, Witnessed, Learnt};
use kernel::{AccountId, GameTime, PersonId, SourceId, Unit};
use world::{Belief, Deed, Evidence};

/// What `Belief` is, with the claim in place of the frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub claim: Claim,
    pub confidence: Unit,
    pub evidence: Evidence,
    pub teller: Option<PersonId>,
    pub via: Option<PersonId>,
    pub hops: u8,
    pub acquired: GameTime,
    pub worn: u8,
}

impl From<&Belief> for Held {
    fn from(b: &Belief) -> Held {
        Held {
            claim: Claim::from_frame(&b.claim),
            confidence: b.confidence,
            evidence: b.evidence,
            teller: b.teller,
            via: b.via,
            hops: b.hops,
            acquired: b.acquired,
            worn: b.worn,
        }
    }
}

impl Held {
    /// The belief with the frame the claim came from.
    pub fn belief(&self) -> Belief {
        Belief {
            claim: *self.claim.view(),
            confidence: self.confidence,
            evidence: self.evidence,
            teller: self.teller,
            via: self.via,
            hops: self.hops,
            acquired: self.acquired,
            worn: self.worn,
        }
    }
}

impl Minds {
    /// Like `holds`.
    pub fn held(&self, who: PersonId, c: &Claim) -> Option<Held> {
        let i = self.held_index(who, c)?;
        Some(Held::from(self.held_view(who, i, c)))
    }

    /// Like `held` for one occurrence alone (`holds_account`).
    pub fn held_account(&self, who: PersonId, c: &Claim, account: AccountId) -> Option<Held> {
        let i = self.held_in(who, c, |m| m.account == Some(account))?;
        Some(Held::from(self.held_view(who, i, c)))
    }

    /// Like `beliefs`: the same order.
    pub fn all_held(&self, who: PersonId) -> Vec<Held> {
        self.beliefs(who).iter().map(Held::from).collect()
    }

    /// Like `learn`.
    pub fn learn_held(&mut self, who: PersonId, h: Held) -> Learnt {
        self.store(who, h.belief(), false, None, None)
    }

    /// Like `absorb`.
    pub fn absorb_held(&mut self, who: PersonId, h: Held) -> Learnt {
        self.store(who, h.belief(), true, None, None)
    }

    /// Like `absorb_account`.
    pub fn absorb_account_held(&mut self, who: PersonId, h: Held, account: AccountId, origin: SourceId) -> Learnt {
        self.store(who, h.belief(), true, Some(account), Some(Origins::one(Origin::External(origin))))
    }

    /// Like `tell_reported`.
    pub fn tell_held(&mut self, teller: PersonId, listener: PersonId, c: &Claim, now: GameTime) -> Told {
        let source = self.held_index(teller, c).filter(|_| self.fits_claims(c, c));
        let account = source.and_then(|i| self.memories[teller.index()][i].account);
        self.tell_reported_inner(teller, listener, c, now, account, source.map(|i| (i, c.clone())))
    }

    /// Like `tell_held`, for a telling the reader made of a line that was said: the belief is
    /// `h` as it was read (its confidence, evidence, teller, via and hops), stored at `now`.
    /// The teller need not hold the claim and need not be one of the town's folk: the teller's
    /// memory is never read. It goes through the same clash, corroboration and found-out path
    /// as a telling by a resident (`take_in`). A `Held` without a teller is taken as told by
    /// the listener. Nothing calls this yet (lingua.md 13.7, step 3S8a).
    pub fn hear_held(&mut self, listener: PersonId, h: Held, now: GameTime) -> Heard {
        let teller = h.teller.unwrap_or(listener);
        let mut nb = h.belief();
        nb.acquired = now;
        self.take_in(teller, listener, &h.claim, now, None, None, Origins::one(Origin::Asserted(teller)), nb)
    }

    /// Like `tell_account_reported`.
    pub fn tell_account_held(&mut self, teller: PersonId, listener: PersonId, c: &Claim, now: GameTime, account: AccountId) -> Told {
        let source = self.held_in(teller, c, |m| m.account == Some(account)).map(|i| (i, c.clone()));
        self.tell_reported_inner(teller, listener, c, now, Some(account), source)
    }

    /// Like `witness_reported`.
    pub fn witness_held(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime) -> Witnessed {
        self.witness_inner(deed, onlookers, dark, seed, now, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::{draw_below, stream, PlaceId};
    use world::social::{deed, feels, Feeling};
    use world::{Frame, Pos, Ref, Thing, Verb};

    fn p(n: u32) -> PersonId {
        PersonId(n)
    }
    fn pick(seed: u64, a: u64, b: u64, n: u32) -> u32 {
        draw_below(seed, stream::TALK, a, b, 0x4845_4C44, n)
    }
    fn random_frame(seed: u64, call: u32, day: u32) -> Frame {
        let s = |slot: u64, n: u32| pick(seed, 1000 + u64::from(call), slot, n);
        let actor = s(1, 6);
        let victim = (actor + 1 + s(2, 5)) % 6;
        let place = PlaceId(1 + s(3, 4));
        let (a, v) = (p(actor), Ref::Person(p(victim)));
        match s(4, 4) {
            0 => deed(Verb::Attack, a, v, Thing::None, place, day),
            1 => deed(Verb::Steal, a, v, Thing::Coins(1 + s(5, 20) as u16), place, day),
            2 => deed(Verb::Insult, a, v, Thing::None, place, day),
            _ => feels(a, Feeling::from_code(s(5, 4) as u8), p(victim)),
        }
    }

    #[test]
    fn absorb_account_held_equals_absorb_account() {
        for seed in 1..=3u64 {
            let (mut a, mut b) = (Minds::new(6), Minds::new(6));
            for n in 0..120u32 {
                let f = random_frame(seed, n, n / 6);
                let who = p(pick(seed, 7000 + u64::from(n), 1, 6));
                let account = AccountId(pick(seed, 7000 + u64::from(n), 2, 4));
                let origin = SourceId(pick(seed, 7000 + u64::from(n), 3, 5));
                let bel = Belief { claim: f, confidence: Unit::from_percent(50 + pick(seed, 7000 + u64::from(n), 4, 40) as u8), evidence: Evidence::Told, teller: None, via: None, hops: 1, acquired: GameTime(u64::from(n)), worn: 0 };
                assert_eq!(a.absorb_account(who, bel, account, origin), b.absorb_account_held(who, Held::from(&bel), account, origin));
                assert_eq!(a.hash(), b.hash());
                for w in 0..6 {
                    assert_eq!(a.account_of(p(w), &f), b.account_of_claim(p(w), &Claim::from_frame(&f)));
                    assert_eq!(a.has_seen(p(w), &f), b.has_seen_claim(p(w), &Claim::from_frame(&f)));
                }
            }
        }
    }

    #[test]
    fn claim_twins_equal_the_frame_forms_over_the_set() {
        use crate::Draw;
        let mut m = Minds::new(6);
        m.set_kinds(&[0, 1, 0, 1, 2, 2]);
        for n in 0..90u32 {
            let f = random_frame(2, n, n / 5);
            let c = Claim::from_frame(&f);
            let who = p(pick(2, 8000 + u64::from(n), 1, 6));
            let bel = Belief { claim: f, confidence: Unit::from_percent(80), evidence: if n % 3 == 0 { Evidence::Witnessed } else { Evidence::Told }, teller: None, via: None, hops: 0, acquired: GameTime(u64::from(n)), worn: 0 };
            m.learn(who, bel);
            let d = Draw { seed: u64::from(n), who, salt: u64::from(n / 3) };
            for steps in 0..4 {
                assert_eq!(*m.lower_claim(&c, steps, d, n / 5).view(), m.lower(&f, steps, d, n / 5));
            }
            assert_eq!(*m.muffled_claim(&c, n % 4, (n % 9) as u8, d, n / 5).view(), m.muffled(&f, n % 4, (n % 9) as u8, d, n / 5));
            assert_eq!(*m.worn_in_telling_claim(&c, (n % 10) as u8, d, n / 5).view(), m.worn_in_telling(&f, (n % 10) as u8, d, n / 5));
            for w in 0..6 {
                assert_eq!(m.account_of_claim(p(w), &c), m.account_of(p(w), &f));
                assert_eq!(m.has_seen_claim(p(w), &c), m.has_seen(p(w), &f));
                assert_eq!(m.concerns_claim(p(w), &c), m.concerns(p(w), &f));
            }
        }
    }

    #[test]
    fn belief_round_trips() {
        let f = deed(Verb::Attack, p(1), Ref::Person(p(2)), Thing::None, PlaceId(1), 3);
        let b = Belief { claim: f, confidence: Unit::from_percent(70), evidence: Evidence::Witnessed, teller: Some(p(3)), via: None, hops: 2, acquired: GameTime(4 * GameTime::DAY), worn: 1 };
        assert_eq!(Held::from(&b).belief(), b);
    }

    #[test]
    fn twins_equal_the_frame_functions() {
        for seed in 1..=3u64 {
            let (mut a, mut b) = (Minds::new(6), Minds::new(6));
            for day in 0..30u32 {
                let now = GameTime(u64::from(day) * GameTime::DAY);
                for call in 0..10u32 {
                    let n = day * 10 + call;
                    let f = random_frame(seed, n, day);
                    let (x, y) = (p(pick(seed, 5000 + u64::from(n), 1, 6)), p(pick(seed, 5000 + u64::from(n), 2, 6)));
                    let c = Claim::from_frame(&f);
                    match call % 5 {
                        0 | 1 => {
                            let d = Deed { frame: f, at: Pos::new(0, 0) };
                            let ons: Vec<Onlooker> = (0..6).filter(|i| p(*i) != x).map(|i| Onlooker { who: p(i), steps: i * 2, senses: 5, busy: i == 3 }).collect();
                            let r1 = a.witness_reported(&d, &ons, call % 2 == 0, seed, now);
                            let r2 = b.witness_held(&d, &ons, call % 2 == 0, seed, now);
                            assert_eq!(r1, r2);
                        }
                        2 => {
                            let bel = Belief { claim: f, confidence: Unit::from_percent(80), evidence: Evidence::Told, teller: Some(y), via: None, hops: 1, acquired: now, worn: 0 };
                            assert_eq!(a.learn(x, bel), b.learn_held(x, Held::from(&bel)));
                            assert_eq!(a.absorb(y, bel), b.absorb_held(y, Held::from(&bel)));
                        }
                        _ => {
                            if x != y {
                                let held = a.beliefs(x).first().map(|b| b.claim).unwrap_or(f);
                                let hc = Claim::from_frame(&held);
                                assert_eq!(a.tell_reported(x, y, held, now), b.tell_held(x, y, &hc, now));
                            }
                        }
                    }
                    for w in 0..6 {
                        let w = p(w);
                        assert_eq!(a.holds(w, &f).map(Held::from), b.held(w, &c));
                        let all: Vec<Held> = a.beliefs(w).iter().map(Held::from).collect();
                        assert_eq!(all, b.all_held(w));
                    }
                    assert_eq!(a.hash(), b.hash());
                }
            }
        }
    }
}
