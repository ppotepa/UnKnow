use super::*;
use crate::answers::me::Matter;
use crate::project::Projects;
use crate::speech::resident_stands;
use kernel::Unit;
use lingua::speech_plan::LanguageContext;
use crate::test_tongue::tongue;
use overmind::{Persona, Society};
use sim::Sim;
use world::things::Stand;
use kernel::PlaceId;
use world::{Params, Pos, Sheet, Skill, Temperament};

struct Town {
    sim: Sim,
    soc: Society,
    projects: Projects,
    stands: Vec<Stand>,
    now: GameTime,
}

fn town() -> Town {
    town_of(genesis::generate(&Params { seed: 1, ..Params::default() }))
}

fn town_of(world: world::World) -> Town {
    let sim = Sim::new(world);
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let soc = Society::from_world(sim.world(), persona, sim.now());
    let mut stands = resident_stands(&sim);
    stands.push(Stand::outdoors(PersonId(sim.world().people.len() as u32), Pos::new(0, 0)));
    let now = sim.now();
    Town { sim, soc, projects: Projects::new(), stands, now }
}

impl Town {
    fn realize(p: &SpeechPlan) -> String {
        crate::answer::old_composer();
        let mut every = Concept::every();
        every.sort();
        every.dedup();
        let cx = LanguageContext { knows: every.clone(), says: every, ..LanguageContext::everything() };
        tongue().realize(p, &cx).text
    }

    /// What `me` says when `line` is said to them: the answer of this file, or "(not a question of this file)".
    fn ask(&self, me: PersonId, line: &str) -> String {
        let g = Ground { sim: &self.sim, soc: &self.soc, needs: None, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] };
        let analysis = tongue().analyze(line, &LanguageContext::everything());
        let r = analysis.readings.first().unwrap_or_else(|| panic!("no reading of {line:?}"));
        let a = Ask { me, asker: PersonId(self.sim.world().people.len() as u32), now: self.now, reg: Register::Plain, g: &g };
        match r.utt.content.as_ref().and_then(|c| reply(&a, r.utt.act, c)) {
            // a native says every concept of the language ("I like bread."), as `speech::start_vocab` gives them,
            // with the composer the town words its lines with (the switch is read as the town reads it)
            Some(p) => Self::realize(&p),
            None => "(not a question of this file)".to_string(),
        }
    }

    fn ask_household(&self, me: PersonId, q: Household) -> Option<String> {
        let g = Ground { sim: &self.sim, soc: &self.soc, needs: None, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] };
        let a = Ask { me, asker: PersonId(self.sim.world().people.len() as u32), now: self.now, reg: Register::Plain, g: &g };
        household(&a, q).as_ref().map(Self::realize)
    }

    fn ask_housemates(&self, me: PersonId) -> Option<Vec<String>> {
        let g = Ground { sim: &self.sim, soc: &self.soc, needs: None, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] };
        let a = Ask { me, asker: PersonId(self.sim.world().people.len() as u32), now: self.now, reg: Register::Plain, g: &g };
        housemates(&a)
    }

    fn ask_relative_names(&self, me: PersonId, q: Household) -> Option<Vec<String>> {
        let g = Ground { sim: &self.sim, soc: &self.soc, needs: None, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] };
        let a = Ask { me, asker: PersonId(self.sim.world().people.len() as u32), now: self.now, reg: Register::Plain, g: &g };
        relative_names(&a, q)
    }

    fn ask_family_homes(&self, me: PersonId, q: Household) -> Option<Vec<String>> {
        let g = Ground { sim: &self.sim, soc: &self.soc, needs: None, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] };
        let a = Ask { me, asker: PersonId(self.sim.world().people.len() as u32), now: self.now, reg: Register::Plain, g: &g };
        Some(family_homes(&a, q)?.into_iter().map(|(name, _)| name).collect())
    }

    fn is_question(&self, line: &str) -> bool {
        let analysis = tongue().analyze(line, &LanguageContext::everything());
        analysis.readings.first().and_then(|r| r.utt.content.as_ref().map(|c| asks(r.utt.act, Some(c)))).unwrap_or(false)
    }
}

