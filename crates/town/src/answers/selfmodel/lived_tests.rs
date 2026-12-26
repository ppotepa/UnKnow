//! The answers about the resident's own life: its doings, its day, its friends and kin (`lived`).
use kernel::{GameTime, PersonId, Unit};
use lingua::mcl::Message;
use lingua::speech_plan::LanguageContext;
use overmind::{Persona, Society};
use sim::Sim;
use world::things::Stand;
use world::{Params, Pos, Sheet, Skill, Temperament};

use crate::answers::own::Ask;
use crate::project::Projects;
use crate::speech::{resident_stands, Ground};

struct Town {
    sim: Sim,
    soc: Society,
    projects: Projects,
    stands: Vec<Stand>,
}

fn town() -> Town {
    let sim = Sim::new(genesis::generate(&Params { seed: 1, size: 44, people: 16, ..Params::default() }));
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let soc = Society::from_world(sim.world(), persona, sim.now());
    let mut stands = resident_stands(&sim);
    stands.push(Stand::outdoors(PersonId(sim.world().people.len() as u32), Pos::new(0, 0)));
    Town { sim, soc, projects: Projects::new(), stands }
}

fn say(p: &lingua::speech_plan::SpeechPlan) -> String {
    crate::answer::old_composer();
    let mut every = lingua::concepts::Concept::every();
    every.sort();
    every.dedup();
    let cx = LanguageContext { knows: every.clone(), says: every, ..LanguageContext::everything() };
    crate::test_tongue::tongue().realize(p, &cx).text
}

impl Town {
    fn who(&self, trade: &str) -> Option<PersonId> {
        self.sim.world().people.iter().find(|p| p.trade == trade).map(|p| p.id)
    }

    /// What `me` answers to the message at the hour, or none when `lived` leaves the line.
    fn ask(&self, me: PersonId, hour: u64, text: &str) -> Option<String> {
        let g = Ground { sim: &self.sim, soc: &self.soc, needs: None, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] };
        let asker = PersonId(self.sim.world().people.len() as u32);
        let now = GameTime(self.sim.now().0 / GameTime::DAY * GameTime::DAY + hour * GameTime::HOUR);
        let a = Ask { me, asker, now, reg: lingua::marks::Register::Plain, g: &g };
        let m = Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
        super::lived(&a, &m, true).map(|p| say(&p))
    }
}

const IF: &str = "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None";
const WH: &str = "mcl1 AskWh sp:speaker ad:addressee c:Sure s:None";

fn do_you(event: &str) -> String {
    format!("{IF} | n0 Ev {event} agent:n1 t:now | n1 En addressee")
}

fn is_no(s: &str) -> bool {
    s.contains("n't") || s.contains(" not ")
}

#[test]
fn a_doing_of_the_day_is_yes_with_the_place_and_one_nobody_has_is_a_plain_no() {
    let t = town();
    for trade in ["keeper", "host", "farmer"] {
        let Some(me) = t.who(trade) else { continue };
        let home = t.sim.world().place(t.sim.world().people[me.index()].home).name.clone();
        let sleep = t.ask(me, 12, &do_you("Sleep")).expect("sleep is answered");
        assert!(sleep.contains("sleep") && !is_no(&sleep) && sleep.contains(&home), "{trade}: {sleep}");
        let eat = t.ask(me, 12, &do_you("Eat")).expect("eat is answered");
        assert!(eat.contains("eat") && !is_no(&eat), "{trade}: {eat}");
        // singing is some residents' pastime and nobody else's doing
        let sings = t.sim.world().bio(me).and_then(|b| b.pastime) == Some(world::Pastime::Sing);
        let sung = t.ask(me, 12, &do_you("Sing")).expect("a doing is answered");
        assert_eq!(is_no(&sung), !sings, "{trade} Sing: {sung}");
        // an event with no activity in the world's graph is no answer of this file's
        assert_eq!(t.ask(me, 12, &do_you("Dream")), None, "{trade} Dream");
        let can = t.ask(me, 12, &format!("{IF} | n0 Ev Sing agent:n1 t:now m:can | n1 En addressee")).expect("can is answered");
        assert!(is_no(&can) != sings && can.contains("can"), "{can}");
        assert_eq!(t.ask(me, 12, &do_you("Sleep")), t.ask(me, 12, &do_you("Sleep")), "the same text twice");
    }
}

