use super::*;
use crate::lore_seed::seed_residents;
use crate::project::Projects;
use crate::speech::resident_stands;
use kernel::Unit;
use know::fx::{Belief, GistForms};
use lingua::speech_plan::LanguageContext;
use crate::test_tongue::tongue;
use overmind::{Persona, Society};
use sim::Sim;
use world::things::Stand;
use world::{Evidence, Gist, Params, Pos, Sheet, Skill, Temperament};

struct Town {
    sim: Sim,
    soc: Society,
    projects: Projects,
    stands: Vec<Stand>,
}

fn town() -> Town {
    let world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let sim = Sim::new(world);
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let soc = Society::from_world(sim.world(), persona, sim.now());
    let mut stands = resident_stands(&sim);
    stands.push(Stand::outdoors(PersonId(sim.world().people.len() as u32), Pos::new(0, 0)));
    Town { sim, soc, projects: Projects::new(), stands }
}

impl Town {
    /// What `me` says to `asker`'s line, on day `day`.
    fn ask(&self, me: PersonId, asker: PersonId, line: &str, day: u32) -> String {
        let g = Ground { sim: &self.sim, soc: &self.soc, needs: None, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] };
        let here = self.stands.iter().find(|s| s.who == me).and_then(|s| s.place).map(|p| p.0);
        let analysis = tongue().analyze(line, &LanguageContext { here, ..LanguageContext::everything() });
        let r = analysis.readings.first().unwrap_or_else(|| panic!("no reading of {line:?}"));
        let a = Ask { me, asker, now: GameTime(u64::from(day) * 86_400 + 40_000), reg: Register::Plain, g: &g };
        match r.utt.content.as_ref().and_then(|c| reply(&a, r.utt.act, c)) {
            Some(p) => tongue().realize(&p, &LanguageContext::everything()).text,
            None => "(not a question of people)".to_string(),
        }
    }

    fn first(&self, p: PersonId) -> String {
        self.sim.world().people[p.index()].name.split_whitespace().next().unwrap_or("").to_string()
    }

    /// A resident, other than `not`, whose first name the reader takes and is the only one so called.
    fn named(&self, not: &[PersonId]) -> PersonId {
        for p in &self.sim.world().people {
            let first = self.first(p.id);
            let a = tongue().analyze(&format!("Who is {first}?"), &LanguageContext::everything());
            let clean = a.unknown.is_empty() && a.readings.first().and_then(|r| r.utt.content.as_ref()).is_some_and(|c| c.agent == Arg::Name(first.clone()));
            let unique = self.sim.world().people.iter().filter(|q| self.first(q.id) == first).count() == 1;
            if !not.contains(&p.id) && clean && unique && p.trade_known() && self.quiet(p.id) {
                return p.id;
            }
        }
        panic!("no resident with a name the reader takes");
    }

    /// Whether none of the town holds a deed of `p`.
    fn quiet(&self, p: PersonId) -> bool {
        self.sim.world().people.iter().all(|q| self.soc.minds.all_held(q.id).iter().all(|h| h.claim.gist().agent != Who::Person(p)))
    }

    /// Sets how `from` stands toward `to` (the town starts with some relations).
    fn set(&mut self, from: PersonId, to: PersonId, familiarity: u8, liking: i8, trust: i8) {
        let r = self.soc.minds.relation(from, to);
        self.soc.minds.adjust(from, to, i16::from(familiarity) - i16::from(r.familiarity), i16::from(liking) - i16::from(r.liking), i16::from(trust) - i16::from(r.trust));
    }

    fn hold(&mut self, who: PersonId, f: Gist, confidence: u8) {
        let b = Belief { claim: f, confidence: Unit::from_percent(confidence), evidence: Evidence::Witnessed, teller: None, via: None, hops: 0, acquired: GameTime(0), worn: 0 };
        self.soc.minds.learn(who, b);
    }
}

trait Known {
    fn trade_known(&self) -> bool;
}
impl Known for world::Person {
    fn trade_known(&self) -> bool {
        crate::concepts::eng_of_trade(&self.trade).is_some_and(|c| c != Concept::Newcomer)
    }
}

