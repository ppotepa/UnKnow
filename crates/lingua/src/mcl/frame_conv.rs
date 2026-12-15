//! The old frame converted to MCL and back (lingua.md 13; packet 2L8).
//!
//! The frame's concepts are the legend's events, its roles the legend's roles, its mode the act
//! and certainty (and an operator or an attribute):
//!
//! | Mode | In MCL |
//! |---|---|
//! | Fact | Assert, Sure |
//! | Not | Assert, Sure, the event `neg` |
//! | Maybe | Assert, Guess |
//! | Wants(r) | Assert, Sure, `Op Wants` of r and the event |
//! | Asks(role) | AskWh, the role holds `asked` |
//! | AsksIf | AskIf |
//!
//! The speaker is `speaker`, the addressee `addressee`, the source none: the frame holds none of
//! them. Four verbs go to the nearest concept: Rescue is Aid, Fright is Frighten, Dwell is
//! Live; Seek is Borrow, whose source is the one sought from (the legend has no concept of
//! seeking with a source; Look and Find read back as Seek too). A role the legend needs and the frame does not need is `unknown`;
//! the topic of Lie and BreakPromise, which the frame has no place for, is the part not
//! understood `Nx 0+0`.
//!
//! The frame's codes that the legend has a concept for are that concept (the 16 trades, 4
//! animals, 10 items, 16 feelings); a code beyond the table rides as the count of a description
//! (a kind beyond the 16 trades is a person with that count, a beast beyond the 4 is a boar, an
//! item a thing, a feeling a joy), and an unidentified animal is a boar with the count 0. The
//! ranks of the frame's times and places ride on descriptions of a day and a place:
//!
//! | Frame | MCL |
//! |---|---|
//! | `Day(d)` | the number `d` |
//! | `About(d)` | a day with the count `d` |
//! | `Lately`, `LongAgo` | a day described near, far |
//! | `At(p)` | the place `p` |
//! | `Near(p)` | a place described near, of the place `p` |
//! | `InTown` | a town |
//! | `Outside`, `Wild(n)` | a place described far (with the count `n`) |
//! | `Town`, `Someone`, `Unspecified` | a town, a person, a thing (described bare) |
//!
//! `from_frame` is total. A question about a role the frame also fills loses the value (the
//! role holds `asked`). Days are those of the frame; MCL's own days relative to today are not
//! the frame's, so a message with a `t:past@-1` does not convert (the list says "time").

use kernel::{PersonId, PlaceId};

use super::ladder::cn;
use super::*;
use crate::{Frame, Mode, Ref, Role as FRole, Thing as FThing, Verb, When, Where};

pub(super) const TRADES: [&str; 16] = [
    "Newcomer", "Host", "Cook", "Keeper", "Clerk", "Warden", "Acolyte", "Smith", "Carpenter", "Farmer",
    "Stallkeeper", "Weaver", "Potter", "Tailor", "Cooper", "Basketmaker",
];
pub(super) const ANIMALS: [&str; 4] = ["Boar", "Wolf", "Deer", "Squirrel"];
pub(super) const ITEMS: [&str; 10] = ["Bread", "Knife", "Spear", "Bow", "Jerkin", "Coat", "Draught", "Tonic", "Meat", "Hide"];
pub(super) const FEELINGS: [&str; 16] = [
    "Joy", "Relief", "Hope", "Gratitude", "Pride", "Fear", "Anxiety", "Suspicion", "Surprise", "Sadness",
    "Frustration", "Anger", "Shame", "Guilt", "Interest", "Boredom",
];

/// The legend concept of the frame's kind of person with this code, for `Part` blurring.
pub fn trade_concept(code: u8) -> Concept {
    cn(TRADES[code as usize % TRADES.len()])
}

pub(super) fn plain(name: &str) -> Ent {
    Ent::Desc { concept: cn(name), count: None, qualities: Vec::new(), of: None, given: false }
}

