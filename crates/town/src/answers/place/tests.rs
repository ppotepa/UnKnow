use super::*;
use crate::project::Projects;
use crate::speech::resident_stands;
use kernel::Unit;
use lingua::speech_plan::LanguageContext;
use crate::test_tongue::tongue;
use overmind::{Persona, Society};
use sim::Sim;
use world::things::Stand;
use know::fx::{Belief, GistForms};
use world::{Evidence, Gist, Params, Pos, Who, Sheet, Skill, Temperament};

struct Town {
    sim: Sim,
    soc: Society,
    projects: Projects,
    stands: Vec<Stand>,
    visitor: PersonId,
}

fn town() -> Town {
    let world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let visitor = PersonId(world.people.len() as u32);
    let sim = Sim::new(world);
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let soc = Society::from_world(sim.world(), persona, sim.now());
    let mut stands = resident_stands(&sim);
    stands.push(Stand::outdoors(visitor, Pos::new(0, 0)));
    Town { sim, soc, projects: Projects::new(), stands, visitor }
}

fn route_for(t: &Town, me: PersonId, asker: PersonId, destination: Concept, from_home: bool) -> Option<Route> {
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let a = Ask { me, asker, now: GameTime(0), reg: Register::Plain, g: &g };
    route(&a, destination, from_home)
}

impl Town {
    fn place(&self, kind: PlaceKind) -> &Place {
        self.sim.world().places.iter().find(|p| p.kind == kind).expect("a place of the kind")
    }

    /// What `me` says to a line, on day `day`: the realised text, or "(not a question of the place)".
    fn ask(&self, me: PersonId, line: &str, day: u32) -> String {
        let g = Ground { sim: &self.sim, soc: &self.soc, needs: None, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] };
        let analysis = tongue().analyze(line, &LanguageContext::everything());
        let r = analysis.readings.first().unwrap_or_else(|| panic!("no reading of {line:?}"));
        let a = Ask { me, asker: me, now: GameTime(u64::from(day) * 86_400 + 40_000), reg: Register::Plain, g: &g };
        match r.utt.content.as_ref().and_then(|c| reply(&a, r.utt.act, c)) {
            Some(plan) => tongue().realize(&plan, &LanguageContext::everything()).text,
            None => "(not a question of the place)".to_string(),
        }
    }

    fn hold(&mut self, who: PersonId, about: PersonId, at: PlaceId, day: u32, confidence: u8) {
        let claim = Gist::new("Live").agent(Who::Person(about)).at(Site::At(at)).on(Moment::Day(day));
        let b = Belief {
            claim,
            confidence: Unit::from_percent(confidence),
            evidence: Evidence::Witnessed,
            teller: None,
            via: None,
            hops: 0,
            acquired: GameTime(u64::from(day) * 86_400),
            worn: 0,
        };
        self.soc.minds.learn(who, b);
    }

    /// A resident whose first name the reader takes, who is not `not` and whom none of them knows: the person and the name.
    fn named(&self, not: &[PersonId]) -> (PersonId, String) {
        for p in &self.sim.world().people {
            let first = p.name.split_whitespace().next().unwrap_or("").to_string();
            let a = tongue().analyze(&format!("Where is {first}?"), &LanguageContext::everything());
            let clean = a.unknown.is_empty() && a.readings.first().and_then(|r| r.utt.content.as_ref()).is_some_and(|c| c.agent == Arg::Name(first.clone()));
            let unique = self.sim.world().people.iter().filter(|q| q.name.split_whitespace().next() == Some(first.as_str())).count() == 1;
            let strange = not.iter().all(|&m| self.soc.minds.relation(m, p.id).familiarity == 0);
            if !not.contains(&p.id) && clean && unique && strange {
                return (p.id, first);
            }
        }
        panic!("no resident with a name the reader takes");
    }
}

const DONT: &str = "I don't know.";

#[test]
fn where_is_a_place_known_and_unknown() {
    let t = town();
    let me = PersonId(0);
    let inn = t.place(PlaceKind::Tavern).name.clone();
    let shop = t.place(PlaceKind::Store).name.clone();
    assert_eq!(t.ask(me, "Where is the inn?", 1), format!("The inn is {inn}."));
    assert_eq!(t.ask(me, "Where is the shop?", 1), format!("The shop is {shop}."));
    // A stranger to the town, out of doors, knows no place.
    assert_eq!(t.ask(t.visitor, "Where is the inn?", 1), DONT);
    assert_eq!(t.ask(t.visitor, "Where is the shop?", 1), DONT);
}

