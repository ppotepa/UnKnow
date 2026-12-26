//! What a reading of a line leaves out (docs/lingua.md 22.25). An older reader takes the words of a line it knows a place for, and
//! says nothing of the rest: "How much is the big jug?" asked with no jug. A noun of the line that stands for a thing, and that no
//! node of the message is, is told as left out, so that the hearer does not answer as if it had heard the whole.

use super::bind::group;
use super::classes::{classify, has, marked, Word};
use crate::english::Analysis;
use crate::mcl::legend::{self, Class};
use crate::mcl::dict::is_a;
use crate::mcl::{Act, Concept, Ent, Message, Node};

/// The concepts a message holds, and how many of its nodes are things the legend has no concept for.
fn held(messages: &[Message]) -> (Vec<Concept>, usize) {
    let (mut concepts, mut beyond) = (Vec::new(), 0);
    for node in messages.iter().flat_map(|m| &m.nodes) {
        match node {
            Node::En(Ent::Desc { concept, qualities, .. }) => {
                concepts.push(*concept);
                concepts.extend(qualities);
            }
            Node::En(Ent::Kind(concept)) => concepts.push(*concept),
            Node::Ev { concept, .. } => concepts.push(*concept),
            Node::En(Ent::Entry(_) | Ent::Canon(_) | Ent::Person(_) | Ent::Place(_) | Ent::Thing(_) | Ent::Record(_)) => beyond += 1,
            _ => {}
        }
    }
    (concepts, beyond)
}

/// Whether the word names a thing and nothing else: "house", and not "work", "rest" or a name.
fn a_thing(w: &Word) -> bool {
    has(w, "N") && !["V", "ADJ", "ADV", "PRON", "NAME", "SITESTART", "SITEMIDDLE", "SITEHEAD", "TIME", "PREP", "DET", "MEASURE"].iter().any(|c| has(w, c)) && !marked(w, "N", "light")
}

/// The first noun of the line that no node of the reading stands for.
pub(in crate::english) fn left_out(text: &str, a: &Analysis) -> Option<(usize, usize)> {
    let messages: Vec<Message> = a.sentences.iter().chain(a.readings.first()).map(|r| crate::english::speech::heard(r).0).collect();
    if messages.is_empty() || !messages.iter().all(|m| matches!(m.act, Act::AskIf | Act::AskWh | Act::Assert | Act::Request)) {
        return None;
    }
    let (concepts, mut beyond) = held(&messages);
    for w in classify(text).iter().filter(|w| a_thing(w)) {
        let said = match group::noun(&w.text) {
            Some((c, _)) if legend::get(c).is_none_or(|e| !matches!(e.class, Class::Thing | Class::Place | Class::Animal | Class::Material | Class::Trade)) => true,
            Some((c, _)) => concepts.iter().any(|&h| is_a(h, c) || is_a(c, h)),
            None if beyond > 0 => {
                beyond -= 1;
                true
            }
            None => false,
        };
        if !said {
            return Some(w.span);
        }
    }
    None
}
