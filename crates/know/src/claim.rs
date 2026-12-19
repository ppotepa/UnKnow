//! A claim: one event meant, as an MCL message with the town's reading of it kept beside it
//! (docs/lingua.md 13.1, step 3S1c).
//!
//! Since step 4L1a the claim is its message: equality, the hash bytes and the saved token come
//! from the message's canonical form. Since 4L1h3 the frame is gone and so is the claim's view of
//! one: the reading beside the message is `lingua::mcl::gist::Gist`, taken from the message when
//! the claim is made, and `covers`, `merge`, `contradicts` and `blur` all run on the message. The
//! order is a key computed from the reading that reproduces the old order (concept, then agent,
//! patient, thing, place, time, mode), so that every place that takes "the first" of a sorted set
//! chooses as it did; a canonical order of MCL's own is a later packet. A question that names the
//! role it asks holds that role as asked and empty (the message cannot hold the value).
use kernel::{Hash64, PersonId};
use lingua::mcl::gist::{Gist, Moment, Site, Stance, Stuff, Who};
use lingua::mcl::rungs::{blur_role, gist_contradicts, takes, Facet};
use lingua::mcl::Message;
use std::cmp::Ordering;
use std::hash::{Hash, Hasher};
use world::About;

/// The width of the order key: a leading byte, then verb (1), agent (5), patient (5), thing (3),
/// place (5), time (5) and mode (6).
const KEY: usize = 31;

/// One event meant. Eq and Hash go by the message's canonical bytes, Ord by the key of them.
#[derive(Clone)]
pub struct Claim {
    msg: Message,
    view: Gist,
    /// The message's canonical bytes (`Message::to_bytes`), computed once.
    canon: Box<[u8]>,
    /// The old frame order of the message, as bytes that compare as the frame did.
    key: [u8; KEY],
}

/// An enum tag, then its payload big-endian in a fixed width, so that bytes compare as the derived
/// `Ord` of the enum does (a payload is only compared when the tags are equal).
fn put(key: &mut [u8; KEY], at: &mut usize, tag: u8, payload: u32, width: usize) {
    key[*at] = tag;
    let b = payload.to_be_bytes();
    key[*at + 1..*at + 1 + width].copy_from_slice(&b[4 - width..]);
    *at += 1 + width;
}

fn put_ref(key: &mut [u8; KEY], at: &mut usize, r: Who) {
    let (tag, p) = match r {
        Who::Unknown => (0, 0),
        Who::Someone => (1, 0),
        Who::Kind(k) => (2, u32::from(k)),
        Who::Person(p) => (3, p.0),
        Who::Beast(b) => (4, u32::from(b)),
        Who::Town => (5, 0),
        Who::SomeBeast => (6, 0),
        Who::Unspecified => (7, 0),
    };
    put(key, at, tag, p, 4);
}

/// The order key: what the claim's frame sorts by, as bytes.
fn order_key(f: &Gist) -> [u8; KEY] {
    let mut key = [0u8; KEY];
    let mut at = 1;
    key[at] = f.verb_index();
    at += 1;
    put_ref(&mut key, &mut at, f.agent);
    put_ref(&mut key, &mut at, f.patient);
    let (tag, p, w) = match f.thing {
        Stuff::None => (0, 0, 2),
        Stuff::Item(k) => (1, u32::from(k), 2),
        Stuff::Coins(n) => (2, u32::from(n), 2),
        Stuff::Fields => (3, 0, 2),
        Stuff::Stores => (4, 0, 2),
        Stuff::Help => (5, 0, 2),
        Stuff::Work => (6, 0, 2),
        Stuff::Feeling(k) => (7, u32::from(k), 2),
    };
    put(&mut key, &mut at, tag, p, w);
    let (tag, p) = match f.place {
        Site::Unknown => (0, 0),
        Site::Outside => (1, 0),
        Site::InTown => (2, 0),
        Site::Wild(n) => (3, u32::from(n)),
        Site::Near(p) => (4, p.0),
        Site::At(p) => (5, p.0),
    };
    put(&mut key, &mut at, tag, p, 4);
    let (tag, p) = match f.time {
        Moment::Unknown => (0, 0),
        Moment::LongAgo => (1, 0),
        Moment::Lately => (2, 0),
        Moment::About(d) => (3, d),
        Moment::Day(d) => (4, d),
        Moment::ClockHour(hour) => (5, u32::from(hour)),
    };
    put(&mut key, &mut at, tag, p, 4);
    match f.mode {
        Stance::Fact => key[at] = 0,
        Stance::Not => key[at] = 1,
        Stance::Maybe => key[at] = 2,
        Stance::Wants(r) => {
            key[at] = 3;
            at += 1;
            put_ref(&mut key, &mut at, r);
        }
        Stance::Asks(role) => {
            key[at] = 4;
            key[at + 1] = role as u8;
        }
        Stance::AsksIf => key[at] = 5,
    }
    key
}

