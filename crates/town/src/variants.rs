//! Cultural variants (docs/overmind.md, packet K1, wave O10).
//!
//! A variant is a way of saying or doing something: a greeting form, a word for a thing, a
//! price custom, a saying. Each person holds sparse, bounded preferences (fixed point).
//! Variants pass between residents only through speech the listener understood, are
//! strengthened by coordination that worked and weakened by coordination that failed, and a
//! traveller carries the preferences of its origin, not of the town it arrives in.
//! Organic speech only: `Variants::off()` is inert and writes nothing into the hash.

use kernel::hash::Hash64;
use kernel::{draw, stream, PersonId};

/// What a variant is a variant of.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Domain {
    Greeting,
    ItemWord,
    PriceCustom,
    Saying,
}

pub const DOMAINS: [Domain; 4] = [Domain::Greeting, Domain::ItemWord, Domain::PriceCustom, Domain::Saying];

/// Variants known per domain.
pub const PER_DOMAIN: u8 = 4;
/// Most entries one person keeps.
pub const MAX_PREFS: usize = 12;
/// Largest preference weight.
pub const CAP: i32 = 1000;
/// Step of exposure to an understood variant.
pub const EXPOSE_STEP: i32 = 40;
/// Pull of exposure against the other variants of the domain.
pub const EXPOSE_DECAY: i32 = 10;
/// Step of reinforcement (up on success, down on failure).
pub const REINFORCE_STEP: i32 = 30;

const SALT: u64 = 0x4B31;

impl Domain {
    fn index(self) -> u64 {
        self as u64
    }
}

/// One way of saying or doing a thing.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct Variant {
    pub domain: Domain,
    pub id: u8,
}

/// Most novel forms one person keeps, over every sense.
pub const MAX_FORMS: usize = 16;
/// Largest weight of a novel form, and the most understood hearings counted.
pub const FORM_CAP: i32 = 1000;
pub const HEARD_CAP: u16 = 255;
/// A novel form heard in a line that was understood: its pull to be said, and what it takes off its competitors.
pub const FORM_HEAR_STEP: i32 = 60;
pub const FORM_HEAR_DECAY: i32 = 20;
/// A novel form that worked or failed (a repair that did not settle it).
pub const FORM_REINFORCE_STEP: i32 = 50;
pub const FORM_FAIL_STEP: i32 = 70;
/// Days of non-use that cost one idle step, and the step.
pub const FORM_IDLE_DAYS: u64 = 3;
pub const FORM_IDLE_STEP: i32 = 25;
/// The weight of a form its own coiner starts with.
pub const FORM_COIN: i32 = 400;
/// Seconds an item word said waits for the sale it was said for, and most such waits kept.
pub const ITEM_WAIT: u64 = 600;
pub const MAX_BOUND: usize = 16;

/// A novel form is a way of saying one sense, held by one person: the sense (the code of a concept) and the form
/// normalized to its key (`repertoire::word_key`). There is no table of forms shared by the town.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub struct FormKey {
    pub sense: u16,
    pub form: u64,
}

/// What one person holds of one novel form. The weight to say it falls to nothing without the form being lost to
/// the ear: `heard` is receptive knowledge and only grows.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Form {
    pub key: FormKey,
    say: i32,
    heard: u16,
    /// Who the form was first heard from (the person themself when they coined it), and in which line.
    pub from: u32,
    pub line: u64,
    /// The referent it was first met with.
    pub taught_of: Option<u32>,
    /// The first line that used it of the holder's own, not quoted, about another referent than the one it was taught
    /// with: the line and the referent.
    pub own: Option<(u64, u32)>,
    last: u64,
    checked: u64,
    misses: u8,
}

impl Form {
    pub fn say(&self) -> i32 {
        self.say
    }
    pub fn heard(&self) -> u16 {
        self.heard
    }
    pub fn misses(&self) -> u8 {
        self.misses
    }
}

