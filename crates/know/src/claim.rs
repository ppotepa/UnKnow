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
use lingua::mcl::{Ent, Message, Node, Role};
use std::cmp::Ordering;
use std::hash::{Hash, Hasher};
use world::About;
mod compare;
use compare::{beyond_message, with_role};
mod encoding;
mod order;
use order::order_key;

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

    /// True for what does not wear away with age: what lies beyond the town, and the public facts of a
    /// townsman (where they work and live, what they sell, their trade and their kin).
    pub fn lasting(&self) -> bool {
        self.beyond() || self.townsfact()
    }

    fn townsfact(&self) -> bool {
        if !self.is_fact() || !self.view.is_absent(Facet::Time) {
            return false;
        }
        let Some(Node::Ev { roles, .. }) = self.msg.nodes.first() else { return false };
        let ent = |role: Role| roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| match self.msg.nodes.get(usize::from(id.0)) {
            Some(Node::En(e)) => Some(e),
            _ => None,
        });
        match self.view.verb {
            "Labour" | "Live" | "Sell" => matches!(ent(Role::Agent), Some(Ent::Person(_))),
            "Be" => {
                matches!(ent(Role::Theme), Some(Ent::Person(_)))
                    && match ent(Role::Quality) {
                        Some(Ent::Desc { of, .. }) => of.is_some() || ent(Role::Place).is_some(),
                        _ => false,
                    }
            }
            _ => false,
        }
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
}

/// A claim is shown as its reading, as the record it replaced was: the pins of the town print
/// reports and requests with `{:?}`.
impl std::fmt::Debug for Claim {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.view, f)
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
