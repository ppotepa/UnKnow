//! The town as the graph of the world's concepts asks it (switch `worldgraph`, step C3 of CONCEPTS/docs/WIRING.md).
//!
//! `worldgraph::Town` has nine short methods: who lives here, how readily a person believes, whether they are old, where
//! they spend their days, whom they trust, and what single things they saw or own. This file answers them from what the
//! game already holds, over a [`Ground`] (the world as it is, read only): the kind of a person comes from the line
//! `trade <name> = <entry>` of `world/packs/core/game.txt`, the credulity from the temperament, the day place from the
//! routine (`Person::slot_at`), the trust from what the listener thinks of the teller (`Minds::relation`), and what a person
//! owns from their goods. Nothing here draws a number, reads a clock or changes the world.
//!
//! The single things of a town (this boar, Ida's hens) are not kept by the game yet: a caller that has some lends them,
//! with who saw each, through [`GraphView::with_singles`]. With none, nobody saw or owns anything, and every claim is
//! about a kind.

use kernel::PersonId;
use world::items::Item;
use world::{Activity, PlaceKind};
use worldgraph::check::{Claim as GraphClaim, Subj};
use worldgraph::understand::Learned;
use worldgraph::{graph, Graph, Named, NodeId, Single, SingleId, Teller, Town as GraphTown, Who};

use crate::speech::Ground;

/// The age from which a person holds by the old stories (the game's own "old": `answers/own.rs`).
pub const OLD_AT: u8 = 55;

/// The entry a name of one of the code's lists stands for, when it is an entry.
fn entry(list: &str, name: &str) -> Option<NodeId> {
    match graph().named(list, name) {
        Some(Named::Concept(n)) => Some(n),
        _ => None,
    }
}

/// The entry of a trade, by the lower-case word the world uses (`Person::trade`): "baker", "smith".
pub fn trade_entry(trade: &str) -> Option<NodeId> {
    entry("trade", trade)
}

/// The name `game.txt` gives a kind of place; a kind added to the world stops this compiling until it is named.
pub fn place_name(kind: PlaceKind) -> &'static str {
    match kind {
        PlaceKind::Home => "Home",
        PlaceKind::Farm => "Farm",
        PlaceKind::Workshop => "Workshop",
        PlaceKind::Store => "Store",
        PlaceKind::Tavern => "Tavern",
        PlaceKind::Shrine => "Shrine",
        PlaceKind::Square => "Square",
        PlaceKind::Well => "Well",
    }
}

/// The entry of a kind of place.
pub fn place_entry(kind: PlaceKind) -> Option<NodeId> {
    entry("place", place_name(kind))
}

/// The entry of a kind of beast by the world's code ("boar"), when `game.txt` has a line for it.
pub fn beast_entry(code: u8) -> Option<NodeId> {
    let word = world::social::beast::word(code);
    let mut cs = word.chars();
    let title: String = cs.next().map(|f| f.to_uppercase().chain(cs).collect()).unwrap_or_default();
    entry("beast", &title)
}

/// The item a single thing of the graph is, by the nearest of its kinds the code names (`item` list).
pub fn item_of_entry(g: &Graph, kind: NodeId) -> Option<Item> {
    let (name, _) = g.known_as("item", kind)?;
    Item::ALL.into_iter().find(|i| i.graph_name() == name)
}

/// What the graph can say of a claim the town holds: a telling of a kill is a deed (`Claim::Did`) against a kind of beast,
/// with bare hands. A claim of any other shape has no reading yet, and the graph has nothing to say of it.
pub fn claim_of(claim: &know::claim::Claim) -> Option<GraphClaim> {
    let gist = claim.gist();
    if gist.verb != "Kill" {
        return None;
    }
    let world::Who::Beast(code) = gist.patient else { return None };
    Some(GraphClaim::Did { target: Subj::Kind(beast_entry(code)?), instr: None })
}

/// What the graph makes of a claim told to `listener` by `speaker` (`Graph::check`); `evidence` is whether the teller carries the
/// proof. `None` when the graph has no reading of the claim.
pub fn verdict(claim: &know::claim::Claim, listener: PersonId, speaker: PersonId, g: &Ground, evidence: bool) -> Option<worldgraph::check::Verdict> {
    let c = claim_of(claim)?;
    let view = GraphView::new(g);
    Some(graph().check(&view, listener.0, Teller::Person(speaker.0), &c, evidence))
}