#[test]
fn a_skill_above_the_bar_is_yes_and_below_it_is_no() {
    let mut t = town();
    let me = t.who("keeper").expect("a keeper");
    let line = format!("{IF} | n0 Ev Talk agent:n1 t:now m:can | n1 En addressee");
    t.soc.people[me.index()].sheet.skills[Skill::Speak as usize] = 80;
    assert!(!is_no(&t.ask(me, 12, &line).expect("answered")));
    t.soc.people[me.index()].sheet.skills[Skill::Speak as usize] = 5;
    assert!(is_no(&t.ask(me, 12, &line).expect("answered")));
}

#[test]
fn a_trade_doing_is_yes_for_the_trade_and_no_for_another() {
    let t = town();
    let line = format!("{IF} | n0 Ev Build agent:n1 theme:n2 t:now | n1 En addressee | n2 En unknown");
    if let Some(me) = t.who("carpenter") {
        assert!(!is_no(&t.ask(me, 12, &line).expect("answered")));
    }
    let me = t.who("keeper").expect("a keeper");
    assert!(is_no(&t.ask(me, 12, &line).expect("answered")));
}

#[test]
fn the_evening_and_the_hours_are_told_from_the_plan_of_the_day() {
    let t = town();
    for trade in ["keeper", "host"] {
        let Some(me) = t.who(trade) else { continue };
        let evening = format!("{WH} | n0 Ev Do agent:n1 theme:n2 time:n3 t:now | n1 En addressee | n2 En asked | n3 En D Evening given");
        let said = t.ask(me, 12, &evening).expect("the evening is answered");
        assert!(said.contains("evening") || said.contains("home"), "{trade}: {said}");
        assert_eq!(Some(said), t.ask(me, 12, &evening), "the same text twice");
        let when = format!("{WH} | n0 Ev Labour agent:n1 time:n2 t:now a:state | n1 En addressee | n2 En asked");
        let said = t.ask(me, 12, &when).expect("the hours are answered");
        assert!(said.contains("work") && said.contains(" in "), "{trade}: {said}");
        let eats = format!("{WH} | n0 Ev Eat agent:n1 place:n2 t:now | n1 En addressee | n2 En asked");
        assert!(t.ask(me, 12, &eats).expect("answered").contains("eat"), "{trade}");
    }
}

#[test]
fn a_kin_word_is_the_kin_the_household_holds() {
    let t = town();
    let world = t.sim.world();
    let brother_of = |me: PersonId| world.bio(me).is_some_and(|b| b.kin.iter().any(|(q, k)| *k == world::Kin::Sibling && world.people[q.index()].sex == world::Sex::Man));
    // a brother is a sibling by the dictionary, and a man
    for p in world.people.iter().take(8) {
        let brother = format!("{IF} | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Brother");
        let said = t.ask(p.id, 12, &brother);
        let said = said.expect("answered");
        let refused = said.contains("say") || said.contains("know");
        if !refused {
            assert_eq!(!is_no(&said), brother_of(p.id), "{}: {said}", p.name);
            assert!(said.contains("brother"), "{said}");
        }
    }
}

#[test]
fn who_the_parents_are_is_never_denied() {
    let t = town();
    for p in t.sim.world().people.iter().take(8) {
        let parents = format!("{WH} | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En asked | n2 En D Parent");
        // With none in the household `lived` leaves the line: what is held of the parents answers it.
        let in_house = t.sim.world().bio(p.id).is_some_and(|b| b.kin.iter().any(|(_, k)| *k == world::Kin::Parent));
        match t.ask(p.id, 12, &parents) {
            Some(said) => assert!(!said.contains("don't have"), "{}: {said}", p.name),
            None => assert!(!in_house, "{}", p.name),
        }
    }
}

