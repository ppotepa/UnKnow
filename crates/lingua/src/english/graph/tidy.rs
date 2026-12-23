//! What the clause builder puts in a role by the word before it and not by what it is: a day is a time, and a sum
//! said of a thing is its price.

use crate::mcl::{legend, Ent, Message, Node, Role};

/// The message with each part in the role of its kind. A change that would leave the message invalid is not made.
pub(super) fn tidy(m: Message) -> Message {
    let m = kept(m, time);
    kept(m, price)
}

fn kept(m: Message, change: impl Fn(&Message) -> Option<Message>) -> Message {
    let sound = |m: &Message| Message { act: crate::mcl::Act::AskIf, ..m.clone() }.validate().is_ok();
    change(&m).filter(sound).unwrap_or(m)
}

fn renamed(m: &Message, from: usize, to: Role) -> Option<Message> {
    let mut out = m.clone();
    let Some(Node::Ev { roles, .. }) = out.nodes.first_mut() else { return None };
    if roles.iter().any(|(r, _)| *r == to) {
        return None;
    }
    roles.get_mut(from)?.0 = to;
    Some(out)
}

fn class(m: &Message, id: crate::mcl::NodeId) -> Option<legend::Class> {
    match m.nodes.get(usize::from(id.0)) {
        Some(Node::En(Ent::Desc { concept, .. })) => legend::get(*concept).map(|e| e.class),
        _ => None,
    }
}

fn event(m: &Message) -> Option<(&'static str, &[(Role, crate::mcl::NodeId)])> {
    match m.nodes.first() {
        Some(Node::Ev { concept, roles, .. }) => Some((legend::name_of(*concept), roles)),
        _ => None,
    }
}

/// "Go to the town tomorrow.": tomorrow is when.
fn time(m: &Message) -> Option<Message> {
    let (_, roles) = event(m)?;
    // "She was at the inn yesterday.": with the place said, a day is no quality of anyone
    let placed = roles.iter().any(|(r, id)| *r == Role::Place && class(m, *id) != Some(legend::Class::Time));
    let at = roles.iter().position(|(r, id)| {
        (matches!(r, Role::Source | Role::Goal | Role::Place | Role::Purpose) || (*r == Role::Quality && placed)) && class(m, *id) == Some(legend::Class::Time)
    })?;
    renamed(m, at, Role::Time)
}

/// "Bread is 3 coins.", "Is it 5 coins?": what a thing costs.
fn price(m: &Message) -> Option<Message> {
    let (name, roles) = event(m)?;
    let sum = roles.iter().position(|(r, id)| *r == Role::Quality && matches!(m.nodes.get(usize::from(id.0)), Some(Node::Nu { coins: true, .. })))?;
    if name != "Be" {
        return None;
    }
    let mut out = renamed(m, sum, Role::Amount)?;
    if let Some(Node::Ev { concept, attrs, .. }) = out.nodes.first_mut() {
        *concept = legend::concept("Cost")?;
        attrs.aspect = None;
    }
    Some(out)
}