#[test]
fn which_way_is_a_place_is_where_it_is() {
    let t = town();
    let me = PersonId(0);
    let well = t.place(PlaceKind::Well).name.clone();
    assert_eq!(t.ask(me, "Which way is the well?", 1), t.ask(me, "Where is the well?", 1));
    assert!(t.ask(me, "Which way is the well?", 1).contains(&well));
    // no direction or distance is told: the legend has neither
    assert_eq!(t.ask(t.visitor, "Which way is the well?", 1), DONT);
}

#[test]
fn where_is_a_trade_known_and_unknown() {
    let mut t = town();
    let world = t.sim.world();
    let smith = world.people.iter().find(|p| p.trade == "smith").expect("a smith");
    let shop = world.place(smith.work).name.clone();
    let me = world.people.iter().find(|p| p.id != smith.id && p.home != smith.work && p.work != smith.work && p.home != smith.home).expect("another").id;
    let smith = smith.id;
    assert_eq!(t.ask(me, "Where can I find the smith?", 1), DONT);
    t.soc.minds.adjust(me, smith, 20, 0, 0);
    assert_eq!(t.ask(me, "Where can I find the smith?", 1), format!("The smith is at {shop}."));
}

#[test]
fn a_kind_is_answered_by_its_name() {
    let mut t = town();
    let inn = t.place(PlaceKind::Tavern).name.clone();
    assert_eq!(t.ask(PersonId(0), "Where is the inn?", 1), format!("The inn is {inn}."));
    // A person or a thing located at a place is "at" it.
    let smith = t.sim.world().people.iter().find(|p| p.trade == "smith").expect("a smith");
    let (work, smith) = (t.sim.world().place(smith.work).name.clone(), smith.id);
    t.soc.minds.adjust(PersonId(0), smith, 20, 0, 0);
    assert_eq!(t.ask(PersonId(0), "Where can I find the smith?", 1), format!("The smith is at {work}."));
}

#[test]
fn sleep_answer_keeps_can() {
    let t = town();
    let inn = t.place(PlaceKind::Tavern).name.clone();
    assert_eq!(t.ask(PersonId(0), "Where can I sleep?", 1), format!("You can sleep at {inn}."));
    assert_eq!(t.ask(PersonId(0), "Where could I sleep tonight?", 1), format!("You can sleep at {inn}."));
    assert_eq!(t.ask(PersonId(0), "Where can I eat?", 1), format!("You can eat at {inn}."));
}

#[test]
fn where_to_sleep_and_eat_known_and_unknown() {
    let mut t = town();
    let inn = t.place(PlaceKind::Tavern).clone();
    let me = PersonId(0);
    assert_eq!(t.ask(me, "Where can I sleep?", 1), format!("You can sleep at {}.", inn.name));
    assert_eq!(t.ask(me, "Where can I eat?", 1), format!("You can eat at {}.", inn.name));
    assert_eq!(t.ask(t.visitor, "Where can I sleep?", 1), DONT);
    assert_eq!(t.ask(t.visitor, "Where can I eat?", 1), DONT);
    // A stranger who was told where someone was knows that place, and no other.
    t.hold(t.visitor, me, inn.id, 1, 90);
    assert_eq!(t.ask(t.visitor, "Where can I sleep?", 1), format!("You can sleep at {}.", inn.name));
    assert_eq!(t.ask(t.visitor, "Where can I eat?", 1), format!("You can eat at {}.", inn.name));
}

#[test]
fn where_am_i_and_what_is_this_place_called() {
    let mut t = town();
    let me = PersonId(0);
    let here = t.sim.world().place(t.stands[0].place.expect("at home at the start")).name.clone();
    assert_eq!(t.ask(me, "Where am I?", 1), format!("You're at {}.", the(&here)));
    let a = tongue().analyze("What is this place called?", &LanguageContext::everything());
    let c = a.readings[0].utt.content.clone().expect("a clause");
    let said = |t: &Town, who| {
        let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
        let ask = Ask { me: who, asker: who, now: GameTime(0), reg: Register::Plain, g: &g };
        reply(&ask, a.readings[0].utt.act, &c).map(|p| tongue().realize(&p, &LanguageContext::everything()).text)
    };
    assert_eq!(said(&t, me), Some(format!("The place is {}.", the(&here))));
    assert_eq!(said(&t, t.visitor), Some(DONT.to_string()));
    assert_eq!(t.ask(t.visitor, "Where am I?", 1), DONT);
    // Standing in a place, a stranger can read its name.
    let inn = t.place(PlaceKind::Tavern).id;
    let v = t.visitor;
    t.stands.last_mut().expect("the visitor").place = Some(inn);
    assert_eq!(t.ask(v, "Where am I?", 1), format!("You're at {}.", the(&t.sim.world().place(inn).name)));
}