#[test]
fn friends_are_named_or_refused_and_never_unanswered() {
    let t = town();
    let who = format!("{WH} | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En asked | n2 En D Friend of:n3 given | n3 En addressee");
    let have = format!("{IF} | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Friend q:Plural");
    for p in t.sim.world().people.iter().take(6) {
        for line in [&who, &have] {
            let said = t.ask(p.id, 12, line).expect("answered");
            println!("{}: {said}", p.name);
            assert!(!said.contains("don't know."), "{said}");
        }
    }
}

#[test]
fn how_the_work_goes_is_never_unanswered() {
    let t = town();
    let me = t.who("keeper").expect("a keeper");
    for line in [
        format!("{WH} | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Work given | n2 En asked"),
        format!("{IF} | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Day given | n2 En D Long"),
    ] {
        let said = t.ask(me, 12, &line).expect("answered");
        assert!(said.contains("busy") || said.contains("tired") || said.contains("work"), "{said}");
    }
}


#[test]
fn friends_and_liked_persons_come_from_the_bonds() {
    let mut t = town();
    let me = t.who("keeper").expect("a keeper");
    let asker = PersonId(t.sim.world().people.len() as u32);
    let have = format!("{IF} | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Friend q:Plural");
    let friends = format!("{WH} | n0 Ev Have agent:n1 theme:n3 t:now a:state | n1 En D Friend of:n2 given | n2 En addressee | n3 En asked");
    let likes = format!("{WH} | n0 Ev Like agent:n1 patient:n2 t:now | n1 En addressee | n2 En asked");
    t.soc.minds.adjust(me, asker, 0, 0, 60);
    // whoever the town's bonds make a friend (liked from the bar, known) is named by both questions; nobody liked is no friend
    let held: Vec<String> = t.sim.world().people.iter()
        .filter(|p| p.id != me && { let r = t.soc.minds.relation(me, p.id); r.familiarity > 0 && r.liking >= crate::answers::people::LIKED_AT })
        .map(|p| p.name.clone()).collect();
    for line in [&friends, &likes] {
        let said = t.ask(me, 12, line).expect("answered");
        assert_eq!(held.iter().any(|n| said.contains(n.as_str())), !held.is_empty(), "{said}");
        assert_eq!(is_no(&said), held.is_empty(), "{said}");
    }
    assert_eq!(is_no(&t.ask(me, 12, &have).expect("answered")), held.is_empty());
    // a bond made from the bar names the one
    let other = t.sim.world().people.iter().map(|p| p.id).find(|p| *p != me && !held.contains(&t.sim.world().people[p.index()].name)).expect("another person");
    t.soc.minds.adjust(me, other, 80, 100, 0);
    let said = t.ask(me, 12, &likes).expect("answered");
    assert!(!is_no(&said), "{said}");
}

fn are_you(quality: &str) -> String {
    format!("{IF} | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En addressee | n2 En D {quality}")
}

/// Sets every number of the temperament and the sheet to the fraction or the attribute given.
fn set_numbers(t: &mut Town, me: PersonId, unit: u16, attribute: u8) {
    let p = &mut t.soc.people[me.index()];
    p.temperament = Temperament { openness: Unit(unit), discipline: Unit(unit), sociability: Unit(unit), warmth: Unit(unit), neuroticism: Unit(unit) };
    p.sheet.attributes = [attribute; 7];
}

#[test]
fn each_row_of_the_traits_says_its_quality_high_and_denies_it_low() {
    let mut t = town();
    let me = t.who("keeper").expect("a keeper");
    for (quality, high_holds) in [("Brave", true), ("Clever", true), ("Friendly", true), ("Kind", true), ("Gentle", true), ("Polite", true), ("Lazy", false)] {
        let word = quality.to_lowercase();
        set_numbers(&mut t, me, 65535, 10);
        let said = t.ask(me, 12, &are_you(quality)).expect("answered");
        assert_eq!(said, if high_holds { format!("I'm {word}.") } else { format!("I'm not {word}.") }, "{quality} high");
        set_numbers(&mut t, me, 0, 1);
        let said = t.ask(me, 12, &are_you(quality)).expect("answered");
        assert_eq!(said.trim_start_matches("I think "), if high_holds { format!("I'm not {word}.") } else { format!("I'm {word}.") }, "{quality} low");
    }
}

