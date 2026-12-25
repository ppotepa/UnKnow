//! Tests of the answers to state questions (own.rs), requests (requests.rs) and the talk about the talk (talk.rs):
//! the exact strings, from the world of seed 1. A string that depends on a seeded draw is checked against the whole
//! set the draw can pick from, each member exact.
use super::{own, requests, talk, me::Me};
use crate::project::Projects;
use crate::speech::{resident_stands, Ground};
use kernel::{GameTime, PersonId, Unit};
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Quality, Register};
use lingua::say::Arg;
use lingua::speech_plan::{Content, LanguageContext, SpeechPlan};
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
    // The game words every line with the composer on (`Said::wording` reads this first); the lingua crate alone starts with it
    // off (the old realizer: "ill", "coins"), so a test that did not call this words by which test ran first.
    let _ = crate::answer::old_composer();
    let sim = Sim::new(genesis::generate(&Params { seed: 1, ..Params::default() }));
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let soc = Society::from_world(sim.world(), persona, sim.now());
    let mut stands = resident_stands(&sim);
    stands.push(Stand::outdoors(PersonId(sim.world().people.len() as u32), Pos::new(0, 0)));
    Fx { sim, soc, projects: Projects::new(), stands }
}

impl Fx {
    fn ground(&self) -> Ground<'_> {
        Ground { sim: &self.sim, soc: &self.soc, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] }
    }
    fn player(&self) -> PersonId {
        PersonId(self.sim.world().people.len() as u32)
    }
    fn at(&self, hour: u64) -> GameTime {
        GameTime(self.sim.now().day() as u64 * GameTime::DAY + hour * GameTime::HOUR)
    }
    /// A resident whose suspicion is under the bar of the reserved, so that private questions are answered.
    fn open_person(&self) -> PersonId {
        self.sim.world().people.iter().find(|p| p.character.suspicion < 65).map(|p| p.id).expect("an open resident")
    }
    fn reserved_person(&self) -> Option<PersonId> {
        self.sim.world().people.iter().find(|p| p.character.suspicion >= 65).map(|p| p.id)
    }
}

/// A few lines have a seeded draw among wordings; a test names the whole set of the composer (the game's realizer). Before fx() set the composer,
/// they were also worded "ill" or "coins" by the old realizer whenever no earlier test in the process had turned it on.
fn is_one_of(said: &str, wordings: &[&str]) -> bool {
    wordings.contains(&said)
}

fn say(p: &SpeechPlan) -> String {
    tongue().realize(p, &LanguageContext::everything()).text
}

fn read(line: &str) -> (Act, Option<Content>) {
    let a = tongue().analyze(line, &LanguageContext::everything());
    let r = a.readings.first().unwrap_or_else(|| panic!("no reading of {line:?}"));
    (r.utt.act, r.utt.content.clone())
}

fn own_says(f: &Fx, me: PersonId, hour: u64, line: &str) -> String {
    let g = f.ground();
    let (act, c) = read(line);
    let a = own::Ask { me, asker: f.player(), now: f.at(hour), reg: Register::Plain, g: &g };
    own::reply(&a, act, &c.expect("a content")).map_or_else(|| "(none)".to_string(), |p| say(&p))
}

#[test]
fn what_is_your_job_is_what_do_you_do() {
    let f = fx();
    for p in f.sim.world().people.iter().take(8) {
        let a = own_says(&f, p.id, 12, "What do you do?");
        for line in ["What is your job?", "What's your work?", "What are you?"] {
            assert_eq!(own_says(&f, p.id, 12, line), a, "{line} of a {}", p.trade);
        }
    }
}

#[test]
fn are_you_a_smith_is_true_to_the_trade() {
    let f = fx();
    let smith = f.sim.world().people.iter().find(|p| p.trade == "smith").expect("a smith");
    let other = f.sim.world().people.iter().find(|p| p.trade != "smith" && p.trade != "baker").expect("another");
    assert_eq!(own_says(&f, smith.id, 12, "Are you a smith?"), "I am a smith.");
    assert_eq!(own_says(&f, other.id, 12, "Are you a smith?"), "I am not a smith.");
    assert_eq!(own_says(&f, other.id, 12, "Are you a baker?"), "I am not a baker.");
}

