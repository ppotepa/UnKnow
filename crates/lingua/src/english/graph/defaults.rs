//! The implied defaults of a reading are a property of MCL (`mcl::implied`); this module keeps the English parts: the
//! wish as an operator, and the check that the neutral list of states is the English valency's.

pub use crate::mcl::implied::{fill, implied, set_implied};

use crate::mcl::{legend, Message, Modality, Node, Op, Role};

/// A wish written as the event `Want` whose topic is an event ("Do you want me to buy bread?") is the operator
/// `Wants` of the holder and the wished event, the form the readers give and the composer says. Any other message,
/// and a negated wish, stays as it is.
pub fn wish_as_operator(m: &Message) -> Message {
    let want = legend::concept("Want");
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return m.clone() };
    if Some(*concept) != want || attrs.negative || attrs.modality != Modality::None {
        return m.clone();
    }
    let part = |role| roles.iter().find(|(r, _)| *r == role).map(|(_, id)| *id);
    let (Some(holder), Some(wished)) = (part(Role::Agent), part(Role::Topic)) else { return m.clone() };
    if roles.len() != 2 || !matches!(m.nodes.get(wished.0 as usize), Some(Node::Ev { .. })) {
        return m.clone();
    }
    let mut out = m.clone();
    out.nodes[0] = Node::Op { op: Op::Wants, args: vec![holder, wished] };
    if out.validate().is_ok() { out.canonical() } else { m.clone() }
}

#[cfg(test)]
mod tests {
    use crate::english::adapt::from_legend;
    use crate::english::frames::{valency, VerbClass};
    use crate::english::lexicon::{self, Form};

    /// The neutral list of states is what the English valency says of each verb of the legend.
    #[test]
    fn the_states_of_mcl_are_the_stative_possession_and_cognition_verbs_of_the_valency() {
        for i in 0..crate::mcl::legend::CONCEPTS.len() {
            let c = crate::mcl::Concept(i as u16);
            let derived = from_legend(c).filter(|e| e.is_verb())
                .and_then(|e| valency(lexicon::verb_word(e, Form::Base)))
                .is_some_and(|v| matches!(v.class, VerbClass::Stative | VerbClass::Possession | VerbClass::Cognition));
            assert_eq!(crate::mcl::implied::is_state(c), derived, "{}", crate::mcl::legend::name_of(c));
        }
    }
}