/// Two residents who are not each other: the one asked, the asker (and the one asked about is a third).
fn trio(t: &Town) -> (PersonId, PersonId, PersonId) {
    let tom = t.named(&[]);
    let ids: Vec<PersonId> = t.sim.world().people.iter().map(|p| p.id).filter(|&p| p != tom).collect();
    // One who has not met `tom` (the town starts with some acquaintance), else any.
    let me = ids.iter().copied().find(|&p| t.soc.minds.relation(p, tom).familiarity == 0).unwrap_or(ids[0]);
    let asker = ids.iter().copied().find(|&p| p != me).expect("another");
    (me, asker, tom)
}

#[test]
fn who_is_names_trade_and_home() {
    let mut t = town();
    let (me, asker, tom) = trio(&t);
    t.set(me, asker, 10, 0, 0);
    let p = t.sim.world().people[tom.index()].clone();
    let work = t.sim.world().place(p.work).name.clone();
    let line = format!("Who is {}?", t.first(tom));
    t.set(me, tom, 20, 0, 0);
    // What the listener holds of the people it has met is all it says of them.
    seed_residents(&mut t.soc.minds, t.sim.world(), GameTime(0));
    let known = |q: &world::Person| q.id == me || q.id == tom || t.soc.minds.relation(me, q.id).familiarity > 0;
    let shared = t.sim.world().people.iter().filter(|q| q.trade == p.trade && known(q)).count() > 1;
    let article = if !shared { "the" } else if p.trade == "acolyte" { "an" } else { "a" };
    let said = t.ask(me, asker, &line, 1);
    assert!(said.starts_with(&format!("{} is {article} ", p.name)), "{said}");
    assert!(!said.contains(&work), "low trust tells no workplace: {said}");
    // Trusted, the place of work is told too.
    t.set(me, asker, 10, 0, OPEN_AT);
    let said = t.ask(me, asker, &line, 1);
    assert!(said.ends_with(&format!(" at {}.", the(&work))), "{said}");
    println!("{said}");
}

#[test]
fn an_unknown_person_is_not_invented() {
    let mut t = town();
    let (me, asker, tom) = trio(&t);
    t.set(me, tom, 0, 0, 0);
    // Not met: the name is all there is, and the world's name for the person is not said.
    let first = t.first(tom);
    let full = t.sim.world().people[tom.index()].name.clone();
    for line in [format!("Who is {first}?"), format!("Do you know {first}?"), format!("Tell me about {first}.")] {
        let said = t.ask(me, asker, &line, 1);
        assert_eq!(said, format!("I don't know {first}."), "{line}");
        assert!(first == full || !said.contains(&full));
    }
}

#[test]
fn do_you_know_follows_familiarity() {
    let mut t = town();
    let (me, asker, tom) = trio(&t);
    let full = t.sim.world().people[tom.index()].name.clone();
    let line = format!("Do you know {}?", t.first(tom));
    t.set(me, tom, 0, 0, 0);
    assert_eq!(t.ask(me, asker, &line, 1), format!("I don't know {}.", t.first(tom)));
    t.set(me, tom, 20, 0, 0);
    assert_eq!(t.ask(me, asker, &line, 1), format!("I know {full}."));
    t.set(me, tom, 70, 0, 0);
    assert_eq!(t.ask(me, asker, &line, 1), format!("I know {full}."));
}

#[test]
fn the_same_question_at_two_levels_of_trust() {
    let mut t = town();
    let (me, asker, tom) = trio(&t);
    let full = t.sim.world().people[tom.index()].name.clone();
    let line = format!("Tell me about {}.", t.first(tom));
    t.set(me, tom, 30, -30, 0);
    t.hold(me, Gist::new("Steal").agent(Who::Person(tom)).patient(Who::Person(asker)).thing(Stuff::Item(world::items::Item::Bread as u8)).on(Moment::Day(1)), 90);
    // Distrusting the asker: refused. Trusting a little: guarded. Trusting: what is held.
    t.set(me, asker, 10, 0, -10);
    let refused = t.ask(me, asker, &line, 2);
    assert_eq!(refused, "I won't say because I don't want to talk.");
    t.set(me, asker, 10, 0, 20);
    let guarded = t.ask(me, asker, &line, 2);
    assert_eq!(guarded, format!("{full} is polite."));
    t.set(me, asker, 10, 0, 60);
    let open = t.ask(me, asker, &line, 2);
    println!("{refused} / {guarded} / {open}");
    assert!(open.starts_with(&format!("{full} isn't good because")), "{open}");
    assert!(open.contains("bread") && open.contains("your"), "{open}");
    assert!(open.len() > guarded.len());
}