fn hex(text: &str) -> String {
    const DIGITS: &[u8] = b"0123456789abcdef";
    let mut token = String::with_capacity(text.len() * 2);
    for b in text.bytes() {
        token.push(DIGITS[usize::from(b >> 4)] as char);
        token.push(DIGITS[usize::from(b & 15)] as char);
    }
    token
}

fn unhex(token: &str) -> Option<String> {
    if token.len() > 4096 || !token.len().is_multiple_of(2) {
        return None;
    }
    let bytes = token
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).ok()?, 16).ok())
        .collect::<Option<Vec<_>>>()?;
    String::from_utf8(bytes).ok()
}

impl Claim {
    /// The claim of the parts; total. The reading kept is the message's own, so a question about a
    /// role it also fills holds that role empty.
    pub fn from_gist(f: &Gist) -> Claim {
        let msg = f.message();
        let view = Gist::of(&msg).unwrap_or(*f);
        Claim::build(msg, view)
    }

    /// Every claim is made here: the message's bytes and the order key are taken once.
    fn build(msg: Message, view: Gist) -> Claim {
        let canon = msg.to_bytes().into_boxed_slice();
        Claim { msg, view, canon, key: order_key(&view) }
    }

    fn build_wide(msg: Message, view: Gist) -> Claim {
        let canon = msg.to_bytes().into_boxed_slice();
        let mut key = order_key(&view);
        key[0] = 1;
        Claim { msg, view, canon, key }
    }

    /// The claim of a message, only when the town can hold it; else the reasons the reading gives
    /// (`source`, `attribute`, `certainty`, `act`, ...).
    pub fn try_from_message(m: &Message) -> Result<Claim, Vec<&'static str>> {
        let view = Gist::of(m)?;
        Ok(Claim::build(m.clone(), view))
    }

    /// The claim of any valid MCL legend message (`try_from_message` first so every narrow claim
    /// keeps exact bytes and `key[0] == 0`; otherwise `Gist::of_wide` with `key[0] = 1`).
    pub fn try_from_message_wide(m: &Message) -> Result<Claim, Vec<&'static str>> {
        // A claim about the canon is always compared by its message: its gist cannot tell one entry from another.
        if !beyond_message(m) {
            if let Ok(c) = Claim::try_from_message(m) {
                return Ok(c);
            }
        }
        let view = Gist::of_wide(m)?;
        Ok(Claim::build_wide(m.clone(), view))
    }

    /// True when the claim is about what lies beyond the town: its message holds a kind or an entry of the canon, or its
    /// source is a legend. Such a belief is not worn away with age (`Minds::fade`).
    pub fn beyond(&self) -> bool {
        beyond_message(&self.msg)
    }

    /// True when this claim required the wider reading (`Gist::of` rejected its message).
    pub fn is_wide(&self) -> bool {
        self.key[0] != 0
    }

    /// How the town reads the claim.
    pub fn gist(&self) -> &Gist {
        &self.view
    }

    pub fn message(&self) -> &Message {
        &self.msg
    }

    /// True when `o` says the same with equal or less detail, in the same mode.
    pub fn covers(&self, o: &Claim) -> bool {
        if self.is_wide() || o.is_wide() {
            return self.msg.covers(&o.msg);
        }
        if self.view.verb != o.view.verb || self.view.mode != o.view.mode {
            return false;
        }
        self.msg.covers(&o.msg)
    }

    /// Two compatible claims make one fuller claim; None where they clash or differ in verb or mode.
    pub fn merge(&self, o: &Claim) -> Option<Claim> {
        if self.is_wide() || o.is_wide() {
            let msg = self.msg.merge(&o.msg)?;
            return Claim::try_from_message_wide(&msg).ok();
        }
        let msg = self.msg.merge(&o.msg)?;
        let view = Gist::of(&msg).ok()?;
        Some(Claim::build(msg, view))
    }

    /// True when the two cannot both be so, by the town's rule.
    pub fn contradicts(&self, o: &Claim) -> bool {
        if self.is_wide() || o.is_wide() {
            return self.msg.contradicts(&o.msg);
        }
        gist_contradicts(&self.view, &o.view)
    }

    /// The claim with one facet blurred one rung.
    pub fn blur(&self, role: Facet, kind_of: &dyn Fn(PersonId) -> u8, today: u32) -> Claim {
        let msg = blur_role(&self.msg, role, kind_of, today);
        match Gist::of(&msg) {
            Ok(view) => Claim::build(msg, view),
            Err(_) => self.clone(),
        }
    }

    /// How much is still known, by the reading.
    pub fn specificity(&self) -> u8 {
        self.view.specificity()
    }

    /// The message's canonical bytes.
    pub fn hash_into(&self, h: &mut Hash64) {
        h.u32(self.canon.len() as u32).bytes(&self.canon);
    }

    /// The token, version 2: the message's text in hex.
    pub fn encode(&self) -> String {
        hex(&self.msg.spell())
    }

    /// The claim of a token of version 2; none for anything that is not canonical (a token of
    /// version 1, the frame's spelling, is not read any more).
    pub fn decode(token: &str) -> Option<Claim> {
        let text = unhex(token)?;
        if !text.starts_with("mcl1") {
            return None;
        }
        let msg = Message::parse(&text).ok()?;
        if msg.spell() != text {
            return None;
        }
        Claim::try_from_message(&msg).ok()
    }

    /// The wide claim of a canonical token of version 2 (`try_from_message_wide`).
    pub fn decode_wide(token: &str) -> Option<Claim> {
        let text = unhex(token)?;
        if !text.starts_with("mcl1") {
            return None;
        }
        let msg = Message::parse(&text).ok()?;
        if msg.spell() != text {
            return None;
        }
        Claim::try_from_message_wide(&msg).ok()
    }
}