#[test]
fn an_opposite_of_the_dictionary_follows_its_row() {
    let mut t = town();
    let me = t.who("keeper").expect("a keeper");
    set_numbers(&mut t, me, 65535, 10);
    assert_eq!(t.ask(me, 12, &are_you("Cruel")).as_deref(), Some("I'm not cruel."));
    assert_eq!(t.ask(me, 12, &are_you("Stupid")).as_deref(), Some("I'm not stupid."));
    set_numbers(&mut t, me, 0, 1);
    assert_eq!(t.ask(me, 12, &are_you("Cruel")).as_deref().map(|s| s.trim_start_matches("I think ")), Some("I'm cruel."));
    assert_eq!(t.ask(me, 12, &are_you("Stupid")).as_deref().map(|s| s.trim_start_matches("I think ")), Some("I'm stupid."));
}

#[test]
fn a_quality_with_no_number_gives_no_answer_of_this_table() {
    let t = town();
    let me = t.who("keeper").expect("a keeper");
    // its own want of honesty nobody tells
    assert_eq!(t.ask(me, 12, &are_you("Honest")).as_deref(), Some("I won't say because I don't know you."));
    for quality in ["Beautiful", "Pretty", "Ugly"] {
        assert_eq!(t.ask(me, 12, &are_you(quality)), None, "{quality}");
    }
}

#[test]
fn the_facts_of_the_traits_are_the_questions_round_trip() {
    let mut t = town();
    let me = t.who("keeper").expect("a keeper");
    set_numbers(&mut t, me, 65535, 10);
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let asker = PersonId(t.sim.world().people.len() as u32);
    let facts = super::facts(me, asker, t.sim.now(), &g);
    let said: Vec<String> = facts.iter().filter(|m| m.spell().contains("D Brave")).map(|m| m.spell()).collect();
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(!said[0].contains(" neg"), "{said:?}");
}

#[test]
fn a_self_description_names_the_clearest_good_quality_or_the_trade() {
    let mut t = town();
    let me = t.who("keeper").expect("a keeper");
    let describe = |t: &Town| {
        let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
        let asker = PersonId(t.sim.world().people.len() as u32);
        let a = Ask { me, asker, now: t.sim.now(), reg: lingua::marks::Register::Plain, g: &g };
        super::traits::describe(&a).map(|p| say(&p))
    };
    // every number at the top: a good quality is named, never a bad one
    set_numbers(&mut t, me, 65535, 10);
    assert_eq!(describe(&t).as_deref(), Some("I'm brave."));
    assert_eq!(describe(&t), describe(&t), "the same text twice");
    // every number at the bottom: what is left is a side of the character, which the numbers do not touch
    set_numbers(&mut t, me, 0, 1);
    assert_eq!(describe(&t).as_deref(), Some("I'm curious."));
}

#[test]
fn a_number_in_the_middle_is_thought_and_the_bad_end_is_only_thought() {
    let mut t = town();
    let me = t.who("keeper").expect("a keeper");
    // kindness (warmth 0.6 and 0.4 of the range: leaning, not clear)
    set_numbers(&mut t, me, 39321, 5);
    assert_eq!(t.ask(me, 12, &are_you("Kind")).as_deref(), Some("I think I'm kind."));
    assert_eq!(t.ask(me, 12, &are_you("Cruel")).as_deref(), Some("I'm not cruel."));
    set_numbers(&mut t, me, 26214, 5);
    assert_eq!(t.ask(me, 12, &are_you("Kind")).as_deref(), Some("I think I'm not kind."));
    assert_eq!(t.ask(me, 12, &are_you("Cruel")).as_deref(), Some("I'm not cruel."));
    // clear ends: plain for the good quality, thought for the bad one
    set_numbers(&mut t, me, 6553, 5);
    assert_eq!(t.ask(me, 12, &are_you("Kind")).as_deref(), Some("I'm not kind."));
    assert_eq!(t.ask(me, 12, &are_you("Cruel")).as_deref(), Some("I think I'm cruel."));
    assert_eq!(t.ask(me, 12, &are_you("Lazy")).as_deref(), Some("I think I'm lazy."));
    // discipline 0.4 is not low enough to be called lazy
    set_numbers(&mut t, me, 26214, 5);
    assert_eq!(t.ask(me, 12, &are_you("Lazy")).as_deref(), Some("I'm not lazy."));
}

