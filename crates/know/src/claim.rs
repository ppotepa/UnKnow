//! A claim: one event meant, as an MCL message with the frame it came from kept as its view
//! (docs/lingua.md 13.1, step 3S1c). Not yet used by the rest of `know`.
//!
//! Since step 4L1a the claim is its message: equality, the hash bytes and the saved token come
//! from the message's canonical form. The order is a key computed from the message that
//! reproduces the frame's old order (verb, then agent, patient, thing, place, time, mode), so that
//! every place that takes "the first" of a sorted set chooses as it did; a canonical order of
//! MCL's own is a later packet. `covers`, `merge`, `contradicts` and `blur` run on the message
//! through `lingua` and are proven equal to the frame's by `tests/claim_diff.rs`. A claim that is
//! not `exact` (a question about a role it also fills, or a time `About` more than 65,535 days)
//! falls back to the view's `Frame` method for those four, so it is equal by construction. The
//! view is still read by the callers; it goes at 4L1h.
use kernel::{Hash64, PersonId};
use lingua::mcl::frame_blur::blur_role;
use lingua::mcl::frame_conv::{from_frame, to_frame};
use lingua::mcl::frame_rules::contradicts_as_frame;
use lingua::mcl::token_v1;
use lingua::mcl::Message;
use std::cmp::Ordering;
use std::hash::{Hash, Hasher};
use world::{About, Frame, Mode, Ref, Role, Thing, Verb, When, Where};

/// The width of the order key: a leading byte, then verb (1), agent (5), patient (5), thing (3),
/// place (5), time (5) and mode (6).
const KEY: usize = 31;