#[test]
fn where_is_a_person_known_and_unknown() {
    let mut t = town();
    let me = PersonId(0);
    let (mara, name) = t.named(&[me]);
    let inn = t.place(PlaceKind::Tavern).clone();
    let line = format!("Where is {name}?");
    let full = t.sim.world().people[mara.index()].name.clone();
    // Not met: nothing is known, whatever the world holds.
    assert_eq!(t.ask(me, &line, 5), DONT);
    // Met, but nothing held: still nothing.
    t.soc.minds.adjust(me, mara, 30, 0, 0);
    assert_eq!(t.ask(me, &line, 5), DONT);
    // Seen today: said as it is. Seen days ago: "I think", with the day.
    t.hold(me, mara, inn.id, 5, 90);
    assert_eq!(t.ask(me, &line, 5), format!("{full} is at {} today.", the(&inn.name)));
    assert_eq!(t.ask(me, &line, 6), format!("I think {full} was at {} yesterday.", the(&inn.name)));
    assert!(t.ask(me, &line, 9).starts_with(&format!("I think {full} ")), "{}", t.ask(me, &line, 9));
}

#[test]
fn answers_come_from_knowledge_not_the_world() {
    let mut t = town();
    let me = PersonId(0);
    let (other, name) = t.named(&[me]);
    let line = format!("Where is {name}?");
    // The world: where `other` stands, and the inn. None of it is told to one who does not know it.
    let truth = t.stands[other.index()].place;
    assert_eq!(t.ask(t.visitor, "Where is the inn?", 1), DONT);
    assert_eq!(t.ask(me, &line, 1), DONT);
    // What `me` holds is told, even when the world has moved on.
    t.soc.minds.adjust(me, other, 30, 0, 0);
    let elsewhere = t.sim.world().places.iter().find(|p| Some(p.id) != truth && p.kind == PlaceKind::Well).expect("a well").clone();
    t.hold(me, other, elsewhere.id, 1, 90);
    let full = t.sim.world().people[other.index()].name.clone();
    assert_eq!(t.ask(me, &line, 1), format!("{full} is at {} today.", the(&elsewhere.name)));
    // And a question that is not about a place is not taken.
    assert_eq!(t.ask(me, "Where do you work?", 1), "(not a question of the place)");
}

/// What `me` says to `asker`, who stands at `tile`, to a line (the reader's reading, the answer of this file).
fn ask_from(t: &mut Town, asker: PersonId, tile: Option<Pos>, me: PersonId, line: &str) -> String {
    t.stands.retain(|s| s.who != asker);
    if let Some(tile) = tile {
        t.stands.push(Stand::outdoors(asker, tile));
    }
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let analysis = tongue().analyze(line, &LanguageContext::everything());
    let r = analysis.readings.first().unwrap_or_else(|| panic!("no reading of {line:?}"));
    let a = Ask { me, asker, now: GameTime(40_000), reg: Register::Plain, g: &g };
    match r.utt.content.as_ref().and_then(|c| reply(&a, r.utt.act, c)) {
        Some(plan) => tongue().realize(&plan, &LanguageContext::everything()).text,
        None => "(not a question of the place)".to_string(),
    }
}

#[test]
fn how_far_is_told_from_the_map_in_three_steps() {
    let mut t = town();
    let door = t.place(PlaceKind::Tavern).entry;
    let (me, v) = (PersonId(0), t.visitor);
    let at = |dx: i32| Some(Pos::new(door.x + dx, door.y));
    for (dx, said) in [(0, "It's nearby."), (NEAR, "It's nearby."), (NEAR + 1, "It isn't far."), (WALK, "It isn't far."), (WALK + 1, "It's far.")] {
        assert_eq!(ask_from(&mut t, v, at(dx), me, "How far is the inn?"), said, "{dx} tiles");
        assert_eq!(ask_from(&mut t, v, at(dx), me, "Is the inn far?"), said, "{dx} tiles");
    }
    // unknown: an asker who stands nowhere, "it", a place the one asked does not know
    assert_eq!(ask_from(&mut t, v, None, me, "How far is the inn?"), DONT);
    assert_eq!(ask_from(&mut t, v, at(3), me, "Is it far?"), DONT);
    assert_eq!(ask_from(&mut t, v, at(3), v, "How far is the inn?"), DONT);
}

