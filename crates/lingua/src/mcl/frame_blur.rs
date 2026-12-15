//! The frame's ladders of knowing less, run on the message (lingua.md 13.1, packet 3S1a).
//!
//! `blur_role` takes a message that [`frame_conv`](super::frame_conv) would make from a frame
//! and lowers one of the frame's five roles by one rung, exactly as `Frame::blur` does, by
//! changing the node of that role. The ladders are the frame's, not those of
//! [`Message::blur`](super::Message::blur) (2L6), which differ from them (13.1, loss 1):
//!
//! | Role | The rungs, each of the frame's own |
//! |---|---|
//! | Agent, Patient | a person, the kind of the person, "a person"; a beast, "some beast"; those last two go to unknown unless the verb needs the role; the town stays the town |
//! | Place | at, near, in town, unknown; a direction, outside, unknown |
//! | Time | the day, about the day, lately (within 30 days of `today`) or long ago, long ago, unknown |
//! | Thing | to nothing |
//!
//! A role the verb needs never goes to unknown (the frame's "last rung"). A role that holds
//! `asked`, a role the verb does not take, and a message that is not a frame's stay as they are.

use kernel::PersonId;

use super::frame_conv::to_frame;
use super::ladder::cn;
use super::*;
use crate::{Role as FRole, Verb};

/// A day counts as "lately" for this many days after it (the frame's own).
const LATELY_DAYS: u32 = 30;

const TRADES: [&str; 16] = [
    "Newcomer", "Host", "Cook", "Keeper", "Clerk", "Warden", "Acolyte", "Smith", "Carpenter", "Farmer",
    "Stallkeeper", "Weaver", "Potter", "Tailor", "Cooper", "Basketmaker",
];
const ANIMALS: [&str; 4] = ["Boar", "Wolf", "Deer", "Squirrel"];

/// What one step does to a node.
enum Step {
    Same,
    To(Node),
    /// Becomes the place `p` described as near, which needs a node of its own.
    NearOf(u32),
    Drop,
}

fn desc(name: &str, count: Option<u16>, qualities: Vec<Concept>) -> Node {
    Node::En(Ent::Desc { concept: cn(name), count, qualities, of: None, given: false })
}

/// The role of the message that holds the frame's role, for this verb.
fn slot(v: Verb, r: FRole) -> Option<Role> {
    let (patient, thing) = match v {
        Verb::Attack | Verb::Hunt | Verb::Insult | Verb::Quarrel | Verb::Kill | Verb::Fright => (Some(Role::Patient), None),
        Verb::Flee => (Some(Role::Source), None),
        Verb::Steal | Verb::Seek => (Some(Role::Source), Some(Role::Theme)),
        Verb::Give | Verb::Offer | Verb::Owe => (Some(Role::Recipient), Some(Role::Theme)),
        Verb::Rescue | Verb::Lie | Verb::BreakPromise => (Some(Role::Recipient), None),
        Verb::Feel => (Some(Role::Patient), Some(Role::Quality)),
        Verb::Ruin | Verb::Need => (None, Some(Role::Theme)),
        Verb::Trespass | Verb::Dwell => (None, None),
    };
    match r {
        FRole::Agent => Some(Role::Agent),
        FRole::Patient => patient,
        FRole::Thing => thing,
        FRole::Place => Some(Role::Place),
        FRole::Time => Some(Role::Time),
    }
}

fn person_step(e: &Ent, kind_of: &dyn Fn(PersonId) -> u8, needed: bool) -> Step {
    match e {
        Ent::Person(p) => {
            let k = kind_of(PersonId(*p));
            Step::To(match TRADES.get(usize::from(k)) {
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
                (n, None) if TRADES.contains(&n) => Step::To(desc("Person", None, Vec::new())),
                (n, None) if ANIMALS.contains(&n) => Step::To(desc("Boar", Some(0), Vec::new())),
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
                ("Place", None, [q], Some(_)) if *q == cn("Near") => Step::To(desc("Town", None, Vec::new())),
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

/// The message with one of the frame's roles one rung lower; the message itself when the role
/// is empty, asked, not taken, or at its last rung, or when the message is not a frame's.
pub fn blur_role(m: &Message, role: FRole, kind_of: &dyn Fn(PersonId) -> u8, today: u32) -> Message {
    let Ok(f) = to_frame(m) else { return m.clone() };
    let needed = f.verb.needs(role);
    let Some(slot) = slot(f.verb, role) else { return m.clone() };
    let ev = match m.nodes.first() {
        Some(Node::Ev { .. }) => 0,
        Some(Node::Op { op: Op::Wants, args }) if args.len() == 2 => args[1].0 as usize,
        _ => return m.clone(),
    };
    let Some(Node::Ev { roles, .. }) = m.nodes.get(ev) else { return m.clone() };
    let Some(&(_, id)) = roles.iter().find(|(r, _)| *r == slot) else { return m.clone() };
    let node = &m.nodes[id.0 as usize];
    let step = match (node, role) {
        (Node::En(Ent::Asked | Ent::Unknown), _) => Step::Same,
        (_, FRole::Agent | FRole::Patient) => match node {
            Node::En(e) => person_step(e, kind_of, needed),
            _ => Step::Same,
        },
        (_, FRole::Thing) if needed => Step::Same,
        (_, FRole::Thing) => Step::Drop,
        (_, FRole::Place) => place_step(node, needed),
        (_, FRole::Time) => time_step(node, today, needed),
    };
    let mut out = m.clone();
    match step {
        Step::Same => return out,
        Step::To(n) => out.nodes[id.0 as usize] = n,
        Step::NearOf(p) => {
            out.nodes.push(Node::En(Ent::Place(p)));
            let x = NodeId((out.nodes.len() - 1) as u8);
            out.nodes[id.0 as usize] =
                Node::En(Ent::Desc { concept: cn("Place"), count: None, qualities: vec![cn("Near")], of: Some(x), given: false });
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