/// One event meant. Eq and Hash go by the message's canonical bytes, Ord by the key of them.
#[derive(Clone)]
pub struct Claim {
    msg: Message,
    view: Frame,
    exact: bool,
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

fn put_ref(key: &mut [u8; KEY], at: &mut usize, r: Ref) {
    let (tag, p) = match r {
        Ref::Unknown => (0, 0),
        Ref::Someone => (1, 0),
        Ref::Kind(k) => (2, u32::from(k)),
        Ref::Person(p) => (3, p.0),
        Ref::Beast(b) => (4, u32::from(b)),
        Ref::Town => (5, 0),
        Ref::SomeBeast => (6, 0),
        Ref::Unspecified => (7, 0),
    };
    put(key, at, tag, p, 4);
}

/// The order key: what the claim's frame sorts by, as bytes.
fn order_key(f: &Frame) -> [u8; KEY] {
    let mut key = [0u8; KEY];
    let mut at = 1;
    key[at] = f.verb as u8;
    at += 1;
    put_ref(&mut key, &mut at, f.agent);
    put_ref(&mut key, &mut at, f.patient);
    let (tag, p, w) = match f.thing {
        Thing::None => (0, 0, 2),
        Thing::Item(k) => (1, u32::from(k), 2),
        Thing::Coins(n) => (2, u32::from(n), 2),
        Thing::Fields => (3, 0, 2),
        Thing::Stores => (4, 0, 2),
        Thing::Help => (5, 0, 2),
        Thing::Work => (6, 0, 2),
        Thing::Feeling(k) => (7, u32::from(k), 2),
    };
    put(&mut key, &mut at, tag, p, w);
    let (tag, p) = match f.place {
        Where::Unknown => (0, 0),
        Where::Outside => (1, 0),
        Where::InTown => (2, 0),
        Where::Wild(n) => (3, u32::from(n)),
        Where::Near(p) => (4, p.0),
        Where::At(p) => (5, p.0),
    };
    put(&mut key, &mut at, tag, p, 4);
    let (tag, p) = match f.time {
        When::Unknown => (0, 0),
        When::LongAgo => (1, 0),
        When::Lately => (2, 0),
        When::About(d) => (3, d),
        When::Day(d) => (4, d),
    };
    put(&mut key, &mut at, tag, p, 4);
    match f.mode {
        Mode::Fact => key[at] = 0,
        Mode::Not => key[at] = 1,
        Mode::Maybe => key[at] = 2,
        Mode::Wants(r) => {
            key[at] = 3;
            at += 1;
            put_ref(&mut key, &mut at, r);
        }
        Mode::Asks(role) => {
            key[at] = 4;
            key[at + 1] = role as u8;
        }
        Mode::AsksIf => key[at] = 5,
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
    /// The claim of a frame; total.
    pub fn from_frame(f: &Frame) -> Claim {
        let msg = from_frame(f);
        let read = to_frame(&msg);
        let exact = read == Ok(*f);
        Claim::build(msg, *f, exact)
    }

    /// Every claim is made here: the message's bytes and the order key are taken once.
    fn build(msg: Message, view: Frame, exact: bool) -> Claim {
        let canon = msg.to_bytes().into_boxed_slice();
        // The key is the view's, not what the message reads as: an inexact claim (a question
        // naming the role it asks) sorts as its frame did, not as the frame with that role empty.
        Claim { msg, view, exact, canon, key: order_key(&view) }
    }

    fn of_message(msg: Message, view: Frame) -> Claim {
        Claim::build(msg, view, true)
    }

    /// The claim of a message, only when a frame can hold it; else the reasons `to_frame` gives
    /// (`source`, `attribute`, `certainty`, `act`, ...).
    pub fn try_from_message(m: &Message) -> Result<Claim, Vec<&'static str>> {
        let view = to_frame(m)?;
        Ok(Claim::of_message(m.clone(), view))
    }

    pub fn view(&self) -> &Frame {
        &self.view
    }

    pub fn message(&self) -> &Message {
        &self.msg
    }

    /// True when the message gives the view back.
    pub fn exact(&self) -> bool {
        self.exact
    }

    /// True when `o` says the same with equal or less detail, in the same mode.
    pub fn covers(&self, o: &Claim) -> bool {
        if self.view.verb != o.view.verb || self.view.mode != o.view.mode {
            return false;
        }
        if self.exact && o.exact {
            self.msg.covers(&o.msg)
        } else {
            self.view.covers(&o.view)
        }
    }

    /// Two compatible claims make one fuller claim; None where `Frame::merge` is None.
    pub fn merge(&self, o: &Claim) -> Option<Claim> {
        if !(self.exact && o.exact) {
            return self.view.merge(&o.view).map(|f| Claim::from_frame(&f));
        }
        let msg = self.msg.merge(&o.msg)?;
        let view = to_frame(&msg).ok()?;
        Some(Claim::of_message(msg, view))
    }

    /// True when the two cannot both be so, by the frame's rule.
    pub fn contradicts(&self, o: &Claim) -> bool {
        if self.exact && o.exact {
            contradicts_as_frame(&self.msg, &o.msg)
        } else {
            self.view.contradicts(&o.view)
        }
    }

    /// The claim with one role blurred one rung.
    pub fn blur(&self, role: Role, kind_of: &dyn Fn(PersonId) -> u8, today: u32) -> Claim {
        if self.exact {
            let msg = blur_role(&self.msg, role, kind_of, today);
            if let Ok(view) = to_frame(&msg) {
                return Claim::of_message(msg, view);
            }
        }
        Claim::from_frame(&self.view.blur(role, kind_of, today))
    }

    /// How much is still known, by the view.
    pub fn specificity(&self) -> u8 {
        self.view.specificity()
    }

    /// The message's canonical bytes.
    pub fn hash_into(&self, h: &mut Hash64) {
        h.u32(self.canon.len() as u32).bytes(&self.canon);
    }

    /// The token, version 2: the message's text in hex. A claim that is not exact (a question about a
    /// role it also fills) carries after a `~` the frame's token of its view, so that a record of it
    /// replays as it was made while the view still exists (the message alone cannot hold the role);
    /// the part after the `~` goes with the view at 4L1h. A frame's token (version 1) is still read.
    pub fn encode(&self) -> String {
        if self.exact {
            hex(&self.msg.spell())
        } else {
            format!("{}~{}", hex(&self.msg.spell()), self.view.encode())
        }
    }

    /// The claim of a token of version 2, or of version 1 through the legacy reader; none for
    /// anything that is not canonical.
    pub fn decode(token: &str) -> Option<Claim> {
        if let Some((a, b)) = token.split_once('~') {
            let text = unhex(a)?;
            let frame = Frame::decode(b)?;
            let claim = Claim::from_frame(&frame);
            return (!claim.exact && claim.msg.spell() == text && Message::parse(&text).is_ok()).then_some(claim);
        }
        let text = unhex(token)?;
        let msg = if text.starts_with("mcl1") {
            let m = Message::parse(&text).ok()?;
            if m.spell() != text {
                return None;
            }
            m
        } else {
            // Version 1: the legacy reader gives the message; the frame it held is kept as the view
            // (while the view exists), so a record of an inexact claim replays as it was made.
            let msg = token_v1::decode(token)?;
            let claim = Claim::from_frame(&Frame::decode(token)?);
            return (claim.msg == msg).then_some(claim);
        };
        Claim::try_from_message(&msg).ok()
    }

    /// The token of version 1, for the readers of a legacy line that must write back what they read.
    pub fn encode_v1(&self) -> String {
        self.view.encode()
    }
}

/// A claim is shown as its view, as the frame was, until the view goes (4L1h): the pins of the
/// town print reports and requests with `{:?}`.
impl std::fmt::Debug for Claim {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.view, f)
    }
}