/// A claim is shown as its reading, as the record it replaced was: the pins of the town print
/// reports and requests with `{:?}`.
impl std::fmt::Debug for Claim {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.view, f)
    }
}

impl PartialEq for Claim {
    fn eq(&self, o: &Claim) -> bool {
        self.canon == o.canon
    }
}

impl Eq for Claim {}

impl PartialOrd for Claim {
    fn partial_cmp(&self, o: &Claim) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Claim {
    fn cmp(&self, o: &Claim) -> Ordering {
        self.key.cmp(&o.key).then_with(|| self.canon.cmp(&o.canon))
    }
}

impl Hash for Claim {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let mut h = Hash64::new();
        h.bytes(&self.canon);
        state.write_u64(h.finish());
    }
}

// What the rest of `know` asks of a claim, answered here from its reading.
impl Claim {
    /// True when the claim is a deed (something done by a person to a thing or a person).
    pub fn is_deed(&self) -> bool {
        self.view.is_deed()
    }

    /// True when the claim is a person's feeling toward another.
    pub fn is_feeling(&self) -> bool {
        self.view.is_feeling()
    }

    /// The person who does it, when one is named.
    pub fn doer(&self) -> Option<PersonId> {
        self.view.doer()
    }

    /// The person it is done to, when one is named.
    pub fn done_to(&self) -> Option<PersonId> {
        self.view.done_to()
    }

    /// The person it is about: its doer.
    pub fn subject(&self) -> Option<PersonId> {
        self.view.subject()
    }

    /// True for a harmful deed.
    pub fn wrong(&self) -> bool {
        self.view.wrong()
    }

    /// How grave a deed is, 0 to 100.
    pub fn gravity(&self) -> u8 {
        self.view.gravity()
    }

    /// The day it happened, when one is named.
    pub fn day(&self) -> Option<u32> {
        self.view.day()
    }

    /// True when the place is a named place.
    pub fn at_a_place(&self) -> bool {
        matches!(self.view.place, Site::At(_))
    }

    /// True when both name one place, or both none.
    pub fn same_place(&self, o: &Claim) -> bool {
        self.view.place == o.view.place
    }