/// An item word said in one line, waiting for the sale of that exchange.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bound {
    pub person: u32,
    pub variant: Variant,
    pub line: u64,
    pub at: u64,
}

/// Everyone's preferences, sorted by variant within each person.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Variants {
    on: bool,
    seed: u64,
    prefs: Vec<Vec<(Variant, i32)>>,
    /// Novel forms, sparse, sorted by key within each person.
    forms: Vec<Vec<Form>>,
    /// The item word of the latest line of each person, until its sale or its wait is over; sorted by person.
    bound: Vec<Bound>,
}

impl Variants {
    /// No variants: every call does nothing, nothing is hashed.
    pub fn off() -> Variants {
        Variants { on: false, seed: 0, prefs: Vec::new(), forms: Vec::new(), bound: Vec::new() }
    }

    /// Variants for `origins.len()` people; `origins[i]` is person i's settlement of origin.
    pub fn new(seed: u64, origins: &[u8]) -> Variants {
        let prefs = origins.iter().map(|&o| initial(seed, o)).collect();
        Variants { on: true, seed, prefs, forms: Vec::new(), bound: Vec::new() }
    }

    /// The customs a settlement starts its people with: a baseline, for which nobody earns credit as an innovation.
    pub fn seeded(seed: u64, origin: u8) -> Vec<(Variant, i32)> {
        initial(seed, origin)
    }

    /// What the person holds now, sorted by variant.
    pub fn snapshot(&self, person: PersonId) -> Vec<(Variant, i32)> {
        self.prefs.get(person.0 as usize).cloned().unwrap_or_default()
    }

    pub fn is_on(&self) -> bool {
        self.on
    }

    /// The seed the preferences were drawn from.
    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// Whether the person has preferences of their own yet.
    pub fn has(&self, person: PersonId) -> bool {
        self.prefs.get(person.0 as usize).is_some_and(|p| !p.is_empty())
    }

    /// A newcomer (or a changed origin): the preferences come from `origin`, not the town.
    pub fn set_origin(&mut self, person: PersonId, origin: u8) {
        if !self.on {
            return;
        }
        let i = person.0 as usize;
        if i >= self.prefs.len() {
            self.prefs.resize(i + 1, Vec::new());
        }
        self.prefs[i] = initial(self.seed, origin);
    }

    /// The weight of a variant for a person.
    pub fn weight(&self, person: PersonId, v: Variant) -> i32 {
        self.prefs.get(person.0 as usize).and_then(|p| p.iter().find(|e| e.0 == v)).map_or(0, |e| e.1)
    }

    /// The listener heard `variant`; only understood speech counts.
    pub fn expose(&mut self, listener: PersonId, variant: Variant, understood: bool) {
        if !self.on || !understood {
            return;
        }
        let Some(p) = self.prefs.get_mut(listener.0 as usize) else { return };
        for e in p.iter_mut() {
            if e.0.domain == variant.domain && e.0 != variant {
                e.1 = (e.1 - EXPOSE_DECAY).max(0);
            }
        }
        bump(p, variant, EXPOSE_STEP);
    }

    /// A coordination using `variant` worked (a greeting returned, a sale made) or did not.
    pub fn reinforce(&mut self, person: PersonId, variant: Variant, success: bool) {
        if !self.on {
            return;
        }
        let Some(p) = self.prefs.get_mut(person.0 as usize) else { return };
        bump(p, variant, if success { REINFORCE_STEP } else { -REINFORCE_STEP });
    }

    /// Picks a variant of `domain` by preference; `rng` is any deterministic draw.
    pub fn choose(&self, person: PersonId, domain: Domain, rng: u64) -> Variant {
        let none = Variant { domain, id: 0 };
        let Some(p) = self.prefs.get(person.0 as usize) else { return none };
        let total: i64 = p.iter().filter(|e| e.0.domain == domain).map(|e| e.1 as i64).sum();
        if total <= 0 {
            return none;
        }
        let mut pick = (rng >> 16) as i64 % total;
        for e in p.iter().filter(|e| e.0.domain == domain) {
            if pick < e.1 as i64 {
                return e.0;
            }
            pick -= e.1 as i64;
        }
        none
    }