#[test]
fn a_resident_is_a_person_and_works_where_the_world_says() {
    let f = fx();
    let p = &f.sim.world().people[0];
    assert_eq!(own_says(&f, p.id, 12, "Are you a person?"), "I am a person.");
    let man = p.sex == world::Sex::Man;
    assert_eq!(own_says(&f, p.id, 12, "Are you a man?"), if man { "I am a man." } else { "I am not a man." });
    assert_eq!(own_says(&f, p.id, 12, "Do you work here?"), format!("I work at {}.", f.sim.world().place(p.work).name));
}

#[test]
fn age_is_the_age_the_world_holds_and_the_reserved_tell_it_too() {
    let f = fx();
    let p = &f.sim.world().people[f.open_person().index()];
    let old = own_says(&f, p.id, 12, "Are you old?");
    let ok = [format!("I am {}.", p.age), format!("I am {} years old.", p.age), "I am old.".to_string(), "I am not old.".to_string()];
    assert!(ok.contains(&old), "{old}");
    if old == "I am old." || old == "I am not old." {
        assert_eq!(p.age >= 55, old == "I am old.");
    }
    if let Some(r) = f.reserved_person() {
        assert_ne!(own_says(&f, r, 12, "Are you old?"), "I won't say.");
    }
}

#[test]
fn family_is_the_household_and_origin_uses_recorded_residence() {
    let f = fx();
    let w = f.sim.world();
    let p = &w.people[f.open_person().index()];
    let home = w.place(p.home).name.clone();
    let mates: Vec<&str> = w.people.iter().filter(|o| o.home == p.home && o.id != p.id).map(|o| o.name.as_str()).take(3).collect();
    let said = own_says(&f, p.id, 12, "Do you have a family?");
    match w.bio(p.id) {
        // the bio's kin, in the order of the answer: a child, a spouse, a parent, a sibling
        Some(bio) => {
            let has = |k: world::Kin| bio.kin.iter().any(|&(_, o)| o == k);
            let want = if has(world::Kin::Child) {
                "I have a child."
            } else if has(world::Kin::Spouse) {
                "I am married."
            } else if has(world::Kin::Parent) {
                "I have a parent."
            } else if has(world::Kin::Sibling) {
                "I have a sibling."
            } else {
                ""
            };
            if want.is_empty() { assert!(said.starts_with("I don't have"), "{said}") } else { assert_eq!(said, want) }
        }
        None => match mates.as_slice() {
            [] => assert_eq!(said, format!("I live at {home} alone.")),
            [one] => assert_eq!(said, format!("I live at {home} with {one}.")),
            _ => assert!(said.starts_with(&format!("I live at {home} with ")) && said.contains(" and "), "{said}"),
        },
    }
    // The biography records residence, never birthplace. A person
    // without a biography can still describe their present home.
    let mut from = Content::new(Concept::Come);
    from.agent = Arg::Addressee;
    from.place = Arg::Asked;
    let g = f.ground();
    let a = own::Ask { me: p.id, asker: f.player(), now: f.at(12), reg: Register::Plain, g: &g };
    let said = say(&own::reply(&a, Act::AskWh(lingua::acts::Wh::Where), &from).expect("an answer"));
    if let Some(bio) = w.bio(p.id) {
        let unit = if bio.years_here == 1 { "year" } else { "years" };
        assert_eq!(said, format!("I have lived in town for {} {unit}.", bio.years_here));
    } else {
        assert_eq!(said, format!("I live at {home}."));
    }
}