    /// True when this one, seen, shows the claimed kill `said` false.
    pub fn belies(&self, said: &Claim) -> bool {
        self.view.belies(&said.view)
    }

    /// True when it is a feeling of `who` (the question "how do I feel about X").
    pub fn feeling_of(&self, who: PersonId) -> bool {
        self.view.verb == "Feel" && self.view.doer() == Some(who)
    }

    /// False only when no rule of covering or clashing can hold between the two: both need the
    /// same verb, except the rival incidents, and every rival rule needs two facts.
    pub fn may_meet(&self, o: &Claim) -> bool {
        let incident = |v: &str| matches!(v, "Frighten" | "Quarrel" | "Steal" | "Ruin");
        let (h, t) = (&self.view, &o.view);
        h.verb == t.verb || (h.mode == Stance::Fact && t.mode == Stance::Fact && incident(h.verb) && incident(t.verb))
    }

    /// True when the claim is stated as so (not denied, wanted, doubted or asked).
    pub fn is_fact(&self) -> bool {
        self.view.mode == Stance::Fact
    }

    /// True when the claim states something, as a fact or a denial or a doubt, and does not ask.
    pub fn asserts(&self) -> bool {
        self.view.asserts()
    }

    /// True when the two are of one verb and one mode.
    pub fn same_kind_as(&self, o: &Claim) -> bool {
        self.view.verb == o.view.verb && self.view.mode == o.view.mode
    }

    /// True when the two are of one verb.
    pub fn same_verb(&self, o: &Claim) -> bool {
        self.view.verb == o.view.verb
    }

    /// True when the person is the doer or the one done to.
    pub fn involves(&self, who: PersonId) -> bool {
        self.view.involves(who)
    }

    /// How many of the roles both claim and both state are equal.
    pub fn shared_roles(&self, o: &Claim) -> i32 {
        let (a, b) = (&self.view, &o.view);
        let mut n = 0;
        for r in Facet::ALL {
            if a.is_absent(r) || b.is_absent(r) {
                continue;
            }
            let same = match r {
                Facet::Agent => a.agent == b.agent,
                Facet::Patient => a.patient == b.patient,
                Facet::Thing => a.thing == b.thing,
                Facet::Place => a.place == b.place,
                Facet::Time => a.time == b.time,
            };
            n += i32::from(same);
        }
        n
    }

    /// True when the role says something.
    pub fn role_stated(&self, role: Facet) -> bool {
        let blank = Gist::new(self.view.verb);
        with_role(blank, &self.view, role) != blank
    }

    /// True when both hold the same value in the role.
    pub fn role_same(&self, o: &Claim, role: Facet) -> bool {
        with_role(self.view, &o.view, role) == self.view
    }

    /// This claim with the role of `from` in place of its own.
    pub fn with_role_of(&self, from: &Claim, role: Facet) -> Claim {
        if self.is_wide() || from.is_wide() {
            return self.clone();
        }
        Claim::from_gist(&with_role(self.view, &from.view, role))
    }

    /// This claim with the role left empty.
    pub fn without_role(&self, role: Facet) -> Claim {
        if self.is_wide() {
            return self.clone();
        }
        Claim::from_gist(&with_role(self.view, &Gist::new(self.view.verb), role))
    }

    /// A claim of the same verb and mode that keeps this one's role and nothing else.
    pub fn only_role(&self, role: Facet) -> Claim {
        if self.is_wide() {
            return self.clone();
        }
        Claim::from_gist(&with_role(Gist::new(self.view.verb).mode(self.view.mode), &self.view, role))
    }

    /// This claim read as a fact (the mode set to fact).
    pub fn as_if_stated_like(&self, o: &Claim) -> Claim {
        if self.is_wide() {
            return self.clone();
        }
        let mut same = self.view;
        same.mode = o.view.mode;
        Claim::from_gist(&same)
    }

    /// The place of the claim, when it is a place and not a general word.
    pub fn spot(&self) -> Option<kernel::PlaceId> {
        self.view.spot()
    }

    /// The lie told by `liar` to `listener`, on `day`, at the claim's place when it has one.
    pub fn lie_told(&self, liar: PersonId, listener: PersonId, day: u32) -> Claim {
        let place = self.view.spot().map_or(Site::Unknown, Site::At);
        Claim::from_gist(&Gist::new("Lie").agent(Who::Person(liar)).patient(Who::Person(listener)).at(place).on(Moment::Day(day)))
    }