impl PartialEq for Claim {
    fn eq(&self, o: &Claim) -> bool {
        // The key is part of equality so that equal claims compare Equal: two frames that share one
        // message (an inexact question) stay two claims, as they were, and Hash (canon only) agrees.
        self.canon == o.canon && self.key == o.key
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

// What the rest of `know` asks of a claim's view, answered here, so that no other shipped file
// of the crate names the frame or its parts (docs/lingua.md 13.9, step 4L1h1). At 4L1h3 these
// read the message; their callers do not change.
impl Claim {
    /// The bytes the frame hashed as, which two hash sites still write (the circle's turns in
    /// `talk` and the town's rumours in `overmind`): the state hashes of every recorded run have
    /// them. They move with the view at 4L1h3, with a re-record.
    pub fn hash_view_into(&self, h: &mut Hash64) {
        self.view.hash_into(h);
    }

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
        matches!(self.view.place, Where::At(_))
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
        self.view.verb == Verb::Feel && self.view.doer() == Some(who)
    }

    /// False only when no rule of covering or clashing can hold between the two: both need the
    /// same verb, except the rival incidents, and every rival rule needs two facts.
    pub fn may_meet(&self, o: &Claim) -> bool {
        let incident = |v: Verb| matches!(v, Verb::Fright | Verb::Quarrel | Verb::Steal | Verb::Ruin);
        let (h, t) = (&self.view, &o.view);
        h.verb == t.verb || (h.mode == Mode::Fact && t.mode == Mode::Fact && incident(h.verb) && incident(t.verb))
    }

    /// True when the claim is stated as so (not denied, wanted, doubted or asked).
    pub fn is_fact(&self) -> bool {
        self.view.mode == Mode::Fact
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
        for r in Role::ALL {
            if a.is_absent(r) || b.is_absent(r) {
                continue;
            }
            let same = match r {
                Role::Agent => a.agent == b.agent,
                Role::Patient => a.patient == b.patient,
                Role::Thing => a.thing == b.thing,
                Role::Place => a.place == b.place,
                Role::Time => a.time == b.time,
            };
            n += i32::from(same);
        }
        n
    }

    /// True when the role says something.
    pub fn role_stated(&self, role: Role) -> bool {
        let blank = Frame::new(self.view.verb);
        with_role(blank, &self.view, role) != blank
    }

    /// True when both hold the same value in the role.
    pub fn role_same(&self, o: &Claim, role: Role) -> bool {
        with_role(self.view, &o.view, role) == self.view
    }

    /// This claim with the role of `from` in place of its own.
    pub fn with_role_of(&self, from: &Claim, role: Role) -> Claim {
        Claim::from_frame(&with_role(self.view, &from.view, role))
    }

    /// This claim with the role left empty.
    pub fn without_role(&self, role: Role) -> Claim {
        Claim::from_frame(&with_role(self.view, &Frame::new(self.view.verb), role))
    }

    /// A claim of the same verb and mode that keeps this one's role and nothing else.
    pub fn only_role(&self, role: Role) -> Claim {
        Claim::from_frame(&with_role(Frame::new(self.view.verb).mode(self.view.mode), &self.view, role))
    }

    /// This claim read as a fact (the mode set to fact).
    pub fn as_if_stated_like(&self, o: &Claim) -> Claim {
        let mut same = self.view;
        same.mode = o.view.mode;
        Claim::from_frame(&same)
    }

    /// The place of the claim, when it is a place and not a general word.
    pub fn spot(&self) -> Option<kernel::PlaceId> {
        self.view.spot()
    }

    /// The lie told by `liar` to `listener`, on `day`, at the claim's place when it has one.
    pub fn lie_told(&self, liar: PersonId, listener: PersonId, day: u32) -> Claim {
        let place = self.view.spot().map_or(Where::Unknown, Where::At);
        Claim::from_frame(&Frame::new(Verb::Lie).agent(Ref::Person(liar)).patient(Ref::Person(listener)).at(place).on(When::Day(day)))
    }

    /// Two claims are rivals of the game's own kind (not the frame's rule): of one exact victim on
    /// one day, two exact doers or two places of the same deed; a pleasant and an unpleasant
    /// feeling of one person toward another; two different incidents at one place on one day.
    pub fn rivals(&self, o: &Claim) -> bool {
        let (a, b) = (&self.view, &o.view);
        if a.mode != Mode::Fact || b.mode != Mode::Fact {
            return false;
        }
        rival_deeds(a, b) || rival_feelings(a, b) || rival_incidents(a, b)
    }

    /// True when a question `self` is answered by `f`: the asked role is stated by `f` and the
    /// rest of the question is covered (docs/lingua.md 13.1, step 3S1j).
    pub fn answered_by(&self, f: &Claim) -> bool {
        let (fv, qv) = (&f.view, &self.view);
        let asked = match qv.mode {
            Mode::Asks(role) => {
                if fv.is_absent(role) {
                    return false;
                }
                Some(role)
            }
            Mode::AsksIf => None,
            _ => return false,
        };
        // The question's other roles must be met; the asked role is open.
        let mut open = *qv;
        open.mode = fv.mode;
        if let Some(role) = asked {
            match role {
                Role::Agent => open.agent = Ref::Unknown,
                Role::Patient => open.patient = Ref::Unknown,
                Role::Thing => open.thing = Thing::None,
                Role::Place => open.place = Where::Unknown,
                Role::Time => open.time = When::Unknown,
            }
        }
        f.covers(&Claim::from_frame(&open))
    }

    /// True when `o` denies this one in other words: one holds, the other denies, and one covers
    /// the other once their modes are made alike.
    pub fn denied_in_other_words_by(&self, o: &Claim) -> bool {
        let (rv, cv) = (&self.view, &o.view);
        let opposed = matches!((rv.mode, cv.mode), (Mode::Fact, Mode::Not) | (Mode::Not, Mode::Fact));
        if !opposed || rv.verb != cv.verb {
            return false;
        }
        let same = o.as_if_stated_like(self);
        same.covers(self) || self.covers(&same)
    }

    /// True when every kind one names is the kind of the person the other names in that role.
    pub fn kinds_agree_by(&self, o: &Claim, kind_of: &dyn Fn(PersonId) -> u8) -> bool {
        let (a, b) = (&self.view, &o.view);
        let agree = |x: Ref, y: Ref| match (x, y) {
            (Ref::Person(p), Ref::Kind(k)) | (Ref::Kind(k), Ref::Person(p)) => kind_of(p) == k,
            _ => true,
        };
        agree(a.agent, b.agent) && agree(a.patient, b.patient)
    }
}

/// The role as a frame; for what is only compared.
fn with_role(mut f: Frame, from: &Frame, role: Role) -> Frame {
    match role {
        Role::Agent => f.agent = from.agent,
        Role::Patient => f.patient = from.patient,
        Role::Thing => f.thing = from.thing,
        Role::Place => f.place = from.place,
        Role::Time => f.time = from.time,
    }
    f
}

pub(crate) fn rival_deeds(a: &Frame, b: &Frame) -> bool {
    let victim = a.patient.is_exact() || a.patient == Ref::Town;
    let same = a.verb == b.verb && a.is_deed() && b.is_deed() && a.patient == b.patient && victim;
    let day = a.day().is_some() && a.day() == b.day();
    let doers = matches!((a.agent, b.agent), (Ref::Person(x), Ref::Person(y)) if x != y);
    let places = matches!((a.place, b.place), (Where::At(x), Where::At(y)) if x != y);
    same && day && (doers || places)
}

/// Two feelings of one person toward another are rivals only when one is
/// pleasant (liking, trust) and the other is not (contempt, fear). Two
/// pleasant feelings, or two unpleasant ones, can both be so.
pub(crate) fn rival_feelings(a: &Frame, b: &Frame) -> bool {
    a.is_feeling() && b.is_feeling() && a.agent == b.agent && a.patient == b.patient && a.agent.is_exact() && a.patient.is_exact() && pleasant(a.feeling()) != pleasant(b.feeling())
}

fn pleasant(f: Option<world::Feeling>) -> bool {
    matches!(f, Some(world::Feeling::Liking | world::Feeling::Trust))
}

/// An incident names no person: a fright, a quarrel, a theft or a ruin by a beast.
fn incident_like(f: &Frame) -> bool {
    matches!(f.verb, Verb::Fright | Verb::Quarrel | Verb::Steal | Verb::Ruin) && f.doer().is_none() && f.done_to().is_none()
}

pub(crate) fn rival_incidents(a: &Frame, b: &Frame) -> bool {
    let here = matches!(a.place, Where::At(_)) && a.place == b.place && a.day().is_some() && a.day() == b.day();
    incident_like(a) && incident_like(b) && here && (a.verb != b.verb || a.agent != b.agent)
}

/// Two frames that cannot both be so: the door for the callers that still hold frames (town's
/// review); the claims' rule is `contradicts_claims`.
pub fn contradicts(a: &Frame, b: &Frame) -> bool {
    crate::contradicts_claims(&Claim::from_frame(a), &Claim::from_frame(b))
}

impl crate::Minds {
    /// True when `held` says what `f` says with equal or more detail, and every
    /// kind `f` names is the kind of the person `held` names there (the frame door).
    pub fn fits(&self, held: &Frame, f: &Frame) -> bool {
        held.covers(f) && self.kinds_agree(&Claim::from_frame(held), &Claim::from_frame(f))
    }
}

// Claims made without a frame in the caller's hands: the builders the tests of the five crates use
// (docs/lingua.md 13.9, step 4L1h1). The deeds, feelings, incidents and debts come from the
// message builders of `world::social`; the edits of a claim's mode are the frame's own edits, made
// here, where the view is.
impl Claim {
    /// The claim of a message a `world::social` builder made.
    pub fn of(m: &Message) -> Claim {
        Claim::try_from_message(m).expect("a builder's message is one a frame holds")
    }