/// 5L3c: "called" is the name of a place; "nearby" is a place within the near distance of the asker.
#[test]
fn a_place_called_and_a_place_nearby() {
    let mut t = town();
    let door = t.place(PlaceKind::Tavern).entry;
    let (inn, shop) = (t.place(PlaceKind::Tavern).name.clone(), t.place(PlaceKind::Store).name.clone());
    let (me, v) = (PersonId(0), t.visitor);
    let here = t.sim.world().place(t.stands[0].place.expect("at home at the start")).name.clone();
    assert_eq!(t.ask(me, "What is this place called?", 1), format!("The place is {}.", the(&here)));
    assert_eq!(t.ask(t.visitor, "What is this place called?", 1), DONT);
    assert_eq!(t.ask(me, "What is the inn called?", 1), format!("The inn is {inn}."));
    assert_eq!(t.ask(me, "What is the shop called?", 1), format!("The shop is {shop}."));
    let town_name = t.sim.world().name.clone();
    assert_eq!(t.ask(me, "What is this town called?", 1), format!("The town is {town_name}."));
    assert_eq!(t.ask(v, "What is this town called?", 1), DONT);
    // nearby: the place of the kind is within NEAR tiles of the asker, or it is a walk, or far
    let at = |dx: i32| Some(Pos::new(door.x + dx, door.y));
    for (dx, said) in [(0, "The inn is nearby."), (NEAR, "The inn is nearby."), (NEAR + 1, "The inn isn't far."), (WALK + 1, "The inn is far.")] {
        assert_eq!(ask_from(&mut t, v, at(dx), me, "Is there an inn nearby?"), said, "{dx} tiles");
    }
    assert_eq!(ask_from(&mut t, v, None, me, "Is there an inn nearby?"), DONT);
}

#[test]
fn route_uses_only_places_the_resident_knows() {
    let t = town();
    assert!(route_for(&t, t.visitor, t.visitor, Concept::Shop, false).is_none());
}

#[test]
fn route_reports_the_bearing_to_the_place_door() {
    let mut t = town();
    let shop = t.place(PlaceKind::Store).clone();
    let origin = Pos::new(shop.entry.x + 5, shop.entry.y - 3);
    let v = t.visitor;
    let stand = t.stands.iter_mut().find(|s| s.who == v).expect("the visitor");
    *stand = Stand::outdoors(stand.who, origin);

    let route = route_for(&t, PersonId(0), v, Concept::Shop, false).expect("known shop");
    let target = t.sim.world().places.iter().find(|p| p.name == route.name).expect("route's place");
    assert_eq!(route.dx, target.entry.x - origin.x);
    assert_eq!(route.dy, target.entry.y - origin.y);
    assert_ne!((route.dx, route.dy), (0, 0));

    let stand = t.stands.iter_mut().find(|s| s.who == v).expect("the visitor");
    *stand = Stand { place: Some(target.id), ..Stand::outdoors(stand.who, target.entry) };
    let here = route_for(&t, PersonId(0), v, Concept::Shop, false).expect("shop where the asker stands");
    assert!(here.here);
    assert_eq!((here.dx, here.dy), (0, 0));
}

#[test]
fn route_from_home_uses_the_residents_home_door() {
    let mut t = town();
    let me = PersonId(0);
    let home = t.sim.world().people[me.index()].home;
    let home_entry = t.sim.world().place(home).entry;
    let asker = t.visitor;
    let shop = t.place(PlaceKind::Store).clone();
    let stand = t.stands.iter_mut().find(|s| s.who == asker).expect("the visitor");
    *stand = Stand { place: Some(shop.id), ..Stand::outdoors(stand.who, shop.entry) };

    let route = route_for(&t, me, asker, Concept::Shop, true).expect("known shop from home");
    let target = t.sim.world().places.iter().find(|p| p.name == route.name).expect("route's place");
    assert_eq!(route.dx, target.entry.x - home_entry.x);
    assert_eq!(route.dy, target.entry.y - home_entry.y);
    assert!(!route.here, "the speaker's home is not the shop");
    assert_ne!((route.dx, route.dy), (0, 0));
}

#[test]
fn a_forge_route_leads_to_a_known_smith_not_the_nearest_joinery() {
    let mut t = town();
    let world = t.sim.world();
    let smith = world.people.iter().find(|p| p.trade == "smith").expect("a smith");
    let carpenter = world.people.iter().find(|p| p.trade == "carpenter").expect("a carpenter");
    assert_ne!(smith.work, carpenter.work, "the fixture has distinct forge and joinery places");
    let (me, asker, carpenter_work, smith_work) = (carpenter.id, t.visitor, carpenter.work, smith.work);
    let carpenter_door = world.place(carpenter_work).entry;
    let smith_name = world.place(smith_work).name.clone();
    let carpenter_name = world.place(carpenter_work).name.clone();
    assert!(smith_name.ends_with("Forge"));
    assert!(carpenter_name.ends_with("Joinery"));
    t.soc.minds.adjust(me, smith.id, 20, 0, 0);
    let stand = t.stands.iter_mut().find(|s| s.who == asker).expect("the visitor");
    *stand = Stand { place: Some(carpenter_work), ..Stand::outdoors(stand.who, carpenter_door) };

    let route = route_for(&t, me, asker, Concept::Forge, false).expect("known smith's forge");
    assert_eq!(route.name, smith_name);
    assert_ne!(route.name, carpenter_name);
}