    /// Two claims are rivals of the game's own kind (not the frame's rule): of one exact victim on
    /// one day, two exact doers or two places of the same deed; a pleasant and an unpleasant
    /// feeling of one person toward another; two different incidents at one place on one day.
    pub fn rivals(&self, o: &Claim) -> bool {
        let (a, b) = (&self.view, &o.view);
        if a.mode != Stance::Fact || b.mode != Stance::Fact {
            return false;
        }
        rival_deeds(a, b) || rival_feelings(a, b) || rival_incidents(a, b)
    }

    /// True when a question `self` is answered by `f`: the asked role is stated by `f` and the
    /// rest of the question is covered (docs/lingua.md 13.1, step 3S1j).
    pub fn answered_by(&self, f: &Claim) -> bool {
        if self.is_wide() || f.is_wide() {
            return wide_answered_by(&self.msg, f);
        }
        let (fv, qv) = (&f.view, &self.view);
        let asked = match qv.mode {
            Stance::Asks(role) => {
                if fv.is_absent(role) {
                    return false;
                }
                Some(role)
            }
            Stance::AsksIf => None,
            _ => return false,
        };
        // The question's other roles must be met; the asked role is open.
        let mut open = *qv;
        open.mode = fv.mode;
        if let Some(role) = asked {
            match role {
                Facet::Agent => open.agent = Who::Unknown,
                Facet::Patient => open.patient = Who::Unknown,
                Facet::Thing => open.thing = Stuff::None,
                Facet::Place => open.place = Site::Unknown,
                Facet::Time => open.time = Moment::Unknown,
            }
        }
        f.covers(&Claim::from_gist(&open))
    }

    /// True when `o` denies this one in other words: one holds, the other denies, and one covers
    /// the other once their modes are made alike.
    pub fn denied_in_other_words_by(&self, o: &Claim) -> bool {
        let (rv, cv) = (&self.view, &o.view);
        let opposed = matches!((rv.mode, cv.mode), (Stance::Fact, Stance::Not) | (Stance::Not, Stance::Fact));
        if !opposed || rv.verb != cv.verb {
            return false;
        }
        if self.is_wide() || o.is_wide() {
            return self.msg.contradicts(&o.msg);
        }
        let same = o.as_if_stated_like(self);
        same.covers(self) || self.covers(&same)
    }

    /// True when every kind one names is the kind of the person the other names in that role.
    pub fn kinds_agree_by(&self, o: &Claim, kind_of: &dyn Fn(PersonId) -> u8) -> bool {
        let (a, b) = (&self.view, &o.view);
        let agree = |x: Who, y: Who| match (x, y) {
            (Who::Person(p), Who::Kind(k)) | (Who::Kind(k), Who::Person(p)) => kind_of(p) == k,
            _ => true,
        };
        agree(a.agent, b.agent) && agree(a.patient, b.patient)
    }
}

fn beyond_message(m: &Message) -> bool {
    use lingua::mcl::{Ent, Node, Source};
    m.source == Source::Legend || m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Kind(_) | Ent::Canon(_))))
}

/// The role as a frame; for what is only compared.
fn with_role(mut f: Gist, from: &Gist, role: Facet) -> Gist {
    match role {
        Facet::Agent => f.agent = from.agent,
        Facet::Patient => f.patient = from.patient,
        Facet::Thing => f.thing = from.thing,
        Facet::Place => f.place = from.place,
        Facet::Time => f.time = from.time,
    }
    f
}

pub(crate) fn rival_deeds(a: &Gist, b: &Gist) -> bool {
    let victim = a.patient.is_exact() || a.patient == Who::Town;
    let same = a.verb == b.verb && a.is_deed() && b.is_deed() && a.patient == b.patient && victim;
    let day = a.day().is_some() && a.day() == b.day();
    let doers = matches!((a.agent, b.agent), (Who::Person(x), Who::Person(y)) if x != y);
    let places = matches!((a.place, b.place), (Site::At(x), Site::At(y)) if x != y);
    same && day && (doers || places)
}

