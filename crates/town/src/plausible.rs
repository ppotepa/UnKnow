//! How likely a telling is to the one who hears it (docs/lingua.md section 22.16): a fixed list of rules over what the
//! listener saw, what the speaker carries, and what the canon says of rare creatures. How far a telling is believed is the
//! trust in the speaker times this. Pure: it reads the ground and changes nothing.
use kernel::PersonId;
use know::claim::Claim;
use lingua::mcl::{legend, Ent, Node};
use world::canon::{Canon, CanonId, Entry, Reality, Rel, Subject};
use world::items::Item;
use world::{Evidence, Who};

use crate::speech::Ground;

/// A telling that the listener has seen otherwise with their own eyes.
pub const CONTRADICTS_OWN: &str = "contradicts-own";
/// A telling of a kill by one who carries meat or a hide.
pub const EVIDENCE_CARRIED: &str = "evidence-carried";
/// A telling of a rare creature, out of its place or in it.
pub const RARE_OUT_OF_PLACE: &str = "rare-out-of-place";
/// A telling of a kill when no beast troubles the town any more.
pub const BEAST_GONE: &str = "beast-gone";
/// A telling of a kill by one who carries nothing of the beast, while the trouble goes on.
pub const UNPROVEN: &str = "unproven";
/// What no rule speaks of.
pub const DEFAULT: &str = "default";

/// The percent of a telling no rule speaks of; `hear.rs` reckons the others against it.
pub const NEUTRAL: u8 = 60;

/// Under this many percent a telling is doubted aloud.
pub const DOUBTED_BELOW: u8 = 20;

/// The percent and the name of the rule, the first of the list that fits.
pub fn plausible(claim: &Claim, listener: PersonId, speaker: PersonId, g: &Ground) -> (u8, &'static str) {
    if g.soc.minds.contradicting_held(listener, claim).is_some_and(|h| h.evidence >= Evidence::Witnessed) {
        return (5, CONTRADICTS_OWN);
    }
    let gist = claim.gist();
    let kill = gist.verb == "Kill" && matches!(gist.patient, Who::Beast(_) | Who::SomeBeast);
    if kill && g.soc.goods.get(speaker.index()).is_some_and(|h| h.count(Item::Meat) > 0 || h.count(Item::Hide) > 0) {
        return (95, EVIDENCE_CARRIED);
    }
    if let Some(percent) = rare_creature(claim, g) {
        return (percent, RARE_OUT_OF_PLACE);
    }
    if kill {
        return if g.sim.trouble().is_none() { (70, BEAST_GONE) } else { (30, UNPROVEN) };
    }
    (NEUTRAL, DEFAULT)
}

/// The rare creature of the canon that a node of a message speaks of, by its kind or by a description.
fn named<'a>(canon: &'a Canon, node: &Node) -> Option<&'a Entry> {
    let Node::En(ent) = node else { return None };
    let concept = match ent {
        Ent::Kind(c) => *c,
        Ent::Desc { concept, .. } => *concept,
        _ => return None,
    };
    let name = legend::name_of(concept);
    canon.entries.iter().find(|e| e.reality == Reality::Rare && e.concept == name)
}

/// For a telling of a rare creature of the canon at a place: 40 in its habitat, 5 anywhere else; none when the telling is not
/// of a rare creature or names no place.
fn rare_creature(claim: &Claim, g: &Ground) -> Option<u8> {
    let canon = &g.sim.world().canon;
    let message = claim.message();
    let creature = message.nodes.iter().find_map(|node| named(canon, node))?;
    let habitat: Vec<CanonId> = canon
        .facts
        .iter()
        .filter(|f| f.subject == Subject::Canon(creature.id) && f.rel == Rel::LivesIn)
        .filter_map(|f| f.object)
        .collect();
    let mut at_place = false;
    for node in &message.nodes {
        let Node::En(ent) = node else { continue };
        match ent {
            Ent::Canon(id) if habitat.contains(&CanonId(*id)) => return Some(40),
            Ent::Desc { concept, .. } if habitat.iter().filter_map(|h| canon.entry(*h)).any(|e| e.concept == legend::name_of(*concept)) => {
                return Some(40);
            }
            Ent::Place(_) | Ent::Canon(_) => at_place = true,
            _ => {}
        }
    }
    at_place.then_some(5)
}