#[test]
fn hunger_and_tiredness_are_read_from_the_town() {
    let f = fx();
    let p = f.open_person();
    // No living state: nobody is hungry. The hour of the night makes one tired.
    assert!(["I am not hungry.", "I don't want to eat."].contains(&own_says(&f, p, 12, "Are you hungry?").as_str()));
    assert_eq!(own_says(&f, p, 12, "Do you need food?"), "I don't need food.");
    assert_eq!(own_says(&f, p, 12, "Are you tired?"), "I am not tired.");
    assert!(["I am tired.", "I want to sleep."].contains(&own_says(&f, p, 23, "Are you tired?").as_str()));
    // the reader now takes "Are you well?" for the class of "How are you?" (`paraphrase/intents-1.ron`, wellbeing), which reply.rs answers
    assert_eq!(own_says(&f, p, 12, "Are you well?"), "(none)");
    assert_eq!(own_says(&f, p, 12, "Are you sick?"), "I am not ill.");
    assert_eq!(own_says(&f, p, 12, "Are you sad?"), "I am not sad.");
    assert_eq!(own_says(&f, p, 12, "Are you happy?"), "I am happy.");
    assert_eq!(own_says(&f, p, 23, "Are you happy?"), "I am not happy.");
}

fn me_at(hour: u32, hunger: u8, working: bool, familiarity: i32) -> Me {
    Me {
        hour,
        hunger,
        anxiety: 0,
        anger: 0,
        sadness: 0,
        fear: 0,
        health: 100,
        working,
        at_work: working,
        next_in: 120,
        next: world::Activity::Home,
        familiarity,
        character: world::character::Character::MID,
        age: 40,
    }
}

fn because_text(c: requests::Cause, me: &Me) -> Option<String> {
    let s = requests::because(c, me, "The Ember Plow")?;
    Some(say(&Say::new(Act::Refuse, Concept::Come).agent(Np::Speaker).because(s).plan()))
}

#[test]
fn each_cause_is_said_when_it_holds_and_only_then() {
    use requests::Cause::*;
    assert_eq!(because_text(Working, &me_at(12, 0, true, 50)).as_deref(), Some("I can't come because I am working."));
    assert_eq!(because_text(Working, &me_at(12, 0, false, 50)), None);
    assert_eq!(because_text(Hungry, &me_at(12, 80, false, 50)).as_deref(), Some("I won't come because I am hungry."));
    assert_eq!(because_text(Hungry, &me_at(12, 10, false, 50)), None);
    assert_eq!(because_text(Late, &me_at(23, 0, false, 50)).as_deref(), Some("I won't come because it is late."));
    assert_eq!(because_text(Late, &me_at(12, 0, false, 50)), None);
    assert_eq!(because_text(Stranger, &me_at(12, 0, false, 3)).as_deref(), Some("I won't come because I don't know you."));
    assert_eq!(because_text(Stranger, &me_at(12, 0, false, 60)), None);
    assert!(is_one_of(&because_text(NeedsCoins, &me_at(12, 0, false, 60)).unwrap(), &["I won't come because I need coins."]));
    assert_eq!(because_text(Duty, &me_at(12, 0, false, 60)).as_deref(), Some("I can't come because I work at The Ember Plow."));
    let mut soon = me_at(12, 0, false, 60);
    soon.next = world::Activity::Work;
    soon.next_in = 10;
    assert_eq!(because_text(Leaving, &soon).as_deref(), Some("I can't come because I am going to work."));
}

#[test]
fn the_causes_of_each_request_are_in_a_fixed_order() {
    use requests::{Cause::*, Req};
    assert_eq!(requests::causes(Req::Escort(Concept::Come)), &[Late, Working, Hungry, Leaving, Duty]);
    assert_eq!(requests::causes(Req::GiveCoin(Concept::Give)), &[Stranger, NeedsCoins]);
    assert!(requests::causes(Req::Lodge(Concept::Stay)).is_empty());
}

fn req_says(f: &Fx, me: PersonId, hour: u64, line: &str) -> String {
    let g = f.ground();
    let (act, c) = read(line);
    let a = requests::Ask { me, asker: f.player(), now: f.at(hour), reg: Register::Plain, g: &g, willing: 60 };
    requests::reply(&a, act, &c.expect("a content")).map_or_else(|| "(none)".to_string(), |(p, _)| say(&p))
}

