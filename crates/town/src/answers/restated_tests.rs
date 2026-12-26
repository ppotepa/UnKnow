//! Questions in other words through the whole reply: each is answered as its plain form is.
use crate::reply::Trade;
use crate::speech::{resident_stands, Ground};
use kernel::{PersonId, Unit};
use lingua::speech_plan::LanguageContext;
use overmind::{Persona, Society};
use sim::Sim;
use world::things::Stand;
use world::{Params, Pos, Sheet, Skill, Temperament};

struct Town {
    sim: Sim,
    soc: Society,
    projects: crate::project::Projects,
    stands: Vec<Stand>,
    requests: Vec<crate::request::Request>,
    /// Seconds the talk is held after the town's clock.
    later: u64,
}

fn town() -> Town {
    let sim = Sim::new(genesis::generate(&Params { seed: 1, ..Params::default() }));
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let soc = Society::from_world(sim.world(), persona, sim.now());
    let mut stands = resident_stands(&sim);
    stands.push(Stand::outdoors(PersonId(sim.world().people.len() as u32), Pos::new(0, 0)));
    Town { sim, soc, projects: crate::project::Projects::new(), stands, requests: Vec::new(), later: 0 }
}

/// The message a line is read as, the arm that answered it and the sentences of the reply.
fn reply_to(t: &Town, me: PersonId, line: &str) -> (String, String, Vec<String>) {
    reply_as(t, me, line, 0, None)
}

/// The same from one who is as willing as `bias` makes them, and listens as well as `listening` says.
fn reply_as(t: &Town, me: PersonId, line: &str, bias: i8, listening: Option<u8>) -> (String, String, Vec<String>) {
    let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &t.requests };
    let cell = std::cell::RefCell::new(crate::trace::Trace::default());
    let tr = Trade { guard_sales: true, organic: true, basis: true, intent: true, canon: true, ladder: true, worldgraph: true, wide_memory: true, focus_on: true, peel: true, orders: true, listening, trace: Some(&cell), ..Trade::OLD };
    let mut ctx = know::context::Context::new(1);
    ctx.owner = Some(PersonId(t.sim.world().people.len() as u32));
    let heard = crate::test_tongue::tongue().analyze(line, &LanguageContext::everything());
    let turn = crate::reply::respond(me, &heard, &mut ctx, &g, kernel::GameTime(t.sim.now().0 + t.later), bias, &tr);
    let read = heard.readings.first().map_or("none".into(), |r| crate::speech::default_tongue().heard(r).0.spell());
    let said = turn.map_or(Vec::new(), |turn| turn.parts.iter().map(|p| crate::test_tongue::tongue().realize(&p.said.plan, &LanguageContext::everything()).text).collect());
    let arm = cell.borrow().arm();
    (read, arm, said)
}

/// Both lines get the same answer, and it is one that says something.
fn as_plainly(t: &Town, other: &str, plain: &str) {
    for me in [0, 3] {
        let (read, arm, said) = reply_to(t, PersonId(me), other);
        assert_eq!(said, reply_to(t, PersonId(me), plain).2, "{other} [{arm}] {read}");
        assert!(!said.is_empty() && !said[0].starts_with("Sorry"), "{other} [{arm}] {read}: {said:?}");
    }
}

#[test]
fn a_wish_to_learn_is_answered_as_its_question() {
    let t = town();
    let who = t.sim.world().people[5].name.clone();
    as_plainly(&t, "I want to hear the news.", "What is the news?");
    as_plainly(&t, "I wonder what the news is.", "What is the news?");
    as_plainly(&t, "I want to know what you sell.", "What do you sell?");
    as_plainly(&t, "I'd like to know where the inn is.", "Where is the inn?");
    as_plainly(&t, &format!("I want to know about {who}."), &format!("Who is {who}?"));
    as_plainly(&t, "I want to know the name of this town.", "What is the name of this town?");
}

#[test]
fn where_one_comes_from_is_where_one_was_born_or_how_long_one_has_lived_here() {
    let t = town();
    as_plainly(&t, "Which town do you come from?", "Where are you from?");
    for me in [0, 3] {
        let said = reply_to(&t, PersonId(me), "Where are you from?").2.join(" ");
        assert!(said.contains("lived in"), "{said}");
    }
}

