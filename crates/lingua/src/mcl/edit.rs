//! Building and editing a message without a frame (docs/lingua.md 13.4 and 13.9, step 4L1e).
//!
//! The town made its claims as frame expressions (`Frame::new(Verb::Need).agent(..).at(..)`) and
//! edited them as frames (`Frame { agent: .., ..f }`, `f.mode(Mode::Wants(..))`). These are the
//! same acts on a message: [`event`] is the empty event of a concept, [`with_role`],
//! [`without_role`] and [`ask_role`] edit one role, [`as_fact`], [`as_not`], [`wanted_by`] and
//! [`as_asks_if`] set what the message is (the frame's mode). Every function gives the canonical
//! message the same frame edit gives through `from_frame`; the tests below prove it over the
//! frames of all twenty verbs.
//!
//! The roles are MCL's (`Agent`, `Recipient`, `Theme`, ...); which one a frame's patient or thing
//! rides in depends on the concept, and the caller names it. A role the concept does not take is
//! left out, as the frame leaves it out. A role a question asks for holds `asked` whatever was
//! there, and a role set on it stays `asked` (the frame's mode wins).

use super::frame_conv::{coded, counted, plain, ANIMALS, FEELINGS, ITEMS, TRADES};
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
    super::frame_conv::verb_info(legend::name_of(*concept)).map(|(_, p, t)| (p, t))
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

#[cfg(test)]
mod tests {
    use super::super::frame_conv::{concept_of, from_frame, ref_ent, thing_node, verb_info};
    use super::*;
    use crate::{Frame, Mode, Ref, Role as FRole, Thing as FThing, Verb, When, Where};
    use kernel::{PersonId, PlaceId};

    const P: PersonId = PersonId(3);
    const Q: PersonId = PersonId(7);
    const PL: PlaceId = PlaceId(5);

    /// The MCL role a frame role rides in for a verb, if any.
    fn mcl_role(v: Verb, fr: FRole) -> Option<Role> {
        let (_, patient, thing) = verb_info(concept_of(v))?;
        match fr {
            FRole::Agent => Some(Role::Agent),
            FRole::Patient => patient,
            FRole::Thing => thing,
            FRole::Place => Some(Role::Place),
            FRole::Time => Some(Role::Time),
        }
    }

    fn refs() -> Vec<Ref> {
        vec![
            Ref::Unknown, Ref::Someone, Ref::Kind(2), Ref::Kind(40), Ref::Person(P), Ref::Person(Q), Ref::Beast(1), Ref::Beast(9),
            Ref::Town, Ref::SomeBeast, Ref::Unspecified,
        ]
    }
    fn things() -> Vec<FThing> {
        vec![
            FThing::None, FThing::Item(1), FThing::Item(30), FThing::Coins(0), FThing::Coins(65535), FThing::Fields, FThing::Stores,
            FThing::Help, FThing::Work, FThing::Feeling(2), FThing::Feeling(99),
        ]
    }
    fn places() -> Vec<Where> {
        vec![Where::Unknown, Where::At(PL), Where::Near(PL), Where::InTown, Where::Outside, Where::Wild(2)]
    }
    fn times() -> Vec<When> {
        vec![When::Unknown, When::Day(0), When::Day(12), When::About(30), When::Lately, When::LongAgo]
    }

    fn val_ref(r: Ref) -> Val {
        ref_ent(r).map_or(Val::Absent, |e| Val::Node(Node::En(e)))
    }
    fn val_thing(t: FThing) -> Val {
        thing_node(t).map_or(Val::Absent, Val::Node)
    }
    fn val_place(w: Where) -> Val {
        match w {
            Where::Unknown => Val::Absent,
            Where::At(p) => place(p.0),
            Where::Near(p) => near(p.0),
            Where::InTown => bare("Town"),
            Where::Outside => Val::Node(Node::En(Ent::Desc { concept: cn("Place"), count: None, qualities: vec![cn("Far")], of: None, given: false })),
            Where::Wild(n) => Val::Node(Node::En(Ent::Desc { concept: cn("Place"), count: Some(u16::from(n)), qualities: vec![cn("Far")], of: None, given: false })),
        }
    }
    fn val_time(t: When) -> Val {
        match t {
            When::Unknown => Val::Absent,
            When::Day(d) => day(d),
            When::About(d) => Val::Node(Node::En(counted("Day", d as u16))),
            When::Lately => Val::Node(Node::En(Ent::Desc { concept: cn("Day"), count: None, qualities: vec![cn("Near")], of: None, given: false })),
            When::LongAgo => Val::Node(Node::En(Ent::Desc { concept: cn("Day"), count: None, qualities: vec![cn("Far")], of: None, given: false })),
        }
    }