    // ---- novel forms: local, sparse, bounded; the competition is among the forms of one sense ----

    fn forms_mut(&mut self, person: PersonId) -> &mut Vec<Form> {
        let i = person.0 as usize;
        if i >= self.forms.len() {
            self.forms.resize(i + 1, Vec::new());
        }
        &mut self.forms[i]
    }

    /// What the person holds of novel forms, sorted by key.
    pub fn forms_of(&self, person: PersonId) -> &[Form] {
        self.forms.get(person.0 as usize).map_or(&[][..], |f| f.as_slice())
    }

    pub fn form(&self, person: PersonId, key: FormKey) -> Option<&Form> {
        self.forms_of(person).iter().find(|f| f.key == key)
    }

    /// The weight to say the form: 0 for a form not held or not preferred any more.
    pub fn form_weight(&self, person: PersonId, key: FormKey) -> i32 {
        self.form(person, key).map_or(0, |f| f.say)
    }

    /// Whether the person understands the form: it was heard in understood speech or coined, and this never lapses.
    pub fn understands_form(&self, person: PersonId, key: FormKey) -> bool {
        self.form(person, key).is_some_and(|f| f.heard > 0)
    }

    /// A person coins a form for a sense: it is theirs from the line `line`, said about `referent`.
    pub fn coin_form(&mut self, person: PersonId, key: FormKey, line: u64, referent: Option<u32>, day: u64) {
        if !self.on {
            return;
        }
        let form = Form { key, say: FORM_COIN, heard: 1, from: person.0, line, taught_of: referent, own: None, last: day, checked: day, misses: 0 };
        insert_form(self.forms_mut(person), form);
    }

    /// The listener heard the form from `speaker` in line `line`; only understood speech counts. The other forms of the same
    /// sense lose weight to say; no other sense is touched and nobody's receptive knowledge goes down.
    pub fn hear_form(&mut self, listener: PersonId, key: FormKey, speaker: PersonId, line: u64, referent: Option<u32>, day: u64, understood: bool) -> bool {
        if !self.on || !understood {
            return false;
        }
        let fs = self.forms_mut(listener);
        for f in fs.iter_mut().filter(|f| f.key.sense == key.sense && f.key != key) {
            f.say = (f.say - FORM_HEAR_DECAY).max(0);
        }
        match fs.binary_search_by(|f| f.key.cmp(&key)) {
            Ok(i) => {
                let f = &mut fs[i];
                f.heard = f.heard.saturating_add(1).min(HEARD_CAP);
                f.say = (f.say + FORM_HEAR_STEP).min(FORM_CAP);
                f.last = day;
                f.checked = day;
            }
            Err(_) => {
                let form = Form { key, say: FORM_HEAR_STEP, heard: 1, from: speaker.0, line, taught_of: referent, own: None, last: day, checked: day, misses: 0 };
                insert_form(fs, form);
            }
        }
        true
    }

    /// The person said the form in line `line` about `referent`. A line that only quotes or echoes does nothing. True when
    /// this is the first line of their own that used it about a referent it was not taught with.
    pub fn say_form(&mut self, person: PersonId, key: FormKey, line: u64, referent: Option<u32>, quoted: bool, day: u64) -> bool {
        if !self.on || quoted {
            return false;
        }
        let Some(f) = self.forms_mut(person).iter_mut().find(|f| f.key == key) else { return false };
        f.last = day;
        f.checked = day;
        match referent {
            Some(r) if f.own.is_none() && f.line != line && f.taught_of != Some(r) => {
                f.own = Some((line, r));
                true
            }
            _ => false,
        }
    }