#[test]
fn a_request_to_come_along_is_refused_with_a_reason_not_a_bare_no() {
    let f = fx();
    let p = f.open_person();
    let said = req_says(&f, p, 23, "Come with me.");
    assert!(said.starts_with("I won't come because "), "{said}");
    for line in ["Will you come with me?", "Can you walk with me?", "Can you come with me?"] {
        let said = req_says(&f, p, 12, line);
        assert!(said.contains(" because "), "{line}: {said}");
        assert!(!said.starts_with("No"), "{said}");
    }
}

#[test]
fn begging_a_coin_is_refused_for_the_stranger_and_the_need() {
    let f = fx();
    let said = req_says(&f, f.open_person(), 12, "Can you spare a coin?");
    assert!(
        is_one_of(
            &said,
            &["I won't give anything because I don't know you.", "I won't give anything because I need coins."]
        ),
        "{said}"
    );
}

#[test]
fn lodging_work_and_help_offered_are_said_as_what_is_held() {
    let f = fx();
    let p = f.open_person();
    // the one asked keeps the inn and answers for its house
    assert_eq!(req_says(&f, p, 12, "Can I stay here tonight?"), "You can sleep at the inn.");
    // the reader now takes "Can I work for you?" for the class of "work" (`paraphrase/intents-2.ron`), answered where the line is met
    assert_eq!(req_says(&f, p, 12, "Can I work for you?"), "(none)");
    // (likewise "Can I help you?": a class of the reader, met where the line is answered)
    assert_eq!(req_says(&f, p, 12, "Can I help you?"), "(none)");
    // Away from their workplace (no stand in this fixture): the resident says it is not theirs.
    assert!(is_one_of(&req_says(&f, p, 12, "Open the shop."), &["I don't work at this place.", "I don't work at the place."]));
}

#[test]
fn help_is_asked_what_for_when_nothing_stands_in_the_way() {
    let f = fx();
    // Scan the day for a minute with no cause holding: the answer is the open question.
    let p = f.open_person();
    let text: Vec<String> = (8..18).map(|h| req_says(&f, p, h, "Can you help me?")).collect();
    assert!(text.iter().any(|t| t == "What do you need?"), "{text:?}");
    assert!(text.iter().all(|t| t == "What do you need?" || t.starts_with("I can't help ") || t.starts_with("I won't help because ")), "{text:?}");
}

#[test]
fn a_generic_refusal_has_a_cause_of_the_body_or_the_hour_or_none() {
    let f = fx();
    let p = f.open_person();
    let g = f.ground();
    let mut look = Content::new(Concept::Look);
    look.agent = Arg::Addressee;
    let ask = |hour| requests::Ask { me: p, asker: f.player(), now: f.at(hour), reg: Register::Plain, g: &g, willing: 60 };
    let said = requests::generic_refusal(&ask(23), &look).map(|p| say(&p)).unwrap_or_default();
    assert!(is_one_of(&said, &["I won't look for anything because it is late."]), "{said}");
    assert!(requests::generic_refusal(&ask(12), &look).is_none(), "by day nothing grounds a refusal: the resident says they did not understand");
    let mut mine = Content::new(Concept::Need);
    mine.agent = Arg::Speaker;
    assert!(requests::generic_refusal(&ask(23), &mine).is_none(), "a line that asks nothing of them is not refused");
}

fn plan_of(act: Act, say: Say, certainty: Certainty) -> SpeechPlan {
    let mut p = say.plan();
    p.utt.act = act;
    p.certainty = certainty;
    p
}

fn talk_says(f: &Fx, me: PersonId, again: Option<&SpeechPlan>, line: &str) -> String {
    let g = f.ground();
    let (act, c) = read(line);
    let a = talk::Ask { me, asker: f.player(), now: f.at(12), reg: Register::Plain, g: &g, again };
    talk::reply(&a, act, c.as_ref()).map_or_else(|| "(none)".to_string(), |p| say(&p))
}