    /// The empty event of a verb: no one, nothing, nowhere, no time; a fact.
    pub fn event(verb: Verb) -> Claim {
        Claim::from_frame(&Frame::new(verb))
    }

    /// The claim after an edit of its frame: a role set, a place or time given, a mode changed.
    /// For tests and the doors; a message edit (`lingua::mcl::edit`) is the way where it can say it.
    pub fn edited(&self, f: impl FnOnce(Frame) -> Frame) -> Claim {
        Claim::from_frame(&f(self.view))
    }

    /// The claim denied, as its view says it: for a claim a message edit cannot hold whole.
    pub fn denial(&self) -> Claim {
        self.edited(|f| f.mode(Mode::Not))
    }

    /// The claim as one person's wish, as its view says it.
    pub fn wished_by(&self, who: PersonId) -> Claim {
        self.edited(|f| f.mode(Mode::Wants(Ref::Person(who))))
    }

    /// The deed that does this claim, done by `doer`: a fact, no place, no time.
    pub fn done_by(&self, doer: PersonId) -> Claim {
        self.edited(|f| Frame { agent: Ref::Person(doer), mode: Mode::Fact, place: Where::Unknown, time: When::Unknown, ..f })
    }

    /// The question one asks about this claim as its view says it: who did it when the doer is not
    /// a person or beast, else where, else whether it is so.
    pub fn question(&self) -> Claim {
        self.edited(|f| {
            if !matches!(f.agent, Ref::Person(_) | Ref::Beast(_)) {
                Frame { agent: Ref::Unknown, mode: Mode::Asks(Role::Agent), ..f }
            } else if !matches!(f.place, Where::At(_) | Where::Near(_) | Where::Wild(_)) && f.verb.takes(Role::Place) {
                Frame { place: Where::Unknown, mode: Mode::Asks(Role::Place), ..f }
            } else {
                f.mode(Mode::AsksIf)
            }
        })
    }

