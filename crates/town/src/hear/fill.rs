//! A part told after the claim: a later line names the doer, the place or the time, and the claim told before takes it.

use know::claim::Claim;
use lingua::marks::Certainty;
use lingua::mcl::legend::{self, Class};
use lingua::mcl::{self, Ent, Message, Node, NodeId, Op, Role};
use lingua::say::Arg;
use lingua::speech_plan::{Analysis, Reading};

use super::{normalise_message, reading_to_mcl, Heard, Hearing};

/// The deed told before, with what this line fills in it. None when the line fills nothing: it is then read by itself.
pub(crate) fn filled(last: &Claim, r: &Reading, h: &Hearing, wide: bool, listening: u8) -> Option<Heard> {
    if !(last.is_deed() || last.wrong()) {
        return None;
    }
    // what else the line could not carry is no matter: only the roles named are taken from it
    let (new, _) = reading_to_mcl(r);
    if new.act != mcl::Act::Assert {
        return None;
    }
    let (event, thought) = said_event(&new)?;
    let mut told = last.message().clone();
    let mut any = false;
    for (role, node) in parts(&new, event, &told, h) {
        any |= fill(&mut told, &new, role, node);
    }
    if !any {
        return None;
    }
    // the "it" of the line is the deed told before, not a claim about nobody
    let mut said = r.clone();
    said.utt.content = None;
    if thought && said.certainty == Certainty::Sure {
        said.certainty = Certainty::Think;
    }
    normalise_message(&said, h, wide, listening, &told, false, None).ok().filter(|heard| heard.held.claim != *last)
}

/// Whether a concept is of a thing, which a pronoun "it" can be taken for.
fn thing(concept: mcl::Concept) -> bool {
    legend::get(concept).is_some_and(|e| matches!(e.class, Class::Thing | Class::Material | Class::Animal))
}

/// Makes the reading of a line that filled `claim` speak of the thing of that deed where it took "it" for another, so that
/// what is kept of the line and what is shown of it say the same as the claim.
pub(crate) fn point_at(analysis: &mut Analysis, claim: &Claim) {
    let told = claim.message();
    let Some(Node::Ev { roles, .. }) = told.nodes.first() else { return };
    let Some(Node::En(Ent::Desc { concept: theme, .. })) =
        roles.iter().find(|(role, _)| *role == Role::Theme).and_then(|(_, id)| told.nodes.get(usize::from(id.0))) else { return };
    let Some(deed) = lingua::concepts::from_mcl(*theme) else { return };
    for reading in analysis.readings.iter_mut().chain(&mut analysis.sentences) {
        let Some(c) = reading.utt.content.as_mut().filter(|c| matches!(c.pred, lingua::concepts::Concept::Be | lingua::concepts::Concept::Do)) else {
            continue;
        };
        for arg in [&mut c.agent, &mut c.thing, &mut c.patient] {
            if let Arg::Thing { concept, det, referent } = arg {
                if thing(concept.mcl()) && *concept != deed {
                    (*concept, *det, *referent) = (deed, lingua::marks::Det::The, None);
                }
            }
        }
        for node in c.frame.iter_mut().filter_map(|f| f.message.as_deref_mut()).flat_map(|m| &mut m.nodes) {
            if let Node::En(Ent::Desc { concept, .. }) = node {
                if thing(*concept) {
                    *concept = *theme;
                }
            }
        }
    }
}

/// What a line says happened or was: its root, or what it is said to be thought or known ("I think it was Vad.").
fn said_event(new: &Message) -> Option<(&Node, bool)> {
    match new.nodes.first()? {
        Node::Op { op: op @ (Op::Believes | Op::Knows), args } if args.len() == 2 => {
            Some((new.nodes.get(usize::from(args[1].0))?, *op == Op::Believes))
        }
        node => Some((node, false)),
    }
}

/// The roles a line can give to a deed told before: "It was Win." and "Win did it." the doer, "It happened yesterday at the
/// market." the time and the place.
fn parts<'a>(new: &'a Message, event: &'a Node, told: &Message, h: &Hearing) -> Vec<(Role, &'a Node)> {
    let Node::Ev { concept, roles, attrs } = event else { return Vec::new() };
    if attrs.negative {
        return Vec::new();
    }
    let of = |role: Role| roles.iter().find(|(x, _)| *x == role).and_then(|(_, id)| new.nodes.get(usize::from(id.0)));
    let person = |n: &&Node| match n {
        Node::En(Ent::Name(k)) => new.names.get(usize::from(*k)).is_some_and(|name| (h.known)(name).is_some()),
        Node::En(Ent::Person(_)) => true,
        _ => false,
    };
    // "it": nothing said, or a thing. A thing is no doer, so a line that makes one of it and a person points back with "it",
    // whatever the reader took "it" for: it is the deed told last.
    let pointed = |n: Option<&Node>| match n {
        None | Some(Node::En(Ent::Unknown)) => true,
        Some(Node::En(Ent::Desc { concept, .. })) => thing(*concept),
        _ => false,
    };
    match legend::name_of(*concept) {
        "Happen" => [Role::Time, Role::Place].into_iter().filter_map(|role| of(role).map(|n| (role, n))).collect(),
        "Do" if pointed(of(Role::Theme)) => of(Role::Agent).filter(person).map(|n| (Role::Agent, n)).into_iter().collect(),
        "Be" => {
            let sides = [of(Role::Agent), of(Role::Theme), of(Role::Quality)];
            let doer = sides.into_iter().flatten().find(person);
            let it = sides.into_iter().flatten().any(|n| !person(&n) && pointed(Some(n)));
            doer.filter(|_| it).map(|n| (Role::Agent, n)).into_iter().collect()
        }
        _ => Vec::new(),
    }
}

/// Puts a node of the new line into a role the deed leaves open.
fn fill(told: &mut Message, new: &Message, role: Role, node: &Node) -> bool {
    let node = match node {
        Node::En(Ent::Name(k)) => {
            let Some(name) = new.names.get(usize::from(*k)) else { return false };
            let Ok(at) = u8::try_from(told.names.len()) else { return false };
            told.names.push(name.clone());
            Node::En(Ent::Name(at))
        }
        // a description that hangs on another node is not carried over
        Node::En(Ent::Desc { of: Some(_), .. }) | Node::En(Ent::Unknown) => return false,
        other => other.clone(),
    };
    let Some(Node::Ev { roles, .. }) = told.nodes.first() else { return false };
    let at = roles.iter().find(|(x, _)| *x == role).map(|(_, id)| usize::from(id.0));
    match at {
        Some(at) if matches!(told.nodes.get(at), Some(Node::En(Ent::Unknown))) => told.nodes[at] = node,
        Some(_) => return false,
        None => {
            let Ok(id) = u8::try_from(told.nodes.len()) else { return false };
            told.nodes.push(node);
            if let Some(Node::Ev { roles, .. }) = told.nodes.first_mut() {
                roles.push((role, NodeId(id)));
            }
        }
    }
    true
}