pub(super) fn counted(name: &str, n: u16) -> Ent {
    Ent::Desc { concept: cn(name), count: Some(n), qualities: Vec::new(), of: None, given: false }
}

pub(super) fn coded(table: &[&str], k: u8, fallback: &str) -> Ent {
    match table.get(k as usize) {
        Some(n) => plain(n),
        None => counted(fallback, u16::from(k)),
    }
}

/// The code of a description: its place in the table, or the count it rides in.
fn uncode(e: &Ent, table: &[&str], fallback: &str) -> Option<u8> {
    let Ent::Desc { concept, count, qualities, of: None, .. } = e else { return None };
    if !qualities.is_empty() {
        return None;
    }
    let name = legend::name_of(*concept);
    match count {
        None => table.iter().position(|n| *n == name).map(|i| i as u8),
        Some(k) if name == fallback && usize::from(*k) >= table.len() => u8::try_from(*k).ok(),
        _ => None,
    }
}

struct B {
    nodes: Vec<Node>,
}

impl B {
    fn push(&mut self, n: Node) -> NodeId {
        self.nodes.push(n);
        NodeId((self.nodes.len() - 1) as u8)
    }
}

pub(super) fn ref_ent(r: Ref) -> Option<Ent> {
    Some(match r {
        Ref::Unknown => return None,
        Ref::Someone => plain("Person"),
        Ref::Kind(k) => coded(&TRADES, k, "Person"),
        Ref::Person(p) => Ent::Person(p.0),
        Ref::Beast(b) => coded(&ANIMALS, b, "Boar"),
        Ref::Town => plain("Town"),
        Ref::SomeBeast => counted("Boar", 0),
        Ref::Unspecified => plain("Thing"),
    })
}

fn ent_ref(e: &Ent) -> Option<Ref> {
    match e {
        Ent::Unknown => Some(Ref::Unknown),
        Ent::Person(p) => Some(Ref::Person(PersonId(*p))),
        Ent::Desc { concept, count, qualities, of: None, .. } if qualities.is_empty() => {
            let name = legend::name_of(*concept);
            if *count == Some(0) && name == "Boar" {
                return Some(Ref::SomeBeast);
            }
            if count.is_none() && name == "Person" {
                return Some(Ref::Someone);
            }
            if count.is_none() && name == "Town" {
                return Some(Ref::Town);
            }
            if count.is_none() && name == "Thing" {
                return Some(Ref::Unspecified);
            }
            if let Some(k) = uncode(e, &TRADES, "Person") {
                return Some(Ref::Kind(k));
            }
            uncode(e, &ANIMALS, "Boar").map(Ref::Beast)
        }
        _ => None,
    }
}

pub(super) fn thing_node(t: FThing) -> Option<Node> {
    Some(match t {
        FThing::None => return None,
        FThing::Item(k) => Node::En(coded(&ITEMS, k, "Thing")),
        FThing::Coins(n) => Node::Nu { n: u32::from(n), coins: true },
        FThing::Fields => Node::En(plain("Field")),
        FThing::Stores => Node::En(plain("Stores")),
        FThing::Help => Node::En(plain("Help")),
        FThing::Work => Node::En(plain("Work")),
        FThing::Feeling(k) => Node::En(coded(&FEELINGS, k, "Joy")),
    })
}

fn node_thing(n: &Node) -> Option<FThing> {
    match n {
        Node::En(Ent::Unknown) => Some(FThing::None),
        Node::Nu { n, coins: true } => u16::try_from(*n).ok().map(FThing::Coins),
        Node::En(e @ Ent::Desc { concept, count: None, qualities, of: None, .. }) if qualities.is_empty() => {
            match legend::name_of(*concept) {
                "Field" => Some(FThing::Fields),
                "Stores" => Some(FThing::Stores),
                "Help" => Some(FThing::Help),
                "Work" => Some(FThing::Work),
                _ => uncode(e, &ITEMS, "Thing")
                    .map(FThing::Item)
                    .or_else(|| uncode(e, &FEELINGS, "Joy").map(FThing::Feeling)),
            }
        }
        Node::En(e @ Ent::Desc { .. }) => uncode(e, &ITEMS, "Thing")
            .map(FThing::Item)
            .or_else(|| uncode(e, &FEELINGS, "Joy").map(FThing::Feeling)),
        _ => None,
    }
}

