//! What kind of difference two readings of one line show, decided on typed values (messages, weights, analyses) and never on
//! the printed text.

use lingua::mcl::{Attrs, Concept, Message, Node, Op};

/// The first thing in which two best messages differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sub {
    /// The act.
    Act,
    /// The concept of the root event.
    Event,
    /// Another number of events, or another operator.
    Shape,
    /// Tense, aspect, modality, negation or certainty.
    Marks,
    /// Same act, event and marks: other roles or fillers (or speaker, addressee, source, names).
    Roles,
    /// Only one side has a best message that can be spoken of (the other lost a role or read nothing valid).
    Absent,
    /// The best message is the same; the other read messages are not (another number or other members).
    List,
    /// The wording of what was read differs (`from-grammar`).
    Said,
}

impl Sub {
    pub const ALL: [Sub; 8] = [Sub::Act, Sub::Event, Sub::Shape, Sub::Marks, Sub::Roles, Sub::Absent, Sub::List, Sub::Said];

    pub fn name(self) -> &'static str {
        ["act", "event", "shape", "marks", "roles", "absent", "list", "said"][Sub::ALL.iter().position(|s| *s == self).unwrap_or(0)]
    }
}

/// The kind of one difference.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// The same analysis and read messages; only the weights differ.
    Weight,
    /// The same messages with the same weights in another order.
    Order,
    /// The best message differs (or, for `list`, the rest of the list).
    Message(Sub),
    /// The older analysis differs while the read messages are the same.
    Analysis,
}

impl Kind {
    /// `weight`, `order`, `analysis` or `message/<sub>`.
    pub fn label(self) -> String {
        match self {
            Kind::Weight => "weight".to_string(),
            Kind::Order => "order".to_string(),
            Kind::Analysis => "analysis".to_string(),
            Kind::Message(s) => format!("message/{}", s.name()),
        }
    }
}

/// One read turn: its weight and the scope and message of each move, best move first.
pub type Keyed = (u8, Vec<(lingua::plan::turn::Scope, Message)>);

fn root_event(m: &Message) -> Option<Concept> {
    match m.nodes.first() {
        Some(Node::Ev { concept, .. }) => Some(*concept),
        _ => None,
    }
}

fn root_attrs(m: &Message) -> Option<Attrs> {
    match m.nodes.first() {
        Some(Node::Ev { attrs, .. }) => Some(*attrs),
        _ => None,
    }
}

fn events(m: &Message) -> usize {
    m.nodes.iter().filter(|n| matches!(n, Node::Ev { .. })).count()
}

fn operators(m: &Message) -> Vec<Op> {
    m.nodes.iter().filter_map(|n| if let Node::Op { op, .. } = n { Some(*op) } else { None }).collect()
}

/// The first thing that differs between two best messages that are not equal.
pub fn sub_of(a: &Message, b: &Message) -> Sub {
    if a.act != b.act {
        Sub::Act
    } else if root_event(a) != root_event(b) {
        Sub::Event
    } else if events(a) != events(b) || operators(a) != operators(b) {
        Sub::Shape
    } else if root_attrs(a) != root_attrs(b) || a.certainty != b.certainty {
        Sub::Marks
    } else {
        Sub::Roles
    }
}

/// Whether two lists hold the same members, in any order.
fn same_members<T: PartialEq>(a: &[T], b: &[T]) -> bool {
    let mut rest: Vec<&T> = b.iter().collect();
    a.len() == b.len()
        && a.iter().all(|x| match rest.iter().position(|y| *y == x) {
            Some(i) => {
                rest.swap_remove(i);
                true
            }
            None => false,
        })
}

/// The kind of a difference between two reads that both stand. `best` is the best message of each side, `turns` the read
/// turns, `same_analysis` whether the older analyses are equal. Equal on all three is no difference: `None`.
pub fn classify(best: (&Option<Message>, &Option<Message>), turns: (&[Keyed], &[Keyed]), same_analysis: bool) -> Option<Kind> {
    match best {
        (Some(x), Some(y)) if x != y => return Some(Kind::Message(sub_of(x, y))),
        (Some(_), None) | (None, Some(_)) => return Some(Kind::Message(Sub::Absent)),
        _ => {}
    }
    let (a, b) = turns;
    if a == b {
        return if same_analysis { None } else { Some(Kind::Analysis) };
    }
    let bare = |t: &[Keyed]| t.iter().map(|(_, m)| m.clone()).collect::<Vec<_>>();
    if bare(a) == bare(b) {
        return Some(Kind::Weight);
    }
    if same_members(a, b) {
        return Some(Kind::Order);
    }
    Some(Kind::Message(Sub::List))
}
