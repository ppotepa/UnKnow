//! What a resident waits to hear while the talk turns aside (packet P17, docs/lingua.md section 22).
//!
//! The anchor of a talk says what the last reply left to point back at, and the next reply replaces it. A
//! resident that asked "What are you offering?" and was then asked the way to the inn still waits for the
//! goods. One such question is kept beside the anchor. It is a hint for reading a short answer: it holds no
//! price, renews no offer and lets nobody act.

use kernel::GameTime;
use lingua::mcl::{legend, Act, Certainty, Ent, Message, Node, Role, Source};

use super::interpret::Anchor;

/// The most open questions kept for a talk.
pub(super) const MAX_OPEN: usize = 3;

/// A question of the resident's own that waits for its answer: the message asked, the role it asks for and when.
#[derive(Clone, Debug)]
pub(super) struct Open {
    pub asked: Message,
    pub role: Role,
    pub at: GameTime,
}

/// What a fragment of an answer is, for the role it can fill: a person (a name, or one of the people), a time word, a
/// thing, a place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Class {
    Person,
    Time,
    Thing,
    Place,
}

impl Open {
    /// The open question in a message the resident said: a question for exactly one role. `None` for any other line.
    pub(super) fn of(m: &Message, now: GameTime) -> Option<Open> {
        if m.act != Act::AskWh {
            return None;
        }
        let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
        let role = roles.iter().find(|(_, id)| matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Asked)))).map(|(r, _)| *r)?;
        Some(Open { asked: m.clone(), role, at: now })
    }

    /// Whether a fragment of this class can answer the question.
    fn fits(&self, class: Class) -> bool {
        matches!(
            (class, self.role),
            (Class::Person, Role::Agent | Role::Patient | Role::Recipient)
                | (Class::Time, Role::Time)
                | (Class::Thing, Role::Theme)
                | (Class::Place, Role::Place)
        )
    }
}

/// Keeps a question, at most `MAX_OPEN`: the oldest goes first, and the same question asked again replaces itself.
pub(super) fn push(opens: &mut Vec<Open>, open: Open) {
    opens.retain(|o| o.role != open.role || o.asked != open.asked);
    if opens.len() >= MAX_OPEN {
        opens.remove(0);
    }
    opens.push(open);
}

/// The class of the entity a fragment names.
fn class_of(e: &Ent) -> Option<Class> {
    match e {
        Ent::Person(_) | Ent::Name(_) => Some(Class::Person),
        Ent::Place(_) => Some(Class::Place),
        Ent::Thing(_) => Some(Class::Thing),
        Ent::Desc { concept, .. } => Some(match legend::name_of(*concept) {
            "Today" | "Tomorrow" | "Yesterday" | "Tonight" | "Morning" | "Evening" | "Night" | "Day" => Class::Time,
            "Person" | "Man" | "Woman" => Class::Person,
            _ => Class::Thing,
        }),
        _ => None,
    }
}

/// A fragment that is a noun group, a name or a time word and nothing else ("Tom", "Tomorrow", "A fish") is bound to the
/// newest open question whose role fits its class: the full message, as the one asked says it, with the role filled. The
/// question is taken off. `None` when the message is not such a fragment, nothing open fits, or the result is not valid.
pub(super) fn bind(opens: &mut Vec<Open>, fragment: &Message, now: GameTime) -> Option<Message> {
    opens.retain(|o| now.since(o.at) <= WAITS);
    let [Node::En(filler)] = fragment.nodes.as_slice() else { return None };
    let class = class_of(filler)?;
    let at = opens.iter().rposition(|o| o.fits(class))?;
    let open = opens.remove(at);
    let mut m = open.asked;
    let mut filler = filler.clone();
    if let Ent::Name(k) = filler {
        let name = fragment.names.get(usize::from(k))?.clone();
        let index = match m.names.iter().position(|n| *n == name) {
            Some(i) => i,
            None => {
                m.names.push(name);
                m.names.len() - 1
            }
        };
        filler = Ent::Name(u8::try_from(index).ok()?);
    }
    // The answer is said by the one who was asked: the two change places.
    for node in &mut m.nodes {
        if let Node::En(e) = node {
            match e {
                Ent::Speaker => *e = Ent::Addressee,
                Ent::Addressee => *e = Ent::Speaker,
                _ => {}
            }
        }
    }
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let id = roles.iter().find(|(r, _)| *r == open.role).map(|(_, id)| *id)?;
    m.nodes[usize::from(id.0)] = Node::En(filler);
    (m.act, m.certainty, m.source) = (Act::Assert, Certainty::Sure, Source::None);
    (m.speaker, m.addressee) = (Ent::Speaker, Ent::Addressee);
    m.validate().ok()?;
    Some(m)
}

/// Replies on something else after which the resident no longer waits.
const ASIDES: u8 = 2;
/// How long it waits (seconds), also when nobody spoke in between.
const WAITS: u64 = 5 * GameTime::MINUTE;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Suspended {
    pub anchor: Anchor,
    /// When the talk turned aside.
    pub at: GameTime,
    pub asides: u8,
}

/// Anchors that leave the resident waiting for the visitor's goods, their number or their price.
fn waits(a: Anchor) -> bool {
    matches!(a, Anchor::Offering | Anchor::Buyer { interested: true, .. })
}

/// Anchors of the same business: what they say about goods stands in place of what was asked before.
pub(super) fn trades(a: Anchor) -> bool {
    matches!(a, Anchor::Offering | Anchor::Buyer { .. } | Anchor::Price { .. } | Anchor::NoStock { .. } | Anchor::NoWares | Anchor::Loan { .. })
}

impl Suspended {
    /// What is waited for once a reply was delivered and the anchor of the talk went from `before` to `after`.
    /// `settled`: the visitor turned the goods down or took its leave.
    pub(super) fn after(last: Option<Self>, before: Anchor, after: Anchor, settled: bool, now: GameTime) -> Option<Self> {
        if settled || trades(after) {
            return None;
        }
        let row = if waits(before) { Some(Self { anchor: before, at: now, asides: 0 }) } else { last };
        row.map(|s| Self { asides: s.asides + 1, ..s }).filter(|s| s.asides <= ASIDES)
    }

    /// The question a short answer about goods goes back to, when nothing nearer is about goods.
    pub(super) fn resumes(last: Option<Self>, nearest: Anchor, now: GameTime) -> Option<Anchor> {
        last.filter(|s| !trades(nearest) && now.since(s.at) <= WAITS).map(|s| s.anchor)
    }
}
