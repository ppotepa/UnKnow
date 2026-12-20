//! Duties: what one person has bound themselves to toward another in talk (docs/lingua.md#contracts-of-reading). A promise makes
//! a duty; it ends as done, broken or void. Reservations and pacts stay in `commitment.rs`, and a reward is paid only
//! by the request book (`request.rs`).

use kernel::{GameTime, Hash64, PersonId, Unit};
use know::claim::Claim;
use lingua::mcl::{Act, Attrs, Certainty, Ent, Message, Modality, Node, Role, Source, Tense};

/// The least certainty, in percent, at which what the creditor holds settles a duty as done.
const SETTLED_PERCENT: u8 = 60;

/// How a duty stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DutyStatus {
    Open,
    Done,
    Broken,
    Void,
}

/// One thing `debtor` is bound to toward `creditor`. People in the messages are world ids.
#[derive(Clone, Debug, PartialEq)]
pub struct Duty {
    pub id: u32,
    pub debtor: PersonId,
    pub creditor: PersonId,
    /// What must come about.
    pub content: Message,
    /// What must come about first ("when you kill the boar").
    pub condition: Option<Message>,
    /// The last day it can be kept on (zero-based).
    pub due_day: Option<u32>,
    pub status: DutyStatus,
    pub made: GameTime,
    /// The posted request it belongs to.
    pub request: Option<u32>,
}

/// The most duties kept; the oldest closed one goes first, then the oldest.
pub const MAX_DUTIES: usize = 64;

/// The duties of the town, oldest first.
#[derive(Clone, Debug, Default)]
pub struct Duties {
    list: Vec<Duty>,
    /// The id the next duty gets: ids count up and stay unique after a duty is dropped.
    next: u32,
}

/// A message as said, with the speaker and the addressee (in the header and in the nodes) given as the world's people.
pub(crate) fn bound(m: &Message, speaker: PersonId, listener: PersonId) -> Message {
    let mut m = m.clone();
    m.speaker = Ent::Person(speaker.0);
    m.addressee = Ent::Person(listener.0);
    for node in &mut m.nodes {
        if let Node::En(e) = node {
            match e {
                Ent::Speaker => *e = Ent::Person(speaker.0),
                Ent::Addressee => *e = Ent::Person(listener.0),
                _ => {}
            }
        }
    }
    m
}

/// The entity that does the root event of a message.
fn agent_of(m: &Message) -> Option<&Ent> {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let (_, id) = roles.iter().find(|(r, _)| *r == Role::Agent)?;
    match m.nodes.get(usize::from(id.0))? {
        Node::En(e) => Some(e),
        _ => None,
    }
}

/// The deed a duty names as a claim of what happened (`claims::does` compares those): a plain statement of fact.
fn deed_of(content: &Message) -> Option<Claim> {
    let mut m = content.clone();
    m.act = Act::Assert;
    m.certainty = Certainty::Sure;
    m.source = Source::None;
    m.speaker = Ent::Speaker;
    m.addressee = Ent::Addressee;
    if let Some(Node::Ev { attrs, .. }) = m.nodes.first_mut() {
        *attrs = Attrs::NONE;
    }
    Claim::try_from_message_wide(&m).ok()
}

/// Whether what is held is the deed a duty names: `claims::does`, and when the deed names a thing, the same kind of thing
/// (never the amount). Bringing and giving to the same person are one deed, as the world records a delivery as a gift.
fn same_deed(held: &Claim, deed: &Claim) -> bool {
    let (h, d) = (held.gist(), deed.gist());
    if d.thing != world::Stuff::None && h.thing != d.thing {
        return false;
    }
    if h.verb != d.verb && matches!(h.verb, "Bring" | "Give") && matches!(d.verb, "Bring" | "Give") {
        return h.patient == d.patient && h.agent == d.agent && h.mode == world::Stance::Fact;
    }
    crate::claims::does(held, deed)
}

impl Duties {
    /// Everything kept, oldest first.
    pub fn all(&self) -> &[Duty] {
        &self.list
    }

    /// Nothing is kept.
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// A duty made by a line the speaker said to the listener: "I will bring you bread.", "I will kill the boar." The
    /// message is as the reader gave it (`Ent::Speaker`, `Ent::Addressee`); the duty holds it with the world's people.
    /// Only a plain promise binds: the act `Promise`, or a statement in the future that the speaker does themselves,
    /// not negative, no wish or ability in it and no condition over it. The same content between the same two, still
    /// open, makes no second duty: the old id is given. The last day is the one the line names, if it names one.
    pub fn promised(&mut self, speaker: PersonId, listener: PersonId, m: &Message, now: GameTime) -> Option<u32> {
        let Some(Node::Ev { attrs, .. }) = m.nodes.first() else { return None };
        if attrs.negative || !matches!(attrs.modality, Modality::None | Modality::Intend) {
            return None;
        }
        match m.act {
            Act::Promise => {}
            Act::Assert if matches!(attrs.tense, Some((Tense::Future, _))) => {}
            _ => return None,
        }
        let content = bound(m, speaker, listener);
        if agent_of(&content) != Some(&Ent::Person(speaker.0)) {
            return None;
        }
        let today = now.day() as u32;
        let due = match attrs.tense {
            Some((Tense::Future, Some(days))) if days >= 0 => Some(today + days as u32),
            _ => None,
        };
        Some(self.owe(speaker, listener, content, None, due, None, now))
    }

