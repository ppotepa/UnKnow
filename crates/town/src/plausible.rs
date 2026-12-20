//! How likely a telling is to the one who hears it (docs/lingua.md#contracts-of-reading): a fixed list of rules over what the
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
/// A telling the graph of the world's concepts holds less likely than the rules do (switch `worldgraph`, `graph_view.rs`).
pub const GRAPH: &str = "graph";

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

/// `plausible`, and with the switch `worldgraph` on, weighed once more against the graph of the world's concepts
/// (`graph_view::weigh`): the kinds a telling speaks of, what the listener thinks of the teller, and whether the teller carries
/// the proof. The two are combined conservatively. The graph can lower the percent of the rules and never raise it, and it
/// never takes a telling under `DOUBTED_BELOW` by itself, so that it alone never has a telling doubted aloud; the rules'
/// own percents (`CONTRADICTS_OWN` and the rest) are kept as they are. With the switch off this is `plausible`, to the digit.
pub fn plausible_with(claim: &Claim, listener: PersonId, speaker: PersonId, g: &Ground, worldgraph: bool) -> (u8, &'static str) {
    let (percent, rule) = plausible(claim, listener, speaker, g);
    if !worldgraph || percent <= DOUBTED_BELOW {
        return (percent, rule);
    }
    match crate::graph_view::weigh(claim, listener, speaker, g, rule == EVIDENCE_CARRIED) {
        Some(graph) if graph.max(DOUBTED_BELOW) < percent => (graph.max(DOUBTED_BELOW), GRAPH),
        _ => (percent, rule),
    }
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
            // A place told by its kind ("in the forest") is a place too, and not the creature's habitat.
            Ent::Place(_) | Ent::Canon(_) => at_place = true,
            Ent::Desc { concept, .. } if legend::get(*concept).is_some_and(|e| e.class == legend::Class::Place) => at_place = true,
            _ => {}
        }
    }
    at_place.then_some(5)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::graph_view::fixture::fx;

    fn boar_kill() -> Claim {
        Claim::from_gist(&world::Gist::new("Kill").patient(world::Who::Beast(world::beast::BOAR)))
    }

    #[test]
    fn with_the_switch_off_the_rules_are_as_they_were() {
        let f = fx();
        let g = f.ground();
        let people = &f.sim.world().people;
        let other = Claim::from_gist(&world::Gist::new("Eat"));
        for claim in [boar_kill(), other] {
            for (a, b) in [(0, 1), (1, 0), (2, 5)] {
                let (l, s) = (people[a].id, people[b].id);
                assert_eq!(plausible_with(&claim, l, s, &g, false), plausible(&claim, l, s, &g));
            }
        }
    }

    #[test]
    fn with_the_switch_on_the_graph_only_lowers_and_never_to_a_doubt_aloud() {
        let f = fx();
        let people = &f.sim.world().people;
        let mut soc = f.soc.clone();
        // one teller carries the meat of a boar, the others carry nothing of it
        soc.goods[1].add(world::items::Item::Meat, 1);
        let g = crate::speech::Ground { soc: &soc, ..f.ground() };
        let other = Claim::from_gist(&world::Gist::new("Eat"));
        for claim in [boar_kill(), other] {
            for l in 0..4 {
                for s in 0..4 {
                    let (l, s) = (people[l].id, people[s].id);
                    let off = plausible(&claim, l, s, &g);
                    let on = plausible_with(&claim, l, s, &g, true);
                    assert!(on.0 <= off.0, "{}: {off:?} then {on:?}", claim.gist().verb);
                    if on != off {
                        assert_eq!(on.1, GRAPH);
                        assert!(on.0 >= DOUBTED_BELOW, "the graph alone never has a telling doubted aloud: {on:?}");
                    }
                    if off.0 <= DOUBTED_BELOW || claim.gist().verb != "Kill" {
                        assert_eq!(on, off, "a telling the rules doubt, or one of no kill, is left as it is");
                    }
                }
            }
        }
    }

    #[test]
    fn the_proof_a_teller_carries_is_weighed_in_the_graph_too() {
        let f = fx();
        let people = &f.sim.world().people;
        let (l, s) = (people[0].id, people[1].id);
        let mut soc = f.soc.clone();
        soc.goods[s.index()].add(world::items::Item::Meat, 1);
        let g = crate::speech::Ground { soc: &soc, ..f.ground() };
        let off = plausible(&boar_kill(), l, s, &g);
        assert_eq!(off, (95, EVIDENCE_CARRIED));
        let on = plausible_with(&boar_kill(), l, s, &g, true);
        assert!(on.0 <= 95 && on.0 >= DOUBTED_BELOW);
        // with the proof the graph holds the telling at least as likely as without it
        let bare = crate::graph_view::verdict(&boar_kill(), l, s, &g, false).expect("a reading");
        let proven = crate::graph_view::verdict(&boar_kill(), l, s, &g, true).expect("a reading");
        assert!(proven.score > bare.score);
    }
}
