//! Tests of `visitor::react` (card H5): one per rule of overmind.md "Facts about a visitor", and no line where no rule holds.
//! The world is seed 1; the visitor is the id after the last resident, as in `asked_tests.rs`.
use super::*;
use crate::project::Projects;
use crate::speech::{resident_stands, Ground};
use kernel::{GameTime, PersonId, Unit};
use lingua::marks::{Register, Time};
use lingua::speech_plan::LanguageContext;
use crate::test_tongue::tongue;
use overmind::{Persona, Society};
use sim::Sim;
use world::things::Stand;
use world::{Params, Pos, Sheet, Skill, Temperament};

struct Fx {
    sim: Sim,
    soc: Society,
    projects: Projects,
    stands: Vec<Stand>,
}

fn fx() -> Fx {
    // The game words every line with the composer on; the lingua crate alone starts with it off.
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
    fn ground(&self) -> Ground<'_> {
        Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] }
    }
    fn visitor(&self) -> PersonId {
        PersonId(self.sim.world().people.len() as u32)
    }
    fn inn_name(&self) -> String {
        self.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Tavern).expect("an inn").name.clone()
    }
    /// What the resident `me` says to the facts `told` of this line, `None` when no rule holds.
    fn react(&self, me: PersonId, told: &[Said]) -> Option<String> {
        let g = self.ground();
        let a = Ask { me, asker: self.visitor(), now: GameTime(12 * GameTime::HOUR), reg: Register::Plain, g: &g, intent: false };
        react(&a, told, &[]).map(|p| tongue().realize(&p, &LanguageContext::everything()).text)
    }
}

fn fact(kind: Kind, concept: Option<Concept>, pred: Option<Concept>, text: &str) -> Said {
    Said { kind, pred, concept, text: text.to_string(), time: Time::None }
}

#[test]
fn a_name_is_answered_by_the_name_rule_not_here() {
    let f = fx();
    let me = PersonId(0);
    assert_eq!(f.react(me, &[fact(Kind::Name, None, None, "Ada")]), None);
    // a name with a trade in the same line is still the name rule's
    assert_eq!(f.react(me, &[fact(Kind::Trade, Some(Concept::Baker), None, ""), fact(Kind::Name, None, None, "Ada")]), None);
}

#[test]
fn a_trade_names_a_resident_with_it_only_when_that_is_known() {
    let mut f = fx();
    let me = f.sim.world().people[0].id;
    let mine = f.sim.world().people[0].trade.clone();
    let concept = |p: &world::Person| crate::concepts::mcl_of_trade(&p.trade).and_then(lingua::concepts::from_mcl);
    let other = f.sim.world().people.iter().find(|p| p.id != me && p.trade != mine && concept(p).is_some()).expect("a resident of another trade").clone();
    let told = [fact(Kind::Trade, concept(&other), None, "")];
    // Nothing held: no line, and nothing is claimed of the town.
    assert_eq!(f.react(me, &told), None);
    let familiarity = f.soc.minds.relation(me, other.id).familiarity;
    f.soc.minds.adjust(me, other.id, 40 - i16::from(familiarity), 0, 0);
    crate::lore_seed::seed_residents(&mut f.soc.minds, f.sim.world(), GameTime(0));
    let said = f.react(me, &told).expect("a line about the trade");
    assert!(f.sim.world().people.iter().any(|p| p.trade == other.trade && said.starts_with(&p.name)), "{said}");
    assert_eq!(f.react(me, &[fact(Kind::Trade, Some(Concept::Baker), None, "")]), None);
}

#[test]
fn an_origin_that_is_a_place_of_the_world_is_near_or_far_and_one_that_is_not_is_asked_about() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    let inn = f.inn_name();
    let said = f.react(me, &[fact(Kind::Origin, None, None, &inn)]).expect("a line about the origin");
    assert!(said.contains(&inn) && (said.contains("near") || said.contains("far")), "{said}");
    let unknown = f.react(me, &[fact(Kind::Origin, None, None, "Nowhere Vale")]).expect("a question back");
    assert!(unknown.contains("Where"), "{unknown}");
}

#[test]
fn an_arrival_is_welcomed_by_the_name_of_the_town() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    let said = f.react(me, &[fact(Kind::Arrival, None, None, "")]).expect("a welcome");
    assert_eq!(said, format!("Welcome to {}.", f.sim.world().name));
}

#[test]
fn hunger_and_thirst_name_the_inn_and_the_price_of_bread() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    let inn = f.inn_name();
    let drink = f.react(me, &[fact(Kind::State, None, None, "thirsty")]).expect("where to drink");
    assert!(drink.contains(&inn) && drink.contains("drink"), "{drink}");
    for state in ["hungry"] {
        let said = f.react(me, &[fact(Kind::State, None, None, state)]).expect("the inn and bread");
        assert!(said.contains(&inn), "{state}: {said}");
        assert!(said.to_lowercase().contains("bread") && said.contains(&Item::Bread.base().to_string()), "{state}: {said}");
    }
}

#[test]
fn tiredness_is_answered_with_where_to_sleep() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    let inn = f.inn_name();
    let said = f.react(me, &[fact(Kind::State, None, None, "tired")]).expect("where to sleep");
    assert!(said.contains("sleep") && said.contains(&inn), "{said}");
}

#[test]
fn sickness_is_answered_by_a_healer_or_by_no_line() {
    let f = fx();
    let w = f.sim.world();
    let me = w.people[0].id;
    let healer = w.people.iter().any(|p| p.id != me && p.trade == "healer");
    let said = f.react(me, &[fact(Kind::State, None, None, "sick")]);
    if healer {
        assert!(said.is_some(), "a healer of the town is named");
    } else {
        assert_eq!(said, None, "the town has no healer");
    }
}