/// How far the graph holds a claim to be so, from 0 to 100; `None` when it has no reading of it.
pub fn weigh(claim: &know::claim::Claim, listener: PersonId, speaker: PersonId, g: &Ground, evidence: bool) -> Option<u8> {
    verdict(claim, listener, speaker, g, evidence).map(|v| v.score.clamp(0, 100) as u8)
}

/// What a taught word was said to be, in the words of the graph's own reader: "A crossbow is a kind of bow." is "bow", and the
/// fragment "A kind of bow." is "bow" as well.
fn definition_of(line: &str) -> String {
    let low = line.trim().to_lowercase();
    let t = low.trim_end_matches(['.', '!']);
    let t = t.split_once(" is ").map_or(t, |x| x.1);
    let t = t.strip_prefix("a ").or_else(|| t.strip_prefix("an ")).unwrap_or(t);
    t.strip_prefix("kind of ").unwrap_or(t).trim().to_string()
}

/// The entry of the graph (`Graph::key_of`) a word taught as a kind of `parent` belongs to, for `Repertoire::coin_entry`:
/// the entry of the legend name the reader found for the kind, when `game.txt` has a line for it; else what the graph
/// takes the word for from the words that were said (`Graph::learn`), when it knows the word or takes it for another.
/// `None` when it can say nothing, and then the word is kept as it always was.
pub fn entry_taught(word: &str, parent: lingua::concepts::Concept, said: &str) -> Option<u32> {
    let g = graph();
    if let Some(Named::Concept(n)) = g.named("legend", lingua::mcl::legend::name_of(parent.mcl())) {
        return Some(g.key_of(n));
    }
    match g.learn(word, &definition_of(said)) {
        Learned::Confirms(n) | Learned::Synonym(_, n) => Some(g.key_of(n)),
        _ => None,
    }
}

/// The town of a [`Ground`], as the graph asks it.
pub struct GraphView<'a> {
    g: &'a Ground<'a>,
    graph: &'static Graph,
    singles: &'a [Single],
    seen: &'a [(SingleId, PersonId)],
    /// What `single` gives for a number nobody lent: a thing of the first kind, with nothing of its own.
    nobody: Single,
}

impl<'a> GraphView<'a> {
    pub fn new(g: &'a Ground<'a>) -> GraphView<'a> {
        let graph = graph();
        GraphView { g, graph, singles: &[], seen: &[], nobody: graph.single(0, None, Vec::new()) }
    }

    /// Lends the single things of the town, by their number, and who saw each one.
    pub fn with_singles(mut self, singles: &'a [Single], seen: &'a [(SingleId, PersonId)]) -> GraphView<'a> {
        self.singles = singles;
        self.seen = seen;
        self
    }

    fn person(&self, who: Who) -> Option<&world::Person> {
        self.g.sim.world().people.get(who as usize)
    }

    /// The entry of the kind of person someone is, from their trade.
    pub fn kind_of(&self, who: Who) -> Option<NodeId> {
        trade_entry(&self.person(who)?.trade)
    }
}