#[test]
fn three_ways_of_asking_what_is_thought_give_the_same_answer() {
    let mut t = town();
    let (me, asker, tom) = trio(&t);
    let f = t.first(tom);
    t.set(me, asker, 10, 0, 60);
    t.set(me, tom, 30, 40, 0);
    let told = t.ask(me, asker, &format!("Tell me about {f}."), 2);
    let full = t.sim.world().people[tom.index()].name.clone();
    // A liking is its own question: it is told from the bond.
    assert_eq!(t.ask(me, asker, &format!("Do you like {f}?"), 2), format!("I like {full}."));
    for line in [format!("What do you think of {f}?"), format!("What is {f} like?")] {
        assert_eq!(t.ask(me, asker, &line, 2), told, "{line}");
    }
    t.set(me, asker, 10, 0, -10);
    assert_eq!(t.ask(me, asker, &format!("What do you think of {f}?"), 2), "I won't say because I don't want to talk.");
    // A thing liked is not a person: that is for own.rs.
    let r = tongue().analyze("Do you like bread?", &LanguageContext::everything());
    let u = &r.readings[0].utt;
    assert!(!asks(u.act, u.content.as_ref()), "a thing liked is own.rs's");
}

#[test]
fn an_opinion_comes_from_what_is_held() {
    let mut t = town();
    let (me, asker, tom) = trio(&t);
    let full = t.sim.world().people[tom.index()].name.clone();
    let line = format!("Tell me about {}.", t.first(tom));
    t.set(me, asker, 10, 0, 60);
    t.set(me, tom, 30, 0, 0);
    // Nothing held, no liking: a side of the character of one known well, and no more.
    assert_eq!(t.ask(me, asker, &line, 2), format!("{full} is polite."));
    // The side that stands out is said before a liking: the good one by a friend, the reproach by one who dislikes them.
    t.set(me, tom, 30, 40, 0);
    assert_eq!(t.ask(me, asker, &line, 2), format!("{full} is polite."));
    t.set(me, tom, 30, -40, 0);
    assert_eq!(t.ask(me, asker, &line, 2), format!("{full} is suspicious."));
    // A deed held outweighs it, and is told with the day; one held weakly is not told.
    t.set(me, tom, 30, 40, 0);
    t.hold(me, Gist::new("Steal").agent(Who::Person(tom)).patient(Who::Person(me)).thing(Stuff::Item(world::items::Item::Bread as u8)).on(Moment::Day(1)), 30);
    assert_eq!(t.ask(me, asker, &line, 2), format!("{full} is polite."));
    t.hold(me, Gist::new("Steal").agent(Who::Person(tom)).patient(Who::Person(me)).thing(Stuff::Item(world::items::Item::Bread as u8)).on(Moment::Day(1)), 90);
    let said = t.ask(me, asker, &line, 2);
    assert!(said.contains("stole my bread yesterday"), "{said}");
    assert!(!said.contains("took"), "{said}");
    println!("{said}");
}

/// A resident who is a smith (by trade), other than `not`.
fn smith_of(t: &Town, not: &[PersonId]) -> Option<PersonId> {
    t.sim.world().people.iter().find(|p| crate::concepts::eng_of_trade(&p.trade) == Some(Concept::Smith) && !not.contains(&p.id)).map(|p| p.id)
}

// The reader gives "Who is a smith?" the trade as its owner, and "Who is the smith?" as a message alone: both are
// the same question (see `want`).
#[test]
fn who_is_the_smith_names_the_one_known() {
    let mut t = town();
    let (me, asker, _) = trio(&t);
    let smith = smith_of(&t, &[me, asker]).expect("a smith in the town");
    let name = t.sim.world().people[smith.index()].name.clone();
    t.set(me, asker, 10, 0, 0);
    t.set(me, smith, 20, 0, 0);
    assert_eq!(t.ask(me, asker, "Who is a smith?", 1), format!("The smith is {name}."));
    assert_eq!(t.ask(me, asker, "Who is the smith?", 1), format!("The smith is {name}."));
}

