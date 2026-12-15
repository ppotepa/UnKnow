//! A claim spelled with names, read from its message (lingua.md 13.9, step 4L1d).
//!
//! `Op::spell`, the chronicle's operation lines and the run's record spell a claim as
//! `kill(agent:you patient:boar place:at(p4) time:d60)`; the text came from the frame, and is
//! now read off the message, so that the frame can go. The codes that `Names` takes (the sixteen
//! trades, four animals, ten items, sixteen feelings, in the order the game numbers them) are the
//! legend's concepts by name; a code beyond a table rides as the count of a description.
//! `overmind/tests/spell_diff.rs` holds the text equal to the old spelling over every frame of the
//! set that a message holds exactly.

use kernel::{PersonId, PlaceId};
use lingua::mcl::legend;
use lingua::mcl::{Act, Certainty, Concept, Ent, Message, Node, NodeId, Op as MOp, Role};
use world::{Frame, Mode, Names, Ref, Thing, When, Where};

const TRADES: [&str; 16] = [
    "Newcomer", "Host", "Cook", "Keeper", "Clerk", "Warden", "Acolyte", "Smith", "Carpenter", "Farmer",
    "Stallkeeper", "Weaver", "Potter", "Tailor", "Cooper", "Basketmaker",
];
const ANIMALS: [&str; 4] = ["Boar", "Wolf", "Deer", "Squirrel"];
const ITEMS: [&str; 10] = ["Bread", "Knife", "Spear", "Bow", "Jerkin", "Coat", "Draught", "Tonic", "Meat", "Hide"];
const FEELINGS: [&str; 16] = [
    "Joy", "Relief", "Hope", "Gratitude", "Pride", "Fear", "Anxiety", "Suspicion", "Surprise", "Sadness",
    "Frustration", "Anger", "Shame", "Guilt", "Interest", "Boredom",
];
pub(crate) const COMPASS: [&str; 8] = ["north", "northeast", "east", "southeast", "south", "southwest", "west", "northwest"];

/// A word as one token: spaces joined by dashes, lower case.
pub(crate) fn token(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join("-").to_lowercase()
}

/// The spelled verb and the roles that carry its patient and its thing.
fn verb_of(concept: &str) -> Option<(&'static str, Option<Role>, Option<Role>)> {
    let p = Some(Role::Patient);
    let r = Some(Role::Recipient);
    let s = Some(Role::Source);
    let th = Some(Role::Theme);
    Some(match concept {
        "Attack" => ("attack", p, None),
        "Hunt" => ("hunt", p, None),
        "Insult" => ("insult", p, None),
        "Quarrel" => ("quarrel", p, None),
        "Kill" => ("kill", p, None),
        "Frighten" => ("fright", p, None),
        "Flee" => ("flee", s, None),
        "Steal" => ("steal", s, th),
        "Give" => ("give", r, th),
        "Offer" => ("offer", r, th),
        "Aid" => ("rescue", r, None),
        "Lie" => ("lie", r, None),
        "BreakPromise" => ("breakpromise", r, None),
        "Owe" => ("owe", r, th),
        "Feel" => ("feel", p, Some(Role::Quality)),
        "Ruin" => ("ruin", None, th),
        "Need" => ("need", None, th),
        "Look" | "Find" => ("seek", None, th),
        "Borrow" => ("seek", s, th),
        "Trespass" => ("trespass", None, None),
        "Live" => ("dwell", None, None),
        _ => return None,
    })
}

