//! Building and editing a message without a frame (docs/lingua.md 13.4 and 13.9, step 4L1e).
//!
//! The town made its claims as frame expressions (`Frame::new(Verb::Need).agent(..).at(..)`) and
//! edited them as frames (`Frame { agent: .., ..f }`, `f.mode(Mode::Wants(..))`). These are the
//! same acts on a message: [`event`] is the empty event of a concept, [`with_role`],
//! [`without_role`] and [`ask_role`] edit one role, [`as_fact`], [`as_not`], [`wanted_by`] and
//! [`as_asks_if`] set what the message is (the frame's mode). Every function gives the canonical
//! message.
//!
//! The roles are MCL's (`Agent`, `Recipient`, `Theme`, ...); which one a frame's patient or thing
//! rides in depends on the concept, and the caller names it. A role the concept does not take is
//! left out, as the frame leaves it out. A role a question asks for holds `asked` whatever was
//! there, and a role set on it stays `asked` (the frame's mode wins).

use super::codes::{coded, counted, plain, ANIMALS, FEELINGS, ITEMS, TRADES};
use super::ladder::cn;
use super::*;

/// A value for a role: nothing (the role is left out), a node, or a place described as near another.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Val {
    /// No value: the role is left out (and is `unknown` where the concept needs it).
    Absent,
    /// An entity or a number.
    Node(Node),
    /// A place described as near the place of this id.
    Near(u32),
}

/// A person.
pub fn person(id: u32) -> Val {
    Val::Node(Node::En(Ent::Person(id)))
}
/// A place.
pub fn place(id: u32) -> Val {
    Val::Node(Node::En(Ent::Place(id)))
}
/// A day, counted from the first.
pub fn day(n: u32) -> Val {
    Val::Node(Node::Nu { n, coins: false })
}
/// A sum of coins.
pub fn coins(n: u16) -> Val {
    Val::Node(Node::Nu { n: u32::from(n), coins: true })
}
/// An animal of a code: the four of the table, else a boar counted by the code.
pub fn beast(code: u8) -> Val {
    Val::Node(Node::En(coded(&ANIMALS, code, "Boar")))
}
/// An animal not told which: a boar counted 0.
pub fn some_beast() -> Val {
    Val::Node(Node::En(counted("Boar", 0)))
}
/// A kind of person by a trade code.
pub fn kind(code: u8) -> Val {
    Val::Node(Node::En(coded(&TRADES, code, "Person")))
}
/// An item of a code.
pub fn item(code: u8) -> Val {
    Val::Node(Node::En(coded(&ITEMS, code, "Thing")))
}
/// A feeling of a code.
pub fn feeling(code: u8) -> Val {
    Val::Node(Node::En(coded(&FEELINGS, code, "Joy")))
}
/// A thing of a legend name, described bare: "Help", "Stores", "Field", "Work", "Town", "Person" (someone), "Thing".
pub fn bare(name: &str) -> Val {
    Val::Node(Node::En(plain(name)))
}
/// A place near the place of this id.
pub fn near(place: u32) -> Val {
    Val::Near(place)
}

/// The roles a concept takes, in the canonical order: what the frame's `Verb::takes` allows,
/// as the roles its patient and thing ride in (`frame_conv::verb_info`). A concept of none of
/// the twenty takes none.
fn takes(name: &str) -> &'static [Role] {
    use Role::{Agent as A, Place as L, Quality as Q, Recipient as R, Source as S, Theme as T, Time as M};
    const PATIENT: Role = Role::Patient;
    match name {
        "Attack" | "Hunt" | "Insult" | "Quarrel" | "Kill" | "Frighten" => &[A, PATIENT, L, M],
        "Aid" | "Lie" | "BreakPromise" => &[A, R, L, M],
        "Flee" => &[A, S, L, M],
        "Steal" | "Borrow" => &[A, T, S, L, M],
        "Give" | "Offer" => &[A, T, R, L, M],
        "Feel" => &[A, PATIENT, Q, L, M],
        "Trespass" | "Live" => &[A, L, M],
        "Ruin" | "Need" => &[A, T, L, M],
        "Owe" => &[A, T, R, M],
        _ => &[],
    }
}

/// The index of the event a message is about: the root, or the event a wish wraps.
fn event_at(m: &Message) -> Option<usize> {
    match m.nodes.first()? {
        Node::Ev { .. } => Some(0),
        Node::Op { op: Op::Wants, args } if args.len() == 2 => Some(args[1].0 as usize),
        _ => None,
    }
}

fn push(m: &mut Message, n: Node) -> NodeId {
    m.nodes.push(n);
    NodeId((m.nodes.len() - 1) as u8)
}

/// Gives each role the concept needs and nothing fills an `unknown` (the topic, a part not understood).
fn fill_needs(m: &mut Message, ev: usize) {
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.get(ev).cloned() else { return };
    let mut roles = roles;
    for alt in legend::signature(concept).needs {
        if !alt.iter().any(|r| roles.iter().any(|(k, _)| k == r)) {
            let r = alt[0];
            let id = if r == Role::Topic { push(m, Node::Nx { start: 0, len: 0 }) } else { push(m, Node::En(Ent::Unknown)) };
            roles.push((r, id));
        }
    }
    if let Node::Ev { roles: slot, .. } = &mut m.nodes[ev] {
        *slot = roles;
    }
}

fn roles_of(m: &mut Message, ev: usize) -> Option<&mut Vec<(Role, NodeId)>> {
    match m.nodes.get_mut(ev)? {
        Node::Ev { roles, .. } => Some(roles),
        _ => None,
    }
}

fn is_asked(m: &Message, id: NodeId) -> bool {
    matches!(m.nodes.get(id.0 as usize), Some(Node::En(Ent::Asked)))
}

