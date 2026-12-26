//! Per-person concept interest scoring (docs/lingua.md 16.6).
//!
//! Computes how much a villager cares about an MCL concept or message right now from their trade,
//! personal likes, pressing needs (`Rel::Eases`), kin/belonging, and character traits (`curiosity`
//! and `gossip`), spread one hop through [`lingua::mcl::dict`] at half strength.

use crate::concepts;
use crate::speech::Ground;
use kernel::PersonId;
use lingua::mcl::dict::{self, Rel};
use lingua::mcl::legend;
use lingua::mcl::{self, Ent, Message, Node};
use world::Activity;

const fn eq_bytes(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn cn(name: &str) -> mcl::Concept {
    let target = name.as_bytes();
    let mut i = 0;
    while i < legend::CONCEPTS.len() {
        if eq_bytes(legend::CONCEPTS[i].name.as_bytes(), target) {
            return mcl::Concept(i as u16);
        }
        i += 1;
    }
    panic!("unknown MCL concept in town::interest")
}

const HUNGER: mcl::Concept = cn("Hunger");
const FOOD: mcl::Concept = cn("Food");
const REST: mcl::Concept = cn("Rest");
const SAFETY: mcl::Concept = cn("Safety");

fn eases(c: mcl::Concept, need: mcl::Concept) -> bool {
    dict::relations(c)
        .iter()
        .any(|&(r, target)| r == Rel::Eases && target == need)
}

fn curiosity_floor(who: PersonId, g: &Ground) -> i32 {
    g.sim
        .world()
        .people
        .get(who.index())
        .map_or(0, |p| i32::from(p.character.curiosity) / 5)
}

/// Direct interest score for `c` excluding the curiosity baseline floor (so 1-hop spread does not
/// amplify baseline curiosity).
fn direct_interest_without_floor(who: PersonId, c: mcl::Concept, g: &Ground) -> i32 {
    let world = g.sim.world();
    let Some(person) = world.people.get(who.index()) else {
        return 0;
    };
    let bio = world.bio(who);
    let mut score = 0i32;

    // Trade & livelihood (+45 direct for own trade or goods sold by it; +30 for own workplace kind).
    let trade_c = concepts::mcl_of_trade(&person.trade);
    if Some(c) == trade_c
        || trade_c.is_some_and(|t| {
            dict::relations(c)
                .iter()
                .any(|&(r, target)| r == Rel::SoldBy && target == t)
        })
    {
        score += 45;
    }
    if world
        .places
        .get(person.work.index())
        .is_some_and(|place| c == concepts::mcl_of_place_kind(place.kind))
    {
        score += 30;
    }

    // Personal likes (+40).
    if bio.is_some_and(|b| {
        b.likes
            .iter()
            .flatten()
            .any(|&liking| concepts::mcl_of_liking(liking) == c)
    }) {
        score += 40;
    }

    // Pressing needs via Rel::Eases.
    let hunger = g.living.map_or(0, |l| i32::from(l.hunger(who)));
    if hunger >= 40 && (eases(c, HUNGER) || dict::is_a(c, FOOD)) {
        score += 15 + (hunger - 40) * 35 / 60;
    }

    let resting = g.sim.now().hour() >= 21
        || g.sim
            .bodies()
            .get(who.index())
            .is_some_and(|b| b.activity == Activity::Sleep);
    if resting && eases(c, REST) {
        score += 35;
    }

    let anx = i32::from(g.sim.tension(who).anxiety.0) * 100 / 65535;
    if anx >= 35
        && (eases(c, SAFETY)
            || matches!(
                legend::name_of(c),
                "Attack" | "Kill" | "Steal" | "Boar" | "Wolf" | "Danger"
            ))
    {
        score += 35;
    }

    // Kin & social belonging (+25, or +35 when loyalty >= 70).
    let has_kin = !g.soc.minds.kin_of(who).is_empty() || bio.is_some_and(|b| !b.kin.is_empty());
    if has_kin
        && matches!(
            legend::name_of(c),
            "Family" | "Child" | "Spouse" | "Parent" | "Sibling" | "Father" | "Mother" | "Sister" | "Home"
        )
    {
        score += if person.character.loyalty >= 70 { 35 } else { 25 };
    }

    // Gossip interest on news and social trouble.
    if matches!(
        legend::name_of(c),
        "News" | "Quarrel" | "Steal" | "Lie" | "Attack" | "Kill" | "Happen" | "Talk"
    ) {
        score += i32::from(person.character.gossip) * 40 / 100;
    }

    score
}

/// How much `who` cares about `concept` right now, 0 to 100 (docs/lingua.md 16.6).
/// Pure integer arithmetic; zero floats, zero HashMap.
pub fn interest(who: PersonId, concept: mcl::Concept, g: &Ground) -> u8 {
    if g.sim.world().people.get(who.index()).is_none() {
        return 0;
    }
    let direct = curiosity_floor(who, g) + direct_interest_without_floor(who, concept, g);
    let spread = dict::neighbors(concept, 1)
        .into_iter()
        .filter(|&(_, hop, _)| hop == 1)
        .map(|(nb, _, _)| direct_interest_without_floor(who, nb, g))
        .max()
        .unwrap_or(0)
        / 2;
    (direct + spread).clamp(0, 100) as u8
}

/// Peak interest of `who` across the concepts named in `msg` (falling back to a baseline from
/// `curiosity` when `msg` names no domain concept).
pub fn interest_in_message(who: PersonId, msg: &Message, g: &Ground) -> u8 {
    let baseline = curiosity_floor(who, g).clamp(0, 100) as u8;
    let mut peak: Option<u8> = None;
    let mut consider = |c: mcl::Concept| {
        let val = interest(who, c, g);
        peak = Some(peak.map_or(val, |p| p.max(val)));
    };
    for node in &msg.nodes {
        match node {
            Node::Ev { concept, .. } => consider(*concept),
            Node::En(Ent::Desc { concept, qualities, .. }) => {
                consider(*concept);
                for &q in qualities {
                    consider(q);
                }
            }
            Node::Op { .. } | Node::En(_) | Node::Nu { .. } | Node::Nx { .. } => {}
        }
    }
    peak.unwrap_or(baseline)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::living::Living;
    use crate::project::Projects;
    use crate::speech::resident_stands;
    use kernel::Unit;
    use lingua::mcl::{Act, Attrs, Certainty, NodeId, Role, Source};
    use overmind::{Persona, Society};
    use sim::Sim;
    use world::{Bio, Character, Liking, Params, PlaceKind, Pos, Sheet, Skill, Temperament};

    struct TestTown {
        sim: Sim,
        soc: Society,
        living: Living,
        projects: Projects,
        stands: Vec<world::things::Stand>,
    }

    impl TestTown {
        fn build(edit: impl FnOnce(&mut world::World)) -> Self {
            let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
            // Clear bios on person 0 so tests have an explicit baseline unless overridden.
            if let Some(b) = world.bios.get_mut(0) {
                *b = Bio::default();
            }
            world.people[0].character = Character::MID;
            edit(&mut world);
            let mut sim = Sim::new(world);
            // Advance to midday so baseline tests run while villagers are awake.
            let hours_until_noon = (12 + 24 - sim.now().hour()) % 24;
            sim.advance(hours_until_noon * 3600);
            let h = Unit::HALF;
            let persona = Persona {
                sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]),
                temperament: Temperament {
                    openness: h,
                    discipline: h,
                    sociability: h,
                    warmth: h,
                    neuroticism: h,
                },
            };
            let soc = Society::from_world(sim.world(), persona, sim.now());
            let mut living = Living::seed(sim.world(), 1);
            living.set_hunger(PersonId(0), 0);
            let stands = resident_stands(&sim);
            Self {
                sim,
                soc,
                living,
                projects: Projects::new(),
                stands,
            }
        }

        fn ground(&self) -> Ground<'_> {
            Ground {
                sim: &self.sim,
                soc: &self.soc,
                needs: None,
                living: Some(&self.living),
                projects: &self.projects,
                stands: self.stands.clone(),
                quote: None, requests: &[],
            }
        }
    }

    fn work_place_of_kind(world: &world::World, kind: PlaceKind) -> kernel::PlaceId {
        world
            .places
            .iter()
            .find(|p| p.kind == kind)
            .map(|p| p.id)
            .expect("place kind in generated world")
    }

    #[test]
    fn smith_cares_more_about_axes_and_iron_than_bread() {
        let town = TestTown::build(|w| {
            w.people[0].trade = "smith".to_string();
            w.people[0].work = work_place_of_kind(w, PlaceKind::Workshop);
        });
        let g = town.ground();
        let smith = PersonId(0);
        let axe = interest(smith, cn("Axe"), &g);
        let iron = interest(smith, cn("Iron"), &g);
        let bread = interest(smith, cn("Bread"), &g);
        assert!(axe > bread, "expected Axe ({axe}) > Bread ({bread})");
        assert!(iron > bread, "expected Iron ({iron}) > Bread ({bread})");
        assert!(axe >= 55 && iron >= 55, "axe={axe}, iron={iron}");
        // Bread gets 10 curiosity floor + 15 (30/2) 1-hop via MadeAt: Workshop.
        assert_eq!(bread, 25);
    }

    #[test]
    fn hungry_villager_gains_high_interest_in_food_and_bread_via_dictionary() {
        let mut town = TestTown::build(|w| {
            w.people[0].trade = "weaver".to_string();
            w.people[0].work = work_place_of_kind(w, PlaceKind::Workshop);
        });
        let who = PersonId(0);

        town.living.set_hunger(who, 0);
        let fed_food = interest(who, cn("Food"), &town.ground());
        let fed_bread = interest(who, cn("Bread"), &town.ground());

        town.living.set_hunger(who, 100);
        let hungry_food = interest(who, cn("Food"), &town.ground());
        let hungry_bread = interest(who, cn("Bread"), &town.ground());

        assert!(
            hungry_food > fed_food + 40,
            "hungry_food={hungry_food}, fed_food={fed_food}"
        );
        assert!(
            hungry_bread > fed_bread + 40,
            "hungry_bread={hungry_bread}, fed_bread={fed_bread}"
        );
        assert!(hungry_food >= 75 && hungry_bread >= 75);
    }

    #[test]
    fn personal_likes_and_gossip_trait_raise_topic_interest() {
        let town_liked = TestTown::build(|w| {
            w.people[0].trade = "weaver".to_string();
            w.people[0].work = work_place_of_kind(w, PlaceKind::Workshop);
            w.people[0].character.gossip = 90;
            if let Some(bio) = w.bios.get_mut(0) {
                bio.likes = [Some(Liking::Fish), None];
            }
        });
        let town_low_gossip = TestTown::build(|w| {
            w.people[0].trade = "weaver".to_string();
            w.people[0].work = work_place_of_kind(w, PlaceKind::Workshop);
            w.people[0].character.gossip = 10;
        });

        let who = PersonId(0);
        let g_high = town_liked.ground();
        let g_low = town_low_gossip.ground();

        let fish = interest(who, cn("Fish"), &g_high);
        let apple = interest(who, cn("Apple"), &g_high);
        assert!(fish >= apple + 40, "fish={fish}, apple={apple}");

        let news_high = interest(who, cn("News"), &g_high);
        let news_low = interest(who, cn("News"), &g_low);
        assert!(news_high > news_low + 25, "news_high={news_high}, news_low={news_low}");

        let quarrel_high = interest(who, cn("Quarrel"), &g_high);
        let quarrel_low = interest(who, cn("Quarrel"), &g_low);
        assert!(quarrel_high > quarrel_low + 25);

        let fish_msg = Message {
            act: Act::Assert,
            speaker: Ent::Speaker,
            addressee: Ent::Addressee,
            certainty: Certainty::Sure,
            source: Source::Saw,
            nodes: vec![
                Node::Ev {
                    concept: cn("See"),
                    roles: vec![(Role::Agent, NodeId(1)), (Role::Theme, NodeId(2))],
                    attrs: Attrs::NONE,
                },
                Node::En(Ent::Speaker),
                Node::En(Ent::Desc {
                    concept: cn("Fish"),
                    count: None,
                    qualities: Vec::new(),
                    of: None,
                    given: false,
                }),
            ],
            names: Vec::new(),
        };
        assert_eq!(interest_in_message(who, &fish_msg, &g_high), fish);

        let empty_msg = Message {
            act: Act::Assert,
            speaker: Ent::Speaker,
            addressee: Ent::Addressee,
            certainty: Certainty::Sure,
            source: Source::Saw,
            nodes: vec![Node::Nx { start: 0, len: 3 }],
            names: Vec::new(),
        };
        assert_eq!(interest_in_message(who, &empty_msg, &g_high), 10);
    }

    #[test]
    fn one_hop_spread_reaches_related_concepts_at_half_strength() {
        // Weaver likes Milk (+40 direct, no Workshop link); Food has 0 direct interest without
        // floor, and Milk -> KindOf -> Food puts Milk in neighbors(Food, 1), boosting Food by 40/2.
        let town = TestTown::build(|w| {
            w.people[0].trade = "weaver".to_string();
            w.people[0].work = work_place_of_kind(w, PlaceKind::Workshop);
            if let Some(bio) = w.bios.get_mut(0) {
                bio.likes = [Some(Liking::Milk), None];
            }
        });
        let g = town.ground();
        let who = PersonId(0);

        let stone = interest(who, cn("Stone"), &g);
        let food = interest(who, cn("Food"), &g);
        let milk = interest(who, cn("Milk"), &g);

        assert_eq!(stone, 10, "baseline curiosity floor only");
        assert_eq!(milk, 50, "10 floor + 40 direct like");
        assert_eq!(food, 30, "10 floor + 40/2 1-hop spread from Milk");
    }

    #[test]
    fn rest_safety_and_kin_raise_matching_concepts() {
        let mut town = TestTown::build(|w| {
            w.people[0].trade = "weaver".to_string();
            w.people[0].work = work_place_of_kind(w, PlaceKind::Workshop);
            w.people[0].character.loyalty = 80;
            w.people[0].temperament.neuroticism = Unit::ONE;
            if let Some(bio) = w.bios.get_mut(0) {
                bio.kin = vec![(PersonId(1), world::Kin::Sibling)];
            }
        });
        let who = PersonId(0);

        // At midday (awake), a fright shock at the person's position raises anxiety for Safety.
        let body = town.sim.bodies()[who.index()];
        let pos = Pos::new(body.x / 256, body.y / 256);
        town.sim.shock(sim::ShockKind::Fright, pos, Unit::ONE);
        {
            let g = town.ground();
            assert!(interest(who, cn("Wolf"), &g) >= 45, "anxiety boosts Wolf");
            assert!(interest(who, cn("Family"), &g) >= 45, "kin + high loyalty boosts Family");
        }

        // Advance to 22:00 for evening rest.
        let hours_until_22 = (22 + 24 - town.sim.now().hour()) % 24;
        town.sim.advance(hours_until_22 * 3600);
        let g = town.ground();
        assert!(interest(who, cn("Bed"), &g) >= 45, "rest at night boosts Bed");
    }
}