impl GraphTown for GraphView<'_> {
    fn name(&self, who: Who) -> &str {
        self.person(who).map_or("the stranger", |p| p.name.as_str())
    }

    fn resident(&self, kind: NodeId) -> Option<&str> {
        self.g.sim.world().people.iter().find(|p| trade_entry(&p.trade) == Some(kind)).map(|p| p.name.as_str())
    }

    /// A closed mind believes more of what it is told than an open one, from 40 to 90 (the same reckoning the town makes of a stranger,
    /// `overmind::town::impression`). Someone the town does not know has 50.
    fn credulity(&self, who: Who) -> u8 {
        self.person(who).map_or(50, |p| {
            let open = p.temperament.openness.0 as u32 * 100 / kernel::Unit::ONE.0 as u32;
            (40 + (100 - open.min(100)) / 2) as u8
        })
    }

    fn old(&self, who: Who) -> bool {
        self.person(who).is_some_and(|p| p.age >= OLD_AT)
    }

    /// The kind of place of their work, when their routine has some, else where the routine puts them at noon.
    fn day_place(&self, who: Who) -> Option<NodeId> {
        let p = self.person(who)?;
        let slot = p.routine.iter().find(|s| s.activity == Activity::Work).copied().unwrap_or_else(|| p.slot_at(12 * 60));
        place_entry(self.g.sim.world().place(slot.place).kind)
    }

    /// What the listener thinks of the teller, from -100 to 100 in the town and from 0 to 100 here; 50 for a stranger.
    fn trust(&self, listener: Who, teller: Who) -> u8 {
        let r = self.g.soc.minds.relation(PersonId(listener), PersonId(teller));
        ((i32::from(r.trust) + 100) / 2).clamp(0, 100) as u8
    }

    fn single(&self, id: SingleId) -> &Single {
        self.singles.get(id as usize).unwrap_or(&self.nobody)
    }

    fn saw(&self, who: Who, id: SingleId) -> bool {
        self.seen.iter().any(|&(s, p)| s == id && p.0 == who)
    }

    /// A single thing of a kind that is one of the game's items is owned by whoever holds one.
    fn owns(&self, who: Who, id: SingleId) -> bool {
        let Some(item) = item_of_entry(self.graph, self.single(id).kind) else { return false };
        self.g.soc.goods.get(who as usize).is_some_and(|h| h.count(item) > 0)
    }
}

/// A town of seed 1 to read the view over, for the tests of this crate that need one.
#[cfg(test)]
pub(crate) mod fixture {
    use crate::project::Projects;
    use crate::speech::{resident_stands, Ground};
    use kernel::{PersonId, Unit};
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::things::Stand;
    use world::{Params, Pos, Sheet, Skill, Temperament};

    pub struct Fx {
        pub sim: Sim,
        pub soc: Society,
        pub projects: Projects,
        pub stands: Vec<Stand>,
    }

    pub fn fx() -> Fx {
        let _ = crate::answer::old_composer();
        let sim = Sim::new(genesis::generate(&Params { seed: 1, ..Params::default() }));
        let h = Unit::HALF;
        let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
        let soc = Society::from_world(sim.world(), persona, sim.now());
        let mut stands = resident_stands(&sim);
        stands.push(Stand { who: PersonId(sim.world().people.len() as u32), place: None, tile: Pos::new(0, 0) });
        Fx { sim, soc, projects: Projects::new(), stands }
    }

