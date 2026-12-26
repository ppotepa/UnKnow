//! Lines of the town that have one wording of their own, whichever way they are asked for: from the message or from the
//! plan that carries it.

use crate::english::Register;
use crate::mcl::{legend, Act, Aspect, Ent, Message, Node, NodeId, Op, Role, Tense};

/// The meanings of the set ways to say one does not know (the rows `miss-*` of `sentences-mend.ron`).
const MISSES: [&str; 10] = [
    "n0 Ev Tell agent:n1 recipient:n2 topic:n3 t:past neg | n1 En unknown | n2 En speaker | n3 Nx 0+0",
    "n0 Ev Know agent:n1 topic:n2 t:now neg | n1 En speaker | n2 En D Place",
    "n0 Ev Know agent:n1 topic:n2 t:now neg | n1 En speaker | n2 En D Person",
    "n0 Ev Know agent:n1 topic:n2 t:now neg | n1 En speaker | n2 En D Day",
    "n0 Ev Know agent:n1 topic:n2 t:now neg | n1 En speaker | n2 En D Coin",
    "n0 Ev Know agent:n1 topic:n2 t:now neg | n1 En speaker | n2 En D Duration",
    "n0 Ev Know agent:n1 topic:n2 t:now neg | n1 En speaker | n2 En D Thing",
    "n0 Ev Know agent:n1 topic:n2 t:fut neg | n1 En unknown | n2 Nx 0+0",
    "n0 Ev See agent:n1 theme:n2 t:fut | n1 En speaker | n2 En unknown",
    "n0 Ev Say agent:n1 topic:n2 neg m:can | n1 En speaker | n2 Nx 0+0",
];

/// Whether the message is one of the set misses: its row's words are said in every register, since no other wording of
/// that meaning is English ("I don't know of any person.").
pub(in crate::english) fn miss(m: &Message) -> bool {
    static SET: std::sync::OnceLock<Vec<Message>> = std::sync::OnceLock::new();
    let set = SET.get_or_init(|| MISSES.iter().filter_map(|n| Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {n}")).ok()).collect());
    set.iter().any(|x| x.act == m.act && x.nodes == m.nodes)
}

/// The wording of `m` when it is one of these lines.
pub(in crate::english) fn wording(m: &Message, reg: Register) -> Option<String> {
    which_of_names(m).or_else(|| at_odds(m)).or_else(|| greeted(m)).or_else(|| still_alive(m)).or_else(|| better(m, reg))
}

/// "Do you mean Ada or Bran?", when the message asks which of some names is meant.
pub(in crate::english) fn which_of_names(m: &Message) -> Option<String> {
    let Some(Node::Op { op: Op::Or, args }) = m.nodes.first().filter(|_| m.act == Act::Clarify) else { return None };
    let names = args.iter().map(|a| name(m, *a)).collect::<Option<Vec<&str>>>()?;
    let (last, first) = names.split_last()?;
    (!first.is_empty()).then(|| format!("Do you mean {} or {last}?", first.join(", ")))
}

/// The name a node is, or the name a read line asks about: "you mean Ada" is told as who is meant to be.
fn name(m: &Message, id: NodeId) -> Option<&str> {
    match m.nodes.get(usize::from(id.0)) {
        Some(Node::En(Ent::Name(k))) => m.names.get(usize::from(*k)).map(String::as_str),
        Some(Node::Ev { concept, roles, .. }) if legend::name_of(*concept) == "Be" => match roles.as_slice() {
            [(Role::Theme, who), (Role::Quality, q)] if matches!(m.nodes.get(usize::from(q.0)), Some(Node::En(Ent::Unknown))) => name(m, *who),
            _ => None,
        },
        _ => None,
    }
}

/// The one who does or says, as a subject.
fn subject(m: &Message, id: NodeId) -> Option<String> {
    match m.nodes.get(usize::from(id.0)) {
        Some(Node::En(Ent::Speaker)) => Some("I".to_string()),
        Some(Node::En(Ent::Addressee)) => Some("You".to_string()),
        _ => name(m, id).map(str::to_string),
    }
}

/// "Ada and Bran are at odds.": a standing quarrel of two who are named.
fn at_odds(m: &Message) -> Option<String> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if m.act != Act::Assert || attrs.aspect != Some(Aspect::State) || attrs.negative || legend::name_of(*concept) != "Quarrel" || roles.len() != 2 {
        return None;
    }
    let of = |r: Role| name(m, roles.iter().find(|x| x.0 == r)?.1);
    Some(format!("{} and {} are at odds.", of(Role::Agent)?, of(Role::Patient)?))
}

/// The agent of a greeting that was given and nothing more.
fn greeter(m: &Message, id: NodeId) -> Option<NodeId> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.get(usize::from(id.0)) else { return None };
    let past = attrs.tense.is_some_and(|t| t.0 == Tense::Past);
    match roles.as_slice() {
        [(Role::Agent, who)] if past && !attrs.negative && legend::name_of(*concept) == "Greet" => Some(*who),
        _ => None,
    }
}