#[test]
fn a_time_spent_a_house_owned_and_the_years_lived_reach_the_plain_question() {
    let t = town();
    as_plainly(&t, "How did you spend yesterday?", "What did you do yesterday?");
    as_plainly(&t, "Which house is yours?", "Where do you live?");
    as_plainly(&t, "Do you have a husband or children?", "Do you have a family?");
    as_plainly(&t, "Where do people sleep around here?", "Where can I sleep?");
    as_plainly(&t, "Do you live near here?", "Where do you live?");
    as_plainly(&t, "Your house?", "Where do you live?");
    as_plainly(&t, "Your wares?", "What do you sell?");
}

#[test]
fn a_liking_that_is_not_listed_is_no_dislike() {
    let t = town();
    for line in ["Do you like fish?", "Do you like bread?", "Do you like candles?"] {
        for me in 0..12 {
            let said = reply_to(&t, PersonId(me), line).2.join(" ");
            assert!(!said.contains("don't like") && !said.contains("do not like"), "{me} {line}: {said}");
        }
    }
    assert!(reply_to(&t, PersonId(0), "Do you like wolves?").2.join(" ").contains("like wolves"));
}

#[test]
fn going_somewhere_asked_of_no_day_is_a_habit_and_no_invitation() {
    let t = town();
    for (me, line) in [(0, "Do you go to the inn?"), (0, "Do you walk to the shrine?"), (3, "Do you go to the shrine?")] {
        let (read, arm, said) = reply_to(&t, PersonId(me), line);
        assert!(arm == "habit" && !said.join(" ").contains("can't come"), "{line} [{arm}] {read}: {said:?}");
    }
    assert_eq!(reply_to(&t, PersonId(0), "Will you come to the inn tonight?").1, "company");
}

#[test]
fn the_ones_who_share_ones_house_are_those_one_lives_with() {
    let t = town();
    as_plainly(&t, "Who lives with you?", "Who do you live with?");
    as_plainly(&t, "Who do you share this house with?", "Who do you live with?");
}

#[test]
fn the_hours_of_a_place_answer_when_it_opens() {
    let t = town();
    for line in ["When does the inn open?", "What time does the shop open in the morning?", "When do you open?", "When does the inn close?"] {
        assert_eq!(reply_to(&t, PersonId(0), line).1, "closing-hours", "{line}");
    }
}

#[test]
fn no_line_of_a_visitor_goes_without_a_reply() {
    let t = town();
    for line in ["How much for a coil of rope?", "I need a horseshoe for my pony.", "Are you still up this late?", "Could you tell me where the inn is, so I can apologise properly?",
        "Will the inn be open tomorrow, or is it a day off?", "The bucket hoop came off again somehow.", "I will bring the splice along.", "Quux blah zorp.", "Goodbye, a tumble of a splice."] {
        for (bias, listening) in [(0, None), (0, Some(45)), (-100, None), (-100, Some(20))] {
            for me in [0, 3, 7] {
                let (read, arm, said) = reply_as(&t, PersonId(me), line, bias, listening);
                assert!(!said.is_empty() && !arm.is_empty(), "{me} {bias} {listening:?} {line} [{arm}] {read}");
            }
        }
    }
}

#[test]
fn a_question_that_names_nothing_is_none_about_the_one_asked() {
    let t = town();
    for line in ["Back to the worry, what is it that keeps you up?", "What is it that keeps you up?", "What is a hayloft, and what is it for?", "What is a splice, and what is it for?", "What is it?"] {
        for me in 0..8 {
            let (read, arm, said) = reply_to(&t, PersonId(me), line);
            assert!(!said.is_empty() && !said.iter().any(|x| x.contains("sk the ") || x.starts_with("I'm ") || x.starts_with("I am ")), "{me} {line} [{arm}] {read}: {said:?}");
        }
    }
}

#[test]
fn a_thing_asked_by_itself_is_answered_of_itself() {
    let t = town();
    for me in 0..8 {
        for (line, of) in [("Do you like fish?", "fish"), ("Do you like candles?", "candle")] {
            let (read, arm, said) = reply_to(&t, PersonId(me), line);
            assert!(said.join(" ").contains(of) && !said.join(" ").contains("don't like"), "{me} {line} [{arm}] {read}: {said:?}");
        }
        for line in ["What do you think of that?", "Do you like it?"] {
            let (read, arm, said) = reply_to(&t, PersonId(me), line);
            let said = said.join(" ");
            assert!(!said.is_empty() && !said.starts_with("I like") && !said.contains("likings"), "{me} {line} [{arm}] {read}: {said}");
        }
    }
}