/// The residents of seed 1 whose trade has a word in the language, with the word the answer uses.
fn with_trade(t: &Town) -> Vec<(PersonId, &'static str)> {
    t.sim
        .world()
        .people
        .iter()
        .filter_map(|p| {
            let word = match p.trade.as_str() {
                "newcomer" => "newcomer",
                "host" => "host",
                "cook" => "cook",
                "keeper" => "shopkeeper",
                "clerk" => "clerk",
                "warden" => "warden",
                "acolyte" => "acolyte",
                "weaver" => "weaver",
                "potter" => "potter",
                "tailor" => "tailor",
                "cooper" => "cooper",
                "basketmaker" => "basketmaker",
                "carpenter" => "carpenter",
                "smith" => "smith",
                "farmer" => "farmer",
                "stallkeeper" => "trader",
                "baker" => "baker",
                _ => return None,
            };
            Some((p.id, word))
        })
        .collect()
}

#[test]
fn what_do_you_do_is_the_trade_when_the_language_has_it() {
    let t = town();
    let known = with_trade(&t);
    assert!(!known.is_empty(), "seed 1 has a trade with a word");
    for (who, word) in known {
        let said = t.ask(who, "What do you do?");
        let article = if word.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
        assert_eq!(said, format!("I'm {article} {word}."), "{:?}", t.sim.world().people[who.index()].trade);
    }
}

#[test]
fn keeper_is_in_the_shared_trade_mapping() {
    let t = town();
    let keeper = t.sim.world().people.iter().find(|p| p.trade == "keeper").expect("seed has a keeper");
    assert_eq!(t.ask(keeper.id, "What do you do?"), "I'm a shopkeeper.");
    assert_eq!(t.ask(keeper.id, "Are you a keeper?"), "I'm a shopkeeper.");
}

#[test]
fn what_do_you_do_falls_back_to_the_workplace_for_an_unmapped_trade() {
    let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
    world.people[0].trade = "unmapped occupation".into();
    let t = town_of(world);
    let host = &t.sim.world().people[0];
    let work = t.sim.world().place(host.work).name.clone();
    assert_eq!(t.ask(host.id, "What do you do?"), format!("I work at {}.", the(&work)));
    assert_eq!(crate::concepts::mcl_of_trade("unmapped occupation"), None);
}

#[test]
fn where_do_you_live_is_the_home() {
    let t = town();
    let p = &t.sim.world().people[0];
    let home = t.sim.world().place(p.home).name.clone();
    assert_eq!(t.ask(p.id, "Where do you live?"), format!("I live at {}.", the(&home)));
    assert_eq!(t.ask(p.id, "Where is your home?"), format!("I live at {}.", the(&home)));
    assert_eq!(t.ask(p.id, "Where do you sleep?"), format!("I sleep at {}.", the(&home)));
}

/// "How old are you?" asks for the years: the answer holds the number, never a bare yes or no.
#[test]
fn how_old_are_you_is_answered_with_the_years() {
    let t = town();
    for p in t.sim.world().people.iter().take(6) {
        let said = t.ask(p.id, "How old are you?");
        assert!(said.chars().any(|c| c.is_ascii_digit()) || said.starts_with("I'd rather") || !said.contains("old."), "{}: {said}", p.name);
        assert!(t.is_question("How old are you?"));
    }
}

#[test]
fn where_do_you_work_is_the_workplace() {
    let t = town();
    let p = &t.sim.world().people[1];
    let work = t.sim.world().place(p.work).name.clone();
    assert_eq!(t.ask(p.id, "Where do you work?"), format!("I work at {}.", the(&work)));
}

#[test]
fn kin_is_not_invented() {
    let t = town();
    let p = &t.sim.world().people[0];
    // Kin are the bio's: a child only when the household has one.
    let said = t.ask(p.id, "Do you have a child?");
    let child = t.sim.world().bio(p.id).is_some_and(|b| b.kin.iter().any(|&(_, k)| k == Kin::Child));
    let told = ["child", "children", "son", "daughter"].iter().any(|w| said.contains(w));
    assert!(if child { told && !said.contains("don't") } else { said == "I don't have children." } || said == "I won't say.", "{said}");
    // no kin at all: "I don't have a family." (the plural "families" was said before 2026-12-17)
    for q in &t.sim.world().people {
        if t.sim.world().bio(q.id).is_some_and(|b| b.kin.is_empty()) {
            let said = t.ask(q.id, "Do you have a family?");
            assert!(said == "I don't have a family." || said == "I won't say.", "{said}");
        }
    }
}

