use super::*;
use crate::project::Projects;
use crate::reply::Trade;
use crate::speech::{resident_stands, Ground};
use crate::test_tongue::tongue;
use kernel::Unit;
use lingua::marks::Register;
use lingua::mcl::Node;
use lingua::speech_plan::LanguageContext;
use overmind::{Persona, Society};
use sim::Sim;
use world::things::Stand;
use world::{Params, Pos, Sheet, Skill, Temperament};

struct Town {
    sim: Sim,
    soc: Society,
    projects: Projects,
    stands: Vec<Stand>,
}

fn town() -> Town {
    let sim = Sim::new(genesis::generate(&Params { seed: 1, ..Params::default() }));
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let soc = Society::from_world(sim.world(), persona, sim.now());
    let mut stands = resident_stands(&sim);
    stands.push(Stand { who: PersonId(sim.world().people.len() as u32), place: None, tile: Pos::new(0, 0) });
    Town { sim, soc, projects: Projects::new(), stands }
}

impl Town {
    fn ground(&self) -> Ground<'_> {
        Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] }
    }

    fn visitor(&self) -> PersonId {
        PersonId(self.sim.world().people.len() as u32)
    }

    /// What resident 0 says to a line of the town, the realised text; none when the line is not one of the town's.
    fn say(&self, me: PersonId, line: &str) -> Option<String> {
        let g = self.ground();
        let q = Query { me, asker: self.visitor(), now: self.sim.now(), g: &g, tr: &Trade::OLD };
        let analysis = tongue().analyze(line, &LanguageContext::everything());
        let r = analysis.readings.first()?;
        let told = super::super::place::town_reply(&q, Register::Plain, r.utt.act, r.utt.content.as_ref(), None)?;
        let mut text = tongue().realize(&told.plan, &LanguageContext::everything()).text;
        for more in &told.more {
            text.push(' ');
            text.push_str(&tongue().realize(more, &LanguageContext::everything()).text);
        }
        Some(text)
    }

    fn facts(&self, me: PersonId) -> Vec<Message> {
        let g = self.ground();
        facts(&Query { me, asker: self.visitor(), now: self.sim.now(), g: &g, tr: &Trade::OLD })
    }
}

fn mentions(m: &Message, place: u32) -> bool {
    m.nodes.iter().any(|n| matches!(n, Node::En(lingua::mcl::Ent::Place(p)) if *p == place))
}

fn root(m: &Message) -> &'static str {
    match m.nodes.first() {
        Some(Node::Ev { concept, .. }) => lingua::mcl::legend::name_of(*concept),
        _ => "",
    }
}

#[test]
fn the_facts_hold_a_message_for_each_kind_of_place_and_each_place() {
    let t = town();
    let world = t.sim.world();
    let facts = t.facts(PersonId(0));
    let mut kinds: Vec<MConcept> = world.places.iter().filter(|p| public(p.kind)).flat_map(|p| kinds_of(world, p)).collect();
    kinds.sort_by_key(|c| c.0);
    kinds.dedup();
    assert_eq!(facts.iter().filter(|m| root(m) == "Have" && m.spell().contains("D Town given")).count(), kinds.len(), "one existence fact for each kind");
    for place in world.places.iter().filter(|p| public(p.kind)) {
        assert!(facts.iter().any(|m| root(m) == "Be" && (mentions(m, place.id.0) || m.names.contains(&place.name))), "{} is told", place.name);
    }
    for place in world.places.iter().filter(|p| !public(p.kind)) {
        assert!(!facts.iter().any(|m| mentions(m, place.id.0) || m.names.contains(&place.name) && root(m) == "Be"), "a home is not told: {}", place.name);
    }
}

#[test]
fn the_facts_hold_the_count_and_no_leader_when_the_chain_has_none() {
    let t = town();
    let n = t.sim.world().people.len() as u32;
    let facts = t.facts(PersonId(0));
    assert!(facts.iter().any(|m| root(m) == "Have" && m.spell().contains(&format!("D Person x{n}"))));
    assert!(!facts.iter().any(|m| m.spell().contains("Mayor")), "no chain, no mayor");
    // the same for the same town
    assert_eq!(facts.iter().map(Message::spell).collect::<Vec<_>>(), t.facts(PersonId(0)).iter().map(Message::spell).collect::<Vec<_>>());
}

#[test]
fn a_trade_nobody_has_is_denied_and_one_somebody_has_is_not() {
    let t = town();
    let world = t.sim.world();
    let mut denied = 0;
    for (line, word) in [("Is there a smith in town?", "smith"), ("Is there a baker in town?", "baker"), ("Is there a weaver in town?", "weaver"), ("Is there a carpenter in town?", "carpenter"), ("Is there a warden in town?", "warden")] {
        let said = t.say(PersonId(0), line).unwrap_or_else(|| panic!("{line} is a question of the town")).to_lowercase();
        let had = world.people.iter().any(|p| p.trade == word);
        assert_eq!(said.contains("doesn't have"), !had, "{line}: {said}");
        if !had {
            denied += 1;
        }
    }
    assert!(denied > 0, "the fixture town lacks a trade among these");
}

#[test]
fn a_kind_the_town_has_is_answered_by_the_place() {
    let t = town();
    let world = t.sim.world();
    let inn = world.places.iter().find(|p| p.kind == PlaceKind::Tavern).expect("an inn");
    let said = t.say(PersonId(0), "Is there an inn here?").expect("a question of the town");
    assert!(said.contains(&inn.name), "{said}");
}

#[test]
fn who_works_at_the_forge_names_only_those_of_a_forge() {
    let t = town();
    let world = t.sim.world();
    let forge = lingua::mcl::legend::concept("Forge").expect("forge");
    let forges: Vec<_> = places_of(world, forge).into_iter().map(|p| p.id).collect();
    assert!(!forges.is_empty(), "a forge stands where a smith works");
    // every resident who knows somebody at a forge names that one, and nobody of a workshop that is no forge
    for p in &world.people {
        let Some(said) = t.say(p.id, "Who works at the forge?") else { panic!("not answered") };
        for q in world.people.iter().filter(|q| !forges.contains(&q.work)) {
            assert!(!said.contains(&q.name), "{} works at {}, no forge: {said}", q.name, world.place(q.work).name);
        }
    }
}



#[test]
fn the_leader_in_office_is_told_and_without_a_chain_nobody_is() {
    let t = town();
    let g = t.ground();
    let chain = crate::chain::Chain::new(&t.soc, overmind::leader::Character::default()).expect("a town with a leader");
    let leader = t.sim.world().people[chain.lead.leader.who.index()].name.clone();
    let line = "Who is the mayor?";
    let analysis = tongue().analyze(line, &LanguageContext::everything());
    let r = analysis.readings.first().expect("a reading");
    let message = tongue().heard(r).0;
    for (chain, told) in [(Some(&chain), true), (None, false)] {
        let tr = Trade { chain, basis: true, ..Trade::OLD };
        let q = Query { me: PersonId(0), asker: t.visitor(), now: t.sim.now(), g: &g, tr: &tr };
        assert_eq!(facts(&q).iter().any(|m| m.spell().contains("D Mayor") && m.names.contains(&leader)), told, "the fact");
        let said = super::super::place::town_reply(&q, Register::Plain, r.utt.act, r.utt.content.as_ref(), Some(&message));
        match said {
            Some(a) => {
                assert!(told, "no chain, no answer");
                let text = tongue().realize(&a.plan, &LanguageContext::everything()).text;
                assert!(text.contains(&leader) && text.contains("mayor"), "{text}");
            }
            None => assert!(!told, "the leader is told"),
        }
    }
}

