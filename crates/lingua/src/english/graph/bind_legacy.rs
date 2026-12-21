//! The older reading of a told lack ("There is no bread at the inn."), kept behind `bind::set_native(false)` so the
//! recipe of the grammar can be compared with it (docs/lingua.md 22.22). It is the former `told_lack` of `meaning.rs`,
//! with the words of the former `binding::EXISTENTIAL` written here and no test of the construction's name: the
//! caller decides when it applies. Nothing else calls it.

use super::super::classes::Word;
use crate::mcl::{self, Message, Node};
use grammar::Tree;

/// The determiner that lacks, the prepositions of the place, and the event of the stock.
const LACKS: &str = "no";
const PLACES: [&str; 2] = word_list!(BIND_LEGACY_PLACES);
const EVENT: &str = "Have";

/// The token of a leaf node.
fn token_of(tree: &Tree, n: usize) -> Option<usize> {
    tree.nodes.get(n)?.leaf.as_ref().map(|l| l.token)
}

/// A negative `Have` of the thing as the theme, no holder known, and the place as the place role. None when the line
/// is another shape: a qualifier or a number before the thing, a determiner that is not the one that lacks, or more
/// after the thing than one place phrase that a place noun fills.
pub(super) fn told_lack(tree: &Tree, words: &[Word]) -> Option<Message> {
    let s = tree.kid(0, "S").filter(|&s| tree.nodes[s].sym == "Np" && tree.kid(0, "neg").is_none())?;
    let phrase = |np: usize| -> Option<(mcl::Concept, Option<String>)> {
        if ["m", "n", "q"].iter().any(|label| tree.kid(np, label).is_some()) {
            return None;
        }
        let head = token_of(tree, tree.kid(np, "h")?)?;
        let (concept, _) = crate::english::lexicon::lookup(&words[head].text).noun?;
        let det = tree.kid(np, "d").and_then(|d| token_of(tree, d)).map(|t| words[t].text.clone());
        Some((concept.mcl(), det))
    };
    let (thing, det) = phrase(s)?;
    if det.as_deref() != Some(LACKS) || !matches!(mcl::legend::get(thing)?.class, mcl::legend::Class::Thing | mcl::legend::Class::Material) {
        return None;
    }
    let rests: Vec<usize> = tree.nodes[0].kids.iter().copied().filter(|&k| tree.nodes[k].sym == "Rest").collect();
    let place = match rests.as_slice() {
        [] => None,
        [rest] => {
            let [pp] = tree.nodes[*rest].kids.as_slice() else { return None };
            let [prep, np] = tree.nodes[*pp].kids.as_slice() else { return None };
            let said = &words[token_of(tree, *prep)?].text;
            if tree.nodes[*pp].sym != "Pp" || tree.nodes[*np].sym != "Np" || !PLACES.contains(&said.as_str()) {
                return None;
            }
            let (place, det) = phrase(*np)?;
            if mcl::legend::get(place)?.class != mcl::legend::Class::Place {
                return None;
            }
            Some((place, matches!(det.as_deref(), Some("the" | "that" | "this"))))
        }
        _ => return None,
    };
    let desc = |concept, given| Node::En(mcl::Ent::Desc { concept, count: None, qualities: Vec::new(), of: None, given });
    let mut nodes = vec![Node::En(mcl::Ent::Unknown), desc(thing, false)];
    let mut roles = vec![(mcl::Role::Agent, mcl::NodeId(1)), (mcl::Role::Theme, mcl::NodeId(2))];
    if let Some((place, given)) = place {
        nodes.push(desc(place, given));
        roles.push((mcl::Role::Place, mcl::NodeId(3)));
    }
    roles.sort_by_key(|(role, _)| *role);
    let attrs = mcl::Attrs { negative: true, ..mcl::Attrs::NONE };
    nodes.insert(0, Node::Ev { concept: mcl::legend::concept(EVENT)?, roles, attrs });
    let m = Message {
        act: mcl::Act::Assert,
        speaker: mcl::Ent::Speaker,
        addressee: mcl::Ent::Addressee,
        certainty: mcl::Certainty::Sure,
        source: mcl::Source::None,
        nodes,
        names: Vec::new(),
    };
    m.validate().ok().map(|_| m.canonical())
}
