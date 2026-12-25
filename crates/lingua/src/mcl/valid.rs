//! Validity (lingua.md 7.4 and 15).

use super::canon::{analyse, children};
use super::legend::{self, Class};
use super::*;

/// A name: one to three words, each a capital and lower-case letters (or `'`), single spaces
/// between them, up to 32 bytes ("Ilka", "Hera Jorlley", "The Ember Plow").
pub(crate) fn good_name(s: &str) -> bool {
    let words: Vec<&str> = s.split(' ').collect();
    s.len() <= 32
        && (1..=3).contains(&words.len())
        && words.iter().all(|w| {
            let mut it = w.chars();
            matches!(it.next(), Some('A'..='Z')) && it.all(|c| c.is_ascii_lowercase() || c == '\'')
        })
}

fn is_prop(n: &Node) -> bool {
    matches!(n, Node::Ev { .. } | Node::Op { .. } | Node::Nx { .. })
}

/// A header entity: no description, no `asked` here.
fn header_ent(e: &Ent, names: usize) -> Result<(), Invalid> {
    match e {
        Ent::Name(k) if *k as usize >= names => Err(Invalid::NameMissing(*k)),
        Ent::Asked => Err(Invalid::AskedOutsideAskWh),
        Ent::Desc { .. } | Ent::Kind(_) | Ent::Canon(_) | Ent::Entry(_) => Err(Invalid::DescClass(NodeId(0))),
        _ => Ok(()),
    }
}

pub(super) fn validate(m: &Message) -> Result<(), Invalid> {
    if m.nodes.len() > MAX_NODES {
        return Err(Invalid::TooMany);
    }
    if m.names.len() > MAX_NAMES || !m.names.iter().all(|n| good_name(n)) {
        return Err(Invalid::BadName);
    }
    header_ent(&m.speaker, m.names.len())?;
    header_ent(&m.addressee, m.names.len())?;
    if let Source::Told(e) = &m.source {
        header_ent(e, m.names.len())?;
    }
    let (depth, reached) = analyse(m)?;
    // Depth first: a too-deep graph is not put in canonical form, so a node left over there is not the first fault.
    if depth > MAX_DEPTH {
        return Err(Invalid::TooDeep);
    }
    if let Some(i) = reached.iter().position(|r| !r) {
        return Err(Invalid::Unreached(NodeId(i as u8)));
    }
    let mut asked = 0usize;
    for (i, n) in m.nodes.iter().enumerate() {
        let id = NodeId(i as u8);
        match n {
            Node::Ev { concept, roles, .. } => event(m, id, *concept, roles)?,
            Node::Op { op, args } => {
                let (lo, hi) = op.arity();
                if args.len() < lo || args.len() > hi {
                    return Err(Invalid::Arity(id));
                }
                for (j, a) in args.iter().enumerate() {
                    let child = &m.nodes[a.0 as usize];
                    if j == 0 && op.has_holder() {
                        if !matches!(child, Node::En(_)) {
                            return Err(Invalid::HolderNotEntity(*a));
                        }
                    } else if !is_prop(child) && !(*op == Op::Or && m.act == Act::Clarify && matches!(child, Node::En(Ent::Name(_)))) {
                        // "Do you mean Ada or Bran?" asks between names
                        return Err(Invalid::ArgumentNotProposition(*a));
                    }
                }
            }
            Node::En(e) => {
                match e {
                    Ent::Asked => asked += 1,
                    Ent::Name(k) if *k as usize >= m.names.len() => return Err(Invalid::NameMissing(*k)),
                    // A kind is a kind of thing, beast, person, trade, place or material (docs/lingua.md 22.16).
                    Ent::Kind(c) => match legend::get(*c).map(|e| e.class) {
                        Some(Class::Thing | Class::Animal | Class::Person | Class::Trade | Class::Place | Class::Material) => {}
                        _ => return Err(Invalid::DescClass(id)),
                    },
                    // An entry of the graph: a number the graph knows by its own name, and no name of the legend
                    // (one meaning, one form: that is a `Kind`).
                    Ent::Entry(k) => {
                        let g = worldgraph::graph();
                        match g.by_key(*k) {
                            Some(n) if g.key_of(n) == *k && g.names_of("legend", n).next().is_none() => {}
                            _ => return Err(Invalid::DescClass(id)),
                        }
                    }
                    Ent::Desc { concept, count, qualities, of, .. } => {
                        match legend::get(*concept) {
                            Some(en) if en.class != Class::Event => {}
                            _ => return Err(Invalid::DescClass(id)),
                        }
                        if legend::name_of(*concept) == "ClockHour"
                            && (!matches!(count, Some(0..=24)) || of.is_some() || !qualities.is_empty()) {
                            return Err(Invalid::ClockHour(id));
                        }
                        let quality = |q: &Concept| {
                            matches!(
                                legend::get(*q).map(|e| e.class),
                                Some(Class::Quality | Class::Feeling | Class::Material)
                            )
                        };
                        if qualities.len() > 3 || !qualities.iter().all(quality) {
                            return Err(Invalid::QualityClass(id));
                        }
                    }
                    _ => {}
                }
                for c in children(n) {
                    if !matches!(m.nodes[c.0 as usize], Node::En(_)) {
                        return Err(Invalid::HolderNotEntity(id));
                    }
                }
            }
            Node::Nu { .. } | Node::Nx { .. } => {}
        }
    }
    // "What do people say about me?", "What have you heard about me?": what is said or heard is asked of a person, so no node is asked
    let about = matches!(m.nodes.first(), Some(Node::Ev { concept, roles, .. }) if matches!(legend::name_of(*concept), "Say" | "Hear")
        && roles.iter().any(|(r, n)| *r == Role::Topic && matches!(m.nodes.get(n.0 as usize), Some(Node::En(Ent::Speaker)))));
    if m.act == Act::AskWh {
        if asked != 1 && !(asked == 0 && about) {
            return Err(Invalid::AskedCount(asked));
        }
    } else if asked > 0 {
        return Err(Invalid::AskedOutsideAskWh);
    }
    Ok(())
}

