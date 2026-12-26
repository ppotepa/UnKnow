//! Whether an answer answers its question (switch `basis`). It names only the faults it is sure of; anything it cannot
//! tell is `Unchecked` and stands, since an answer in other terms (a yes by a want, a place for a place, the age for "old")
//! is an answer. No event and no concept is named here (decision 454).
use lingua::mcl::{dict, legend, Act, Certainty, Concept, Ent, Message, Modality, Node, NodeId, Role};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cover {
    Covers,
    OffEvent,
    DropsRole(Role),
    /// The line asks nothing, the answer is a refusal, a not-knowing, a referral or a question back, or nothing sure can
    /// be told of the pair.
    Unchecked,
}

/// The roles that say what a question is about. When, where, with what and how may be left out of an answer.
const CORE: [Role; 6] = [Role::Agent, Role::Patient, Role::Theme, Role::Topic, Role::Quality, Role::Recipient];

/// Whether `answer` answers `question`, by what the question gives: every core role filled with something that is neither
/// asked nor unknown is looked for among the nodes of the answer. One that meets none of them is off the question; one of
/// the same event has to meet them all, unless the question is of a part ("What are you good at?"): then it says that part.
pub(crate) fn cover(question: &Message, answer: &Message) -> Cover {
    if !matches!(question.act, Act::AskIf | Act::AskWh) || answer.act != Act::Assert || answer.certainty == Certainty::DontKnow {
        return Cover::Unchecked;
    }
    let (Some(Node::Ev { concept: asked, roles, attrs }), Some(Node::Ev { concept: said, roles: said_roles, attrs: said_attrs })) =
        (question.nodes.first(), answer.nodes.first())
    else {
        return Cover::Unchecked;
    };
    // advice, offers, abilities and "I can't say." are answered in other terms
    if attrs.modality != Modality::None || said_attrs.modality != Modality::None {
        return Cover::Unchecked;
    }
    if let Some(mismatch) = property_gap(question, answer) {
        return mismatch;
    }
    // what the composer words by itself (a name of the world, "it", "tomorrow") is a hole in the message: not to be judged
    if said_roles.iter().any(|&(r, id)| CORE.contains(&r) && node(answer, id).is_none_or(|n| matches!(n, Node::Nx { .. } | Node::En(Ent::Unknown)))) {
        return Cover::Unchecked;
    }
    let mut given = 0;
    let mut met = 0;
    let mut others = 0;
    let mut unmet = None;
    for &(role, id) in roles.iter().filter(|(r, _)| CORE.contains(r)) {
        let Some(filler) = node(question, id).filter(|n| concrete(n)) else { continue };
        // "What is the news?": the answer says what it is, and need not name it
        if matches!(role, Role::Theme | Role::Quality) && matches!(filler, Node::En(Ent::Desc { of: None, .. }))
            && roles.iter().any(|&(r, at)| matches!(r, Role::Theme | Role::Quality) && node(question, at) == Some(&Node::En(Ent::Asked)))
        {
            continue;
        }
        // a place read as how someone is ("Do you feel well?") is a word misread, and trouble is told of in any terms
        if concept_of(filler).is_some_and(|c| an_event(c) || (role == Role::Quality && class(c) == Some(legend::Class::Place))) {
            continue;
        }
        if meets(question, role, filler, answer) {
            given += 1;
            met += 1;
        } else if is_person(filler) && said_roles.iter().any(|&(r, at)| r == role && node(answer, at).is_some_and(is_person)) {
            // "Do you sell bread?" / "The baker sells bread.": who does it instead is an answer
            others += 1;
        } else {
            given += 1;
            unmet = unmet.or(Some(role));
        }
    }
    // "Is there a well near here?" / "The Well is a well.": one named is an answer to whether there is one
    let one_named = unmet == Some(Role::Quality) && roles.iter().any(|(r, id)| *r == Role::Theme && matches!(node(question, *id), Some(Node::En(Ent::Desc { given: false, of: None, .. }))))
        && said_roles.iter().any(|(r, id)| *r == Role::Theme && matches!(node(answer, *id), Some(Node::En(Ent::Name(_) | Ent::Place(_) | Ent::Person(_) | Ent::Thing(_)))));
    if one_named || others > 0 && unmet.is_none() {
        return Cover::Unchecked;
    }
    if given > 0 && met == 0 {
        Cover::OffEvent
    } else if question.act == Act::AskIf && kin_events(*asked, *said) {
        unmet.map_or(Cover::Covers, Cover::DropsRole)
    } else {
        Cover::Unchecked
    }
}

