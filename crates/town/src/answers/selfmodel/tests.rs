use super::*;
use crate::project::Projects;
use crate::request::Request;
use crate::speech::resident_stands;
use kernel::Unit;
use know::fx::{Belief, GistForms};
use lingua::mcl::Node;
use overmind::{Persona, Society};
use sim::Sim;
use world::character::Character;
use world::things::Stand;
use world::{Activity, Evidence, Gist, Moment, Params, Pos, Sheet, Site, Skill, Stuff, Temperament, Who};

struct Town {
    sim: Sim,
    soc: Society,
    projects: Projects,
    stands: Vec<Stand>,
    requests: Vec<Request>,
}

fn town() -> Town {
    let sim = Sim::new(genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() }));
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let mut soc = Society::from_world(sim.world(), persona, sim.now());
    soc.minds.cap_held(0);
    let mut stands = resident_stands(&sim);
    stands.push(Stand::outdoors(PersonId(sim.world().people.len() as u32), Pos::new(0, 0)));
    Town { sim, soc, projects: Projects::new(), stands, requests: Vec::new() }
}

impl Town {
    fn ground(&self) -> Ground<'_> {
        Ground { sim: &self.sim, soc: &self.soc, needs: None, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &self.requests }
    }

    fn asker(&self) -> PersonId {
        PersonId(self.sim.world().people.len() as u32)
    }

    fn person(&self, i: usize) -> PersonId {
        self.sim.world().people[i].id
    }

    /// The day the facts are read on: the town's now, plus days.
    fn later(&self, days: u64) -> GameTime {
        GameTime(self.sim.now().0 + days * GameTime::DAY)
    }
}

fn calm() -> Me {
    Me { hour: 12, food: crate::answers::wellbeing::Level::Fed, rest: crate::answers::wellbeing::Level::Rested, anxiety: 0, anger: 0, sadness: 0, fear: 0, health: 100, working: false, at_work: false, next_in: 60, next: Activity::Work, familiarity: 50, character: Character::default(), age: 30 }
}

/// The facts of one kind read from a module, for a state of the resident.
fn read(t: &Town, me: PersonId, now: GameTime, state: &Me, private: bool, add: fn(&mut Vec<Message>, &Cx)) -> Vec<Message> {
    let g = t.ground();
    let cx = Cx { me, asker: t.asker(), now, g: &g, state, private };
    let mut out = Vec::new();
    add(&mut out, &cx);
    out
}

fn negative(m: &Message) -> bool {
    matches!(m.nodes.first(), Some(Node::Ev { attrs, .. }) if attrs.negative)
}

fn spells(out: &[Message]) -> Vec<String> {
    out.iter().map(Message::spell).collect()
}

fn holds(t: &mut Town, who: PersonId, claim: Gist) {
    let b = Belief { claim, confidence: Unit::from_percent(90), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: GameTime(0), worn: 0 };
    t.soc.minds.learn(who, b);
}

fn any(out: &[Message], needle: &str) -> bool {
    spells(out).iter().any(|s| s.contains(needle))
}

#[test]
fn hunger_wants_food_and_calm_wants_nothing() {
    let t = town();
    let me = t.person(1);
    let hungry = Me { food: crate::answers::wellbeing::Level::Hungry, ..calm() };
    let out = read(&t, me, t.sim.now(), &hungry, false, wants::add);
    assert!(any(&out, "Ev Want agent:n1 theme:n2") && any(&out, "D Food"), "{:?}", spells(&out));
    assert!(any(&out, "Ev Need "), "{:?}", spells(&out));
    assert!(read(&t, me, t.sim.now(), &calm(), false, wants::add).is_empty());
}

#[test]
fn a_feeling_is_said_when_over_the_bar_and_denied_when_under() {
    let t = town();
    let me = t.person(1);
    let out = read(&t, me, t.sim.now(), &Me { fear: 40, sadness: 39, ..calm() }, false, feelings::add);
    assert_eq!(out.len(), 6);
    let by = |q: &str| out.iter().find(|m| m.spell().contains(q)).unwrap();
    assert!(!negative(by("D Afraid")) && negative(by("D Sad")) && negative(by("D Angry")) && negative(by("D Hungry")));
    let out = read(&t, me, t.sim.now(), &Me { fear: 39, ..calm() }, false, feelings::add);
    assert!(negative(out.iter().find(|m| m.spell().contains("D Afraid")).unwrap()));
}

#[test]
fn answers_share_need_state_without_negating_absent_samples() {
    use crate::answers::wellbeing::Level;
    let t = town();
    let me = t.person(1);
    let missing = Me { food: Level::Unknown, rest: Level::Unknown, ..calm() };
    let facts = read(&t, me, t.sim.now(), &missing, false, feelings::add);
    assert!(!any(&facts, "D Tired") && !any(&facts, "D Hungry"));
    let due = Me { food: Level::Wants, rest: Level::Pressing, ..calm() };
    let facts = read(&t, me, t.sim.now(), &due, false, wants::add);
    assert!(any(&facts, "Ev Want ") && !any(&facts, "Ev Need "));
    let states = read(&t, me, t.sim.now(), &due, false, feelings::add);
    assert!(!negative(states.iter().find(|m| m.spell().contains("D Tired")).unwrap()));
}

#[test]
fn a_reserved_resident_gives_no_private_fact() {
    let t = town();
    let me = t.person(1);
    for add in [feelings::add, fears::add, people::add] {
        assert!(read(&t, me, t.sim.now(), &Me { fear: 90, ..calm() }, true, add).is_empty());
    }
}