/// The table position of a plain description, or the count a code beyond the table rides in.
fn code(e: &Ent, table: &[&str], fallback: &str) -> Option<u8> {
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

fn plain(e: &Ent, name: &str) -> bool {
    matches!(e, Ent::Desc { concept, count: None, qualities, of: None, .. } if qualities.is_empty() && legend::name_of(*concept) == name)
}

/// A person or beast, as `spell_ref` of the old spelling gave it.
fn spell_ent(e: &Ent, n: &dyn Names) -> Option<String> {
    Some(match e {
        Ent::Unknown => "unknown".into(),
        Ent::Person(p) => token(&n.person(PersonId(*p))),
        Ent::Desc { concept, count: Some(0), qualities, of: None, .. } if qualities.is_empty() && legend::name_of(*concept) == "Boar" => {
            "some-beast".into()
        }
        _ if plain(e, "Person") => "someone".into(),
        _ if plain(e, "Town") => "town".into(),
        _ if plain(e, "Thing") => "unspecified".into(),
        _ => {
            if let Some(k) = code(e, &TRADES, "Person") {
                format!("a-{}", token(&n.kind(k)))
            } else {
                token(&n.beast(code(e, &ANIMALS, "Boar")?))
            }
        }
    })
}

fn spell_thing(node: &Node, n: &dyn Names) -> Option<String> {
    match node {
        Node::Nu { n: c, coins: true } => u16::try_from(*c).ok().map(|c| format!("{c}-coins")),
        Node::En(e) => {
            for (name, word) in [("Field", "fields"), ("Stores", "stores"), ("Help", "help"), ("Work", "work")] {
                if plain(e, name) {
                    return Some(word.into());
                }
            }
            if let Some(i) = code(e, &ITEMS, "Thing") {
                return Some(token(&n.item(i)));
            }
            code(e, &FEELINGS, "Joy").map(|f| token(&n.feeling(f)))
        }
        _ => None,
    }
}

fn place_at(m: &Message, id: NodeId) -> Option<PlaceId> {
    match m.nodes.get(id.0 as usize)? {
        Node::En(Ent::Place(p)) => Some(PlaceId(*p)),
        _ => None,
    }
}

fn spell_where(m: &Message, node: &Node, n: &dyn Names) -> Option<String> {
    let Node::En(e) = node else { return None };
    match e {
        Ent::Place(p) => Some(format!("at({})", token(&n.place(PlaceId(*p))))),
        Ent::Desc { concept, count, qualities, of, .. } => {
            let is = |q: &Concept, name: &str| legend::name_of(*q) == name;
            match (legend::name_of(*concept), count, qualities.as_slice(), of) {
                ("Town", None, [], None) => Some("intown".into()),
                ("Place", None, [q], None) if is(q, "Far") => Some("outside".into()),
                ("Place", Some(k), [q], None) if is(q, "Far") => u8::try_from(*k).ok().map(|d| format!("wild-{}", COMPASS[usize::from(d % 8)])),
                ("Place", None, [q], Some(x)) if is(q, "Near") => Some(format!("near({})", token(&n.place(place_at(m, *x)?)))),
                _ => None,
            }
        }
        _ => None,
    }
}

fn spell_when(node: &Node) -> Option<String> {
    match node {
        Node::Nu { n, coins: false } => Some(format!("d{n}")),
        Node::En(Ent::Desc { concept, count, qualities, of: None, .. }) if legend::name_of(*concept) == "Day" => {
            let name = |q: &Concept| legend::name_of(*q);
            match (count, qualities.as_slice()) {
                (Some(c), []) => Some(format!("about(d{c})")),
                (None, [q]) if name(q) == "Near" => Some("lately".into()),
                (None, [q]) if name(q) == "Far" => Some("longago".into()),
                _ => None,
            }
        }
        _ => None,
    }
}

/// A claim's message in the project's context language, with names in place of ids:
/// `kill(agent:you patient:boar place:at(p4) time:d60)`. Roles that say nothing are left out; a
/// mode other than fact wraps the event, as in `not(...)`, `maybe(...)`, `wants(edda kill(...))`,
/// `ask(agent attack(...))`, `askif(...)`. A message that holds no frame is spelled as its text.
pub fn spell_message(m: &Message, n: &dyn Names) -> String {
    spell_event(m, n).unwrap_or_else(|| m.spell())
}

fn spell_event(m: &Message, n: &dyn Names) -> Option<String> {
    let node = |id: NodeId| m.nodes.get(id.0 as usize);
    let (ev, wants) = match m.nodes.first()? {
        Node::Ev { .. } => (NodeId(0), None),
        Node::Op { op: MOp::Wants, args } if args.len() == 2 => (args[1], Some(args[0])),
        _ => return None,
    };
    let Node::Ev { concept, roles, attrs } = node(ev)? else { return None };
    let (verb, patient_role, thing_role) = verb_of(legend::name_of(*concept))?;
    let (mut agent, mut patient, mut thing, mut place, mut time) = (None, None, None, None, None);
    let mut asked: Option<&str> = None;
    for (role, id) in roles {
        let nd = node(*id)?;
        let slot = match role {
            Role::Agent => "agent",
            Role::Place => "place",
            Role::Time => "time",
            r if Some(*r) == patient_role => "patient",
            r if Some(*r) == thing_role => "thing",
            Role::Topic if matches!(nd, Node::Nx { start: 0, len: 0 }) => continue,
            _ => return None,
        };
        if matches!(nd, Node::En(Ent::Asked)) {
            asked = Some(slot);
            continue;
        }
        let text = match slot {
            "agent" | "patient" => {
                let Node::En(e) = nd else { return None };
                let t = spell_ent(e, n)?;
                (t != "unknown").then_some(t)
            }
            "thing" => match nd {
                Node::En(Ent::Unknown) => None,
                _ => Some(spell_thing(nd, n)?),
            },
            "place" => match nd {
                Node::En(Ent::Unknown) => None,
                _ => Some(spell_where(m, nd, n)?),
            },
            _ => match nd {
                Node::En(Ent::Unknown) => None,
                _ => Some(spell_when(nd)?),
            },
        };
        match slot {
            "agent" => agent = text,
            "patient" => patient = text,
            "thing" => thing = text,
            "place" => place = text,
            _ => time = text,
        }
    }
    let mut args: Vec<String> = Vec::new();
    for (key, v) in [("agent", agent), ("patient", patient), ("thing", thing), ("place", place), ("time", time)] {
        if let Some(v) = v {
            args.push(format!("{key}:{v}"));
        }
    }
    let body = format!("{verb}({})", args.join(" "));
    let negative = attrs.negative;
    Some(match (m.act, m.certainty, wants) {
        (Act::Assert, Certainty::Sure, None) if negative => format!("not({body})"),
        (Act::Assert, Certainty::Sure, None) => body,
        (Act::Assert, Certainty::Guess, None) if !negative => format!("maybe({body})"),
        (Act::Assert, Certainty::Sure, Some(h)) if !negative => {
            let Node::En(e) = node(h)? else { return None };
            format!("wants({} {body})", spell_ent(e, n)?)
        }
        (Act::AskIf, _, None) if !negative => format!("askif({body})"),
        (Act::AskWh, _, None) if !negative => format!("ask({} {body})", asked?),
        _ => return None,
    })
}

// The frame's own spelling, kept as the oracle of `tests/spell_diff.rs` and read by `Claim::view` callers until 4L1h3.
fn view_ref(r: Ref, n: &dyn Names) -> String {
    match r {
        Ref::Unknown => "unknown".into(),
        Ref::Someone => "someone".into(),
        Ref::SomeBeast => "some-beast".into(),
        Ref::Unspecified => "unspecified".into(),
        Ref::Kind(k) => format!("a-{}", token(&n.kind(k))),
        Ref::Person(p) => token(&n.person(p)),
        Ref::Beast(b) => token(&n.beast(b)),
        Ref::Town => "town".into(),
    }
}

fn view_thing(t: Thing, n: &dyn Names) -> String {
    match t {
        Thing::None => "none".into(),
        Thing::Item(i) => token(&n.item(i)),
        Thing::Coins(c) => format!("{c}-coins"),
        Thing::Fields => "fields".into(),
        Thing::Stores => "stores".into(),
        Thing::Help => "help".into(),
        Thing::Work => "work".into(),
        Thing::Feeling(f) => token(&n.feeling(f)),
    }
}

fn view_where(w: Where, n: &dyn Names) -> String {
    match w {
        Where::Unknown => "unknown".into(),
        Where::Outside => "outside".into(),
        Where::InTown => "intown".into(),
        Where::Wild(d) => format!("wild-{}", COMPASS[usize::from(d % 8)]),
        Where::Near(p) => format!("near({})", token(&n.place(p))),
        Where::At(p) => format!("at({})", token(&n.place(p))),
    }
}

fn view_when(t: When) -> String {
    match t {
        When::Unknown => "unknown".into(),
        When::LongAgo => "longago".into(),
        When::Lately => "lately".into(),
        When::About(d) => format!("about(d{d})"),
        When::Day(d) => format!("d{d}"),
    }
}

pub(crate) fn spell_view(f: &Frame, n: &dyn Names) -> String {
    let mut args: Vec<String> = Vec::new();
    if f.agent != Ref::Unknown {
        args.push(format!("agent:{}", view_ref(f.agent, n)));
    }
    if f.patient != Ref::Unknown {
        args.push(format!("patient:{}", view_ref(f.patient, n)));
    }
    if f.thing != Thing::None {
        args.push(format!("thing:{}", view_thing(f.thing, n)));
    }
    if f.place != Where::Unknown {
        args.push(format!("place:{}", view_where(f.place, n)));
    }
    if f.time != When::Unknown {
        args.push(format!("time:{}", view_when(f.time)));
    }
    let body = format!("{}({})", f.verb.name(), args.join(" "));
    match f.mode {
        Mode::Fact => body,
        Mode::Not => format!("not({body})"),
        Mode::Maybe => format!("maybe({body})"),
        Mode::Wants(r) => format!("wants({} {body})", view_ref(r, n)),
        Mode::Asks(role) => format!("ask({} {body})", role.name()),
        Mode::AsksIf => format!("askif({body})"),
    }
}