#[test]
fn the_smith_asked_who_the_smith_is_says_so() {
    let t = town();
    let (_, asker, _) = trio(&t);
    let me = smith_of(&t, &[asker]).expect("a smith in the town");
    assert_eq!(t.ask(me, asker, "Who is a smith?", 1), "I'm the smith.");
}

#[test]
fn who_lives_here_names_a_resident_of_the_place() {
    let mut t = town();
    let (me, asker, _) = trio(&t);
    // The listener stands at the home of some resident other than themselves.
    let home = t.sim.world().people.iter().find(|p| p.id != me && p.id != asker).map(|p| p.home).expect("a resident");
    let expected = t.sim.world().people.iter().filter(|p| p.home == home && p.id != me).min_by_key(|p| p.id).expect("a resident of the place").clone();
    let place = t.sim.world().place(home).name.clone();
    t.stands.iter_mut().find(|s| s.who == me).expect("the listener stands somewhere").place = Some(home);
    let unheld = t.ask(me, asker, "Who lives here?", 1);
    assert!(!unheld.starts_with("Nobody"), "{unheld}");
    t.set(me, expected.id, 40, 0, 0);
    seed_residents(&mut t.soc.minds, t.sim.world(), GameTime(0));
    let said = t.ask(me, asker, "Who lives here?", 1);
    assert!(said.contains(&expected.name) && said.contains(&place), "{said}");
    // A listener who stands at no place is told that nobody is known there.
    t.stands.iter_mut().find(|s| s.who == me).expect("the listener stands somewhere").place = None;
    let nowhere = t.ask(me, asker, "Who lives here?", 1);
    assert!(nowhere.contains("Which place"), "{nowhere}");
}

#[test]
fn the_smith_and_the_place_are_questions_of_this_file() {
    let t = town();
    let (_, asker, _) = trio(&t);
    let who = format!("Who is {}?", t.sim.world().people[asker.index()].name);
    for line in ["Who is a smith?", "Who is the smith?", "Who lives here?", who.as_str()] {
        let r = tongue().analyze(line, &LanguageContext::everything());
        let u = &r.readings[0].utt;
        assert!(asks(u.act, u.content.as_ref()), "{line}: {:?}", r.readings[0]);
    }
}

/// A probe-like run: three residents are asked the same three questions on seed 1.
#[test]
fn three_villagers_are_asked() {
    let mut t = town();
    let ids: Vec<PersonId> = t.sim.world().people.iter().map(|p| p.id).collect();
    let asker = ids[0];
    let tom = t.named(&[asker]);
    let askers = [ids[1], ids[2], ids[3]];
    for (i, &me) in askers.iter().enumerate() {
        let me = if me == tom { ids[4] } else { me };
        t.set(me, tom, 20 + 30 * i as u8, 25 * i as i8 - 25, 0);
        t.set(me, asker, 10, 0, [-20, 10, 50][i]);
        let f = t.first(tom);
        let (who, know, op) = (t.ask(me, asker, &format!("Who is {f}?"), 1), t.ask(me, asker, &format!("Do you know {f}?"), 1), t.ask(me, asker, &format!("Tell me about {f}."), 1));
        println!("{}: Who is {f}? -> {who} | Do you know {f}? -> {know} | Tell me about {f}. -> {op}", t.first(me));
    }
}

#[test]
fn a_neighbours_marriage_is_told_as_it_is_held() {
    let mut t = town();
    let (me, asker, tom) = trio(&t);
    seed_residents(&mut t.soc.minds, t.sim.world(), GameTime(0));
    let wed = t.sim.world().bio(tom).is_some_and(|b| b.kin.iter().any(|&(_, k)| k == world::Kin::Spouse));
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let a = Ask { me, asker, now: GameTime(86_400 + 40_000), reg: Register::Plain, g: &g };
    let name = t.first(tom);
    let said = tongue().realize(&held::family(&a, &name, Concept::Spouse), &LanguageContext::everything()).text;
    assert!(!said.contains("know"), "{said}");
    assert_eq!(said.contains("n't") || said.contains(" not "), !wed, "{said}");
}