fn event(m: &Message, id: NodeId, concept: Concept, roles: &[(Role, NodeId)]) -> Result<(), Invalid> {
    match legend::get(concept) {
        Some(e) if e.class == Class::Event => {}
        _ => return Err(Invalid::DescClass(id)),
    }
    let sig = legend::signature(concept);
    let words = legend::need_words(concept);
    // "Why did you refuse?", "Why won't you tell me?", "Why did you say that?": the cause is the thing asked, and what the
    // deed needs besides may be left unsaid (docs/lingua.md 22.16)
    let why = roles.iter().any(|(r, n)| *r == Role::Cause && matches!(m.nodes.get(n.0 as usize), Some(Node::En(Ent::Asked))));
    let bare = why && matches!(legend::name_of(concept), "Refuse" | "Tell" | "Say");
    for (alt, word) in sig.needs.iter().zip(words) {
        if bare {
            break;
        }
        if !alt.iter().any(|r| roles.iter().any(|(have, _)| have == r)) {
            return Err(Invalid::NeedsRole(id, word));
        }
    }
    // "How long have you lived here?": an amount may be added to an event whose time is a Duration
    let long = roles.iter().any(|(r, n)| {
        *r == Role::Time && matches!(&m.nodes[n.0 as usize], Node::En(Ent::Desc { concept, .. }) if legend::name_of(*concept) == "Duration")
    });
    for (i, (role, child)) in roles.iter().enumerate() {
        // when, where, with whom, with what, for whom, what for and why are said of any deed
        let allowed = matches!(role, Role::Time | Role::Place | Role::Until | Role::Side | Role::Instrument | Role::Beneficiary | Role::Purpose | Role::Cause)
            || (*role == Role::Amount && long)
            // a price said after any deed: "I will kill the boar for 15 coins." (docs/lingua.md 22.14)
            || (*role == Role::Amount && matches!(m.nodes.get(child.0 as usize), Some(Node::Nu { coins: true, .. })))
            || (*role == Role::Cause && why)
            || sig.may.contains(role)
            || sig.needs.iter().any(|alt| alt.contains(role));
        if !allowed || roles[..i].iter().any(|(r, _)| r == role) {
            return Err(Invalid::RoleNotAllowed(id, *role));
        }
        let held = &m.nodes[child.0 as usize];
        if *role == Role::Topic {
            // "What happened?", "What are people talking about?", "What did I promise?": what happens, is talked of or promised may
            // be the thing asked
            let asked = (matches!(held, Node::En(Ent::Asked | Ent::Unknown)) && matches!(legend::name_of(concept), "Happen" | "Talk"))
                || (matches!(held, Node::En(Ent::Asked)) && matches!(legend::name_of(concept), "Say" | "Promise"));
            // "Do you know the baker?", "I don't know of a road.": one knows a person or a thing as well as a fact
            // (decision 55, 2026-12-17)
            // and, as `Know`, one remembers a person ("Do you remember me?"), asks, tells or talks about a thing
            // ("Did I ask you about apples?", "What did I tell you?") (decision 59, 2026-12-17); one hears about a thing
            // ("Did you hear about the boar?") and what is said may be the thing asked ("What did you say?", docs/lingua.md 19.6)
            let known = matches!(held, Node::En(_)) && matches!(legend::name_of(concept), "Know" | "Remember" | "Ask" | "Tell" | "Talk" | "Hear" | "Say" | "Fight" | "Attack" | "Quarrel" | "Happen" | "Mean")
                // but not a thing left unknown: one says a fact, not nothing
                && !(matches!(held, Node::En(Ent::Unknown)) && legend::name_of(concept) == "Say");
            if !is_prop(held) && !asked && !known {
                return Err(Invalid::TopicNotProposition(*child));
            }
        } else if matches!(held, Node::Ev { .. } | Node::Op { .. }) {
            return Err(Invalid::PropositionInRole(id, *role));
        }
    }
    Ok(())
}
