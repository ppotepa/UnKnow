//! Who knows what: the belief store, witnessing a deed, telling, finding a
//! lie out, and knowing less (FOUNDATION 7.1, 7.4; decision 35).
//!
//! What is believed is a `Frame`. A person who holds an exact frame also holds
//! every blurring of it. Two compatible fragments merge into one fuller
//! belief. Knowing less is the frame with less exact roles: a bystander at the
//! edge of hearing, news worn down in the telling and a memory fading with age
//! all lower roles one step at a time.
#![forbid(unsafe_code)]

use kernel::{chance, draw_below, stream, GameTime, Hash64, PersonId, Unit};
use std::collections::BTreeMap;
use world::{About, Belief, Deed, Evidence, Frame, Mode, Ref, Relation, Role, Verb, When, Where};

/// Separates the draws of knowing less from every other use of the talk stream.
const BLUR: u64 = 0x424C_5552;
/// A memory starts to blur after this many days, and loses one step every `FADE_EVERY` days.
const FADE_FROM: u64 = 4;
const FADE_EVERY: u64 = 2;
/// Heard news is dropped after this many days, or after `WEAK_DAYS` when held weakly.
const DROP_AFTER: u64 = 12;
const WEAK_DAYS: u64 = 3;
/// What concerns oneself or one's kin wears far more slowly: it starts to blur
/// after this many days, loses a step every `NEAR_EVERY` days, and is dropped
/// after `NEAR_DROP` days, never for being held weakly.
const NEAR_FROM: u64 = 12;
const NEAR_EVERY: u64 = 6;
const NEAR_DROP: u64 = 40;

/// Two frames that cannot both be so: what `Frame::contradicts` finds, and the
/// game's own rules beside it. Of one exact victim on one day, two exact doers
/// or two exact places of the same deed; two different feelings of one person
/// toward another; two different incidents at one place on one day.
pub fn contradicts(a: &Frame, b: &Frame) -> bool {
    if a.contradicts(b) {
        return true;
    }
    if a.mode != Mode::Fact || b.mode != Mode::Fact {
        return false;
    }
    rival_deeds(a, b) || rival_feelings(a, b) || rival_incidents(a, b)
}

fn rival_deeds(a: &Frame, b: &Frame) -> bool {
    let victim = a.patient.is_exact() || a.patient == Ref::Town;
    let same = a.verb == b.verb && a.is_deed() && b.is_deed() && a.patient == b.patient && victim;
    let day = a.day().is_some() && a.day() == b.day();
    let doers = matches!((a.agent, b.agent), (Ref::Person(x), Ref::Person(y)) if x != y);
    let places = matches!((a.place, b.place), (Where::At(x), Where::At(y)) if x != y);
    same && day && (doers || places)
}

fn rival_feelings(a: &Frame, b: &Frame) -> bool {
    a.is_feeling() && b.is_feeling() && a.agent == b.agent && a.patient == b.patient && a.agent.is_exact() && a.patient.is_exact() && a.thing != b.thing
}

/// An incident names no person: a fright, a quarrel, a theft or a ruin by a beast.
fn incident_like(f: &Frame) -> bool {
    matches!(f.verb, Verb::Fright | Verb::Quarrel | Verb::Steal | Verb::Ruin) && f.doer().is_none() && f.done_to().is_none()
}

fn rival_incidents(a: &Frame, b: &Frame) -> bool {
    let here = matches!(a.place, Where::At(_)) && a.place == b.place && a.day().is_some() && a.day() == b.day();
    incident_like(a) && incident_like(b) && here && (a.verb != b.verb || a.agent != b.agent)
}

/// How many steps away a person with these Senses sees all of a deed: half
/// as far in the dark, and half again when busy.
pub fn reach(senses: u8, dark: bool, busy: bool) -> u32 {
    let mut r = 2 + senses as u32;
    if dark {
        r /= 2;
    }
    if busy {
        r /= 2;
    }
    r
}

/// Whose draw it is: the world's seed, the person, and a salt that tells
/// this occasion from others.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Draw {
    pub seed: u64,
    pub who: PersonId,
    pub salt: u64,
}

/// Someone near a deed, with how far away and how alert.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Onlooker {
    pub who: PersonId,
    pub steps: u32,
    pub senses: u8,
    pub busy: bool,
}

/// How a listener took a telling.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Heard {
    New,
    Known,
    Doubted,
    Refuted { liar: PersonId },
}

/// What a telling changed, for the game's record.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Told {
    /// How the listener took it.
    pub heard: Heard,
    /// True when the listener did not hold the frame before and holds it now.
    pub new_belief: bool,
    /// For `Doubted` and `Refuted`: the belief the listener already held that contradicts the frame.
    pub contradicted: Option<Belief>,
}