    /// This claim with one role set (a doer, one done to, a thing, a place, a time, a mode): the
    /// frame's setters, for tests, read as claims.
    pub fn agent(&self, r: Ref) -> Claim {
        self.edited(|f| f.agent(r))
    }

    pub fn patient(&self, r: Ref) -> Claim {
        self.edited(|f| f.patient(r))
    }

    pub fn thing(&self, t: Thing) -> Claim {
        self.edited(|f| f.thing(t))
    }

    pub fn at(&self, w: Where) -> Claim {
        self.edited(|f| f.at(w))
    }

    pub fn on(&self, t: When) -> Claim {
        self.edited(|f| f.on(t))
    }

    pub fn mode(&self, m: Mode) -> Claim {
        self.edited(|f| f.mode(m))
    }

    /// This claim denied.
    pub fn not(&self) -> Claim {
        self.edited(|f| f.mode(Mode::Not))
    }

    /// This claim as a doubt.
    pub fn maybe(&self) -> Claim {
        self.edited(|f| f.mode(Mode::Maybe))
    }

    /// This claim as a plain fact (what was asked or denied is stated).
    pub fn fact(&self) -> Claim {
        self.edited(|f| f.mode(Mode::Fact))
    }

    /// The question whether it is so.
    pub fn asks_if(&self) -> Claim {
        self.edited(|f| f.mode(Mode::AsksIf))
    }

    /// The question of one role.
    pub fn asks(&self, role: Role) -> Claim {
        self.edited(|f| f.mode(Mode::Asks(role)))
    }

    /// This claim as the wish of a holder.
    pub fn wanted_by(&self, holder: Ref) -> Claim {
        self.edited(|f| f.mode(Mode::Wants(holder)))
    }

    /// True when the frame behind the claim is one the verb allows (every role it fills is a role
    /// the verb takes).
    pub fn valid(&self) -> bool {
        self.view.valid()
    }

    /// The text of the view, one line of ids (`Frame::spell`); the pins print it.
    pub fn spell_view(&self) -> String {
        self.view.spell()
    }
}

/// The builders of `world::social` as claims.
pub mod build {
    use super::Claim;
    use kernel::{PersonId, PlaceId};
    use lingua::mcl::frame_conv::event_message;
    use world::social;
    use world::{Feeling, Ref, Thing, Verb};

    /// A deed of a person: `verb` done by `who` to `to`, with a thing, at a place on a day.
    pub fn deed(verb: Verb, who: PersonId, to: Ref, thing: Thing, place: PlaceId, day: u32) -> Claim {
        Claim::of(&event_message(verb, Ref::Person(who), to, thing, Some(place), Some(day), None))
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
