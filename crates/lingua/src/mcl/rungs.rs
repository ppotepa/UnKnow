//! The ladders of knowing less and the rule of contradiction of the town's claims, run on the
//! message (docs/lingua.md 13.1 and 13.9, steps 3S1a, 3S1b and 4L1h3; what were `frame_blur` and
//! `frame_rules`).
//!
//! A claim is an event of the legend with up to five facets: the doer, the one done to, the thing,
//! the place and the time ([`Facet`]). Which MCL role holds the second and the third depends on the
//! concept (`codes::verb_info`), and which facets a concept needs is [`needs`].
//!
//! [`blur_role`] lowers one facet by one rung:
//!
//! | Facet | The rungs |
//! |---|---|
//! | Doer, Done | a person, the kind of the person, "a person"; a beast, "some beast"; those last two go to unknown unless the concept needs the facet; the town stays the town |
//! | Place | at, near, in town, unknown; a direction, outside, unknown |
//! | Time | the day, about the day, lately (within 30 days of `today`) or long ago, long ago, unknown |
//! | Thing | to nothing |
//!
//! A facet the concept needs never goes to unknown. A facet that holds `asked`, one the concept
//! does not take, and a message that is not a claim's stay as they are.
//!
//! [`contradicts`] is the rule of the town and no more: two messages that both assert (Assert,
//! Sure, no wish) of one concept contradict when one is a fact and the other denies it and the
//! fact is at least as exact as the denial in every facet, or when both are facts of the concept
//! with one doer (kill) that name the same exact victim and two different exact doers.

use kernel::PersonId;

use super::codes::{verb_info, ANIMALS, TRADES};
use super::gist::{Gist, Stance};
use super::ladder::cn;
use super::*;

/// The five facets of a claim.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum Facet {
    Agent,
    Patient,
    Thing,
    Place,
    Time,
}

impl Facet {
    /// Every facet, in the order of the roles.
    pub const ALL: [Facet; 5] = [Facet::Agent, Facet::Patient, Facet::Thing, Facet::Place, Facet::Time];

    fn bit(self) -> u8 {
        1 << (self as u8)
    }
}

const A: u8 = 1;
const P: u8 = 2;
const T: u8 = 4;
const L: u8 = 8;
const M: u8 = 16;

/// The facets a concept takes and needs, as masks; none for a concept the town's claims do not use.
fn masks(name: &str) -> Option<(u8, u8)> {
    let apl = A | P | L | M;
    let aptl = A | P | T | L | M;
    Some(match name {
        "Attack" | "Hunt" | "Aid" | "Insult" | "Quarrel" => (apl, A | P),
        "Flee" | "Lie" | "BreakPromise" => (apl, A),
        "Kill" | "Frighten" => (apl, P),
        "Steal" | "Offer" | "Look" | "Find" | "Borrow" | "Feel" => (aptl, A | T),
        "Give" => (aptl, A | P | T),
        "Trespass" | "Live" => (A | L | M, A | L),
        "Ruin" => (A | T | L | M, A | T | L),
        "Owe" => (A | P | T | M, A | P | T),
        "Need" => (A | T | L | M, A | T),
        _ => return None,
    })
}

/// True when a claim of the concept may say something in the facet.
pub fn takes(name: &str, f: Facet) -> bool {
    masks(name).is_some_and(|(t, _)| t & f.bit() != 0)
}

/// True when a claim of the concept is not whole without the facet (unless it asks for it).
pub fn needs(name: &str, f: Facet) -> bool {
    masks(name).is_some_and(|(_, n)| n & f.bit() != 0)
}

/// The role of the message that holds the facet, for the concept.
pub fn role_of(name: &str, f: Facet) -> Option<Role> {
    let (patient, thing) = verb_info(name)?;
    match f {
        Facet::Agent => Some(Role::Agent),
        Facet::Patient => patient,
        Facet::Thing => thing,
        Facet::Place => Some(Role::Place),
        Facet::Time => Some(Role::Time),
    }
}