/// The empty assertion of a concept: an Assert, sure, from the speaker to the addressee, with
/// each role the concept needs `unknown`. It is the message of `Frame::new(verb)` for the verb of
/// that concept.
pub fn event(concept: &str) -> Message {
    let mut m = Message {
        act: Act::Assert,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: Certainty::Sure,
        source: Source::None,
        nodes: vec![Node::Ev { concept: cn(concept), roles: Vec::new(), attrs: Attrs::NONE }],
        names: Vec::new(),
    };
    fill_needs(&mut m, 0);
    m.canonical()
}

/// The message with one role of its event set to a value. A value of [`Val::Absent`] leaves the
/// role out (see [`without_role`]); a role the concept does not take, or that holds `asked`, is
/// left as it is.
pub fn with_role(m: &Message, role: Role, v: &Val) -> Message {
    let mut m = m.clone();
    let Some(ev) = event_at(&m) else { return m };
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.get(ev) else { return m };
    if !takes(legend::name_of(*concept)).contains(&role) {
        return m.canonical();
    }
    if roles.iter().any(|(k, id)| *k == role && is_asked(&m, *id)) {
        return m.canonical();
    }
    let id = match v {
        Val::Absent => None,
        Val::Node(n) => Some(push(&mut m, n.clone())),
        Val::Near(p) => {
            let of = push(&mut m, Node::En(Ent::Place(*p)));
            Some(push(
                &mut m,
                Node::En(Ent::Desc { concept: cn("Place"), count: None, qualities: vec![cn("Near")], of: Some(of), given: false }),
            ))
        }
    };
    if let Some(roles) = roles_of(&mut m, ev) {
        roles.retain(|(k, _)| *k != role);
        if let Some(id) = id {
            roles.push((role, id));
        }
    }
    fill_needs(&mut m, ev);
    m.canonical()
}

/// The message with the concept's patient set: the role the concept's patient rides in (the
/// victim, the recipient, the source, ...), as `frame_conv` places it. A concept with none leaves
/// the message as it is.
pub fn with_patient(m: &Message, v: &Val) -> Message {
    match concept_roles(m) {
        Some((Some(role), _)) => with_role(m, role, v),
        _ => m.clone(),
    }
}

/// The message with the concept's thing set: the role the concept's thing rides in (the theme,
/// the feeling's quality).
pub fn with_thing(m: &Message, v: &Val) -> Message {
    match concept_roles(m) {
        Some((_, Some(role))) => with_role(m, role, v),
        _ => m.clone(),
    }
}

/// The roles the patient and the thing ride in for the event of the message.
fn concept_roles(m: &Message) -> Option<(Option<Role>, Option<Role>)> {
    let Some(Node::Ev { concept, .. }) = m.nodes.get(event_at(m)?) else { return None };
    super::codes::verb_info(legend::name_of(*concept))
}

/// The message with one role of its event left out (and `unknown` where the concept needs it).
pub fn without_role(m: &Message, role: Role) -> Message {
    with_role(m, role, &Val::Absent)
}

/// What the message says, as a plain assertion: a fact, sure, not a wish and not a question. A role
/// that was asked holds nothing now. This is the frame edit `mode(Mode::Fact)`.
pub fn as_fact(m: &Message) -> Message {
    let mut m = m.clone();
    let Some(ev) = event_at(&m) else { return m };
    if ev != 0 {
        m.nodes[0] = m.nodes[ev].clone();
    }
    m.act = Act::Assert;
    m.certainty = Certainty::Sure;
    let asked: Vec<Role> = match &m.nodes[0] {
        Node::Ev { roles, .. } => roles.iter().filter(|(_, id)| is_asked(&m, *id)).map(|(k, _)| *k).collect(),
        _ => return m,
    };
    if let Node::Ev { roles, attrs, .. } = &mut m.nodes[0] {
        attrs.negative = false;
        roles.retain(|(k, _)| !asked.contains(k));
    }
    fill_needs(&mut m, 0);
    m.canonical()
}

/// The message denied: the same event, negative (`mode(Mode::Not)`).
pub fn as_not(m: &Message) -> Message {
    let mut m = as_fact(m);
    if let Node::Ev { attrs, .. } = &mut m.nodes[0] {
        attrs.negative = true;
    }
    m.canonical()
}

/// The message as a wish of a holder (`mode(Mode::Wants(holder))`); the holder is a node of an
/// entity, or [`Val::Absent`] for none known.
pub fn wanted_by(m: &Message, holder: &Val) -> Message {
    let mut m = as_fact(m);
    let h = match holder {
        Val::Node(n @ Node::En(_)) => n.clone(),
        _ => Node::En(Ent::Unknown),
    };
    let root = m.nodes[0].clone();
    let ev = push(&mut m, root);
    let h = push(&mut m, h);
    m.nodes[0] = Node::Op { op: Op::Wants, args: vec![h, ev] };
    m.canonical()
}

/// The message as the question whether it is so (`mode(Mode::AsksIf)`).
pub fn as_asks_if(m: &Message) -> Message {
    let mut m = as_fact(m);
    m.act = Act::AskIf;
    m.canonical()
}

/// The message as the question of one role (`mode(Mode::Asks(role))`): an AskWh whose role holds
/// `asked`, whatever it held. A role the concept does not take is not asked, as the frame's.
pub fn ask_role(m: &Message, role: Role) -> Message {
    let mut m = as_fact(m);
    m.act = Act::AskWh;
    let asked = push(&mut m, Node::En(Ent::Asked));
    if let Node::Ev { concept, roles, .. } = &mut m.nodes[0] {
        if takes(legend::name_of(*concept)).contains(&role) {
            roles.retain(|(k, _)| *k != role);
            roles.push((role, asked));
        }
    }
    m.canonical()
}