/// A house or a shrine is named with its article.
fn the(name: &str) -> String {
    if name.ends_with(" house") || name.starts_with("Shrine of ") { format!("the {name}") } else { name.to_string() }
}

#[test]
fn what_is_known_of_a_person_goes_on_with_the_weightiest_recent_deed() {
    let mut t = town();
    let (me, asker, tom) = trio(&t);
    t.set(me, tom, 20, 0, 0);
    t.set(me, asker, 10, 0, 10);
    let mut c = Content::new(Concept::Know);
    c.agent = Arg::Addressee;
    c.patient = Arg::Name(t.first(tom));
    let at = |t: &Town, day: u32| {
        let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
        let a = Ask { me, asker, now: GameTime(u64::from(day) * 86_400), reg: Register::Plain, g: &g };
        also_held(&a, Act::AskWh(Wh::What), &c).map(|p| tongue().realize(&p, &LanguageContext::everything()).text)
    };
    assert_eq!(at(&t, 3), None, "nothing held of them");
    t.hold(me, Gist::new("Steal").agent(Who::Person(tom)).patient(Who::Person(asker)).thing(Stuff::Item(world::items::Item::Bread as u8)).on(Moment::Day(2)), 90);
    assert!(at(&t, 3).is_some_and(|s| s.contains("bread")), "{:?}", at(&t, 3));
    assert_eq!(at(&t, 90), None, "long ago is not recent");
}

#[test]
fn a_killed_beast_is_told_even_to_one_distrusted() {
    let mut t = town();
    let (me, asker, tom) = trio(&t);
    t.set(me, asker, 0, -50, -50);
    t.hold(me, Gist::new("Kill").agent(Who::Person(tom)).patient(Who::Beast(world::beast::BOAR)).on(Moment::Day(2)), 90);
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let q = crate::answers::query::Query { me, asker, now: GameTime(3 * 86_400), g: &g, tr: &crate::reply::Trade::OLD };
    let h = t.soc.minds.held_of(me).iter().find(|h| h.claim.doer() == Some(tom)).expect("held");
    assert!(crate::answers::query::may_tell(&q, h));
}

#[test]
fn a_swap_for_what_is_not_held_is_answered_by_the_lack_alone() {
    let t = town();
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let analysis = tongue().analyze("If I bring you wood, will you give me bread?", &LanguageContext::everything());
    let m = analysis.readings[0].utt.content.as_ref().and_then(|c| c.frame.as_ref()).and_then(|f| f.message.clone()).expect("a message");
    let holds = |p: &PersonId| t.soc.goods.get(p.index()).is_some_and(|h| h.count(world::items::Item::Bread) > 0);
    let folk = || (0..t.sim.world().people.len() as u32).map(PersonId);
    let says = |me: PersonId| -> Vec<String> {
        let turn = crate::answers::weighed::deal(&g, me, &m, Register::Plain).expect("a deal");
        turn.parts.iter().map(|p| tongue().realize(&p.said.plan, &LanguageContext::everything()).text).collect()
    };
    let without = folk().find(|p| !holds(p)).expect("somebody without bread");
    assert_eq!(says(without), ["I don't have bread."]);
    // control: one who holds bread weighs the two prices and answers the swap
    let with = folk().find(holds).expect("somebody with bread");
    assert_eq!(says(with).last().map(String::as_str), Some("Yes."), "{:?}", says(with));
}

#[test]
fn an_opinion_of_a_person_is_a_whole_sentence() {
    let message = |theme: &str| {
        lingua::mcl::Message::parse(&format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En {theme} | n2 En D Honest | names Faric"))
            .expect("a message")
    };
    let of_a_person = message("name:0");
    assert!(super::manner::keeps_verb(&of_a_person));
    let plan = crate::speech::default_tongue().plan_of(&of_a_person, Register::Plain).expect("worded");
    assert_eq!(tongue().realize(&plan, &LanguageContext::everything()).text, "Faric is honest.");
    assert!(!super::manner::keeps_verb(&message("D Bread given")));
}