    /// A use of the form worked (a sale, an understanding) or failed (a repair asked for it that did not settle).
    /// Success also takes weight off the other forms of the sense; failure only costs this form.
    pub fn settle_form(&mut self, person: PersonId, key: FormKey, success: bool, day: u64) {
        if !self.on {
            return;
        }
        let fs = self.forms_mut(person);
        if !fs.iter().any(|f| f.key == key) {
            return;
        }
        if success {
            for f in fs.iter_mut().filter(|f| f.key.sense == key.sense && f.key != key) {
                f.say = (f.say - FORM_HEAR_DECAY).max(0);
            }
        }
        if let Some(f) = fs.iter_mut().find(|f| f.key == key) {
            if success {
                f.say = (f.say + FORM_REINFORCE_STEP).min(FORM_CAP);
                f.misses = 0;
                f.last = day;
                f.checked = day;
            } else {
                f.say = (f.say - FORM_FAIL_STEP).max(0);
                f.misses = f.misses.saturating_add(1);
            }
        }
    }

    /// Non-use costs one idle step for each full `FORM_IDLE_DAYS` since the form was last used, heard or accounted. How
    /// often this is called does not change the result.
    pub fn lapse_forms(&mut self, day: u64) {
        if !self.on {
            return;
        }
        for f in self.forms.iter_mut().flatten() {
            let due = day.saturating_sub(f.checked) / FORM_IDLE_DAYS;
            if due > 0 {
                let cost = due.min(u64::from(FORM_CAP as u32)) as i32 * FORM_IDLE_STEP;
                f.say = (f.say - cost).max(0);
                f.checked += due * FORM_IDLE_DAYS;
            }
        }
    }

    /// Picks a form of `sense` by weight, or none when no form of it is preferred (the standard word is said then).
    pub fn choose_form(&self, person: PersonId, sense: u16, rng: u64) -> Option<FormKey> {
        let held = || self.forms_of(person).iter().filter(|f| f.key.sense == sense && f.say > 0);
        let total: i64 = held().map(|f| i64::from(f.say)).sum();
        if total <= 0 {
            return None;
        }
        let mut pick = (rng >> 16) as i64 % total;
        for f in held() {
            if pick < i64::from(f.say) {
                return Some(f.key);
            }
            pick -= i64::from(f.say);
        }
        None
    }

    // ---- the item word of one exchange ----

    /// The person said an item word in line `line` at second `at`: it waits for the sale of that exchange. A newer word of
    /// the same person replaces the older one.
    pub fn bind_item(&mut self, person: PersonId, variant: Variant, line: u64, at: u64) {
        if !self.on {
            return;
        }
        let bound = Bound { person: person.0, variant, line, at };
        match self.bound.binary_search_by_key(&person.0, |b| b.person) {
            Ok(i) => self.bound[i] = bound,
            Err(i) => {
                self.bound.insert(i, bound);
                if self.bound.len() > MAX_BOUND {
                    // The oldest wait goes first, the lowest person among equals.
                    let oldest = (0..self.bound.len()).min_by_key(|&k| (self.bound[k].at, self.bound[k].person)).unwrap_or(0);
                    self.bound.remove(oldest);
                }
            }
        }
    }

    /// What the person's item word of the exchange still waiting is, if its wait is not over; it is taken, so one sale pays
    /// one word once.
    pub fn take_item(&mut self, person: PersonId, now: u64) -> Option<Variant> {
        let i = self.bound.binary_search_by_key(&person.0, |b| b.person).ok()?;
        let b = self.bound.remove(i);
        (now.saturating_sub(b.at) <= ITEM_WAIT).then_some(b.variant)
    }

    pub fn bound_item(&self, person: PersonId) -> Option<Bound> {
        self.bound.binary_search_by_key(&person.0, |b| b.person).ok().map(|i| self.bound[i])
    }