fn near_far(name: &str) -> Vec<Concept> {
    vec![cn(name)]
}

fn node_time(n: &Node) -> Option<When> {
    match n {
        Node::En(Ent::Unknown) => Some(When::Unknown),
        Node::Nu { n, coins: false } => Some(When::Day(*n)),
        Node::En(Ent::Desc { concept, count, qualities, of: None, .. }) if legend::name_of(*concept) == "Day" => {
            match (count, qualities.as_slice()) {
                (Some(c), []) => Some(When::About(u32::from(*c))),
                (None, [q]) if *q == cn("Near") => Some(When::Lately),
                (None, [q]) if *q == cn("Far") => Some(When::LongAgo),
                _ => None,
            }
        }
        _ => None,
    }
}

fn node_place(m: &Message, n: &Node) -> Option<Where> {
    match n {
        Node::En(Ent::Unknown) => Some(Where::Unknown),
        Node::En(Ent::Place(p)) => Some(Where::At(PlaceId(*p))),
        Node::En(Ent::Desc { concept, count, qualities, of, .. }) => {
            let name = legend::name_of(*concept);
            match (name, count, qualities.as_slice(), of) {
                ("Town", None, [], None) => Some(Where::InTown),
                ("Place", None, [q], None) if *q == cn("Far") => Some(Where::Outside),
                ("Place", Some(k), [q], None) if *q == cn("Far") => u8::try_from(*k).ok().map(Where::Wild),
                ("Place", None, [q], Some(x)) if *q == cn("Near") => match m.nodes.get(x.0 as usize)? {
                    Node::En(Ent::Place(p)) => Some(Where::Near(PlaceId(*p))),
                    _ => None,
                },
                _ => None,
            }
        }
        _ => None,
    }
}

/// The legend concept a verb is, and the roles its patient and thing ride in.
pub(super) fn concept_of(v: Verb) -> &'static str {
    match v {
        Verb::Attack => "Attack",
        Verb::Flee => "Flee",
        Verb::Kill => "Kill",
        Verb::Hunt => "Hunt",
        Verb::Steal => "Steal",
        Verb::Give => "Give",
        Verb::Rescue => "Aid",
        Verb::Insult => "Insult",
        Verb::Lie => "Lie",
        Verb::BreakPromise => "BreakPromise",
        Verb::Trespass => "Trespass",
        Verb::Quarrel => "Quarrel",
        Verb::Fright => "Frighten",
        Verb::Ruin => "Ruin",
        Verb::Feel => "Feel",
        Verb::Owe => "Owe",
        Verb::Need => "Need",
        Verb::Offer => "Offer",
        Verb::Seek => "Borrow",
        Verb::Dwell => "Live",
    }
}

/// The verb of a concept, and the roles of its patient and thing.
pub(super) fn verb_info(name: &str) -> Option<(Verb, Option<Role>, Option<Role>)> {
    let p = Some(Role::Patient);
    let r = Some(Role::Recipient);
    let s = Some(Role::Source);
    let th = Some(Role::Theme);
    Some(match name {
        "Attack" => (Verb::Attack, p, None),
        "Hunt" => (Verb::Hunt, p, None),
        "Insult" => (Verb::Insult, p, None),
        "Quarrel" => (Verb::Quarrel, p, None),
        "Kill" => (Verb::Kill, p, None),
        "Frighten" => (Verb::Fright, p, None),
        "Flee" => (Verb::Flee, s, None),
        "Steal" => (Verb::Steal, s, th),
        "Give" => (Verb::Give, r, th),
        "Offer" => (Verb::Offer, r, th),
        "Aid" => (Verb::Rescue, r, None),
        "Lie" => (Verb::Lie, r, None),
        "BreakPromise" => (Verb::BreakPromise, r, None),
        "Owe" => (Verb::Owe, r, th),
        "Feel" => (Verb::Feel, p, Some(Role::Quality)),
        "Ruin" => (Verb::Ruin, None, th),
        "Need" => (Verb::Need, None, th),
        "Look" | "Find" => (Verb::Seek, None, th),
        "Borrow" => (Verb::Seek, s, th),
        "Trespass" => (Verb::Trespass, None, None),
        "Live" => (Verb::Dwell, None, None),
        _ => return None,
    })
}