#[test]
fn nobody_is_sent_to_a_trade_for_the_weather_or_a_span_of_time() {
    let t = town();
    for line in ["Is it going to be a dry week?", "Will the summer be long?", "How long does a candle last?", "How long will the bread keep?"] {
        for me in [0, 3, 5] {
            let (read, arm, said) = reply_to(&t, PersonId(me), line);
            assert!(!said.is_empty() && !said.iter().any(|x| x.starts_with("Ask the")), "{me} {line} [{arm}] {read}: {said:?}");
        }
    }
}

#[test]
fn why_is_answered_by_a_cause_only() {
    let t = town();
    for line in ["Why did you choose to be a potter in a town like this?", "Why is there a village?", "Why is there a king?"] {
        for me in [0, 3, 5] {
            let (read, arm, said) = reply_to(&t, PersonId(me), line);
            assert!(!said.is_empty() && !said.iter().any(|x| x.contains("There is a ")), "{me} {line} [{arm}] {read}: {said:?}");
        }
    }
}

#[test]
fn a_job_of_no_place_is_not_the_work_of_the_place_asked() {
    let mut t = town();
    let me = PersonId(0);
    let want = know::claim::Claim::from_gist(&world::Gist::new("Mend").patient(world::Who::Town));
    t.requests.push(crate::request::Request { id: 1, want, author: me, backers: vec![(me, 8)], day: 0, mark: 0, terms: Vec::new(), done: None, by: None, lapsed: false, false_claim: false, gone: None });
    let farm = t.sim.world().places.iter().find(|p| p.kind == world::PlaceKind::Farm).expect("a farm").name.clone();
    for line in [format!("Is there work at {farm}?"), "Is there any work on the farm?".to_string(), "Is there any work at the mill?".to_string()] {
        let (read, arm, said) = reply_to(&t, me, &line);
        assert!(said[0].contains("don't know of any jobs"), "{line} [{arm}] {read}: {said:?}");
    }
    let (read, arm, said) = reply_to(&t, me, "Is there any work?");
    assert!(said[0].contains("help"), "[{arm}] {read}: {said:?}");
}

#[test]
fn what_people_of_a_trade_eat_is_told_from_the_files() {
    let t = town();
    for (line, words) in [("What do carpenters eat?", "eat bread"), ("What do farmers eat around here?", "eat bread")] {
        for me in [0, 3] {
            let (read, arm, said) = reply_to(&t, PersonId(me), line);
            assert!(said.join(" ").to_lowercase().contains(words), "{me} {line} [{arm}] {read}: {said:?}");
        }
    }
}

#[test]
fn a_hand_nobody_needs_is_denied() {
    let t = town();
    for me in [0, 3, 5] {
        let (read, arm, said) = reply_to(&t, PersonId(me), "Do you need anyone to carry the grain to the mill?");
        assert!(said.join(" ").contains("need") && !said.join(" ").contains("job"), "{me} [{arm}] {read}: {said:?}");
    }
}

/// What stands in the reply of the one asked, or in what way it fails.
fn holds(t: &Town, line: &str, any: &[&str], none: &[&str]) {
    for me in [0, 3, 5] {
        let (read, arm, said) = reply_to(t, PersonId(me), line);
        let said = said.join(" ");
        assert!((any.is_empty() || any.iter().any(|x| said.contains(x))) && !none.iter().any(|x| said.contains(x)) && !said.is_empty(), "{me} {line} [{arm}] {read}: {said}");
    }
}

#[test]
fn a_day_a_night_and_a_beast_are_answered_of_oneself() {
    let t = town();
    let t = Town { later: (kernel::GameTime::DAY * 2 + kernel::GameTime::HOUR * 19) - t.sim.now().second_of_day(), ..t };
    holds(&t, "Where have you been all day?", &["was at "], &["the place"]);
    holds(&t, "What did you do today?", &["worked"], &["remember"]);
    holds(&t, "Did you sleep well?", &["Yes", "at home", "in my home"], &["there"]);
    holds(&t, "What would you do about the boar?", &["kill"], &["I'm a "]);
    holds(&t, "Would you walk with me to the inn after breakfast?", &["can't", "can go", "Yes"], &["don't know"]);
}

