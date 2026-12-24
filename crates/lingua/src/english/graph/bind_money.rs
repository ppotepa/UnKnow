//! Readers of a captured phrase for a `bind` (docs/lingua.md 22.22): `Count` (a number alone), `Coins` (a sum of money: a number and the
//! word for a coin), `Name` (a name of one to three capitalised words) and `Poss` (a possessive determiner or a
//! possessor's name, and the noun it holds). Each reads the words under one capture by their grammar: the number and the
//! unit by the lexicon, the name by its capitals, the possessor by the class POSS of the determiner. No phrase or line is
//! listed. The readers give nodes; the lowering of `bind.rs` puts them in the message.

use crate::english::graph::classes::{has, marked, Word};
use crate::english::lexicon;
use crate::mcl::legend::{self, Class};
use crate::mcl::{Ent, Node, NodeId};

/// The amount of a sum of money: a number word, digits or an indefinite article, then the noun that names a coin
/// ("three coins", "12 coins", "a coin"). The node is the amount, in coins.
pub(super) fn coins(words: &[Word]) -> Option<Node> {
    let [count, unit] = words else { return None };
    let n = match count.text.as_str() {
        "a" | "an" => 1,
        text => lexicon::number_word(text).or_else(|| text.parse().ok())?,
    };
    let (concept, _) = lexicon::lookup(&unit.text).noun?;
    (n > 0 && Some(concept.mcl()) == legend::concept("Coin")).then_some(Node::Nu { n, coins: true })
}

/// A number alone, as a word or in digits ("two", "12"): how many of what the talk is about.
pub(super) fn count(words: &[Word]) -> Option<Node> {
    let [only] = words else { return None };
    let n = lexicon::number_word(&only.text).or_else(|| only.text.parse().ok())?;
    (n > 0).then_some(Node::Nu { n, coins: false })
}

/// The index of a name in the names of the message, added when it is new.
fn name_index(name: String, names: &mut Vec<String>) -> Option<u8> {
    let k = names.iter().position(|n| *n == name).unwrap_or_else(|| {
        names.push(name);
        names.len() - 1
    });
    u8::try_from(k).ok()
}

/// A name of one to three words that all begin with a capital ("Old Tom Miller", "The Ember Plow"): one named entity
/// with the whole name. A single word that is also a noun of the lexicon stays a noun.
pub(super) fn name(words: &[Word], names: &mut Vec<String>) -> Option<Ent> {
    // a told name (graph/classes.rs) may be a noun too: "They call me Smith."
    if words.iter().any(|w| !w.cap) || (words.len() == 1 && !has(&words[0], "TOLD") && lexicon::lookup(&words[0].text).noun.is_some()) {
        return None;
    }
    name_of(words, names)
}

/// The words as one name, as they are written.
pub(super) fn name_of(words: &[Word], names: &mut Vec<String>) -> Option<Ent> {
    let name = words.iter().map(|w| w.orig.as_str()).collect::<Vec<_>>().join(" ");
    crate::mcl::good_name(&name).then_some(())?;
    Some(Ent::Name(name_index(name, names)?))
}

/// The possessor the words before the noun stand for: the speaker for the first-person determiner, the listener for the
/// second (a word of the class POSS), or a name with the possessive ending, which the tokenizer makes a word of its own
/// ("Tom" "'s").
pub(super) fn possessor(before: &[Word], names: &mut Vec<String>) -> Option<Ent> {
    match before {
        [det] if marked(det, "POSS", "speaker") => Some(Ent::Speaker),
        [det] if marked(det, "POSS", "addressee") => Some(Ent::Addressee),
        [owner @ .., ending] if ending.orig == "'s" => name(owner, names),
        _ => None,
    }
}

/// A possessive phrase: the possessor and the noun it holds ("my grain", "your axe", "Tom's axe"). The nodes are the
/// possessor and the described thing, whose `of` points to the possessor; `at` is the number the first node takes in the
/// message. None when the noun is an event or more words stand between.
pub(super) fn poss(words: &[Word], names: &mut Vec<String>, at: usize) -> Option<Vec<Node>> {
    let (noun, before) = words.split_last()?;
    let owner = possessor(before, names)?;
    let (concept, _) = lexicon::lookup(&noun.text).noun?;
    let concept = concept.mcl();
    (legend::get(concept)?.class != Class::Event).then_some(())?;
    let of = NodeId(u8::try_from(at).ok()?);
    let thing = Ent::Desc { concept, count: None, qualities: Vec::new(), of: Some(of), given: true };
    Some(vec![Node::En(owner), Node::En(thing)])
}
