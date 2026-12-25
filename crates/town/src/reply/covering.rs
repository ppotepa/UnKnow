//! Whether an answer answers its question (switch `basis`). It names only the faults it is sure of; anything it cannot
//! tell is `Unchecked` and stands, since an answer in other terms (a yes by a want, a place for a place, the age for "old")
//! is an answer.
use lingua::mcl::{dict, legend, Act, Attrs, Certainty, Concept, Ent, Message, Modality, Node, NodeId, Role};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cover {
    Covers,
    OffEvent,
    DropsRole(Role),
    /// The line asks nothing, the answer is a refusal, a not-knowing, a referral or a question back, or nothing sure can
    /// be told of the pair.
    Unchecked,
}

/// The root event of a message.
struct Root<'a> {
    concept: Concept,
    roles: &'a [(Role, NodeId)],
    attrs: &'a Attrs,
}

fn root(m: &Message) -> Option<Root<'_>> {
    match m.nodes.first()? {
        Node::Ev { concept, roles, attrs } => Some(Root { concept: *concept, roles, attrs }),
        _ => None,
    }
}

fn at<'a>(m: &'a Message, root: &Root, role: Role) -> Option<&'a Node> {
    root.roles.iter().find(|(r, _)| *r == role).and_then(|(_, id)| m.nodes.get(usize::from(id.0)))
}

/// Whether any node of the message is of the concept.
fn speaks_of(m: &Message, c: Concept) -> bool {
    m.nodes.iter().any(|n| match n {
        Node::Ev { concept, .. } => *concept == c,
        Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) => *concept == c,
        _ => false,
    })
}

fn names_one_of_the_two(m: &Message) -> bool {
    m.nodes.iter().any(|n| matches!(n, Node::En(Ent::Speaker | Ent::Addressee)))
}

/// Whether `answer` answers `question`: the same root event or a kind of it, keeping what the question gives. When, where,
/// with what and how may be left out.
pub(crate) fn cover(question: &Message, answer: &Message) -> Cover {
    if !matches!(question.act, Act::AskIf | Act::AskWh) || answer.act != Act::Assert || answer.certainty == Certainty::DontKnow {
        return Cover::Unchecked;
    }
    let (Some(asked), Some(said)) = (root(question), root(answer)) else { return Cover::Unchecked };
    // advice, offers and abilities are answered in other terms; "Say" is "I can't say."
    if asked.attrs.modality != Modality::None || said.attrs.modality != Modality::None || legend::name_of(said.concept) == "Say" {
        return Cover::Unchecked;
    }
    let same = dict::is_a(said.concept, asked.concept) || dict::is_a(asked.concept, said.concept);
    if same {
        // "Do you enjoy sewing?" is not answered by a liking of something else
        if legend::name_of(asked.concept) == "Like" {
            for role in [Role::Topic, Role::Theme, Role::Patient] {
                if matches!(at(question, &asked, role), Some(Node::Ev { concept, .. }) if !speaks_of(answer, *concept)) {
                    return Cover::DropsRole(role);
                }
            }
        }
        // "Are those apples fresh?" is not answered with what apples are
        if legend::name_of(asked.concept) == "Be" && question.act == Act::AskIf && at(question, &asked, Role::Quality).is_some() {
            if let Some(Node::En(Ent::Desc { concept: thing, given: true, .. })) = at(question, &asked, Role::Theme) {
                let kind = match at(answer, &said, Role::Theme) {
                    Some(Node::En(Ent::Kind(c))) => c == thing,
                    Some(Node::En(Ent::Desc { concept, given: false, of: None, count: None, .. })) => concept == thing,
                    _ => false,
                };
                if kind {
                    return Cover::DropsRole(Role::Theme);
                }
            }
        }
        return Cover::Covers;
    }
    // "Are you happy here?" answered with a thing of the town: a question of how one is, and an answer that is of neither
    // of the two who talk and does not say the quality.
    if question.act == Act::AskIf {
        let of_hearer = [Role::Agent, Role::Theme].into_iter().any(|r| matches!(at(question, &asked, r), Some(Node::En(Ent::Addressee))));
        let quality = match at(question, &asked, Role::Quality) {
            Some(Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))) => Some(*concept),
            _ => None,
        };
        if of_hearer && quality.is_some_and(|q| !speaks_of(answer, q)) && !names_one_of_the_two(answer) {
            return Cover::OffEvent;
        }
    }
    Cover::Unchecked
}

#[cfg(test)]
#[path = "covering_tests.rs"]
mod tests;