/// The concept's name and the node of its event, for a message the town's claims can hold: a plain
/// header, no source, no attribute but a denial, a concept of the table, and one event as the root
/// or under a wish.
fn event_of(m: &Message) -> Option<(&'static str, usize)> {
    if m.speaker != Ent::Speaker || m.addressee != Ent::Addressee || m.source != Source::None {
        return None;
    }
    let ev = match m.nodes.first()? {
        Node::Ev { .. } => 0,
        Node::Op { op: Op::Wants, args } if args.len() == 2 => args[1].0 as usize,
        _ => return None,
    };
    let Some(Node::Ev { concept, attrs, .. }) = m.nodes.get(ev) else { return None };
    if attrs.tense.is_some() || attrs.aspect.is_some() || attrs.modality != Modality::None {
        return None;
    }
    let name = legend::name_of(*concept);
    verb_info(name)?;
    Some((name, ev))
}

/// A day counts as "lately" for this many days after it.
const LATELY_DAYS: u32 = 30;

/// What one step does to a node.
enum Step {
    Same,
    To(Node),
    /// Becomes the place `p` described as near, which needs a node of its own.
    NearOf(u32),
    Drop,
}

/// The town as the place of a site: the one town both know, so it is given. The only builder of it.
pub(super) fn site_town() -> Node {
    Node::En(Ent::Desc { concept: cn("Town"), count: None, qualities: Vec::new(), of: None, given: true })
}

/// A place near the place at node `x`, as the place of a site. The only builder of it.
pub(super) fn site_near(x: NodeId) -> Node {
    Node::En(Ent::Desc { concept: cn("Place"), count: None, qualities: vec![cn("Near")], of: Some(x), given: false })
}

fn desc(name: &str, count: Option<u16>, qualities: Vec<Concept>) -> Node {
    Node::En(Ent::Desc { concept: cn(name), count, qualities, of: None, given: false })
}

fn person_step(e: &Ent, kind_of: &dyn Fn(PersonId) -> u8, needed: bool) -> Step {
    match e {
        Ent::Person(p) => {
            let k = kind_of(PersonId(*p));
            Step::To(match TRADES.names.get(usize::from(k)) {
                Some(n) => desc(n, None, Vec::new()),
                None => desc("Person", Some(u16::from(k)), Vec::new()),
            })
        }
        Ent::Desc { concept, count, qualities, of: None, .. } if qualities.is_empty() => {
            let name = legend::name_of(*concept);
            match (name, count) {
                ("Boar", Some(0)) | ("Person", None) | ("Thing", None) => {
                    if needed { Step::Same } else { Step::Drop }
                }
                ("Town", None) => Step::Same,
                ("Person", Some(_)) => Step::To(desc("Person", None, Vec::new())),
                ("Boar", Some(_)) => Step::To(desc("Boar", Some(0), Vec::new())),
                (n, None) if TRADES.names.contains(&n) => Step::To(desc("Person", None, Vec::new())),
                (n, None) if ANIMALS.names.contains(&n) => Step::To(desc("Boar", Some(0), Vec::new())),
                _ => Step::Same,
            }
        }
        _ => Step::Same,
    }
}

fn place_step(n: &Node, needed: bool) -> Step {
    let down = |s: Step| if needed { Step::Same } else { s };
    match n {
        Node::En(Ent::Place(p)) => Step::NearOf(*p),
        Node::En(Ent::Desc { concept, count, qualities, of, .. }) => {
            match (legend::name_of(*concept), count, qualities.as_slice(), of) {
                ("Town", None, [], None) => down(Step::Drop),
                ("Place", None, [q], None) if *q == cn("Far") => down(Step::Drop),
                ("Place", Some(k), [q], None) if *q == cn("Far") && u8::try_from(*k).is_ok() => {
                    Step::To(desc("Place", None, vec![cn("Far")]))
                }
                ("Place", None, [q], Some(_)) if *q == cn("Near") => Step::To(site_town()),
                _ => Step::Same,
            }
        }
        _ => Step::Same,
    }
}

fn time_step(n: &Node, today: u32, needed: bool) -> Step {
    let down = |s: Step| if needed { Step::Same } else { s };
    match n {
        Node::Nu { n, coins: false } => Step::To(desc("Day", Some(u16::try_from(*n).unwrap_or(u16::MAX)), Vec::new())),
        Node::En(Ent::Desc { concept, count, qualities, of: None, .. }) if legend::name_of(*concept) == "Day" => {
            match (count, qualities.as_slice()) {
                (Some(c), []) if today.saturating_sub(u32::from(*c)) <= LATELY_DAYS => {
                    Step::To(desc("Day", None, vec![cn("Near")]))
                }
                (Some(_), []) => Step::To(desc("Day", None, vec![cn("Far")])),
                (None, [q]) if *q == cn("Near") => Step::To(desc("Day", None, vec![cn("Far")])),
                (None, [q]) if *q == cn("Far") => down(Step::Drop),
                _ => Step::Same,
            }
        }
        _ => Step::Same,
    }
}