/// Who saw a deed, and which of them gained a belief by it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Witnessed {
    /// Everyone who noticed, in ascending id order.
    pub seen: Vec<PersonId>,
    /// Those of them who did not hold the frame before.
    pub newly: Vec<PersonId>,
    /// What each of them took in, in the order of `seen`: the whole deed, or
    /// less of it from the edge of sight.
    pub took: Vec<Frame>,
}

/// What `learn` or `absorb` did to the listener's store.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Learnt {
    /// A belief in a frame not held before.
    New,
    /// A belief replaced one with the same frame; this was the old one.
    Replaced { old: Belief },
    /// The frame merged with a fragment held before into one fuller belief;
    /// this was the fragment.
    Merged { old: Belief },
}

/// A memory that faded: the frame it was, and what is left (none when forgotten).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Faded {
    pub who: PersonId,
    pub was: Frame,
    pub now: Option<Frame>,
}

/// Confidence in percent as raw `Unit` points.
fn pct(p: i32) -> i32 {
    Unit::from_percent(p as u8).0 as i32
}

fn unit(v: i32) -> Unit {
    Unit(v.clamp(0, 65535) as u16)
}

/// What everybody believes, and how everybody stands toward everybody.
#[derive(Clone, Debug)]
pub struct Minds {
    beliefs: Vec<Vec<Belief>>,
    relations: BTreeMap<(PersonId, PersonId), Relation>,
    /// The kind code of each person, for blurring a person to their kind.
    kinds: Vec<u8>,
    /// Each person's own people (household and closest friends), whose
    /// affairs a person remembers as long as their own.
    kin: Vec<Vec<PersonId>>,
}

impl Minds {
    /// One mind for each id from 0 to `people - 1`. The player is a person like any other.
    pub fn new(people: usize) -> Minds {
        Minds { beliefs: vec![Vec::new(); people], relations: BTreeMap::new(), kinds: vec![0; people], kin: vec![Vec::new(); people] }
    }

    /// Sets a person's own people: those whose affairs they remember as their own.
    pub fn set_kin(&mut self, who: PersonId, kin: Vec<PersonId>) {
        if let Some(slot) = self.kin.get_mut(who.index()) {
            *slot = kin;
        }
    }

    /// A person's own people, as set by `set_kin`.
    pub fn kin_of(&self, who: PersonId) -> &[PersonId] {
        self.kin.get(who.index()).map_or(&[], |v| v.as_slice())
    }

    /// True when a frame names the person or one of their own as doer or done to.
    pub fn concerns(&self, who: PersonId, f: &Frame) -> bool {
        f.involves(who) || self.kin_of(who).iter().any(|&k| f.involves(k))
    }

    /// Sets the kind of each person, indexed by id.
    pub fn set_kinds(&mut self, kinds: &[u8]) {
        for (slot, k) in self.kinds.iter_mut().zip(kinds) {
            *slot = *k;
        }
    }

    /// The kind code of a person; 0 when not known.
    pub fn kind_of(&self, p: PersonId) -> u8 {
        self.kinds.get(p.index()).copied().unwrap_or(0)
    }

    /// In a fixed order: sorted by frame.
    pub fn beliefs(&self, who: PersonId) -> &[Belief] {
        self.beliefs.get(who.index()).map_or(&[], |v| v.as_slice())
    }

    /// True when `held` says what `f` says with equal or more detail, and every
    /// kind `f` names is the kind of the person `held` names there.
    pub fn fits(&self, held: &Frame, f: &Frame) -> bool {
        held.covers(f) && self.kinds_agree(held, f)
    }

    fn kinds_agree(&self, a: &Frame, b: &Frame) -> bool {
        let agree = |x: Ref, y: Ref| match (x, y) {
            (Ref::Person(p), Ref::Kind(k)) | (Ref::Kind(k), Ref::Person(p)) => self.kind_of(p) == k,
            _ => true,
        };
        agree(a.agent, b.agent) && agree(a.patient, b.patient)
    }

    /// The belief by which `who` holds `f`: the very frame, or failing that a
    /// more exact one that covers it.
    pub fn holds(&self, who: PersonId, f: &Frame) -> Option<&Belief> {
        let list = self.beliefs(who);
        match list.binary_search_by(|b| b.claim.cmp(f)) {
            Ok(i) => Some(&list[i]),
            Err(_) => list.iter().find(|b| self.fits(&b.claim, f)),
        }
    }

    /// Stores a belief as it is, replacing one with the same frame. For genesis and tests.
    pub fn learn(&mut self, who: PersonId, belief: Belief) -> Learnt {
        let list = &mut self.beliefs[who.index()];
        match list.binary_search_by(|b| b.claim.cmp(&belief.claim)) {
            Ok(i) => {
                let old = list[i];
                list[i] = belief;
                Learnt::Replaced { old }
            }
            Err(i) => {
                list.insert(i, belief);
                Learnt::New
            }
        }
    }