/// A yes/no question about a person's state needs that person's property.
/// Leave actions with their own object and answers in other terms alone.
pub(super) fn property_gap(question: &Message, answer: &Message) -> Option<Cover> {
    fn at(m: &Message, wanted: Role) -> Option<&Node> {
        let Node::Ev { roles, .. } = m.nodes.first()? else { return None };
        node(m, roles.iter().find(|(r, _)| *r == wanted)?.1)
    }
    fn subject(m: &Message) -> Option<&Ent> {
        let Node::Ev { attrs, .. } = m.nodes.first()? else { return None };
        if attrs.modality != Modality::None {
            return None;
        }
        match (at(m, Role::Agent), at(m, Role::Theme)) {
            (Some(Node::En(who)), None) | (None, Some(Node::En(who))) => Some(who),
            _ => None,
        }
    }

    if question.act != Act::AskIf || answer.act != Act::Assert || answer.certainty == Certainty::DontKnow {
        return None;
    }
    let who = subject(question)?;
    if !matches!(who, Ent::Speaker | Ent::Addressee | Ent::Person(_) | Ent::Name(_)) {
        return None;
    }
    let asked = concept_of(at(question, Role::Quality)?)?;
    if !matches!(class(asked), Some(legend::Class::Quality | legend::Class::Feeling)) {
        return None;
    }
    let said = subject(answer)?;
    let quality = at(answer, Role::Quality).and_then(concept_of);
    // A companion may answer a question about living alone. A place by itself cannot.
    let place_only = at(answer, Role::Place).is_some_and(concrete) && !at(answer, Role::Side).is_some_and(concrete);
    if quality.is_none() && !place_only {
        return None;
    }
    if matches!(said, Ent::Unknown) {
        let missing = if at(answer, Role::Agent).is_some() { Role::Agent } else { Role::Theme };
        return Some(Cover::DropsRole(missing));
    }
    if !same_one(question, who, answer, said) {
        return Some(Cover::OffEvent);
    }
    if quality.is_some_and(|q| kin_events(asked, q) || dict::related(asked, dict::Rel::Opposite).contains(&q)) {
        return None;
    }
    Some(Cover::DropsRole(Role::Quality))
}

/// Whether an answer to "why" gives a cause: a role of cause that is filled, or a clause joined by a reason. True of any other question.
pub(crate) fn gives_a_cause(question: &Message, answer: &Message) -> bool {
    let causes = |m: &Message| m.nodes.iter().filter_map(|n| match n {
        Node::Ev { roles, .. } => roles.iter().find(|(r, _)| *r == Role::Cause).and_then(|(_, id)| node(m, *id)).cloned(),
        _ => None,
    }).collect::<Vec<_>>();
    let asked = Node::En(Ent::Asked);
    !(question.act == Act::AskWh && causes(question).contains(&asked)) || causes(answer).iter().any(|n| *n != asked)
        || matches!(answer.nodes.first(), Some(Node::Op { op: lingua::mcl::Op::Because, .. }))
}

/// Whether the answer is of the place the question names. True of a question that names none.
pub(crate) fn of_the_place(question: &Message, answer: &Message) -> bool {
    let Some(Node::Ev { roles, .. }) = question.nodes.first() else { return true };
    roles.iter().filter(|(r, _)| *r == Role::Place).filter_map(|&(r, id)| node(question, id).map(|n| (r, n)))
        .filter(|(_, n)| concrete(n) && concept_of(n).is_none_or(|c| !matches!(legend::name_of(c), "Town" | "Here" | "Near")))
        // another kind of place is another place, though both are places
        .all(|(r, n)| match concept_of(n) {
            Some(c) => answer.nodes.iter().any(|x| matches!(x, Node::En(Ent::Place(_) | Ent::Name(_))) || concept_of(x).is_some_and(|k| kin_events(k, c))),
            None => meets(question, r, n, answer),
        })
}

fn node(m: &Message, id: NodeId) -> Option<&Node> {
    m.nodes.get(usize::from(id.0))
}

fn concrete(n: &Node) -> bool {
    matches!(
        n,
        Node::Ev { .. }
            | Node::Nu { .. }
            | Node::En(Ent::Speaker | Ent::Addressee | Ent::Person(_) | Ent::Place(_) | Ent::Thing(_) | Ent::Name(_) | Ent::Desc { .. } | Ent::Kind(_))
    )
}

/// The concept a noun of the message names; none for an event of its own.
fn concept_of(n: &Node) -> Option<Concept> {
    match n {
        Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) => Some(*concept),
        _ => None,
    }
}

/// Whether the noun names something that happens, in the legend or in the world's files ("trouble").
fn an_event(c: Concept) -> bool {
    let graph = worldgraph::graph();
    class(c) == Some(legend::Class::Event)
        || graph.by_name(&legend::name_of(c).to_lowercase()).zip(graph.by_name("event")).is_some_and(|(n, event)| graph.is_under(n, event))
}

fn is_person(n: &Node) -> bool {
    match n {
        Node::En(Ent::Speaker | Ent::Addressee | Ent::Person(_)) => true,
        Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) => of_persons(*concept),
        _ => false,
    }
}

fn kin_events(a: Concept, b: Concept) -> bool {
    dict::is_a(a, b) || dict::is_a(b, a)
}