/// The message with one facet one rung lower; the message itself when the facet is empty, asked,
/// not taken, or at its last rung, or when the message is not a claim's.
pub fn blur_role(m: &Message, facet: Facet, kind_of: &dyn Fn(PersonId) -> u8, today: u32) -> Message {
    let Some((name, ev)) = event_of(m) else { return m.clone() };
    let needed = needs(name, facet);
    let Some(slot) = role_of(name, facet) else { return m.clone() };
    let Some(Node::Ev { roles, .. }) = m.nodes.get(ev) else { return m.clone() };
    let Some(&(_, id)) = roles.iter().find(|(r, _)| *r == slot) else { return m.clone() };
    let node = &m.nodes[id.0 as usize];
    let step = match (node, facet) {
        (Node::En(Ent::Asked | Ent::Unknown), _) => Step::Same,
        (_, Facet::Agent | Facet::Patient) => match node {
            Node::En(e) => person_step(e, kind_of, needed),
            _ => Step::Same,
        },
        (_, Facet::Thing) if needed => Step::Same,
        (_, Facet::Thing) => Step::Drop,
        (_, Facet::Place) => place_step(node, needed),
        (_, Facet::Time) => time_step(node, today, needed),
    };
    let mut out = m.clone();
    match step {
        Step::Same => return out,
        Step::To(n) => out.nodes[id.0 as usize] = n,
        Step::NearOf(p) => {
            out.nodes.push(Node::En(Ent::Place(p)));
            let x = NodeId((out.nodes.len() - 1) as u8);
            out.nodes[id.0 as usize] = site_near(x);
        }
        Step::Drop => {
            out.nodes[id.0 as usize] = Node::En(Ent::Unknown);
            let Node::Ev { concept, roles, .. } = &mut out.nodes[ev] else { return m.clone() };
            // An unknown role that the legend does not need says nothing, as an absent one does.
            let needs = legend::signature(*concept).needs;
            let held: Vec<Role> = roles.iter().map(|(r, _)| *r).collect();
            let keep = needs.iter().any(|alt| alt.contains(&slot) && !alt.iter().any(|x| *x != slot && held.contains(x)));
            if !keep {
                roles.retain(|(r, _)| *r != slot);
            }
        }
    }
    out.canonical()
}

/// True when the two messages cannot both be so by the town's rule, and by no other: only two
/// claims that assert (a fact or a denial) of one concept can contradict, when one denies the
/// other and the fact is at least as exact in every facet, or when both are facts of the concept
/// with one doer (the killing of a person) that name the same victim and two different exact doers. False for
/// any message the town cannot hold.
pub fn contradicts(a: &Message, b: &Message) -> bool {
    let (Ok(x), Ok(y)) = (Gist::of(a), Gist::of(b)) else { return false };
    gist_contradicts(&x, &y)
}

/// The rule of [`contradicts`] on two readings.
pub fn gist_contradicts(x: &Gist, y: &Gist) -> bool {
    if x.verb != y.verb {
        return false;
    }
    let covers = |p: &Gist, q: &Gist| {
        p.agent.covers(q.agent) && p.patient.covers(q.patient) && p.thing.covers(q.thing) && p.place.covers(q.place) && p.time.covers(q.time)
    };
    match (x.mode, y.mode) {
        (Stance::Fact, Stance::Not) => covers(x, y),
        (Stance::Not, Stance::Fact) => covers(y, x),
        // One person dies once. "A boar" is a kind of beast: two hunters can each have killed one, or one of them together.
        (Stance::Fact, Stance::Fact) => {
            x.verb == "Kill" && matches!(x.patient, super::gist::Who::Person(_)) && x.patient == y.patient && x.agent.is_exact() && y.agent.is_exact() && x.agent != y.agent
        }
        _ => false,
    }
}