    /// Stores a new belief, merging it with a compatible fragment already held:
    /// the two become one fuller frame, which keeps the stronger evidence and
    /// the higher confidence of the two.
    pub fn absorb(&mut self, who: PersonId, belief: Belief) -> Learnt {
        let f = belief.claim;
        let part = self.beliefs(who).iter().find(|b| b.claim != f && self.kinds_agree(&b.claim, &f) && b.claim.merge(&f).is_some()).copied();
        let Some(old) = part else { return self.learn(who, belief) };
        let mut whole = if old.evidence > belief.evidence { old } else { belief };
        whole.claim = old.claim.merge(&f).unwrap_or(f);
        whole.confidence = old.confidence.max(belief.confidence);
        whole.worn = 0;
        self.forget(who, &old.claim);
        if self.holds(who, &whole.claim).is_none() {
            self.learn(who, whole);
        }
        Learnt::Merged { old }
    }

    fn forget(&mut self, who: PersonId, f: &Frame) {
        self.beliefs[who.index()].retain(|b| b.claim != *f);
    }

    /// How `from` stands toward `to`. `Relation::STRANGER` until something changes it.
    pub fn relation(&self, from: PersonId, to: PersonId) -> Relation {
        self.relations.get(&(from, to)).copied().unwrap_or(Relation::STRANGER)
    }

    /// Adds to the three parts and clamps them to their ranges.
    pub fn adjust(&mut self, from: PersonId, to: PersonId, familiarity: i16, liking: i16, trust: i16) {
        let r = self.relation(from, to);
        let new = Relation {
            familiarity: (r.familiarity as i16 + familiarity).clamp(0, 100) as u8,
            liking: (r.liking as i16 + liking).clamp(-100, 100) as i8,
            trust: (r.trust as i16 + trust).clamp(-100, 100) as i8,
        };
        self.relations.insert((from, to), new);
    }

    fn own(claim: Frame, evidence: Evidence, confidence: Unit, now: GameTime) -> Belief {
        Belief { claim, confidence, evidence, teller: None, via: None, hops: 0, acquired: now, worn: 0 }
    }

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

    // ---- seeing and telling ----

    /// Step 2 of the chain. Returns the onlookers who noticed, in ascending id order.
    pub fn witness(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime) -> Vec<PersonId> {
        self.witness_reported(deed, onlookers, dark, seed, now).seen
    }

    /// Like `witness`, and says who gained a belief by seeing it and what each
    /// took in. An onlooker within their reach sees the deed whole; one at the
    /// edge, who notices only by chance, takes in a blurred frame.
    pub fn witness_reported(&mut self, deed: &Deed, onlookers: &[Onlooker], dark: bool, seed: u64, now: GameTime) -> Witnessed {
        let claim = deed.claim();
        for p in deed.parties() {
            self.learn(p, Self::own(claim, Evidence::Own, Unit::ONE, now));
        }
        let today = now.day() as u32;
        let mut seen: Vec<(PersonId, Frame)> = Vec::new();
        let mut newly = Vec::new();
        for o in onlookers {
            let reach = reach(o.senses, dark, o.busy);
            let noticed = o.steps <= reach
                || (o.steps <= reach + 3
                    && chance(seed, stream::TALK, o.who.0 as u64, 0, deed.day() as u64, Unit::HALF));
            if !noticed || seen.iter().any(|s| s.0 == o.who) {
                continue;
            }
            let d = Draw { seed, who: o.who, salt: deed.day() as u64 };
            let took = self.muffled(&claim, o.steps.saturating_sub(reach), o.senses, d, today);
            seen.push((o.who, took));
            if self.holds(o.who, &took).is_none() {
                self.absorb(o.who, Self::own(took, Evidence::Witnessed, Unit::from_percent(95), now));
                newly.push(o.who);
            }
        }
        seen.sort();
        newly.sort();
        Witnessed { seen: seen.iter().map(|s| s.0).collect(), newly, took: seen.iter().map(|s| s.1).collect() }
    }

    /// Like `tell`, and says what changed: whether the belief is new to the
    /// listener and, for `Doubted` and `Refuted`, which held belief clashed.
    pub fn tell_reported(&mut self, teller: PersonId, listener: PersonId, claim: Frame, now: GameTime) -> Told {
        let before = self.holds(listener, &claim).is_some();
        let clash = self.beliefs(listener).iter().find(|b| contradicts(&b.claim, &claim)).copied();
        let heard = self.tell(teller, listener, claim, now);
        let new_belief = !before && self.holds(listener, &claim).is_some();
        let contradicted = match heard {
            Heard::Doubted | Heard::Refuted { .. } => clash,
            _ => None,
        };
        Told { heard, new_belief, contradicted }
    }