fn class(c: Concept) -> Option<legend::Class> {
    legend::get(c).map(|e| e.class)
}

fn of_persons(c: Concept) -> bool {
    matches!(class(c), Some(legend::Class::Person | legend::Class::Trade))
}

/// One a kind of the other, of one class of the legend, or a tie and the person it is had with ("a family", "a child").
fn kin(a: Concept, b: Concept) -> bool {
    let tie = |x, y| class(x) == Some(legend::Class::Relation) && of_persons(y);
    kin_events(a, b) || (class(a).is_some() && class(a) == class(b)) || tie(a, b) || tie(b, a)
}

/// Whether some node of the answer is what the question puts in `role`, the speaker and the addressee swapped.
fn meets(question: &Message, role: Role, filler: &Node, answer: &Message) -> bool {
    // a number or a price tells of the thing or the quality asked
    if matches!(role, Role::Theme | Role::Quality) && answer.nodes.iter().any(|n| matches!(n, Node::Nu { .. })) {
        return true;
    }
    match filler {
        Node::Ev { concept, .. } => answer.nodes.iter().any(|n| matches!(n, Node::Ev { concept: c, .. } if kin_events(*c, *concept))),
        Node::Nu { .. } => answer.nodes.contains(filler),
        Node::En(Ent::Desc { concept, given, of, .. }) => {
            described(*concept, *given || of.is_some(), answer)
                // "What is your job?" / "I am a smith.": the answer tells of the one whose it is
                || of.and_then(|id| node(question, id)).is_some_and(|holder| concrete(holder) && meets(question, role, holder, answer))
                // "Busy day?" / "I am busy.": how a time is, is how the one asked has it
                || (*given && class(*concept) == Some(legend::Class::Time) && answer.nodes.contains(&Node::En(Ent::Speaker)))
        }
        Node::En(Ent::Kind(concept)) => described(*concept, false, answer),
        Node::En(who) => answer.nodes.iter().any(|n| matches!(n, Node::En(e) if same_one(question, who, answer, e))),
        Node::Op { .. } | Node::Nx { .. } => false,
    }
}

/// `held` is a thing the hearer knows or someone's own: the bare kind of it is another thing.
fn described(concept: Concept, held: bool, answer: &Message) -> bool {
    // "I don't have horses." denies this horse too; of the thing itself ("Apples aren't fresh.") it is another matter
    let denied = matches!(answer.nodes.first(), Some(Node::Ev { roles, attrs, .. }) if attrs.negative && roles.iter().any(|(r, _)| *r == Role::Agent));
    let held = held && !denied;
    answer.nodes.iter().any(|n| match n {
        Node::En(Ent::Desc { concept: c, given, of, count, .. }) => {
            let bare = !given && of.is_none() && count.is_none();
            !(held && bare && *c == concept) && kin(*c, concept)
        }
        Node::En(Ent::Kind(c)) => !(held && *c == concept) && kin(*c, concept),
        // a named one may be the one described: the message does not show that it is not
        Node::En(Ent::Person(_)) => of_persons(concept),
        Node::En(Ent::Place(_)) => class(concept) == Some(legend::Class::Place),
        Node::En(Ent::Thing(_)) => class(concept) == Some(legend::Class::Thing),
        // the days have names too ("Friday")
        Node::En(Ent::Name(_)) => of_persons(concept) || matches!(class(concept), Some(legend::Class::Place | legend::Class::Time)),
        _ => false,
    })
}

/// Whether the two name one, or nothing in the messages shows that they do not (a name against an id, a description).
fn same_one(question: &Message, asked: &Ent, answer: &Message, said: &Ent) -> bool {
    match (asked, said) {
        (Ent::Speaker, Ent::Addressee) | (Ent::Addressee, Ent::Speaker) => true,
        (Ent::Speaker | Ent::Addressee, _) => false,
        (Ent::Person(a), Ent::Person(b)) | (Ent::Place(a), Ent::Place(b)) | (Ent::Thing(a), Ent::Thing(b)) => a == b,
        (Ent::Name(a), Ent::Name(b)) => question.names.get(usize::from(*a)) == answer.names.get(usize::from(*b)),
        (Ent::Name(_), Ent::Person(_) | Ent::Place(_) | Ent::Thing(_)) | (Ent::Person(_) | Ent::Place(_) | Ent::Thing(_), Ent::Name(_)) => true,
        (Ent::Person(_) | Ent::Name(_), Ent::Desc { concept, .. } | Ent::Kind(concept)) => of_persons(*concept),
        (Ent::Place(_), Ent::Desc { concept, .. } | Ent::Kind(concept)) => class(*concept) == Some(legend::Class::Place),
        (Ent::Thing(_), Ent::Desc { concept, .. } | Ent::Kind(concept)) => class(*concept) == Some(legend::Class::Thing),
        _ => false,
    }
}

#[cfg(test)]
#[path = "covering_tests.rs"]
mod tests;