/// Two feelings of one person toward another are rivals only when one is
/// pleasant (liking, trust) and the other is not (contempt, fear). Two
/// pleasant feelings, or two unpleasant ones, can both be so.
pub(crate) fn rival_feelings(a: &Gist, b: &Gist) -> bool {
    a.is_feeling() && b.is_feeling() && a.agent == b.agent && a.patient == b.patient && a.agent.is_exact() && a.patient.is_exact() && pleasant(a.feeling()) != pleasant(b.feeling())
}

fn pleasant(f: Option<world::Feeling>) -> bool {
    matches!(f, Some(world::Feeling::Liking | world::Feeling::Trust))
}

/// An incident names no person: a fright, a quarrel, a theft or a ruin by a beast.
fn incident_like(f: &Gist) -> bool {
    matches!(f.verb, "Frighten" | "Quarrel" | "Steal" | "Ruin") && f.doer().is_none() && f.done_to().is_none()
}

pub(crate) fn rival_incidents(a: &Gist, b: &Gist) -> bool {
    let here = matches!(a.place, Site::At(_)) && a.place == b.place && a.day().is_some() && a.day() == b.day();
    incident_like(a) && incident_like(b) && here && (a.verb != b.verb || a.agent != b.agent)
}

// Claims made from parts: the builders the tests of the crates use. The deeds, feelings, incidents
// and debts come from the message builders of `world::social`; the edits of a claim's parts are
// made on its reading and rebuilt as a message.
impl Claim {
    /// The claim of a message a `world::social` builder made.
    pub fn of(m: &Message) -> Claim {
        Claim::try_from_message(m).expect("a builder's message is one the town holds")
    }

    /// The empty event of a verb: no one, nothing, nowhere, no time; a fact.
    pub fn event(verb: &'static str) -> Claim {
        Claim::from_gist(&Gist::new(verb))
    }

    /// The claim after an edit of its parts: a role set, a place or time given, a mode changed.
    /// For tests and the doors; a message edit (`lingua::mcl::edit`) is the way where it can say it.
    pub fn edited(&self, f: impl FnOnce(Gist) -> Gist) -> Claim {
        Claim::from_gist(&f(self.view))
    }

    /// The claim denied, as its view says it: for a claim a message edit cannot hold whole.
    pub fn denial(&self) -> Claim {
        self.edited(|f| f.mode(Stance::Not))
    }

    /// The claim as one person's wish, as its view says it.
    pub fn wished_by(&self, who: PersonId) -> Claim {
        self.edited(|f| f.mode(Stance::Wants(Who::Person(who))))
    }

    /// The deed that does this claim, done by `doer`: a fact, no place, no time.
    pub fn done_by(&self, doer: PersonId) -> Claim {
        self.edited(|f| Gist { agent: Who::Person(doer), mode: Stance::Fact, place: Site::Unknown, time: Moment::Unknown, ..f })
    }

    /// The question one asks about this claim as its view says it: who did it when the doer is not
    /// a person or beast, else where, else whether it is so.
    pub fn question(&self) -> Claim {
        self.edited(|f| {
            if !matches!(f.agent, Who::Person(_) | Who::Beast(_)) {
                Gist { agent: Who::Unknown, mode: Stance::Asks(Facet::Agent), ..f }
            } else if !matches!(f.place, Site::At(_) | Site::Near(_) | Site::Wild(_)) && takes(f.verb, Facet::Place) {
                Gist { place: Site::Unknown, mode: Stance::Asks(Facet::Place), ..f }
            } else {
                f.mode(Stance::AsksIf)
            }
        })
    }

    /// This claim with one role set (a doer, one done to, a thing, a place, a time, a mode): the
    /// frame's setters, for tests, read as claims.
    pub fn agent(&self, r: Who) -> Claim {
        self.edited(|f| f.agent(r))
    }

    pub fn patient(&self, r: Who) -> Claim {
        self.edited(|f| f.patient(r))
    }

    pub fn thing(&self, t: Stuff) -> Claim {
        self.edited(|f| f.thing(t))
    }

    pub fn at(&self, w: Site) -> Claim {
        self.edited(|f| f.at(w))
    }

    pub fn on(&self, t: Moment) -> Claim {
        self.edited(|f| f.on(t))
    }

    pub fn mode(&self, m: Stance) -> Claim {
        self.edited(|f| f.mode(m))
    }

    /// This claim denied.
    pub fn not(&self) -> Claim {
        self.edited(|f| f.mode(Stance::Not))
    }