fn value(f: &Frame, fr: FRole, b: &mut B) -> Option<NodeId> {
    let ent = |r: Ref, b: &mut B| ref_ent(r).map(|e| b.push(Node::En(e)));
    match fr {
        FRole::Agent => ent(f.agent, b),
        FRole::Patient => ent(f.patient, b),
        FRole::Thing => thing_node(f.thing).map(|n| b.push(n)),
        FRole::Place => match f.place {
            Where::Unknown => None,
            Where::Outside => Some(b.push(Node::En(Ent::Desc {
                concept: cn("Place"),
                count: None,
                qualities: near_far("Far"),
                of: None,
                given: false,
            }))),
            Where::InTown => Some(b.push(Node::En(plain("Town")))),
            Where::Wild(n) => Some(b.push(Node::En(Ent::Desc {
                concept: cn("Place"),
                count: Some(u16::from(n)),
                qualities: near_far("Far"),
                of: None,
                given: false,
            }))),
            Where::Near(p) => {
                let x = b.push(Node::En(Ent::Place(p.0)));
                Some(b.push(Node::En(Ent::Desc {
                    concept: cn("Place"),
                    count: None,
                    qualities: near_far("Near"),
                    of: Some(x),
                    given: false,
                })))
            }
            Where::At(p) => Some(b.push(Node::En(Ent::Place(p.0)))),
        },
        FRole::Time => match f.time {
            When::Unknown => None,
            When::Day(d) => Some(b.push(Node::Nu { n: d, coins: false })),
            When::About(d) => Some(b.push(Node::En(counted("Day", u16::try_from(d).unwrap_or(u16::MAX))))),
            When::Lately => Some(b.push(Node::En(Ent::Desc {
                concept: cn("Day"),
                count: None,
                qualities: near_far("Near"),
                of: None,
                given: false,
            }))),
            When::LongAgo => Some(b.push(Node::En(Ent::Desc {
                concept: cn("Day"),
                count: None,
                qualities: near_far("Far"),
                of: None,
                given: false,
            }))),
        },
    }
}

fn build_event(f: &Frame, b: &mut B, at: usize) {
    let name = concept_of(f.verb);
    let concept = cn(name);
    let (_, patient_role, thing_role) = verb_info(name).unwrap_or((f.verb, None, None));
    let asked = match f.mode {
        Mode::Asks(r) => Some(r),
        _ => None,
    };
    let mut roles: Vec<(Role, NodeId)> = Vec::new();
    for fr in FRole::ALL {
        if !f.verb.takes(fr) {
            continue;
        }
        let role = match fr {
            FRole::Agent => Some(Role::Agent),
            FRole::Patient => patient_role,
            FRole::Thing => thing_role,
            FRole::Place => Some(Role::Place),
            FRole::Time => Some(Role::Time),
        };
        let Some(role) = role else { continue };
        let id = if asked == Some(fr) { Some(b.push(Node::En(Ent::Asked))) } else { value(f, fr, b) };
        if let Some(id) = id {
            roles.push((role, id));
        }
    }
    for alt in legend::signature(concept).needs {
        if !alt.iter().any(|r| roles.iter().any(|(k, _)| k == r)) {
            let r = alt[0];
            let id = if r == Role::Topic { b.push(Node::Nx { start: 0, len: 0 }) } else { b.push(Node::En(Ent::Unknown)) };
            roles.push((r, id));
        }
    }
    let attrs = Attrs { negative: f.mode == Mode::Not, ..Attrs::NONE };
    b.nodes[at] = Node::Ev { concept, roles, attrs };
}