#[test]
fn repeat_says_the_last_line_again_and_the_reasoned_one_shorter() {
    let f = fx();
    let p = f.open_person();
    let last = plan_of(Act::Refuse, Say::new(Act::Refuse, Concept::Come).agent(Np::Speaker).because(Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(Quality::Busy)), Certainty::Sure);
    assert_eq!(say(&last), "I can't come because I am busy.");
    for line in ["What did you say?", "Could you repeat that?", "Repeat that."] {
        assert_eq!(talk_says(&f, p, Some(&last), line), "I can't come because I am busy.", "{line}");
    }
    for line in ["Pardon?", "I do not understand."] {
        assert_eq!(talk_says(&f, p, Some(&last), line), "I won't come.", "{line}");
    }
    assert_eq!(talk_says(&f, p, None, "Pardon?"), "I didn't say a thing.", "with nothing said there is no line to give back, and that is said");
}

#[test]
fn sure_is_answered_from_how_firm_the_last_line_was() {
    let f = fx();
    let p = f.open_person();
    let firm = plan_of(Act::Assert, Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Bread)), Certainty::Sure);
    let unsure = plan_of(Act::Assert, Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Bread)), Certainty::Think);
    assert_eq!(talk_says(&f, p, Some(&firm), "Are you sure?"), "Yes.");
    assert_eq!(talk_says(&f, p, Some(&firm), "Really?"), "Yes.");
    assert_eq!(talk_says(&f, p, Some(&unsure), "Are you sure?"), "I am not sure.");
    assert_eq!(talk_says(&f, p, None, "Can you hear me?"), "Yes.");
}

#[test]
fn an_ok_is_never_thanked() {
    let f = fx();
    let g = f.ground();
    let mut seen = std::collections::BTreeSet::new();
    for who in f.sim.world().people.iter().take(12) {
        for hour in 8..20 {
            let a = talk::Ask { me: who.id, asker: f.player(), now: f.at(hour), reg: Register::Plain, g: &g, again: None };
            for refused in [false, true] {
                if let Some(p) = talk::acknowledge(&a, refused) {
                    seen.insert((refused, say(&p)));
                }
            }
        }
    }
    let said: Vec<&str> = seen.iter().map(|s| s.1.as_str()).collect();
    assert!(!said.iter().any(|s| s.contains("Thank")), "{said:?}");
    assert!(seen.contains(&(false, "I see.".to_string())));
    assert!(seen.iter().all(|(refused, s)| s == "I see." || (*refused && s == "No harm done.")), "{seen:?}");
}

#[test]
fn company_and_invitations_are_decided() {
    let f = fx();
    let p = f.open_person();
    let g = f.ground();
    for line in ["Let's go to the well.", "Can I walk with you?", "Will you come to the inn tonight?"] {
        let read = crate::test_tongue::tongue().analyze(line, &lingua::speech_plan::LanguageContext::everything());
        let m = crate::speech::default_tongue().heard(&read.readings[0]).0;
        let a = requests::Ask { me: p, asker: f.player(), now: f.at(12), reg: Register::Plain, g: &g, willing: 60 };
        let said = crate::answers::company::reply(&a, &m).unwrap_or_else(|| panic!("no decision: {line}"));
        assert!(matches!(said.plan.utt.act, Act::Accept | Act::Refuse), "{line}: {:?}", said.plan.utt.act);
    }
    for line in ["Could you kill a boar?", "Would you leave this town?"] {
        let read = crate::test_tongue::tongue().analyze(line, &lingua::speech_plan::LanguageContext::everything());
        let m = crate::speech::default_tongue().heard(&read.readings[0]).0;
        let a = requests::Ask { me: p, asker: f.player(), now: f.at(12), reg: Register::Plain, g: &g, willing: 60 };
        let said = crate::answers::company::reply(&a, &m).unwrap_or_else(|| panic!("no decision: {line}"));
        assert!(matches!(said.plan.utt.act, Act::Assert | Act::Refuse), "{line}: {:?}", said.plan.utt.act);
    }
    let read = crate::test_tongue::tongue().analyze("I give you 2 coins.", &lingua::speech_plan::LanguageContext::everything());
    let m = crate::speech::default_tongue().heard(&read.readings[0]).0;
    assert!(crate::answers::company::unowed(&m, false, Register::Plain).is_some(), "{}", m.spell());
}
