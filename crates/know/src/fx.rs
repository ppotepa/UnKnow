//! A bridge for tests: the frame-shaped calls of the store before step 4L1b, written over the
//! store's own `Held` functions. Production code never uses it (it is compiled for tests only,
//! or with the `fx` feature a dependant asks for in its dev-dependencies); it goes with the
//! frame at 4L1h, and a test that still needs it builds its meanings with MCL builders then.
use crate::claim::Claim;
use crate::{Draw, Heard, Held, Learnt, Minds, Onlooker, Told, Witnessed};
use kernel::{AccountId, GameTime, PersonId, SourceId, Unit};
use world::{Deed, Evidence, Frame};

/// What `Held` was before the claim replaced the frame in it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Belief {
    pub claim: Frame,
    pub confidence: Unit,
    pub evidence: Evidence,
    pub teller: Option<PersonId>,
    pub via: Option<PersonId>,
    pub hops: u8,
    pub acquired: GameTime,
    pub worn: u8,
}

impl From<&Held> for Belief {
    fn from(h: &Held) -> Belief {
        Belief { claim: *h.claim.view(), confidence: h.confidence, evidence: h.evidence, teller: h.teller, via: h.via, hops: h.hops, acquired: h.acquired, worn: h.worn }
    }
}

impl From<&Belief> for Held {
    fn from(b: &Belief) -> Held {
        Held { claim: Claim::from_frame(&b.claim), confidence: b.confidence, evidence: b.evidence, teller: b.teller, via: b.via, hops: b.hops, acquired: b.acquired, worn: b.worn }
    }
}

impl From<Belief> for Held {
    fn from(b: Belief) -> Held {
        Held::from(&b)
    }
}

impl From<Held> for Belief {
    fn from(h: Held) -> Belief {
        Belief::from(&h)
    }
}

/// The frame-shaped calls.
pub trait FrameForms {
    fn beliefs(&self, who: PersonId) -> Vec<Belief>;
    fn holds(&self, who: PersonId, f: &Frame) -> Option<Belief>;
    fn holds_account(&self, who: PersonId, f: &Frame, account: AccountId) -> Option<Belief>;
    fn learn(&mut self, who: PersonId, b: Belief) -> Learnt;
    fn absorb(&mut self, who: PersonId, b: Belief) -> Learnt;
    fn absorb_account(&mut self, who: PersonId, b: Belief, account: AccountId, origin: SourceId) -> Learnt;
    fn witness(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime) -> Vec<PersonId>;
    fn witness_reported(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime) -> Witnessed;
    fn witness_account_reported(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime, account: AccountId) -> Witnessed;
    fn tell(&mut self, teller: PersonId, listener: PersonId, claim: Frame, now: GameTime) -> Heard;
    fn tell_reported(&mut self, teller: PersonId, listener: PersonId, claim: Frame, now: GameTime) -> Told;
    fn retell_reported(&mut self, teller: PersonId, listener: PersonId, intact: Frame, spoken: Frame, now: GameTime) -> Told;
    fn tell_account_reported(&mut self, teller: PersonId, listener: PersonId, claim: Frame, now: GameTime, account: AccountId) -> Told;
    fn concerns(&self, who: PersonId, f: &Frame) -> bool;
    fn account_of(&self, who: PersonId, f: &Frame) -> Option<AccountId>;
    fn has_seen(&self, who: PersonId, f: &Frame) -> bool;
    fn lower(&self, f: &Frame, steps: u32, d: Draw, today: u32) -> Frame;
    fn muffled(&self, f: &Frame, over: u32, senses: u8, d: Draw, today: u32) -> Frame;
    fn worn_in_telling(&self, f: &Frame, wits: u8, d: Draw, today: u32) -> Frame;
}

fn c(f: &Frame) -> Claim {
    Claim::from_frame(f)
}

impl FrameForms for Minds {
    fn beliefs(&self, who: PersonId) -> Vec<Belief> {
        self.held_of(who).iter().map(Belief::from).collect()
    }
    fn holds(&self, who: PersonId, f: &Frame) -> Option<Belief> {
        self.held(who, &c(f)).map(Belief::from)
    }
    fn holds_account(&self, who: PersonId, f: &Frame, account: AccountId) -> Option<Belief> {
        self.held_account(who, &c(f), account).map(Belief::from)
    }
    fn learn(&mut self, who: PersonId, b: Belief) -> Learnt {
        self.learn_held(who, b.into())
    }
    fn absorb(&mut self, who: PersonId, b: Belief) -> Learnt {
        self.absorb_held(who, b.into())
    }
    fn absorb_account(&mut self, who: PersonId, b: Belief, account: AccountId, origin: SourceId) -> Learnt {
        self.absorb_account_held(who, b.into(), account, origin)
    }
    fn witness(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime) -> Vec<PersonId> {
        self.witness_held(deed, onlookers, dark, seed, now).seen
    }
    fn witness_reported(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime) -> Witnessed {
        self.witness_held(deed, onlookers, dark, seed, now)
    }
    fn witness_account_reported(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime, account: AccountId) -> Witnessed {
        self.witness_account_held(deed, onlookers, dark, seed, now, account)
    }
    fn tell(&mut self, teller: PersonId, listener: PersonId, claim: Frame, now: GameTime) -> Heard {
        self.tell_held(teller, listener, &c(&claim), now).heard
    }
    fn tell_reported(&mut self, teller: PersonId, listener: PersonId, claim: Frame, now: GameTime) -> Told {
        self.tell_held(teller, listener, &c(&claim), now)
    }
    fn retell_reported(&mut self, teller: PersonId, listener: PersonId, intact: Frame, spoken: Frame, now: GameTime) -> Told {
        self.retell_held(teller, listener, &c(&intact), &c(&spoken), now)
    }
    fn tell_account_reported(&mut self, teller: PersonId, listener: PersonId, claim: Frame, now: GameTime, account: AccountId) -> Told {
        self.tell_account_held(teller, listener, &c(&claim), now, account)
    }
    fn concerns(&self, who: PersonId, f: &Frame) -> bool {
        self.concerns_claim(who, &c(f))
    }
    fn account_of(&self, who: PersonId, f: &Frame) -> Option<AccountId> {
        self.account_of_claim(who, &c(f))
    }
    fn has_seen(&self, who: PersonId, f: &Frame) -> bool {
        self.has_seen_claim(who, &c(f))
    }
    fn lower(&self, f: &Frame, steps: u32, d: Draw, today: u32) -> Frame {
        *self.lower_claim(&c(f), steps, d, today).view()
    }
    fn muffled(&self, f: &Frame, over: u32, senses: u8, d: Draw, today: u32) -> Frame {
        *self.muffled_claim(&c(f), over, senses, d, today).view()
    }
    fn worn_in_telling(&self, f: &Frame, wits: u8, d: Draw, today: u32) -> Frame {
        *self.worn_in_telling_claim(&c(f), wits, d, today).view()
    }
}

impl PartialEq<Held> for Belief {
    fn eq(&self, h: &Held) -> bool {
        *self == Belief::from(h)
    }
}

impl PartialEq<Belief> for Held {
    fn eq(&self, b: &Belief) -> bool {
        *b == Belief::from(self)
    }
}

impl Minds {
    /// A belief as the holder's own.
    pub fn own(claim: Frame, evidence: Evidence, confidence: Unit, now: GameTime) -> Belief {
        Belief { claim, confidence, evidence, teller: None, via: None, hops: 0, acquired: now, worn: 0 }
    }
}