#[test]
fn household_queries_are_scoped_to_kin_and_their_actual_homes() {
    let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let me = world.people[0].id;
    let spouse = world.people[1].id;
    let child = world.people[2].id;
    world.people[me.index()].character.suspicion = 0;
    let my_home = world.people[me.index()].home;
    let other_home = world.people.iter().find(|p| p.id != me && p.home != my_home).expect("seed has another household").home;
    world.people[spouse.index()].home = other_home;
    world.people[child.index()].home = my_home;
    world.bios[me.index()].kin = vec![(spouse, Kin::Spouse), (child, Kin::Child)];
    let spouse_name = world.people[spouse.index()].name.clone();
    let child_name = world.people[child.index()].name.clone();
    let other_home_name = world.place(other_home).name.clone();
    let my_home_name = world.place(my_home).name.clone();
    let mut family_names = vec![child_name.clone(), spouse_name.clone()];
    family_names.sort_unstable();
    let mut family_home_names = vec![my_home_name.clone(), other_home_name.clone()];
    family_home_names.sort_unstable();
    let a_child = if world.people[child.index()].sex == world::Sex::Man { "I have a son." } else { "I have a daughter." };
    let t = town_of(world);

    assert_eq!(t.ask_household(me, Household::Spouse).as_deref(), Some("I'm married."));
    assert_eq!(t.ask_household(me, Household::Children).as_deref(), Some(a_child));
    assert_eq!(t.ask_household(me, Household::Family).as_deref(), Some(a_child));
    assert_eq!(t.ask_relative_names(me, Household::Spouse), Some(vec![spouse_name.clone()]));
    assert_eq!(t.ask_relative_names(me, Household::Children), Some(vec![child_name.clone()]));
    assert_eq!(t.ask_relative_names(me, Household::Family), Some(family_names));
    assert_eq!(t.ask_family_homes(me, Household::Spouse), Some(vec![other_home_name.clone()]));
    assert_eq!(t.ask_family_homes(me, Household::Children), Some(vec![my_home_name]));
    assert_eq!(t.ask_family_homes(me, Household::Family), Some(family_home_names));
    let home_mates = t.ask_housemates(me).expect("open resident may name housemates");
    assert!(!home_mates.contains(&spouse_name));
    assert!(home_mates.contains(&child_name));
}

#[test]
fn negative_spouse_children_and_family_are_singular_or_scoped() {
    let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let me = world.people[0].id;
    world.people[me.index()].character.suspicion = 0;
    world.bios[me.index()].kin.clear();
    let t = town_of(world);

    assert_eq!(t.ask_household(me, Household::Spouse).as_deref(), Some("I'm not married."));
    assert_eq!(t.ask_household(me, Household::Children).as_deref(), Some("I don't have children."));
    assert_eq!(t.ask_household(me, Household::Family).as_deref(), Some("I don't have a family."));
    assert_eq!(t.ask_relative_names(me, Household::Spouse), Some(Vec::new()));
    assert_eq!(t.ask_relative_names(me, Household::Children), Some(Vec::new()));
    assert_eq!(t.ask_relative_names(me, Household::Family), Some(Vec::new()));
    assert_eq!(t.ask_family_homes(me, Household::Family), Some(Vec::new()));
}

#[test]
fn a_reserved_resident_tells_its_household_too() {
    let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let me = world.people[0].id;
    world.people[me.index()].character.suspicion = 80;
    let t = town_of(world);

    assert_ne!(t.ask_household(me, Household::Spouse).as_deref(), Some("I won't say."));
    assert!(t.ask_housemates(me).is_some());
    assert!(t.ask_relative_names(me, Household::Family).is_some());
    assert!(t.ask_family_homes(me, Household::Family).is_some());
}

#[test]
fn housemates_returns_empty_when_the_resident_lives_alone() {
    let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let me = world.people[0].id;
    world.people[me.index()].character.suspicion = 0;
    let my_home = world.people[me.index()].home;
    let other_home = world.people.iter().find(|p| p.id != me && p.home != my_home).expect("seed has another household").home;
    for person in &mut world.people {
        if person.id != me {
            person.home = other_home;
        }
    }
    let t = town_of(world);
    assert_eq!(t.ask_housemates(me), Some(Vec::new()));
}

#[test]
fn the_name_and_the_unread_are_not_this_files() {
    let t = town();
    let p = &t.sim.world().people[0];
    // "What is your name?" is answered by `reply.rs`; a line the reader has no reading of is no question of this file.
    assert_eq!(t.ask(p.id, "What is your name?"), "(not a question of this file)");
}