    /// Step 3: `teller` states `claim` to `listener`.
    pub fn tell(&mut self, teller: PersonId, listener: PersonId, claim: Frame, now: GameTime) -> Heard {
        let t = self.holds(teller, &claim).copied();
        let nb = self.version(t, teller, listener, claim, now);
        if let Some(old) = self.holds(listener, &claim).copied() {
            let mut kept = old;
            if old.teller != Some(teller) {
                let up = (old.confidence.0 as i32 + pct(15)).min(pct(95)).max(old.confidence.0 as i32);
                kept.confidence = unit(up);
            }
            self.learn(listener, kept);
            return Heard::Known;
        }
        let clash = self.beliefs(listener).iter().find(|b| contradicts(&b.claim, &claim)).copied();
        let Some(e) = clash else {
            self.absorb(listener, nb);
            return Heard::New;
        };
        let carrier = t.filter(|t| t.evidence < Evidence::Witnessed).and_then(|t| t.teller);
        if e.evidence >= Evidence::Witnessed {
            let liar = carrier.unwrap_or(teller);
            return self.found_out(teller, listener, liar, t, claim, now);
        }
        if let (Some(tb), Some(liar)) = (t, e.teller) {
            if tb.evidence >= Evidence::Witnessed {
                self.forget(listener, &e.claim);
                self.learn(listener, nb);
                return self.found_out(teller, listener, liar, t, claim, now);
            }
        }
        let mine = [e.teller, e.via];
        let mut theirs = vec![t.and_then(|t| t.teller), t.and_then(|t| t.via)];
        if t.is_none_or(|t| t.teller.is_none()) {
            theirs.push(Some(teller));
        }
        if let Some(liar) = mine.iter().flatten().find(|p| theirs.contains(&Some(**p))).copied() {
            let mut weak = e;
            weak.confidence = Unit(e.confidence.0 / 2);
            self.learn(listener, weak);
            return self.found_out(teller, listener, liar, t, claim, now);
        }
        let mut old = e;
        old.confidence = unit(e.confidence.0 as i32 * 6 / 10);
        self.learn(listener, old);
        let mut new = nb;
        new.confidence = unit(nb.confidence.0 as i32 * 6 / 10);
        self.learn(listener, new);
        Heard::Doubted
    }

    /// The listener's new belief in what the teller said.
    fn version(&self, t: Option<Belief>, teller: PersonId, listener: PersonId, claim: Frame, now: GameTime) -> Belief {
        let strong = t.is_none_or(|t| t.evidence >= Evidence::Witnessed);
        let hops = t.map_or(1, |t| t.hops.saturating_add(1));
        let base = if strong { pct(70) } else { pct(45) };
        let trust = self.relation(listener, teller).trust as i32;
        let factor = if trust >= 0 { 100 + 30 * trust / 100 } else { 100 + 50 * trust / 100 };
        let conf = base * factor / 100 - pct(8) * (hops as i32 - 1);
        Belief {
            claim,
            confidence: unit(conf.clamp(pct(5), pct(95))),
            evidence: if strong { Evidence::Told } else { Evidence::Hearsay },
            teller: Some(teller),
            via: t.and_then(|t| t.teller),
            hops,
            acquired: now,
            worn: 0,
        }
    }