#[test]
fn what_one_thinks_of_a_thing_said_of_somebody_unnamed_is_not_who_it_is() {
    let t = town();
    holds(&t, "Do you think she trusts me, a newcomer?", &[], &["who trusts"]);
    holds(&t, "Do you think it's safe to go out after dark?", &["safe", "dangerous"], &["I don't know."]);
}

#[test]
fn the_one_of_a_trade_is_the_person_known_of_it() {
    let t = town();
    let trades: Vec<_> = t.sim.world().people.iter().map(|p| p.trade.clone()).collect();
    let one = |k: &str| trades.iter().filter(|x| *x == k).count() == 1;
    let trade = ["smith", "baker", "miller", "potter", "carpenter", "keeper", "acolyte", "cook", "cooper", "tailor", "warden"].into_iter().find(|k| one(k)).unwrap_or_else(|| panic!("{trades:?}"));
    let who = &t.sim.world().people.iter().find(|p| p.trade == trade).expect("the person").name;
    for me in 0..12 {
        let (read, arm, said) = reply_to(&t, PersonId(me), &format!("What's the {trade} like?"));
        let plain = reply_to(&t, PersonId(me), &format!("Tell me about {who}.")).2;
        let id = t.sim.world().people.iter().find(|p| p.trade == trade).expect("the person").id;
        if me != id.0 && t.soc.minds.relation(PersonId(me), id).familiarity > 0 {
            assert!(said == plain, "{me} [{arm}] {read}: {said:?} {plain:?}");
            assert_eq!(reply_to(&t, PersonId(me), &format!("Is the {trade} a good man?")).2, plain, "{me}");
        }
    }
}

#[test]
fn wishes_tastes_and_people_are_answered_as_one_knows_them() {
    let t = town();
    holds(&t, "Would you like to build a house one day?", &["want to build", "Yes", "Ok"], &["I don't know"]);
    holds(&t, "Do you like keeping the house?", &["like it"], &["I don't know"]);
    holds(&t, "Would you want to know if someone lied to you?", &["Yes"], &["I don't know"]);
    holds(&t, "What's the food like at the tavern?", &["is good", "know"], &[]);
    holds(&t, "What did you say about the old well?", &[], &["I see."]);
    holds(&t, "What do you think of that?", &[], &["I can't say that I like", "I like"]);
}

#[test]
fn safety_work_habits_and_what_is_had_from_another_reach_their_plain_question() {
    let t = town();
    as_plainly(&t, "Is it safe to walk the roads after dark?", "Is the town safe?");
    as_plainly(&t, "Is it safe to stay in the town overnight?", "Is the town safe?");
    as_plainly(&t, "Is it hard work?", "Is your work hard?");
    as_plainly(&t, "Who brings you the iron?", "Who sells iron?");
    as_plainly(&t, "Do you know about the boar?", "What do you know about the boar?");
    for me in [0, 3] {
        let (read, arm, said) = reply_to(&t, PersonId(me), "Do you walk to the shrine every morning?");
        assert!(arm == "habit", "{me} [{arm}] {read}: {said:?}");
    }
}

#[test]
fn things_offered_after_an_open_question_ask_for_no_taste() {
    let t = town();
    for me in 0..6 {
        for line in ["What are sheep kept for, wool or meat?", "What do carpenters eat, bread or porridge?"] {
            let (read, arm, said) = reply_to(&t, PersonId(me), line);
            assert!(!said.iter().any(|s| s.contains("I like")), "{me} [{arm}] {read}: {said:?}");
        }
    }
}

#[test]
fn who_mends_a_thing_and_where_a_ware_comes_from_is_the_trade_that_does_it() {
    let t = town();
    let away = |trades: &[&str]| t.sim.world().people.iter().find(|p| !trades.contains(&p.trade.as_str())).map(|p| p.id).expect("another trade");
    for line in ["Who can mend my axe?", "Where does the salt come from?"] {
        let (read, arm, said) = reply_to(&t, away(&["smith", "shopkeeper", "keeper", "clerk"]), line);
        println!("TRADE [{arm}] {read}: {said:?}");
        assert!(said.iter().any(|s| s.contains("Ask the") || s.contains("smith") || s.contains("shop")), "[{arm}] {read}: {said:?}");
    }
}