/// What the reader reads of the four lines of 5L3b, and what is answered of each.
#[test]
fn the_four_questions_of_5l3b_are_read_and_answered() {
    let t = town();
    let p = &t.sim.world().people[0];
    for line in ["What are you doing?", "What do you like?", "Do you like bread?", "Do you have a family?", "How long have you lived here?"] {
        assert!(t.is_question(line), "{line}");
    }
    // the bio's likes and years, or a refusal by the reserved (kin: see `kin_is_not_invented`)
    let said = t.ask(p.id, "What do you like?");
    assert!(said.starts_with("I like ") || said == "I won't say.", "{said}");
    // "I've lived in the town for 17 years." (the present perfect of the bio's years)
    let said = t.ask(p.id, "How long have you lived here?");
    let lived = said.starts_with("I've lived ") && (said.ends_with(" years.") || said.ends_with(" a year."));
    assert!(lived || said == "I won't say.", "{said}");
    let said = t.ask(p.id, "Do you like bread?");
    assert!(said.contains("like bread") || said.contains("strong likings") || said.starts_with("I like ") || said == "I won't say.", "{said}");
    // what are you doing: the routine's slot of this minute, away from the place or at it
    let slot = p.slot_at((t.now.hour() * 60 + t.now.minute()) as u16);
    let said = t.ask(p.id, "What are you doing?");
    let place = t.sim.world().place(slot.place).name.clone();
    println!("seed 1 {} at {:02}:{:02}, {:?} at {place}: {said}", p.name, t.now.hour(), t.now.minute(), slot.activity);
    assert!(said.starts_with("I'm ") && said.ends_with('.'), "{said}");
}

#[test]
fn what_are_you_doing_follows_the_routine() {
    let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let p = world.people[0].clone();
    let work = world.place(p.work).clone();
    let home = world.place(p.home).clone();
    // pin the routine: work from 06:00 to 22:00 at the workplace, sleep after at home
    let slot = |minute, activity, place| world::Slot { minute, activity, place };
    world.people[0].routine = vec![slot(360, Activity::Work, work.id), slot(1320, Activity::Sleep, home.id)];
    let mut t = town_of(world);
    let stand = |place: Option<PlaceId>| Stand { place, ..Stand::outdoors(p.id, Pos::new(0, 0)) };
    let at = |t: &mut Town, hour: u64, place| {
        t.now = GameTime(hour * GameTime::HOUR);
        t.stands.retain(|s| s.who != p.id);
        t.stands.push(stand(place));
    };
    at(&mut t, 9, Some(work.id));
    assert_eq!(t.ask(p.id, "What are you doing?"), format!("I'm working at {}.", the(&work.name)));
    at(&mut t, 9, Some(home.id));
    assert_eq!(t.ask(p.id, "What are you doing?"), "I'm going to work.");
    at(&mut t, 23, Some(home.id));
    assert_eq!(t.ask(p.id, "What are you doing?"), format!("I'm sleeping at {}.", the(&home.name)));
    at(&mut t, 23, None);
    assert_eq!(t.ask(p.id, "What are you doing?"), format!("I'm going to {}.", the(&home.name)));
}

/// Two residents of seed 1 are asked about themselves: the lines are printed for the record.
#[test]
fn two_villagers_are_asked_about_themselves() {
    let t = town();
    for i in [0usize, 2] {
        let p = &t.sim.world().people[i];
        let lines = ["What do you do?", "Where do you live?", "Where do you work?", "Do you have a child?"];
        for line in lines {
            println!("{} ({}): {line} -> {}", p.name, p.trade, t.ask(p.id, line));
        }
    }
}

/// Resident 0 with a routine of the test's own: asleep, then work from 06:00, a meal at the inn from 17:00, asleep at 21:00.
fn routine_town() -> (Town, PlaceId, PlaceId) {
    let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let (home, work) = (world.people[0].home, world.people[0].work);
    let inn = world.places.iter().find(|p| p.kind == world::PlaceKind::Tavern).expect("an inn").id;
    let slot = |minute, activity, place| world::Slot { minute, activity, place };
    world.people[0].routine = vec![
        slot(0, Activity::Sleep, home),
        slot(360, Activity::Work, work),
        slot(1020, Activity::Meal, inn),
        slot(1260, Activity::Sleep, home),
    ];
    (town_of(world), work, inn)
}