    /// Every `Refuted`: the listener loses trust in the culprit and remembers the lie.
    fn found_out(&mut self, teller: PersonId, listener: PersonId, liar: PersonId, t: Option<Belief>, claim: Frame, now: GameTime) -> Heard {
        self.adjust(listener, liar, 0, -15, -40);
        let place = claim.spot().map_or(Where::Unknown, Where::At);
        let lie = Frame::new(Verb::Lie).agent(Ref::Person(liar)).patient(Ref::Person(listener)).at(place).on(When::Day(now.day() as u32));
        self.learn(listener, Self::own(lie, Evidence::Own, Unit::from_percent(95), now));
        if teller != liar {
            if let Some(mut tb) = t.filter(|t| t.evidence < Evidence::Witnessed) {
                tb.confidence = Unit(tb.confidence.0 / 2);
                self.learn(teller, tb);
            }
            self.adjust(teller, liar, 0, 0, -25);
        }
        Heard::Refuted { liar }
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
        for i in 0..self.beliefs.len() {
            let who = PersonId(i as u32);
            let list = std::mem::take(&mut self.beliefs[i]);
            let mut kept: Vec<Belief> = Vec::with_capacity(list.len());
            for b in list {
                match self.aged(who, b, now) {
                    Some(n) if n.claim != b.claim => {
                        out.push(Faded { who, was: b.claim, now: Some(n.claim) });
                        kept.push(n);
                    }
                    Some(n) => kept.push(n),
                    None => out.push(Faded { who, was: b.claim, now: None }),
                }
            }
            self.beliefs[i] = self.settle(kept);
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

    /// Sorted by frame, with no belief that another one of the list covers.
    fn settle(&self, mut list: Vec<Belief>) -> Vec<Belief> {
        list.sort_by(|a, b| a.claim.cmp(&b.claim).then(b.evidence.cmp(&a.evidence)));
        list.dedup_by(|a, b| a.claim == b.claim);
        let all = list.clone();
        list.retain(|b| !all.iter().any(|o| o.claim != b.claim && self.fits(&o.claim, &b.claim)));
        list
    }

    pub fn hash(&self) -> u64 {
        let mut h = Hash64::new();
        for list in &self.beliefs {
            h.u32(list.len() as u32);
            for b in list {
                b.claim.hash_into(&mut h);
                h.u16(b.confidence.0).u8(b.evidence as u8).u8(b.hops).u64(b.acquired.0).u8(b.worn);
                h.u32(b.teller.map_or(u32::MAX, |p| p.0)).u32(b.via.map_or(u32::MAX, |p| p.0));
            }
        }
        for ((a, b), r) in &self.relations {
            h.u32(a.0).u32(b.0).u8(r.familiarity).u8(r.liking as u8).u8(r.trust as u8);
        }
        h.finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kernel::PlaceId;
    use world::Pos;

    const fn p(n: u32) -> PersonId {
        PersonId(n)
    }
    const NOW: GameTime = GameTime(5 * GameTime::DAY);

    fn theft(who: u32) -> Frame {
        world::social::deed(Verb::Steal, p(who), Ref::Person(p(9)), world::Thing::Coins(5), PlaceId(1), 5)
    }
    fn looker(who: u32, steps: u32, busy: bool) -> Onlooker {
        Onlooker { who: p(who), steps, senses: 0, busy }
    }
    fn saw(claim: Frame) -> Belief {
        Minds::own(claim, Evidence::Witnessed, Unit::from_percent(95), NOW)
    }
    fn pc(m: &Minds, who: u32, c: &Frame) -> i32 {
        m.holds(p(who), c).unwrap().confidence.0 as i32
    }

    #[test]
    fn beating_in_an_alley() {
        let mut m = Minds::new(6);
        let deed = Deed { frame: world::social::deed(Verb::Attack, p(0), Ref::Person(p(1)), world::Thing::None, PlaceId(1), 5), at: Pos { x: 0, y: 0 } };
        let seen = m.witness(&deed, &[looker(3, 1, false), looker(2, 2, false), looker(4, 10, true)], false, 7, NOW);
        assert_eq!(seen, vec![p(2), p(3)]);
        let c = deed.claim();
        assert_eq!(m.holds(p(0), &c).unwrap().evidence, Evidence::Own);
        assert_eq!(m.holds(p(1), &c).unwrap().confidence, Unit::ONE);
        assert_eq!(m.holds(p(2), &c).unwrap().evidence, Evidence::Witnessed);
        assert!(m.holds(p(4), &c).is_none() && m.beliefs(p(5)).is_empty());
    }

    #[test]
    fn no_onlookers_only_the_involved() {
        let mut m = Minds::new(4);
        let deed = Deed { frame: world::social::deed(Verb::Steal, p(0), Ref::Person(p(1)), world::Thing::Coins(5), PlaceId(1), 5), at: Pos { x: 0, y: 0 } };
        assert!(m.witness(&deed, &[], false, 1, NOW).is_empty());
        let n = (0..4).filter(|&i| !m.beliefs(p(i)).is_empty()).count();
        assert_eq!(n, 2);
    }

    #[test]
    fn chain_of_telling() {
        let mut m = Minds::new(3);
        let c = theft(0);
        m.learn(p(0), saw(c));
        assert_eq!(m.tell(p(0), p(1), c, NOW), Heard::New);
        assert_eq!(m.tell(p(1), p(2), c, NOW), Heard::New);
        let (b, cc) = (m.holds(p(1), &c).unwrap(), m.holds(p(2), &c).unwrap());
        assert_eq!((b.evidence, b.hops, b.via), (Evidence::Told, 1, None));
        assert_eq!((cc.evidence, cc.hops, cc.via, cc.teller), (Evidence::Hearsay, 2, Some(p(0)), Some(p(1))));
        assert!(cc.confidence < b.confidence);
    }

    #[test]
    fn a_lie_told_to_two_friends_is_found_out_through_them() {
        let mut m = Minds::new(5);
        let (x, y) = (theft(2), theft(3));
        assert_eq!(m.tell(p(0), p(1), x, NOW), Heard::New);
        assert_eq!(m.tell(p(0), p(4), y, NOW), Heard::New);
        let r = m.tell(p(1), p(4), x, NOW);
        assert_eq!(r, Heard::Refuted { liar: p(0) });
        assert!(m.relation(p(4), p(0)).trust < 0 && m.relation(p(1), p(0)).trust < 0);
        let lie = world::social::deed(Verb::Lie, p(0), Ref::Person(p(4)), world::Thing::None, PlaceId(1), 5);
        assert!(m.holds(p(4), &lie).is_some());
        assert!(m.holds(p(4), &x).is_none());
    }

    #[test]
    fn a_lie_refuted_by_a_witness() {
        let mut m = Minds::new(4);
        let (truth, lie) = (theft(2), theft(3));
        m.learn(p(1), saw(truth));
        m.tell(p(0), p(2), lie, NOW);
        let r = m.tell(p(1), p(2), truth, NOW);
        assert_eq!(r, Heard::Refuted { liar: p(0) });
        assert!(m.holds(p(2), &lie).is_none());
        assert_eq!(m.holds(p(2), &truth).unwrap().evidence, Evidence::Told);
    }

    #[test]
    fn a_witness_refutes_a_false_version() {
        let mut m = Minds::new(3);
        m.learn(p(1), saw(theft(2)));
        assert_eq!(m.tell(p(0), p(1), theft(0), NOW), Heard::Refuted { liar: p(0) });
        assert!(m.relation(p(1), p(0)).trust < 0);
        assert!(m.holds(p(1), &theft(0)).is_none());
    }

    #[test]
    fn unrelated_versions_are_doubted() {
        let mut m = Minds::new(4);
        m.tell(p(0), p(3), theft(1), NOW);
        let before = pc(&m, 3, &theft(1));
        assert_eq!(m.tell(p(2), p(3), theft(2), NOW), Heard::Doubted);
        assert!(pc(&m, 3, &theft(1)) < before && m.holds(p(3), &theft(2)).is_some());
        assert_eq!((m.relation(p(3), p(0)).trust, m.relation(p(3), p(2)).trust), (0, 0));
    }

    #[test]
    fn a_second_teller_raises_confidence() {
        let mut m = Minds::new(3);
        let c = theft(0);
        m.tell(p(0), p(2), c, NOW);
        let before = pc(&m, 2, &c);
        assert_eq!(m.tell(p(1), p(2), c, NOW), Heard::Known);
        assert!(pc(&m, 2, &c) > before);
        m.tell(p(0), p(2), c, NOW);
        assert!(pc(&m, 2, &c) <= pct(95));
    }

    #[test]
    fn distrust_leaves_less_confidence() {
        let mut m = Minds::new(3);
        m.adjust(p(1), p(0), 0, 0, 80);
        m.adjust(p(2), p(0), 0, 0, -80);
        m.tell(p(0), p(1), theft(0), NOW);
        m.tell(p(0), p(2), theft(0), NOW);
        assert!(pc(&m, 1, &theft(0)) > pc(&m, 2, &theft(0)));
    }

    #[test]
    fn fade_drops_old_weak_hearsay() {
        let mut m = Minds::new(3);
        // A theft by someone else: hearsay of one's own deeds wears slowly.
        let mut weak = saw(theft(3));
        weak.evidence = Evidence::Hearsay;
        weak.confidence = Unit::from_percent(20);
        m.learn(p(0), weak);
        m.learn(p(1), saw(theft(1)));
        let mut strong = weak;
        strong.claim = theft(2);
        strong.confidence = Unit::from_percent(60);
        m.learn(p(0), strong);
        let later = NOW.plus(4 * GameTime::DAY);
        m.fade(later);
        let once = m.hash();
        m.fade(later);
        assert_eq!(m.hash(), once);
        assert_eq!(m.beliefs(p(0)).len(), 1);
        assert_eq!(m.beliefs(p(1)).len(), 1);
        m.fade(NOW.plus(13 * GameTime::DAY));
        assert!(m.beliefs(p(0)).is_empty() && m.beliefs(p(1)).len() == 1);
    }

    #[test]
    fn hash_follows_the_sequence() {
        let run = |extra: bool| {
            let mut m = Minds::new(3);
            m.tell(p(0), p(1), theft(0), NOW);
            if extra {
                m.adjust(p(1), p(2), 1, 0, 0);
            }
            m.hash()
        };
        assert_eq!(run(false), run(false));
        assert_ne!(run(false), run(true));
    }
}

#[cfg(test)]
mod report_tests {
    use super::*;
    use kernel::PlaceId;

    const fn p(n: u32) -> PersonId {
        PersonId(n)
    }
    const NOW: GameTime = GameTime(5 * GameTime::DAY);

    fn theft(who: u32) -> Frame {
        world::social::deed(Verb::Steal, p(who), Ref::Person(p(9)), world::Thing::Coins(5), PlaceId(1), 5)
    }

    #[test]
    fn tell_reports_new_and_known() {
        let mut m = Minds::new(3);
        let t = m.tell_reported(p(0), p(1), theft(0), NOW);
        assert_eq!((t.heard, t.new_belief, t.contradicted), (Heard::New, true, None));
        let t = m.tell_reported(p(2), p(1), theft(0), NOW);
        assert_eq!((t.heard, t.new_belief, t.contradicted), (Heard::Known, false, None));
    }

    #[test]
    fn a_refutation_names_the_belief_that_clashed() {
        let mut m = Minds::new(3);
        let truth = theft(2);
        let seen = Belief { claim: truth, confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: NOW, worn: 0 };
        assert_eq!(m.learn(p(1), seen), Learnt::New);
        let t = m.tell_reported(p(0), p(1), theft(0), NOW);
        assert_eq!(t.heard, Heard::Refuted { liar: p(0) });
        assert!(!t.new_belief);
        assert_eq!(t.contradicted.map(|b| b.claim), Some(truth));
        assert!(matches!(m.learn(p(1), seen), Learnt::Replaced { old } if old.claim == truth));
    }

    #[test]
    fn a_doubt_names_the_clashing_belief_too() {
        let mut m = Minds::new(4);
        m.tell(p(0), p(3), theft(1), NOW);
        let t = m.tell_reported(p(2), p(3), theft(2), NOW);
        assert_eq!(t.heard, Heard::Doubted);
        assert!(t.new_belief);
        assert_eq!(t.contradicted.map(|b| b.claim), Some(theft(1)));
    }

    #[test]
    fn witnessing_reports_who_gained_a_belief() {
        let mut m = Minds::new(5);
        let deed = Deed { frame: world::social::deed(Verb::Attack, p(0), Ref::Person(p(1)), world::Thing::None, PlaceId(1), 5), at: world::Pos { x: 0, y: 0 } };
        let on = |who, steps| Onlooker { who: p(who), steps, senses: 0, busy: false };
        m.learn(p(3), Belief { claim: deed.claim(), confidence: Unit::ONE, evidence: Evidence::Told, teller: Some(p(0)), via: None, hops: 1, acquired: NOW, worn: 0 });
        let w = m.witness_reported(&deed, &[on(2, 1), on(3, 1), on(4, 30)], false, 7, NOW);
        assert_eq!(w.seen, vec![p(2), p(3)]);
        assert_eq!(w.newly, vec![p(2)]);
    }
}

#[cfg(test)]
mod less_tests {
    use super::*;
    use kernel::PlaceId;
    use world::{beast, Thing};

    const fn p(n: u32) -> PersonId {
        PersonId(n)
    }
    const NOW: GameTime = GameTime(9 * GameTime::DAY);
    const EDDA: PersonId = PersonId(2);
    const MILL: PlaceId = PlaceId(4);

    fn attack() -> Frame {
        Frame::new(Verb::Attack).agent(Ref::Beast(beast::BOAR)).patient(Ref::Person(EDDA)).at(Where::At(MILL)).on(When::Day(9))
    }

    fn saw(f: Frame) -> Belief {
        Belief { claim: f, confidence: Unit::from_percent(95), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: NOW, worn: 0 }
    }

    #[test]
    fn whoever_holds_the_whole_holds_its_blurrings() {
        let mut m = Minds::new(4);
        m.set_kinds(&[3, 9, 9, 3]);
        m.learn(p(0), saw(attack()));
        let vague = attack().blur(Role::Time, &|_| 0, 9).blur(Role::Place, &|_| 0, 9);
        assert!(m.holds(p(0), &vague).is_some());
        let farmer = attack().blur(Role::Patient, &|_| 9, 9);
        assert_eq!(farmer.patient, Ref::Kind(9));
        assert!(m.holds(p(0), &farmer).is_some());
        // Edda is a farmer, not a keeper.
        assert!(m.holds(p(0), &attack().patient(Ref::Kind(3))).is_none());
    }

    #[test]
    fn two_fragments_from_two_tellers_merge_into_one_belief() {
        let mut m = Minds::new(5);
        let someone_attacked_edda = Frame::new(Verb::Attack).agent(Ref::Someone).patient(Ref::Person(EDDA));
        let a_boar_attacked_someone = Frame::new(Verb::Attack).agent(Ref::Beast(beast::BOAR)).patient(Ref::Someone).at(Where::Near(MILL));
        m.learn(p(0), saw(someone_attacked_edda));
        m.learn(p(1), saw(a_boar_attacked_someone));
        assert_eq!(m.tell(p(0), p(3), someone_attacked_edda, NOW), Heard::New);
        assert_eq!(m.tell(p(1), p(3), a_boar_attacked_someone, NOW), Heard::New);
        let held = m.beliefs(p(3));
        assert_eq!(held.len(), 1, "{held:?}");
        let whole = Frame::new(Verb::Attack).agent(Ref::Beast(beast::BOAR)).patient(Ref::Person(EDDA)).at(Where::Near(MILL));
        assert_eq!(held[0].claim, whole);
        assert_eq!(held[0].evidence, Evidence::Told);
        assert!(m.holds(p(3), &someone_attacked_edda).is_some() && m.holds(p(3), &a_boar_attacked_someone).is_some());
    }

    #[test]
    fn the_edge_of_sight_gives_less_and_sharp_eyes_more() {
        let deed = Deed { frame: attack(), at: world::Pos::default() };
        let mut lost = 0;
        for seed in 0..40 {
            let mut m = Minds::new(8);
            let far = Onlooker { who: p(5), steps: 6, senses: 1, busy: false };
            let near = Onlooker { who: p(6), steps: 2, senses: 1, busy: false };
            let w = m.witness_reported(&deed, &[far, near], false, seed, NOW);
            for (who, took) in w.seen.iter().zip(&w.took) {
                assert!(attack().covers(took));
                if *who == p(6) {
                    assert_eq!(*took, attack());
                } else if *took != attack() {
                    lost += 1;
                }
            }
        }
        assert!(lost >= 5, "{lost}");
        let m = Minds::new(8);
        let sharp = (0..40).filter(|&s| m.muffled(&attack(), 1, 9, Draw { seed: s, who: p(1), salt: 0 }, 9) != attack()).count();
        let dull = (0..40).filter(|&s| m.muffled(&attack(), 1, 0, Draw { seed: s, who: p(1), salt: 0 }, 9) != attack()).count();
        assert!(sharp < dull, "{sharp} {dull}");
    }

    #[test]
    fn a_dull_teller_wears_news_down_more_often() {
        let m = Minds::new(4);
        let worn = |wits| (0..200).filter(|&s| m.worn_in_telling(&attack(), wits, Draw { seed: s, who: p(1), salt: 3 }, 9) != attack()).count();
        let (dull, sharp) = (worn(1), worn(8));
        assert!(dull > sharp && sharp > 0, "{dull} {sharp}");
        let f = m.worn_in_telling(&attack(), 0, Draw { seed: 1, who: p(1), salt: 3 }, 9);
        assert!(attack().covers(&f) && attack().specificity() - f.specificity() <= 1);
    }

    #[test]
    fn a_memory_blurs_by_steps_before_it_is_dropped() {
        let mut m = Minds::new(3);
        let mut heard = saw(attack());
        heard.evidence = Evidence::Told;
        heard.confidence = Unit::from_percent(70);
        m.learn(p(1), heard);
        m.learn(p(2), saw(attack()));
        let mut last = attack().specificity();
        for day in [5, 7, 9, 11] {
            let at = NOW.plus(day * GameTime::DAY);
            m.fade(at);
            let b = m.beliefs(p(1))[0];
            assert!(b.claim.specificity() < last && attack().covers(&b.claim), "day {day}: {}", b.claim.spell());
            last = b.claim.specificity();
            let once = m.hash();
            m.fade(at);
            assert_eq!(m.hash(), once);
        }
        let gone = m.fade(NOW.plus(13 * GameTime::DAY));
        assert!(m.beliefs(p(1)).is_empty() && gone.iter().any(|f| f.who == p(1) && f.now.is_none()));
        assert_eq!(m.beliefs(p(2))[0].claim, attack());
    }

    #[test]
    fn what_concerns_oneself_or_ones_kin_wears_far_more_slowly() {
        let mut m = Minds::new(6);
        m.set_kin(p(3), vec![EDDA]);
        let mut heard = saw(attack());
        heard.evidence = Evidence::Told;
        heard.confidence = Unit::from_percent(25);
        for who in [1, 3, 2] {
            m.learn(p(who), heard);
        }
        m.fade(NOW.plus(5 * GameTime::DAY));
        assert!(m.beliefs(p(1)).is_empty(), "hearsay held weakly is gone");
        for who in [2, 3] {
            assert_eq!(m.beliefs(p(who))[0].claim, attack(), "{who} still holds it whole");
        }
        m.fade(NOW.plus(15 * GameTime::DAY));
        let worn = m.beliefs(p(3))[0].claim;
        assert!(worn != attack() && attack().covers(&worn));
        m.fade(NOW.plus(41 * GameTime::DAY));
        assert!(m.beliefs(p(2)).is_empty() && m.beliefs(p(3)).is_empty());
    }

    #[test]
    fn the_game_rules_beside_the_frame() {
        let feel = |f| world::social::feels(p(1), f, p(2));
        assert!(contradicts(&feel(world::Feeling::Liking), &feel(world::Feeling::Fear)));
        let fright = world::social::incident(world::social::incident::FRIGHT, MILL, 3);
        let quarrel = world::social::incident(world::social::incident::QUARREL, MILL, 3);
        assert!(contradicts(&fright, &quarrel) && !contradicts(&fright, &fright));
        let blurred = attack().agent(Ref::Someone);
        assert!(!contradicts(&attack(), &blurred));
        let not = attack().mode(Mode::Not);
        assert!(contradicts(&attack(), &not));
        let _ = Thing::None;
    }
}
