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
}

fn town() -> Town {
    let sim = Sim::new(genesis::generate(&Params { seed: 1, ..Params::default() }));
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let soc = Society::from_world(sim.world(), persona, sim.now());
    let mut stands = resident_stands(&sim);
    stands.push(Stand::outdoors(PersonId(sim.world().people.len() as u32), Pos::new(0, 0)));
    Town { sim, soc, projects: crate::project::Projects::new(), stands }
}

/// The message a line is read as, the arm that answered it and the sentences of the reply.
fn reply_to(t: &Town, me: PersonId, line: &str) -> (String, String, Vec<String>) {
    reply_as(t, me, line, 0, None)
}

/// The same from one who is as willing as `bias` makes them, and listens as well as `listening` says.
fn reply_as(t: &Town, me: PersonId, line: &str, bias: i8, listening: Option<u8>) -> (String, String, Vec<String>) {
    let g = Ground { sim: &t.sim, soc: &t.soc, living: None, projects: &t.projects, stands: t.stands.clone(), quote: None, requests: &[] };
    let cell = std::cell::RefCell::new(crate::trace::Trace::default());
    let tr = Trade { guard_sales: true, organic: true, basis: true, intent: true, canon: true, ladder: true, worldgraph: true, wide_memory: true, focus_on: true, peel: true, orders: true, listening, trace: Some(&cell), ..Trade::OLD };
    let mut ctx = know::context::Context::new(1);
    ctx.owner = Some(PersonId(t.sim.world().people.len() as u32));
    let heard = crate::test_tongue::tongue().analyze(line, &LanguageContext::everything());
    let turn = crate::reply::respond(me, &heard, &mut ctx, &g, t.sim.now(), bias, &tr);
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
    for line in ["What is it that keeps you up?", "What is a hayloft, and what is it for?", "What is a splice, and what is it for?", "What is it?"] {
        for me in 0..8 {
            let (read, arm, said) = reply_to(&t, PersonId(me), line);
            assert!(!said.is_empty() && !said.iter().any(|x| x.starts_with("I'm ") || x.starts_with("I am ")), "{me} {line} [{arm}] {read}: {said:?}");
        }
    }
}