    /// Drops the waits that are over and says whose they were.
    pub fn expire_items(&mut self, now: u64) -> Vec<PersonId> {
        let gone: Vec<PersonId> = self.bound.iter().filter(|b| now.saturating_sub(b.at) > ITEM_WAIT).map(|b| PersonId(b.person)).collect();
        if !gone.is_empty() {
            self.bound.retain(|b| now.saturating_sub(b.at) <= ITEM_WAIT);
        }
        gone
    }

    /// Hashed only when on, so old mode hashes as before. Forms and waits are hashed only when there are any.
    pub fn hash_into(&self, h: &mut Hash64) {
        if !self.on {
            return;
        }
        h.u8(0xCB).u64(self.seed).u64(self.prefs.len() as u64);
        for p in &self.prefs {
            h.u64(p.len() as u64);
            for (v, w) in p {
                h.u8(v.domain as u8).u8(v.id).i32(*w);
            }
        }
        if self.forms.iter().any(|f| !f.is_empty()) {
            h.u8(0xCD);
            for (i, fs) in self.forms.iter().enumerate().filter(|(_, fs)| !fs.is_empty()) {
                h.u32(i as u32).u64(fs.len() as u64);
                for f in fs {
                    h.u16(f.key.sense).u64(f.key.form).i32(f.say).u16(f.heard).u32(f.from).u64(f.line);
                    h.u8(f.taught_of.is_some() as u8).u32(f.taught_of.unwrap_or(0));
                    h.u8(f.own.is_some() as u8).u64(f.own.map_or(0, |o| o.0)).u32(f.own.map_or(0, |o| o.1));
                    h.u64(f.last).u64(f.checked).u8(f.misses);
                }
            }
        }
        if !self.bound.is_empty() {
            h.u8(0xCE).u64(self.bound.len() as u64);
            for b in &self.bound {
                h.u32(b.person).u8(b.variant.domain as u8).u8(b.variant.id).u64(b.line).u64(b.at);
            }
        }
    }
}

/// Puts a form in its place by key; past the most kept, the weakest of the others goes: the one least said, then least
/// heard, then least lately used, then by key. A form that is no longer said still counts as known until it is the weakest.
fn insert_form(fs: &mut Vec<Form>, form: Form) {
    let key = form.key;
    match fs.binary_search_by(|f| f.key.cmp(&key)) {
        Ok(i) => fs[i] = form,
        Err(i) => fs.insert(i, form),
    }
    if fs.len() > MAX_FORMS {
        let weakest = (0..fs.len()).filter(|&k| fs[k].key != key).min_by_key(|&k| (fs[k].say, fs[k].heard, fs[k].last, fs[k].key));
        if let Some(k) = weakest {
            fs.remove(k);
        }
    }
}

fn bump(p: &mut Vec<(Variant, i32)>, v: Variant, by: i32) {
    match p.binary_search_by(|e| e.0.cmp(&v)) {
        Ok(i) => {
            p[i].1 = (p[i].1 + by).clamp(0, CAP);
            if p[i].1 == 0 {
                p.remove(i);
            }
        }
        Err(i) => {
            if by <= 0 {
                return;
            }
            p.insert(i, (v, by.min(CAP)));
            if p.len() > MAX_PREFS {
                // Forget the weakest (the first of equals, in sorted order).
                let weakest = (0..p.len()).min_by_key(|&k| p[k].1).unwrap_or(0);
                p.remove(weakest);
            }
        }
    }
}