/// An event built role by role, with no frame made on the way (docs/lingua.md 13.8): an Assert,
/// or an AskWh when `asks` names the role asked. For the same arguments it is the message
/// `from_frame` gives the frame of the same roles; `world::social`'s twins and their tests rely
/// on that. A role the verb does not take is left out, a role the legend needs and nothing fills
/// is `unknown`.
pub fn event_message(
    verb: Verb,
    agent: Ref,
    patient: Ref,
    thing: FThing,
    place: Option<PlaceId>,
    day: Option<u32>,
    asks: Option<FRole>,
) -> Message {
    let mut b = B { nodes: vec![Node::Nx { start: 0, len: 0 }] };
    let name = concept_of(verb);
    let concept = cn(name);
    let (_, patient_role, thing_role) = verb_info(name).unwrap_or((verb, None, None));
    let mut roles: Vec<(Role, NodeId)> = Vec::new();
    for fr in FRole::ALL {
        if !verb.takes(fr) {
            continue;
        }
        let role = match fr {
            FRole::Agent => Some(Role::Agent),
            FRole::Patient => patient_role,
            FRole::Thing => thing_role,
            FRole::Place => Some(Role::Place),
            FRole::Time => Some(Role::Time),
        };
        let Some(role) = role else { continue };
        let node = if asks == Some(fr) {
            Some(Node::En(Ent::Asked))
        } else {
            match fr {
                FRole::Agent => ref_ent(agent).map(Node::En),
                FRole::Patient => ref_ent(patient).map(Node::En),
                FRole::Thing => thing_node(thing),
                FRole::Place => place.map(|p| Node::En(Ent::Place(p.0))),
                FRole::Time => day.map(|n| Node::Nu { n, coins: false }),
            }
        };
        if let Some(node) = node {
            let id = b.push(node);
            roles.push((role, id));
        }
    }
    for alt in legend::signature(concept).needs {
        if !alt.iter().any(|r| roles.iter().any(|(k, _)| k == r)) {
            let r = alt[0];
            let id = if r == Role::Topic { b.push(Node::Nx { start: 0, len: 0 }) } else { b.push(Node::En(Ent::Unknown)) };
            roles.push((r, id));
        }
    }
    b.nodes[0] = Node::Ev { concept, roles, attrs: Attrs::NONE };
    Message {
        act: if asks.is_some() { Act::AskWh } else { Act::Assert },
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: Certainty::Sure,
        source: Source::None,
        nodes: b.nodes,
        names: Vec::new(),
    }
    .canonical()
}

/// The frame as a message: an Assert, an AskIf or an AskWh by the frame's mode.
pub fn from_frame(f: &Frame) -> Message {
    let mut b = B { nodes: vec![Node::Nx { start: 0, len: 0 }] };
    let (act, certainty) = match f.mode {
        Mode::Asks(_) => (Act::AskWh, Certainty::Sure),
        Mode::AsksIf => (Act::AskIf, Certainty::Sure),
        Mode::Maybe => (Act::Assert, Certainty::Guess),
        _ => (Act::Assert, Certainty::Sure),
    };
    if let Mode::Wants(r) = f.mode {
        let h = b.push(Node::En(ref_ent(r).unwrap_or(Ent::Unknown)));
        let ev = b.push(Node::Nx { start: 0, len: 0 });
        build_event(f, &mut b, ev.0 as usize);
        b.nodes[0] = Node::Op { op: Op::Wants, args: vec![h, ev] };
    } else {
        build_event(f, &mut b, 0);
    }
    Message {
        act,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty,
        source: Source::None,
        nodes: b.nodes,
        names: Vec::new(),
    }
    .canonical()
}