    /// This claim as a doubt.
    pub fn maybe(&self) -> Claim {
        self.edited(|f| f.mode(Stance::Maybe))
    }

    /// This claim as a plain fact (what was asked or denied is stated).
    pub fn fact(&self) -> Claim {
        self.edited(|f| f.mode(Stance::Fact))
    }

    /// The question whether it is so.
    pub fn asks_if(&self) -> Claim {
        self.edited(|f| f.mode(Stance::AsksIf))
    }

    /// The question of one role.
    pub fn asks(&self, role: Facet) -> Claim {
        self.edited(|f| f.mode(Stance::Asks(role)))
    }

    /// This claim as the wish of a holder.
    pub fn wanted_by(&self, holder: Who) -> Claim {
        self.edited(|f| f.mode(Stance::Wants(holder)))
    }

    /// True when the frame behind the claim is one the verb allows (every role it fills is a role
    /// the verb takes).
    pub fn valid(&self) -> bool {
        self.view.valid()
    }

    /// The text of the reading, one line of ids (`Gist::spell`); the pins print it.
    pub fn spell_view(&self) -> String {
        self.view.spell()
    }
}

fn wide_root_ev(m: &Message) -> Option<(lingua::mcl::Concept, &[(lingua::mcl::Role, lingua::mcl::NodeId)])> {
    use lingua::mcl::Node;
    let idx = match m.nodes.first()? {
        Node::Ev { .. } => 0,
        Node::Op { args, .. } => {
            args.iter().rev().map(|id| id.0 as usize).find(|&i| matches!(m.nodes.get(i), Some(Node::Ev { .. })))?
        }
        _ => return None,
    };
    match m.nodes.get(idx)? {
        Node::Ev { concept, roles, .. } => Some((*concept, roles.as_slice())),
        _ => None,
    }
}

fn wide_answered_by(qm: &Message, f: &Claim) -> bool {
    use lingua::mcl::{Act as MclAct, Ent, Node};
    if !f.asserts() {
        return false;
    }
    let ans = &f.msg;
    let (Some((qc, qroles)), Some((ac, aroles))) = (wide_root_ev(qm), wide_root_ev(ans)) else {
        return false;
    };
    if qc != ac {
        return false;
    }
    if qm.act == MclAct::AskWh {
        let Some((asked_role, _)) = qroles
            .iter()
            .find(|(_, id)| matches!(qm.nodes.get(id.0 as usize), Some(Node::En(Ent::Asked))))
        else {
            return false;
        };
        let Some((_, aid)) = aroles.iter().find(|(r, _)| r == asked_role) else {
            return false;
        };
        !matches!(ans.nodes.get(aid.0 as usize), Some(Node::En(Ent::Asked | Ent::Unknown)) | None)
    } else {
        qm.act == MclAct::AskIf
    }
}

/// The builders of `world::social` as claims.
pub mod build {
    use super::Claim;
    use kernel::{PersonId, PlaceId};
    use lingua::mcl::gist::{Gist, Moment, Site};
    use world::social;
    use world::{Feeling, Stuff, Who};

    /// A deed of a person: `verb` done by `who` to `to`, with a thing, at a place on a day.
    pub fn deed(verb: &'static str, who: PersonId, to: Who, thing: Stuff, place: PlaceId, day: u32) -> Claim {
        Claim::from_gist(&Gist::new(verb).agent(Who::Person(who)).patient(to).thing(thing).at(Site::At(place)).on(Moment::Day(day)))
    }

    /// `who` feels a feeling toward another person.
    pub fn feels(who: PersonId, feeling: Feeling, toward: PersonId) -> Claim {
        Claim::of(&social::feels_message(who, feeling, toward))
    }

    /// The question "how does `who` feel about `toward`?".
    pub fn asks_feeling(who: PersonId, toward: PersonId) -> Claim {
        Claim::of(&social::asks_feeling_message(who, toward))
    }

    /// `who` owes `to` a sum of coins.
    pub fn owes(who: PersonId, to: PersonId, coins: u16) -> Claim {
        Claim::of(&social::owes_message(who, to, coins))
    }

    /// An incident of a code at a place on a day.
    pub fn incident(what: u8, place: PlaceId, day: u32) -> Claim {
        Claim::of(&social::incident_message(what, place, day))
    }
}