#[test]
fn what_is_new_and_what_one_likes_at_leisure_reach_their_plain_question() {
    const WH: &str = "mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None";
    const IF: &str = "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None";
    let plain = |text: &str| super::question(&lingua::mcl::Message::parse(text).expect("a message")).map(|m| m.spell());
    let news = plain(&format!("{IF} | n0 Ev Hear agent:n1 theme:n2 t:past | n1 En addressee | n2 En D News"));
    assert!(news.is_some());
    for text in [
        format!("{WH} | n0 Ev Be theme:n1 place:n2 quality:n3 t:now a:state | n1 En asked | n2 En D Market given | n3 En D New"),
        format!("{IF} | n0 Ev Go agent:n1 goal:n2 t:now a:ong | n1 En unknown | n2 En unknown"),
    ] {
        assert_eq!(plain(&text), news, "{text}");
    }
    // one who goes somewhere, and what was new once, are no news
    assert_ne!(plain(&format!("{IF} | n0 Ev Go agent:n1 goal:n2 t:now a:ong | n1 En addressee | n2 En D Market given")), news);
    let leisure = plain(&format!("{WH} | n0 Op After n1 n5 | n1 Ev Be theme:n2 quality:n3 t:now a:state | n2 En asked | n3 En D Pastime of:n4 | n4 En addressee | n5 Ev Stop agent:n6 t:now | n6 En D Work"));
    assert!(leisure.as_ref().is_some_and(|m| m.contains("Pastime") && !m.contains("After")), "{leisure:?}");
}

#[test]
fn why_one_stays_at_a_place_is_what_one_does_there() {
    let t = town();
    let world = t.sim.world();
    let meal = |p: &world::Person| p.routine.iter().find(|s| s.activity == world::Activity::Meal && s.place != p.home && s.place != p.work).map(|s| s.place);
    let (me, place) = world.people.iter().filter(|p| p.work != p.home).find_map(|p| Some((p, meal(p)?))).expect("one who eats out");
    for (at, verb) in [(place, "eat"), (me.work, "work")] {
        let text = format!("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Stay agent:n1 place:n2 cause:n3 t:now a:state | n1 En addressee | n2 En name:0 | n3 En asked | names {}", world.place(at).name);
        let put = super::question(&lingua::mcl::Message::parse(&text).expect("a message")).expect("a plainer question");
        let g = Ground { sim: &t.sim, soc: &t.soc, needs: None, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &t.requests };
        let ask = crate::answers::own::Ask { me: me.id, asker: PersonId(world.people.len() as u32), now: t.sim.now(), reg: lingua::marks::Register::Plain, g: &g };
        let plan = crate::answers::selfmodel::lived(&ask, &put, true).expect("a reason");
        let said = crate::test_tongue::tongue().realize(&plan, &LanguageContext::everything()).text;
        assert!(said.contains(verb), "{said}");
    }
}

#[test]
fn a_witness_is_no_trade_and_work_of_the_body_is_hard() {
    let t = town();
    for me in 0..8 {
        let (read, arm, said) = reply_to(&t, PersonId(me), "Who saw the cart?");
        assert!(!said.iter().any(|s| s.contains("Ask the")), "{me} [{arm}] {read}: {said:?}");
    }
    for (trade, hard) in [("smith", true), ("farmer", true)] {
        let Some(p) = t.sim.world().people.iter().find(|p| p.trade == trade) else { continue };
        let (read, arm, said) = reply_to(&t, p.id, "Is your work hard?");
        assert!(said.iter().any(|s| s.contains("hard") && hard != s.contains("n't")), "{trade} [{arm}] {read}: {said:?}");
    }
}

#[test]
fn one_who_asks_to_be_forgiven_is_answered_as_one_who_is_sorry() {
    let t = town();
    for me in [0, 3, 5] {
        let sorry = reply_to(&t, PersonId(me), "I am sorry.").2;
        assert!(!sorry.is_empty());
        for line in ["Please forgive me.", "Forgive me.", "Can you forgive me?"] {
            let (read, arm, said) = reply_to(&t, PersonId(me), line);
            assert_eq!(said, sorry, "{me} {line} [{arm}] {read}");
        }
    }
}