    /// The starting frames of a verb: the empty one, a full one, and each mode on the full one.
    /// A frame that asks has the asked role's value unknown (the message does not keep it).
    fn starts(v: Verb) -> Vec<Frame> {
        let mut full = Frame::new(v);
        if v.takes(FRole::Agent) {
            full = full.agent(Ref::Person(P));
        }
        if v.takes(FRole::Patient) {
            full = full.patient(Ref::Person(Q));
        }
        if v.takes(FRole::Thing) {
            full = full.thing(FThing::Coins(5));
        }
        if v.takes(FRole::Place) {
            full = full.at(Where::At(PL));
        }
        if v.takes(FRole::Time) {
            full = full.on(When::Day(61));
        }
        let mut out = vec![Frame::new(v), full];
        for mode in [Mode::Not, Mode::Maybe, Mode::AsksIf, Mode::Wants(Ref::Person(Q)), Mode::Wants(Ref::Someone), Mode::Wants(Ref::Unknown)] {
            out.push(full.mode(mode));
            out.push(Frame::new(v).mode(mode));
        }
        for fr in FRole::ALL {
            if v.takes(fr) {
                let mut f = full.mode(Mode::Asks(fr));
                match fr {
                    FRole::Agent => f.agent = Ref::Unknown,
                    FRole::Patient => f.patient = Ref::Unknown,
                    FRole::Thing => f.thing = FThing::None,
                    FRole::Place => f.place = Where::Unknown,
                    FRole::Time => f.time = When::Unknown,
                }
                out.push(f);
                out.push(Frame::new(v).mode(Mode::Asks(fr)));
            }
        }
        out
    }

    #[test]
    fn the_empty_event_is_the_empty_frame_for_each_verb() {
        for v in Verb::ALL {
            assert_eq!(event(concept_of(v)), from_frame(&Frame::new(v)), "{v:?}");
        }
    }

    #[test]
    fn the_roles_a_concept_takes_are_the_roles_the_verb_takes() {
        for v in Verb::ALL {
            for fr in FRole::ALL {
                let mine = mcl_role(v, fr).is_some_and(|r| takes(concept_of(v)).contains(&r));
                let old = v.takes(fr) && mcl_role(v, fr).is_some();
                assert_eq!(mine, old, "{v:?} {fr:?}");
            }
        }
    }

    #[test]
    fn with_role_and_without_role_equal_the_frame_edit() {
        let mut n = 0;
        for v in Verb::ALL {
            for f in starts(v) {
                let m = from_frame(&f);
                for fr in FRole::ALL {
                    let Some(role) = mcl_role(v, fr) else { continue };
                    let cases: Vec<(Val, Frame)> = match fr {
                        FRole::Agent => refs().into_iter().map(|r| (val_ref(r), Frame { agent: r, ..f })).collect(),
                        FRole::Patient => refs().into_iter().map(|r| (val_ref(r), Frame { patient: r, ..f })).collect(),
                        FRole::Thing => things().into_iter().map(|t| (val_thing(t), Frame { thing: t, ..f })).collect(),
                        FRole::Place => places().into_iter().map(|w| (val_place(w), Frame { place: w, ..f })).collect(),
                        FRole::Time => times().into_iter().map(|t| (val_time(t), Frame { time: t, ..f })).collect(),
                    };
                    for (val, edited) in cases {
                        assert_eq!(with_role(&m, role, &val), from_frame(&edited), "{v:?} {fr:?} {val:?} on {f:?}");
                        n += 1;
                    }
                    // Leaving a role out is the frame with that role unknown.
                    let blank = match fr {
                        FRole::Agent => Frame { agent: Ref::Unknown, ..f },
                        FRole::Patient => Frame { patient: Ref::Unknown, ..f },
                        FRole::Thing => Frame { thing: FThing::None, ..f },
                        FRole::Place => Frame { place: Where::Unknown, ..f },
                        FRole::Time => Frame { time: When::Unknown, ..f },
                    };
                    assert_eq!(without_role(&m, role), from_frame(&blank), "without {v:?} {fr:?} on {f:?}");
                    n += 1;
                }
            }
        }
        eprintln!("with_role and without_role: {n} edits equal");
        assert!(n > 18_000);
    }

    #[test]
    fn the_mode_edits_equal_the_frame_modes() {
        let mut n = 0;
        for v in Verb::ALL {
            for f in starts(v) {
                let m = from_frame(&f);
                assert_eq!(as_fact(&m), from_frame(&f.mode(Mode::Fact)), "fact {v:?} {f:?}");
                assert_eq!(as_not(&m), from_frame(&f.mode(Mode::Not)), "not {v:?} {f:?}");
                assert_eq!(as_asks_if(&m), from_frame(&f.mode(Mode::AsksIf)), "asks if {v:?} {f:?}");
                n += 3;
                for r in refs() {
                    assert_eq!(wanted_by(&m, &val_ref(r)), from_frame(&f.mode(Mode::Wants(r))), "wants {r:?} {v:?} {f:?}");
                    n += 1;
                }
                for fr in FRole::ALL {
                    let Some(role) = mcl_role(v, fr) else {
                        continue;
                    };
                    assert_eq!(ask_role(&m, role), from_frame(&f.mode(Mode::Asks(fr))), "asks {fr:?} {v:?} {f:?}");
                    n += 1;
                }
            }
        }
        eprintln!("mode edits: {n} equal");
        assert!(n > 5_000);
    }
}