#[test]
fn kind_and_gentle_answer_from_one_number() {
    let mut t = town();
    let me = t.who("keeper").expect("a keeper");
    for unit in [0, 20000, 26214, 39321, 50000, 65535] {
        set_numbers(&mut t, me, unit, 5);
        let kind = t.ask(me, 12, &are_you("Kind")).expect("answered");
        let gentle = t.ask(me, 12, &are_you("Gentle")).expect("answered");
        assert_eq!(kind.replace("kind", "gentle"), gentle, "{unit}");
    }
}

#[test]
fn friends_are_asked_whether_even_by_a_reserved_resident() {
    let mut t = town();
    let me = t.who("keeper").expect("a keeper");
    t.soc.people[me.index()].temperament.sociability = Unit(0);
    let have = format!("{IF} | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Friend q:Plural");
    let who = format!("{WH} | n0 Ev Have agent:n1 theme:n3 t:now a:state | n1 En D Friend of:n2 given | n2 En addressee | n3 En asked");
    let said = t.ask(me, 12, &have).expect("answered");
    assert!(said.contains("friends"), "{said}");
    let _ = t.ask(me, 12, &who).expect("answered");
}

#[test]
fn what_it_eats_is_never_a_place() {
    let t = town();
    let me = t.who("keeper").expect("a keeper");
    let line = format!("{WH} | n0 Ev Eat agent:n1 theme:n2 t:now | n1 En addressee | n2 En asked");
    // with nothing in the books the line is no answer of the day; no place answers a "what"
    if let Some(said) = t.ask(me, 12, &line) {
        assert!(!said.contains(" at "), "{said}");
    }
}

#[test]
fn loneliness_is_answered_from_kin_and_friends() {
    let t = town();
    let me = t.who("keeper").expect("a keeper");
    let said = t.ask(me, 12, &format!("{IF} | n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En addressee | n2 En D Alone"));
    assert!(said.as_ref().is_some_and(|s| !s.contains("don't know")), "{said:?}");
}

#[test]
fn them_is_the_family_only_after_the_family_was_spoken_of() {
    let ask = |line: &str| Message::parse(line).expect("a message");
    let miss = ask(&format!("{IF} | n0 Ev Miss agent:n1 patient:n2 t:now a:state | n1 En addressee | n2 En unknown"));
    let kin = ask("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Die agent:n1 t:past | n1 En D Parent");
    let none = ask("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Rain t:now");
    let plan = |m: &Message| crate::speech::default_tongue().plan_of(m, lingua::marks::Register::Plain);
    assert!(super::them_as_kin(&miss, plan(&kin).as_ref()).is_some());
    assert!(super::them_as_kin(&miss, plan(&none).as_ref()).is_none() && super::them_as_kin(&miss, None).is_none());
}

#[test]
fn fear_is_denied_help_is_asked_back_and_a_marriage_is_told() {
    let mut t = town();
    crate::lore_seed::seed_residents(&mut t.soc.minds, t.sim.world(), t.sim.now());
    let me = t.who("farmer").expect("a farmer");
    let other = t.sim.world().people.iter().find(|p| p.id != me).expect("a neighbour").name.clone();
    for line in [
        format!("{WH} | n0 Ev Frighten agent:n1 patient:n2 t:now a:state | n1 En asked | n2 En addressee"),
        format!("{WH} | n0 Ev Aid agent:n1 recipient:n2 t:now m:can | n1 En asked | n2 En speaker"),
        format!("{IF} | n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En name:0 | n2 En D Family | names {other}"),
    ] {
        let said = t.ask(me, 12, &line);
        assert!(said.is_some_and(|s| !s.contains("don't know") && !s.contains("do not know")), "{line}");
    }
}