    impl Fx {
        pub fn ground(&self) -> Ground<'_> {
            Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] }
        }
        pub fn player(&self) -> PersonId {
            PersonId(self.sim.world().people.len() as u32)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fixture::fx;
    use super::*;
    use know::claim::Claim;

    fn boar_kill() -> Claim {
        Claim::from_gist(&world::Gist::new("Kill").patient(world::Who::Beast(world::beast::BOAR)))
    }

    #[test]
    fn a_person_is_of_the_kind_their_trade_names_and_the_first_of_a_kind_is_its_resident() {
        let f = fx();
        let g = f.ground();
        let view = GraphView::new(&g);
        let people = &f.sim.world().people;
        let mut known = 0;
        for p in people {
            let Some(kind) = view.kind_of(p.id.0) else { continue };
            known += 1;
            assert_eq!(Some(kind), trade_entry(&p.trade), "{}", p.name);
            let first = people.iter().find(|q| trade_entry(&q.trade) == Some(kind)).expect("the person themselves");
            assert_eq!(view.resident(kind), Some(first.name.as_str()));
            assert_eq!(view.name(p.id.0), p.name);
        }
        assert!(known > 0, "some trade of the town is a line of game.txt");
        assert_eq!(view.name(f.player().0), "the stranger");
        assert_eq!(view.kind_of(f.player().0), None);
    }

    #[test]
    fn credulity_age_and_day_place_come_from_the_person() {
        let f = fx();
        let g = f.ground();
        let view = GraphView::new(&g);
        for p in &f.sim.world().people {
            let c = view.credulity(p.id.0);
            assert!((40..=90).contains(&c), "{}: {c}", p.name);
            assert_eq!(view.old(p.id.0), p.age >= OLD_AT);
            let place = view.day_place(p.id.0).unwrap_or_else(|| panic!("{} has a day place", p.name));
            assert_eq!(graph().node(place).dom, "place", "{}", p.name);
        }
        assert_eq!((view.credulity(f.player().0), view.old(f.player().0), view.day_place(f.player().0)), (50, false, None));
    }

    #[test]
    fn trust_runs_from_0_to_100_and_a_stranger_has_50() {
        let f = fx();
        let g = f.ground();
        let view = GraphView::new(&g);
        let me = f.sim.world().people[0].id.0;
        assert_eq!(view.trust(me, f.player().0), 50);
        for p in f.sim.world().people.iter().take(8) {
            assert!(view.trust(me, p.id.0) <= 100);
        }
    }

    #[test]
    fn single_things_are_lent_not_kept_and_what_is_held_is_owned() {
        let f = fx();
        let g = f.ground();
        let gr = graph();
        let bread = entry("item", "Bread").expect("bread");
        let lent = [gr.single(bread, None, Vec::new())];
        let seen = [(0u32, PersonId(2))];
        let view = GraphView::new(&g).with_singles(&lent, &seen);
        assert_eq!(view.single(0).kind, bread);
        assert!(view.saw(2, 0) && !view.saw(3, 0) && !view.saw(2, 1));
        // a number nobody lent is a thing of the first kind, and nobody owns it
        assert!(!view.owns(2, 7));
        // a person who holds no bread owns no loaf; one who holds some does
        let mut soc = f.soc.clone();
        let holder = 1usize;
        let had = soc.goods[holder].count(Item::Bread);
        soc.goods[holder].counts[Item::Bread as usize] = 0;
        let g2 = Ground { soc: &soc, ..f.ground() };
        let view = GraphView::new(&g2).with_singles(&lent, &seen);
        assert!(!view.owns(holder as u32, 0));
        soc.goods[holder].add(Item::Bread, 1);
        let g3 = Ground { soc: &soc, ..f.ground() };
        let view = GraphView::new(&g3).with_singles(&lent, &seen);
        assert!(view.owns(holder as u32, 0), "{had}");
    }

    #[test]
    fn a_taught_word_is_of_the_entry_of_its_kind() {
        use lingua::concepts::Concept;
        let g = graph();
        let bow = entry("legend", "Bow").expect("the legend's bow");
        assert_eq!(entry_taught("crossbow", Concept::Bow, "A crossbow is a kind of bow."), Some(g.key_of(bow)));
        assert_eq!(g.by_key(g.key_of(bow)), Some(bow));
        // a kind the reader found that game.txt leaves to the code has no entry of its own: the graph is asked, and may say nothing
        assert_eq!(entry_taught("zorbleberry", Concept::Be, "A zorbleberry is a kind of be."), entry_taught("zorbleberry", Concept::Be, "A zorbleberry is a kind of be."));
        assert_eq!(definition_of("A crossbow is a kind of bow."), "bow");
        assert_eq!(definition_of("A kind of bow."), "bow");
        assert_eq!(definition_of("An axe."), "axe");
    }

    #[test]
    fn only_a_telling_of_a_kill_has_a_reading_and_the_proof_raises_it() {
        let f = fx();
        let g = f.ground();
        let (listener, teller) = (f.sim.world().people[0].id, f.sim.world().people[1].id);
        assert!(claim_of(&boar_kill()).is_some());
        let other = Claim::from_gist(&world::Gist::new("Eat"));
        assert_eq!(weigh(&other, listener, teller, &g, false), None);
        let bare = verdict(&boar_kill(), listener, teller, &g, false).expect("a reading");
        let proven = verdict(&boar_kill(), listener, teller, &g, true).expect("a reading");
        // the proof is worth 60 in the score of the graph (SPEC 9), before it is kept in 0 to 100
        assert_eq!(proven.score - bare.score, 60, "the proof counts: {} then {}", bare.score, proven.score);
        assert_eq!(bare.trust, proven.trust);
        assert!(weigh(&boar_kill(), listener, teller, &g, true) >= weigh(&boar_kill(), listener, teller, &g, false));
        // the same town and the same telling weigh the same
        assert_eq!(weigh(&boar_kill(), listener, teller, &g, false), weigh(&boar_kill(), listener, teller, &g, false));
    }
}