/// "I said hello.", and a greeting quoted from a line that was said: `I said, "Hello."`.
fn greeted(m: &Message) -> Option<String> {
    if m.act != Act::Assert && m.act != Act::Report {
        return None;
    }
    if let Some(Node::Op { op: Op::Says, args }) = m.nodes.first() {
        let [holder, said] = args.as_slice() else { return None };
        greeter(m, *said)?;
        return Some(format!("{} said, \"Hello.\"", subject(m, *holder)?));
    }
    Some(format!("{} said hello.", subject(m, greeter(m, NodeId(0))?)?))
}

/// "Is your father still alive?": whether one of the family lives, with nothing asked of where.
fn still_alive(m: &Message) -> Option<String> {
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|x| x.0 == r).and_then(|x| m.nodes.get(usize::from(x.1 .0)));
    if m.act != Act::AskIf || legend::name_of(*concept) != "Live" || !matches!(at(Role::Place), None | Some(Node::En(Ent::Unknown))) {
        return None;
    }
    let Some(Node::En(Ent::Desc { concept: kin, of: Some(of), count: None, .. })) = at(Role::Agent) else { return None };
    let family = ["Parent", "Sibling", "Spouse", "Son", "Daughter", "Child"];
    if !family.iter().any(|f| legend::concept(f).is_some_and(|f| crate::mcl::dict::is_a(*kin, f))) {
        return None;
    }
    let whose = match m.nodes.get(usize::from(of.0)) {
        Some(Node::En(Ent::Speaker)) => "my".to_string(),
        Some(Node::En(Ent::Addressee)) => "your".to_string(),
        _ => format!("{}'s", name(m, *of)?),
    };
    Some(format!("Is {whose} {} still alive?", super::simple::noun_lemma(*kin, false)?))
}

/// "The spear is better.": which of two was asked; one of few words says the thing alone.
fn better(m: &Message, reg: Register) -> Option<String> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    if m.act != Act::Assert || m.certainty != crate::mcl::Certainty::Sure || attrs.negative || legend::name_of(*concept) != "Be" || roles.len() != 2 {
        return None;
    }
    let at = |r: Role| roles.iter().find(|x| x.0 == r).and_then(|x| m.nodes.get(usize::from(x.1 .0)));
    let Some(Node::En(Ent::Desc { concept: quality, of: None, .. })) = at(Role::Quality) else { return None };
    let Some(Node::En(Ent::Desc { concept: thing, of: None, given: true, count: None, qualities })) = at(Role::Theme) else { return None };
    if legend::name_of(*quality) != "Better" || !qualities.is_empty() {
        return None;
    }
    let thing = super::simple::noun_lemma(*thing, false)?;
    Some(if reg == Register::Curt { format!("The {thing}.") } else { format!("The {thing} is better.") })
}