    /// A duty of `debtor` to `creditor`, with what must come about first (a request's deed before its payment), the last
    /// day and the request it belongs to. The same open duty between the same two is not made twice: its id is given.
    #[allow(clippy::too_many_arguments)]
    pub fn owe(&mut self, debtor: PersonId, creditor: PersonId, content: Message, condition: Option<Message>, due_day: Option<u32>,
        request: Option<u32>, now: GameTime) -> u32 {
        if let Some(old) = self.list.iter().find(|d| d.status == DutyStatus::Open && d.debtor == debtor && d.creditor == creditor
            && d.content == content && d.condition == condition) {
            return old.id;
        }
        if self.list.len() >= MAX_DUTIES {
            let at = self.list.iter().position(|d| d.status != DutyStatus::Open).unwrap_or(0);
            self.list.remove(at);
        }
        let id = self.next;
        self.next += 1;
        self.list.push(Duty { id, debtor, creditor, content, condition, due_day, status: DutyStatus::Open, made: now, request });
        id
    }

    /// Settles the open duties: one whose deed the creditor holds as done, at 60 percent or more, is `Done`; one whose
    /// last day has passed is `Broken`. A duty that waits on a condition, and one whose content is no deed the town can
    /// judge, is never done by itself (a request's duties follow the request book, `follow`); with no last day it stays
    /// open. Gives the ids of the duties closed.
    pub fn settle(&mut self, minds: &know::Minds, today: u32) -> Vec<u32> {
        let enough = Unit::from_percent(SETTLED_PERCENT).0;
        let mut closed = Vec::new();
        for d in self.list.iter_mut().filter(|d| d.status == DutyStatus::Open) {
            let made = d.made;
            let done = d.condition.is_none() && deed_of(&d.content).is_some_and(|deed| {
                minds.held_of(d.creditor).iter().any(|h| h.confidence.0 >= enough && h.evidence != world::Evidence::Opinion && h.acquired >= made && same_deed(&h.claim, &deed))
            });
            if done {
                d.status = DutyStatus::Done;
                closed.push(d.id);
            } else if d.due_day.is_some_and(|due| due < today) {
                d.status = DutyStatus::Broken;
                closed.push(d.id);
            }
        }
        closed
    }

    /// Closes the open duties that belong to a request as `verdict` says (the request book knows whether it was done, lapsed
    /// or given up); `None` leaves a duty open. Gives the ids closed.
    pub fn follow(&mut self, verdict: impl Fn(&Duty) -> Option<DutyStatus>) -> Vec<u32> {
        let mut closed = Vec::new();
        for d in self.list.iter_mut().filter(|d| d.status == DutyStatus::Open && d.request.is_some()) {
            if let Some(status) = verdict(d).filter(|s| *s != DutyStatus::Open) {
                d.status = status;
                closed.push(d.id);
            }
        }
        closed
    }

    /// The duties in the hash: nothing at all when there are none.
    pub fn hash_into(&self, h: &mut Hash64) {
        if self.list.is_empty() {
            return;
        }
        h.u8(0xD7).u64(self.list.len() as u64).u32(self.next);
        for d in &self.list {
            h.u32(d.id).u32(d.debtor.0).u32(d.creditor.0).u64(d.content.fingerprint()).u8(d.status as u8);
            h.u64(d.condition.as_ref().map_or(0, Message::fingerprint));
            h.u32(d.due_day.unwrap_or(u32::MAX)).u64(d.made.0).u32(d.request.unwrap_or(u32::MAX));
        }
    }

    /// The open duties between two people, either way, oldest first.
    pub fn between(&self, a: PersonId, b: PersonId) -> Vec<&Duty> {
        self.list.iter().filter(|d| d.status == DutyStatus::Open
            && ((d.debtor == a && d.creditor == b) || (d.debtor == b && d.creditor == a))).collect()
    }

    /// The open duties of one person, oldest first.
    pub fn of(&self, debtor: PersonId) -> Vec<&Duty> {
        self.list.iter().filter(|d| d.status == DutyStatus::Open && d.debtor == debtor).collect()
    }
}