/// The message as a frame, or the list of what the frame cannot hold: an act, a certainty, a
/// source, a shape, a concept, a role, a participant, a thing, a place, a time, an attribute.
pub fn to_frame(m: &Message) -> Result<Frame, Vec<&'static str>> {
    let mut err: Vec<&'static str> = Vec::new();
    let bad = |e: &'static str, err: &mut Vec<&'static str>| {
        if !err.contains(&e) {
            err.push(e);
        }
    };
    if m.speaker != Ent::Speaker || m.addressee != Ent::Addressee {
        bad("header", &mut err);
    }
    if m.source != Source::None {
        bad("source", &mut err);
    }
    let Some(root) = m.nodes.first() else { return Err(vec!["shape"]) };
    let (ev_id, wants) = match root {
        Node::Ev { .. } => (NodeId(0), None),
        Node::Op { op: Op::Wants, args } if args.len() == 2 => (args[1], Some(args[0])),
        _ => return Err(vec!["shape"]),
    };
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.get(ev_id.0 as usize) else { return Err(vec!["shape"]) };
    let Some((verb, patient_role, thing_role)) = verb_info(legend::name_of(*concept)) else {
        return Err(vec!["concept"]);
    };
    if attrs.tense.is_some() || attrs.aspect.is_some() || attrs.modality != Modality::None {
        bad("attribute", &mut err);
    }
    let mut f = Frame::new(verb);
    let mut asked: Option<FRole> = None;
    for (role, id) in roles {
        let Some(node) = m.nodes.get(id.0 as usize) else {
            bad("shape", &mut err);
            continue;
        };
        let slot = match role {
            Role::Agent => Some(FRole::Agent),
            Role::Place => Some(FRole::Place),
            Role::Time => Some(FRole::Time),
            r if Some(*r) == patient_role => Some(FRole::Patient),
            r if Some(*r) == thing_role => Some(FRole::Thing),
            Role::Topic if matches!(node, Node::Nx { start: 0, len: 0 }) => continue,
            _ => None,
        };
        let Some(slot) = slot else {
            bad("role", &mut err);
            continue;
        };
        if let Node::En(Ent::Asked) = node {
            if asked.replace(slot).is_some() {
                bad("role", &mut err);
            }
            continue;
        }
        match slot {
            FRole::Agent | FRole::Patient => match node {
                Node::En(e) => match ent_ref(e) {
                    Some(r) if slot == FRole::Agent => f.agent = r,
                    Some(r) => f.patient = r,
                    None => bad("participant", &mut err),
                },
                _ => bad("participant", &mut err),
            },
            FRole::Thing => match node_thing(node) {
                Some(t) => f.thing = t,
                None => bad("thing", &mut err),
            },
            FRole::Place => match node_place(m, node) {
                Some(p) => f.place = p,
                None => bad("place", &mut err),
            },
            FRole::Time => match node_time(node) {
                Some(t) => f.time = t,
                None => bad("time", &mut err),
            },
        }
    }
    let negative = attrs.negative;
    let mode = match (m.act, m.certainty, wants) {
        (Act::Assert, Certainty::Sure, None) => Some(if negative { Mode::Not } else { Mode::Fact }),
        (Act::Assert, Certainty::Guess, None) if !negative => Some(Mode::Maybe),
        (Act::Assert, Certainty::Sure, Some(h)) if !negative => match m.nodes.get(h.0 as usize) {
            Some(Node::En(e)) => ent_ref(e).map(Mode::Wants),
            _ => None,
        },
        (Act::AskIf, _, None) if !negative => Some(Mode::AsksIf),
        (Act::AskWh, _, None) if !negative => asked.map(Mode::Asks),
        (Act::Assert | Act::AskIf | Act::AskWh, ..) => {
            bad("certainty", &mut err);
            None
        }
        _ => {
            bad("act", &mut err);
            None
        }
    };
    match (mode, err.is_empty()) {
        (Some(mode), true) => Ok(f.mode(mode)),
        (_, true) => Err(vec!["act"]),
        _ => Err(err),
    }
}