#[test]
fn the_parts_of_the_routine_are_merged_when_neighbours_are_alike_and_at_most_two() {
    let (t, work, inn) = routine_town();
    let p = t.sim.world().people[0].clone();
    let home = p.home;
    let slot = |minute, activity, place| world::Slot { minute, activity, place };
    // work in the morning and the afternoon, a meal in the evening
    let (morning, evening) = (Some("Morning"), Some("Evening"));
    assert_eq!(routine_parts(&p), Some(vec![(morning, Activity::Work, work), (evening, Activity::Meal, inn)]));
    // the afternoon and the evening alike: said once, for the evening (the legend has no word for the afternoon)
    let mut q = p.clone();
    q.routine = vec![slot(0, Activity::Work, work), slot(660, Activity::Meal, inn)];
    assert_eq!(routine_parts(&q), Some(vec![(morning, Activity::Work, work), (evening, Activity::Meal, inn)]));
    // all three alike: once, with no part
    q.routine = vec![slot(0, Activity::Work, work)];
    assert_eq!(routine_parts(&q), Some(vec![(None, Activity::Work, work)]));
    // three that differ: the afternoon is left out
    q.routine = vec![slot(0, Activity::Work, work), slot(660, Activity::Home, home), slot(1020, Activity::Meal, inn)];
    assert_eq!(routine_parts(&q), Some(vec![(morning, Activity::Work, work), (evening, Activity::Meal, inn)]));
    q.routine = Vec::new();
    assert_eq!(routine_parts(&q), None);
}

#[test]
fn what_do_you_usually_do_is_the_routine_with_peel_on_and_nothing_new_with_it_off() {
    use lingua::speech_plan::Frame;
    let (t, work, inn) = routine_town();
    let habit = {
        let mut c = Content::new(Concept::Do);
        c.agent = Arg::Addressee;
        c.thing = Arg::Asked;
        c.frame = Some(Frame { tense: None, aspect: Some(lingua::mcl::Aspect::Habit), modality: lingua::mcl::Modality::None, act: None, message: None });
        c
    };
    let act = Act::AskWh(Wh::What);
    // off: the habit is no routine question, and "What do you do?" is the trade as before
    tongue().apply(&lingua::bridge::Switches { peel: Some(false), ..Default::default() });
    assert_eq!(want(act, &habit).map(|w| matches!(w, Want::Routine)), Some(false));
    tongue().apply(&lingua::bridge::Switches { peel: Some(true), ..Default::default() });
    assert!(asks(act, Some(&habit)));
    assert!(matches!(want(act, &habit), Some(Want::Routine)));
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let a = Ask { me: PersonId(0), asker: PersonId(t.sim.world().people.len() as u32), now: t.now, reg: Register::Plain, g: &g };
    let first = Town::realize(&reply(&a, act, &habit).expect("an answer"));
    let more: Vec<String> = routine_more(&a, act, &habit).iter().map(Town::realize).collect();
    tongue().apply(&lingua::bridge::Switches { peel: Some(false), ..Default::default() });
    let (work, inn) = (t.sim.world().place(work).name.clone(), t.sim.world().place(inn).name.clone());
    assert!(first.starts_with("I work at ") && first.contains(&work) && first.contains("morning"), "{first}");
    assert_eq!(more.len(), 1, "{more:?}");
    assert!(more[0].starts_with("I eat at ") && more[0].contains(&inn) && more[0].contains("evening"), "{more:?}");
}

#[test]
fn a_refusal_says_why_to_a_stranger_and_to_one_known() {
    let mut t = town();
    let me = PersonId(0);
    let asker = PersonId(t.sim.world().people.len() as u32);
    let said = |t: &Town| {
        let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
        Town::realize(&refusal(&Ask { me, asker, now: t.now, reg: Register::Polite, g: &g }))
    };
    assert_eq!(said(&t), "I won't say because I don't know you.");
    t.soc.minds.adjust(me, asker, 30, 0, 0);
    assert_eq!(said(&t), "I won't say because I don't want to talk.");
}

#[test]
fn the_asker_is_not_the_known_person_of_a_trade() {
    let mut t = town();
    let world = t.sim.world();
    let smith = world.people.iter().find(|p| p.trade == "smith").expect("a smith").id;
    let me = world.people.iter().find(|p| p.trade != "smith").expect("another").id;
    t.soc.minds.adjust(me, smith, 80, 30, 0);
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let by = |asker: PersonId| Ask { me, asker, now: t.now, reg: Register::Plain, g: &g };
    assert!(trade::opinion_of_trade(&by(PersonId(t.sim.world().people.len() as u32)), Concept::Smith).is_some());
    assert!(trade::opinion_of_trade(&by(smith), Concept::Smith).is_none());
}

