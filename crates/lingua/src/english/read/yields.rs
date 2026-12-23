//! Whether the listener has the words of a reading.

use super::Analysis;
use crate::mcl::{Ent, Node};

/// Whether the listener knows every word the message of a reading needs. A row knows only the grammar: a line with a word the
/// listener lacks goes to the readers that say which word it was.
pub(super) fn within(a: &Analysis, cx: &super::LanguageContext) -> bool {
    let knows = |c: &crate::mcl::Concept| super::adapt::from_legend(*c).is_none_or(|c| super::known(cx, c));
    a.readings.iter().chain(&a.sentences).all(|r| {
        super::adapt::reading_to_mcl(r).0.nodes.iter().all(|n| match n {
            Node::Ev { concept, .. } => knows(concept),
            Node::En(Ent::Desc { concept, qualities, .. }) => knows(concept) && qualities.iter().all(knows),
            _ => true,
        })
    })
}
