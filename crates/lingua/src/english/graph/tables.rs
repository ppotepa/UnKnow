//! What the tables of the package say over a recipe: a preposition of an `attach` line names the role of its phrase, and
//! a participle that is also an adjective is a state when nobody is said to do it.

use super::super::analyze::{generic_reading, Generic};
use super::super::families::Kind;
use super::classes::Word;
use grammar::Tree;
use crate::mcl::{self, Ent, Message, Node, Role};

/// The kind of what fills a role, as the older reader names the kind of a preposition's child.
pub(super) fn kind_of(node: &Node) -> Option<Kind> {
    use mcl::legend::Class;
    match node {
        Node::En(Ent::Name(_) | Ent::Person(_) | Ent::Speaker | Ent::Addressee) => Some(Kind::Person),
        Node::En(Ent::Desc { concept, .. }) if mcl::legend::name_of(*concept) == "Coin" => Some(Kind::Money),
        Node::En(Ent::Desc { concept, .. }) => match mcl::legend::get(*concept)?.class {
            Class::Animal => Some(Kind::Animal),
            Class::Place => Some(Kind::Place),
            Class::Thing | Class::Material => Some(Kind::Goods),
            _ => None,
        },
        _ => None,
    }
}

/// The place of the root deed, taken by the role the table of families gives its preposition and kind, when the table
/// names another role that nothing holds yet.
pub(super) fn attached(m: Message, words: &[Word]) -> Message {
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return m };
    let places: Vec<usize> = (0..roles.len()).filter(|i| roles[*i].0 == Role::Place).collect();
    let [at] = places[..] else { return m };
    let Some(kind) = m.nodes.get(usize::from(roles[at].1 .0)).and_then(kind_of) else { return m };
    let Some(prep) = words.iter().rev().find(|w| w.cls.iter().any(|c| c.class == "PREP")) else { return m };
    let table = super::super::attach::table();
    let Generic::Role(role) = generic_reading(table, table.view_of_concept(*concept), &prep.text, Some(kind)) else { return m };
    if role == Role::Place || roles.iter().any(|(r, _)| *r == role) {
        return m;
    }
    let mut out = m.clone();
    if let Some(Node::Ev { roles, .. }) = out.nodes.first_mut() {
        roles[at].0 = role;
    }
    let out = out.canonical();
    if out.validate().is_ok() { out } else { m }
}

/// "The shop is shut.": a passive construction whose participle the lexicon also has as an adjective, with no doer said.
/// The line says a state, so the passive is not its reading.
pub(super) fn states_rather_than_is_done(construction: &str, tree: &Tree, words: &[Word]) -> bool {
    construction.starts_with("passive")
        && !words.iter().any(|w| w.text == "by")
        && tree.kid(0, "L").and_then(|n| super::meaning::token_of(tree, n)).is_some_and(|t| {
            // "Were you born here?": an adjective that is what one did says no state
            words[t].cls.iter().any(|c| c.class == "ADJ") && crate::english::entry::entries_for(&words[t].text).any(|e| e.cat == crate::english::morph::Cat::Adj && e.concept.and_then(mcl::legend::get).is_some_and(|e| e.class != mcl::legend::Class::Event))
        })
}

/// "I can bring bread for 8 coins.": a sum of coins is what the deed is done for, never where it goes or what it is made of.
fn priced(m: Message) -> Message {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return m };
    let coins = |id: &mcl::NodeId| matches!(m.nodes.get(usize::from(id.0)), Some(Node::Nu { coins: true, .. }));
    let astray = roles.iter().position(|(r, id)| matches!(r, Role::Goal | Role::Source | Role::Instrument | Role::Beneficiary | Role::Purpose) && coins(id));
    let (Some(at), false) = (astray, roles.iter().any(|(r, _)| *r == Role::Amount)) else { return m };
    let mut out = m.clone();
    // "I can make the axe for 3 coins.": what one can do for a price is offered
    let own = roles.iter().any(|(r, id)| *r == Role::Agent && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Speaker)));
    if let (mcl::Act::Assert, true, Some(Node::Ev { attrs, .. })) = (m.act, own, m.nodes.first()) {
        if attrs.modality == mcl::Modality::Can && !attrs.negative && attrs.aspect.is_none() && m.certainty == mcl::Certainty::Sure {
            out.act = mcl::Act::Offer;
        }
    }
    if let Some(Node::Ev { roles, .. }) = out.nodes.first_mut() {
        roles[at].0 = Role::Amount;
        // "make bread for you for 8 coins": the one it is made for is not what it is made of
        if let Some(who) = roles.iter().position(|(r, id)| *r == Role::Source && matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Speaker | Ent::Addressee)))) {
            roles[who].0 = Role::Beneficiary;
        }
    }
    let done = out.canonical();
    if done.validate().is_ok() {
        return done;
    }
    // a thing brought is brought somewhere: with no place said, it is not known where
    out.nodes.push(Node::En(Ent::Unknown));
    let to = mcl::NodeId(u8::try_from(out.nodes.len() - 1).unwrap_or(0));
    if let Some(Node::Ev { roles, .. }) = out.nodes.first_mut() {
        roles.push((Role::Goal, to));
    }
    let done = out.canonical();
    if done.validate().is_ok() { done } else { m }
}

/// "Why don't we go to the workshop?": no reason is asked for, a deed done together is proposed.
fn proposed(m: Message, words: &[Word]) -> Message {
    let said = |t: &str| words.iter().any(|w| w.text == t);
    let Some(Node::Ev { roles, attrs, .. }) = m.nodes.first() else { return m };
    let own = roles.iter().any(|(r, id)| *r == Role::Agent && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Speaker)));
    let now = attrs.tense.is_none_or(|t| t.0 == mcl::Tense::Now) && attrs.aspect.is_none();
    if m.act != mcl::Act::AskWh || !attrs.negative || !own || !now || !said("why") || !said("we") {
        return m;
    }
    let mut out = m.clone();
    (out.act, out.certainty) = (mcl::Act::Propose, mcl::Certainty::Sure);
    if let Some(Node::Ev { roles, attrs, .. }) = out.nodes.first_mut() {
        roles.retain(|(r, _)| *r != Role::Cause);
        (attrs.negative, attrs.tense) = (false, None);
    }
    let out = out.canonical();
    if out.validate().is_ok() { out } else { m }
}

/// What the line says over the message a recipe or a clause gave: the attach lines of the package, and "best", which the
/// lemma reads as plain "good".
pub(in crate::english) fn tidied(m: Message, words: &[Word]) -> Message {
    let mut m = proposed(priced(attached(m, words)), words);
    let best = crate::english::Quality::Best.mcl();
    let good = crate::english::Quality::Good.mcl();
    if let (Some(best), Some(good), true) = (best, good, words.iter().any(|w| w.text == "best")) {
        for node in &mut m.nodes {
            if let Node::En(Ent::Desc { concept, qualities, .. }) = node {
                if *concept == good {
                    *concept = best;
                }
                for q in qualities.iter_mut().filter(|q| **q == good) {
                    *q = best;
                }
            }
        }
    }
    m
}