/// A settlement's customs: per domain a leading variant and a weaker second.
fn initial(seed: u64, origin: u8) -> Vec<(Variant, i32)> {
    let mut out = Vec::new();
    for d in DOMAINS {
        let r = draw(seed, stream::TALK, origin as u64, SALT, d.index());
        let first = ((r >> 32) % PER_DOMAIN as u64) as u8;
        let second = (first + 1 + ((r >> 8) % (PER_DOMAIN as u64 - 1)) as u8) % PER_DOMAIN;
        out.push((Variant { domain: d, id: first }, 700));
        out.push((Variant { domain: d, id: second }, 150));
    }
    out.sort_by_key(|e| e.0);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(id: u8) -> Variant {
        Variant { domain: Domain::Greeting, id }
    }
    fn lead(x: &Variants, p: PersonId, d: Domain) -> Variant {
        x.prefs[p.0 as usize].iter().filter(|e| e.0.domain == d).max_by_key(|e| e.1).unwrap().0
    }

    #[test]
    fn exposure_needs_understanding() {
        let mut x = Variants::new(7, &[0, 0]);
        let p = PersonId(0);
        let other = (0..PER_DOMAIN).map(v).find(|c| x.weight(p, *c) == 0).unwrap();
        x.expose(p, other, false);
        assert_eq!(x.weight(p, other), 0);
        x.expose(p, other, true);
        assert_eq!(x.weight(p, other), EXPOSE_STEP);
    }

    #[test]
    fn reinforcement_follows_success() {
        let mut x = Variants::new(7, &[0]);
        let p = PersonId(0);
        let c = lead(&x, p, Domain::Greeting);
        let w = x.weight(p, c);
        x.reinforce(p, c, true);
        assert_eq!(x.weight(p, c), w + REINFORCE_STEP);
        x.reinforce(p, c, false);
        x.reinforce(p, c, false);
        assert_eq!(x.weight(p, c), w - REINFORCE_STEP);
    }

    #[test]
    fn traveller_carries_own_variants() {
        let seed = (1..200u64).find(|&s| lead(&Variants::new(s, &[0, 1]), PersonId(0), Domain::ItemWord) != lead(&Variants::new(s, &[0, 1]), PersonId(1), Domain::ItemWord)).unwrap();
        let mut x = Variants::new(seed, &[0, 1]);
        let town = Variants::new(seed, &[0, 0]);
        x.set_origin(PersonId(1), 1);
        for d in DOMAINS {
            assert_eq!(lead(&x, PersonId(1), d), lead(&Variants::new(seed, &[1]), PersonId(0), d));
        }
        assert_ne!(lead(&x, PersonId(1), Domain::ItemWord), lead(&town, PersonId(1), Domain::ItemWord));
    }

    #[test]
    fn bounded_and_deterministic() {
        let run = || {
            let mut x = Variants::new(3, &[0, 1, 2]);
            for i in 0..500u64 {
                let p = PersonId((i % 3) as u32);
                let var = Variant { domain: DOMAINS[(i % 4) as usize], id: (i / 4 % PER_DOMAIN as u64) as u8 };
                if i % 3 == 0 {
                    x.reinforce(p, var, i % 2 == 0);
                } else {
                    x.expose(p, var, true);
                }
            }
            x
        };
        let (a, b) = (run(), run());
        assert_eq!(a, b);
        for p in &a.prefs {
            assert!(p.len() <= MAX_PREFS);
            assert!(p.iter().all(|e| e.1 > 0 && e.1 <= CAP));
        }
        let c = a.choose(PersonId(0), Domain::Saying, 99);
        assert_eq!(c, b.choose(PersonId(0), Domain::Saying, 99));
        let (mut h1, mut h2) = (Hash64::new(), Hash64::new());
        a.hash_into(&mut h1);
        b.hash_into(&mut h2);
        assert_eq!(h1.finish(), h2.finish());
    }

    #[test]
    fn old_mode_unchanged() {
        let mut x = Variants::off();
        x.expose(PersonId(0), v(1), true);
        x.reinforce(PersonId(0), v(1), true);
        x.set_origin(PersonId(0), 2);
        assert_eq!(x, Variants::off());
        let (mut h, fresh) = (Hash64::new(), Hash64::new());
        x.hash_into(&mut h);
        assert_eq!(h.finish(), fresh.finish());
    }
}