#[test]
fn a_beast_that_harmed_is_feared_by_one_uneasy_and_a_dangerous_one_by_one_fearful() {
    let mut t = town();
    let me = t.person(1);
    holds(&mut t, me, Gist::new("Ruin").agent(Who::Beast(world::social::beast::BOAR)).thing(Stuff::Fields).at(Site::InTown).on(Moment::Day(0)));
    let uneasy = Me { anxiety: 60, ..calm() };
    let out = read(&t, me, t.sim.now(), &uneasy, false, fears::add);
    assert!(any(&out, "Ev Frighten") && any(&out, "D Boar"), "{:?}", spells(&out));
    assert!(read(&t, me, t.sim.now(), &calm(), false, fears::add).is_empty());
    let bold = Me { character: Character { risk: 10, ..Character::default() }, ..calm() };
    let out = read(&t, me, t.sim.now(), &bold, false, fears::add);
    assert!(any(&out, "D Boar") && any(&out, "D Wolf") && !any(&out, "Squirrel"), "{:?}", spells(&out));
}

#[test]
fn friends_trusted_and_disliked_follow_the_relation_and_what_may_be_told() {
    let mut t = town();
    let (me, asker) = (t.person(1), t.asker());
    t.soc.minds.adjust(me, asker, 0, 0, 60);
    for i in 2..7 {
        t.soc.minds.adjust(me, t.person(i), 80, 30 + i as i16, 0);
    }
    t.soc.minds.adjust(me, t.person(8), 80, -50, 50);
    t.soc.minds.adjust(me, t.person(9), 10, 90, 90);
    let out = read(&t, me, t.sim.now(), &calm(), false, people::add);
    // what the world holds, ranked as the facts rank it: liking, then the id
    let world = t.sim.world();
    let well: Vec<(i8, PersonId)> = world.people.iter().filter(|p| p.id != me && p.id != asker)
        .map(|p| (t.soc.minds.relation(me, p.id), p.id)).filter(|(r, _)| r.familiarity >= 60).map(|(r, p)| (r.liking, p)).collect();
    let mut liked: Vec<(i8, PersonId)> = well.iter().copied().filter(|(l, _)| *l >= 20).map(|(l, p)| (-l, p)).collect();
    liked.sort();
    let top: Vec<&str> = liked.iter().take(3).map(|(_, p)| world.people[p.index()].name.as_str()).collect();
    let friend_facts: Vec<String> = spells(&out).into_iter().filter(|s| s.contains("D Friend")).collect();
    assert_eq!(friend_facts.len(), top.len().min(3), "{friend_facts:?}");
    assert!(top.iter().all(|n| friend_facts.iter().any(|s| s.contains(n))), "{friend_facts:?} {top:?}");
    // every one known well and over the bar is good, the disliked one is not good
    let opinions = well.iter().filter(|(l, _)| l.abs() >= 20).count();
    assert!(out.iter().filter(|m| m.spell().contains("D Good")).count() == opinions && out.iter().any(|m| m.spell().contains("D Good") && negative(m)), "{:?}", spells(&out));
    assert!(any(&out, "D Trust") && any(&out, "neg"), "{:?}", spells(&out));
    assert!(!any(&out, &t.sim.world().people[9].name), "hardly known");
    assert_eq!(out.iter().map(Message::spell).collect::<Vec<_>>(), read(&t, me, t.sim.now(), &calm(), false, people::add).iter().map(Message::spell).collect::<Vec<_>>());
    // a guarded resident tells nothing of people
    t.soc.minds.adjust(me, asker, 0, 0, -50);
    assert!(read(&t, me, t.sim.now(), &calm(), false, people::add).is_empty());
}

#[test]
fn yesterday_is_told_from_the_routine_once_there_was_one() {
    let t = town();
    let me = t.person(1);
    assert!(read(&t, me, t.sim.now(), &calm(), false, day::add).is_empty() == (t.sim.now().day() < 1));
    let out = read(&t, me, t.later(2), &calm(), false, day::add);
    assert!(!out.is_empty() && out.iter().all(|m| m.spell().contains("D Yesterday") && m.spell().contains("t:past")), "{:?}", spells(&out));
    assert!(any(&out, "Ev Labour"));
}

#[test]
fn the_town_is_safe_unless_a_recent_harm_in_it_is_held() {
    let mut t = town();
    let me = t.person(1);
    let now = t.later(5);
    let safe = read(&t, me, now, &calm(), false, safety::add);
    assert!(safe.len() == 1 && !negative(&safe[0]) && safe[0].spell().contains("c:Think"), "{:?}", spells(&safe));
    let (p2, p3, here) = (t.person(2), t.person(3), t.sim.world().places[1].id);
    holds(&mut t, me, Gist::new("Steal").agent(Who::Person(p2)).patient(Who::Person(p3)).thing(Stuff::Coins(5)).at(Site::At(here)).on(Moment::Day(now.day() as u32 - 1)));
    assert!(negative(&read(&t, me, now, &calm(), false, safety::add)[0]), "{:?} {:?} {}", t.soc.minds.held_of(me).iter().map(|h| (h.claim.gist().verb, h.claim.gist().place, h.claim.gist().time, h.claim.gravity(), h.claim.wrong())).collect::<Vec<_>>(), now.day(), t.sim.now().day());
    // too old to count
    assert!(!negative(&read(&t, me, t.later(30), &calm(), false, safety::add)[0]));
}

#[test]
fn the_facts_are_the_same_for_the_same_town() {
    let t = town();
    let g = t.ground();
    let a = facts(t.person(1), t.asker(), t.later(2), &g);
    assert_eq!(spells(&a), spells(&facts(t.person(1), t.asker(), t.later(2), &g)));
    assert!(any(&a, "D Safe") && any(&a, "n1 En P1"));
}