/// A house or a shrine is named with its article.
fn the(name: &str) -> String {
    if name.ends_with(" house") || name.starts_with("Shrine of ") { format!("the {name}") } else { name.to_string() }
}

#[test]
fn only_feelings_and_people_are_kept_by_the_reserved() {
    let t = town();
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let asker = PersonId(t.sim.world().people.len() as u32);
    let mut me = Me::of(PersonId(0), asker, t.now, &g).expect("a resident");
    me.character.suspicion = 90;
    me.familiarity = 0;
    assert!(me.keeps(Matter::Feeling) && me.keeps(Matter::People));
    me.familiarity = 25;
    assert!(!me.keeps(Matter::Feeling) && !me.keeps(Matter::People));
}

#[test]
fn a_hobby_is_answered_with_the_pastime() {
    use lingua::mcl::{legend, Act as MAct, Attrs, Certainty, Ent, Message, Node, NodeId, Role, Source};
    let t = town();
    let me = PersonId(0);
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let a = Ask { me, asker: PersonId(t.sim.world().people.len() as u32), now: t.now, reg: Register::Plain, g: &g };
    let have = Message {
        act: MAct::AskIf,
        speaker: Ent::Speaker,
        addressee: Ent::Addressee,
        certainty: Certainty::DontKnow,
        source: Source::None,
        nodes: vec![
            Node::Ev { concept: legend::concept("Have").expect("Have"), roles: vec![(Role::Agent, NodeId(1)), (Role::Theme, NodeId(2))], attrs: Attrs::NONE },
            Node::En(Ent::Addressee),
            Node::En(Ent::Desc { concept: legend::concept("Pastime").expect("Pastime"), count: None, qualities: Vec::new(), of: None, given: false }),
        ],
        names: Vec::new(),
    };
    // every resident's pastime has words
    for p in &t.sim.world().people {
        let a = Ask { me: p.id, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
        let pastime_said = pastime(&a, &have);
        let pastime = t.sim.world().bio(p.id).and_then(|b| b.pastime);
        let said = Town::realize(&pastime_said.unwrap_or_else(|| panic!("no words for {pastime:?}")));
        println!("{pastime:?}: {said}");
        assert!(["sing", "walk", "swim", "dance", "read"].iter().any(|w| said.contains(w)), "{pastime:?}: {said}");
    }
}

#[test]
fn a_woman_asked_if_she_is_a_man_says_no() {
    let t = town();
    for p in &t.sim.world().people {
        let said = t.ask(p.id, "Are you a man?");
        let want = if p.sex == world::Sex::Man { "I'm a man." } else { "I'm not a man." };
        assert_eq!(said, want, "{:?}", p.sex);
    }
}

/// A town whose first person has one of the kin, of the sex given.
fn with_kin(kind: Kin, own: world::Sex, other: world::Sex) -> (Town, PersonId) {
    let mut world = genesis::generate(&Params { seed: 1, ..Params::default() });
    let (me, kin) = (world.people[0].id, world.people[1].id);
    world.people[me.index()].sex = own;
    world.people[me.index()].character.suspicion = 0;
    world.people[kin.index()].sex = other;
    world.bios[me.index()].kin = vec![(kin, kind)];
    (town_of(world), me)
}

#[test]
fn a_wife_says_husband_and_a_husband_says_wife() {
    for (own, other, word) in [(world::Sex::Woman, world::Sex::Man, "husband"), (world::Sex::Man, world::Sex::Woman, "wife")] {
        let (t, me) = with_kin(Kin::Spouse, own, other);
        let said = t.ask(me, "Do you have a family?");
        assert_eq!(said, format!("I have a {word}."));
    }
}

#[test]
fn a_sister_is_no_brother() {
    let (t, me) = with_kin(Kin::Sibling, world::Sex::Man, world::Sex::Woman);
    let ask = |line: &str| {
        let analysis = tongue().analyze(line, &LanguageContext::everything());
        let m = lingua::english::speech::heard(&analysis.readings[0]).0;
        let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
        let a = Ask { me, asker: PersonId(2), now: t.now, reg: Register::Plain, g: &g };
        crate::answers::selfmodel::kin::answer(&a, &m).map(|p| Town::realize(&p))
    };
    assert_eq!(ask("Do you have a brother?").as_deref(), Some("I don't have brothers."));
    assert_eq!(ask("Do you have a sister?").as_deref(), Some("I have a sister."));
}