#[test]
fn a_purpose_of_work_is_the_help_wanted_answer() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    // the same answer as "Does anyone need help?": a line of help, or "I don't know."
    assert!(f.react(me, &[fact(Kind::Purpose, Some(Concept::Work), None, "")]).is_some());
}

#[test]
fn a_purpose_of_sleep_is_the_sleep_answer() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    let said = f.react(me, &[fact(Kind::Purpose, Some(Concept::Sleep), None, "")]).expect("the inn to sleep at");
    assert!(said.contains("sleep"), "{said}");
}

#[test]
fn a_person_sought_by_name_is_placed_or_not_known() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    let said = f.react(me, &[fact(Kind::Purpose, None, None, "Zzqx")]).expect("an answer about the person");
    assert!(said.contains("know") && said.contains("Zzqx"), "{said}");
}

#[test]
fn kin_and_friends_with_a_name_are_placed_or_not_known() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    for kind in [Kind::Kin, Kind::Friend] {
        let said = f.react(me, &[fact(kind, None, None, "Zzqx")]).expect("an answer about the person");
        assert!(said.contains("know") && said.contains("Zzqx"), "{kind:?}: {said}");
    }
    assert_eq!(f.react(me, &[fact(Kind::Kin, None, None, "")]), None, "kin without a name gives no line");
}

#[test]
fn a_skill_with_no_job_posted_is_answered_with_a_word() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    // no request is open in the seed, so the reply is the plain word, never silence
    assert!(f.react(me, &[fact(Kind::Skill, Some(Concept::Build), None, "")]).is_some());
}

#[test]
fn a_plan_to_leave_is_a_farewell_and_a_plan_to_stay_is_the_sleep_answer() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    let leave = f.react(me, &[fact(Kind::Plan, None, Some(Concept::Leave), "")]).expect("a farewell");
    assert!(!leave.contains("sleep"), "{leave}");
    let stay = f.react(me, &[fact(Kind::Plan, None, Some(Concept::Stay), "")]).expect("the inn to sleep at");
    assert!(stay.contains("sleep"), "{stay}");
}

#[test]
fn no_rule_gives_none() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    assert_eq!(f.react(me, &[]), None, "a line with no fact");
    assert_eq!(f.react(me, &[fact(Kind::Age, None, None, "")]), None, "age has no rule here");
    assert_eq!(f.react(me, &[fact(Kind::Need, Some(Concept::Bread), None, "")]), None, "a need has no rule here");
    assert_eq!(f.react(me, &[fact(Kind::State, None, None, "happy")]), None, "a state no rule names");
}

#[test]
fn fine_or_well_is_met_with_gladness_and_not_well_sad_or_angry_with_sympathy() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    for state in ["fine", "well"] {
        assert_eq!(f.react(me, &[fact(Kind::State, None, None, state)]).as_deref(), Some("I am glad."), "{state}");
    }
    for state in ["not well", "sad", "angry"] {
        assert_eq!(f.react(me, &[fact(Kind::State, None, None, state)]).as_deref(), Some("I am sorry to hear that."), "{state}");
    }
}

#[test]
fn busy_is_answered_with_a_word_of_the_visitors_time() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    assert_eq!(f.react(me, &[fact(Kind::State, None, None, "busy")]).as_deref(), Some("Oh, you are busy!"));
}

#[test]
fn age_and_old_or_young_have_no_line() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    assert_eq!(f.react(me, &[fact(Kind::State, None, None, "old")]), None, "old");
    assert_eq!(f.react(me, &[fact(Kind::State, None, None, "young")]), None, "young");
    assert_eq!(f.react(me, &[fact(Kind::Age, None, None, "20")]), None, "twenty");
}

#[test]
fn a_purpose_of_a_room_is_the_inn_to_sleep_at() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    let inn = f.inn_name();
    assert_eq!(f.react(me, &[fact(Kind::Purpose, Some(Concept::Room), None, "")]), Some(format!("You can sleep at {inn}.")));
}

#[test]
fn a_purpose_of_settling_with_no_work_posted_gives_no_line() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    assert_eq!(f.react(me, &[fact(Kind::Purpose, Some(Concept::Live), None, "")]), None, "no work is posted in the seed");
    assert_eq!(f.react(me, &[fact(Kind::Purpose, Some(Concept::Stay), None, "")]), None, "no work is posted in the seed");
}

#[test]
fn a_purpose_of_a_person_with_no_name_gives_no_line() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    assert_eq!(f.react(me, &[fact(Kind::Purpose, Some(Concept::Brother), None, "")]), None, "no name to look for");
}

#[test]
fn a_plan_to_go_is_a_farewell_like_a_plan_to_leave_and_is_worded_goodbye() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    assert_eq!(f.react(me, &[fact(Kind::Plan, None, Some(Concept::Go), "")]).as_deref(), Some("Goodbye."));
}

#[test]
fn a_compass_or_landscape_word_as_origin_gets_no_line_and_no_where_question() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    for word in ["north", "south", "east", "west", "coast", "river", "forest", "town", "village", "mountains"] {
        assert_eq!(f.react(me, &[fact(Kind::Origin, None, None, word)]), None, "{word}: not a place of the world");
    }
}

#[test]
fn an_unknown_lowercase_origin_gets_no_where_question() {
    let f = fx();
    let me = f.sim.world().people[0].id;
    assert_eq!(f.react(me, &[fact(Kind::Origin, None, None, "zorbel")]), None, "a lowercase word is not a proper name");
    let asked = f.react(me, &[fact(Kind::Origin, None, None, "Zorbel")]).expect("a question about the name");
    assert!(asked.contains("Where"), "{asked}");
}