#[test]
fn mill_does_not_resolve_to_an_unrelated_workshop() {
    let t = town();
    assert!(route_for(&t, PersonId(0), t.visitor, Concept::Mill, false).is_none());
}

/// "Where is the forge?" as the general question of a kind (the reading a line of several parts gives it): the forge is
/// the workshop a smith works at, never the nearest workshop, and no workshop is a mill while no miller works in the town.
#[test]
fn a_finer_kind_of_place_is_the_one_its_workers_show() {
    let mut t = town();
    let world = t.sim.world();
    let smith = world.people.iter().find(|p| p.trade == "smith").expect("a smith");
    let carpenter = world.people.iter().find(|p| p.trade == "carpenter").expect("a carpenter");
    assert!(!world.people.iter().any(|p| p.trade == "miller"), "the fixture has no miller");
    let (me, smith_id) = (carpenter.id, smith.id);
    let forge = world.place(smith.work).name.clone();
    let joinery = world.place(carpenter.work).name.clone();
    assert_ne!(forge, joinery);
    t.soc.minds.adjust(me, smith_id, 20, 0, 0);
    // the test's language has no noun for the finer kind and words it as a place; the name is what is checked
    let said = t.ask(me, "Where is the forge?", 1);
    assert!(said.ends_with(&format!(" is {forge}.")), "{said}");
    assert!(!t.ask(me, "Is the forge far?", 1).contains(&joinery));
    for line in ["Where is the mill?", "Is the mill far?"] {
        let said = t.ask(me, line, 1);
        assert!(!said.contains(&joinery) && !said.contains(&forge), "{line}: {said}");
    }
    // a kind of the world's own is still any place of the kind: the carpenter's own workshop is the nearest
    let said = t.ask(me, "Where is the workshop?", 1);
    assert!(said.ends_with(&format!(" is {joinery}.")), "{said}");
}

/// One kind, two places: the way leads to the nearer of them, from wherever the asker stands.
#[test]
fn of_two_workshops_the_way_leads_to_the_nearer() {
    let mut t = town();
    let world = t.sim.world();
    let smith = world.people.iter().find(|p| p.trade == "smith").expect("a smith");
    let carpenter = world.people.iter().find(|p| p.trade == "carpenter").expect("a carpenter");
    let (me, asker) = (carpenter.id, t.visitor);
    let (smith_id, smith_work, carpenter_work) = (smith.id, smith.work, carpenter.work);
    let smith_name = world.place(smith_work).name.clone();
    let carpenter_name = world.place(carpenter_work).name.clone();
    let (smith_door, carpenter_door) = (world.place(smith_work).entry, world.place(carpenter_work).entry);
    t.soc.minds.adjust(me, smith_id, 20, 0, 0);
    for (door, place, expected) in [(carpenter_door, carpenter_work, &carpenter_name), (smith_door, smith_work, &smith_name)] {
        let stand = t.stands.iter_mut().find(|s| s.who == asker).expect("the visitor");
        *stand = Stand { place: Some(place), ..Stand::outdoors(stand.who, door) };
        let route = route_for(&t, me, asker, Concept::Workshop, false).expect("a workshop");
        assert_eq!(&route.name, expected, "the nearer workshop from its own door");
    }
}

/// A shop is the store of the world; a kind the town has none of has no way, and is not the nearest place of another kind.
#[test]
fn a_shop_is_the_store_and_a_kind_the_town_lacks_has_no_way() {
    let t = town();
    let store = t.place(PlaceKind::Store).name.clone();
    let route = route_for(&t, PersonId(0), t.visitor, Concept::Shop, false).expect("the store");
    assert_eq!(route.name, store);
    assert!(route_for(&t, PersonId(0), t.visitor, Concept::Mill, false).is_none());
}

/// A house or a shrine is named with its article.
fn the(name: &str) -> String {
    if let Some(rest) = name.strip_prefix("The ") {
        return format!("the {rest}");
    }
    if name.ends_with(" house") || name.starts_with("Shrine of ") { format!("the {name}") } else { name.to_string() }
}
