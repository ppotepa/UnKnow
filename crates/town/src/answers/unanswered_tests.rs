//! Tests of the answer built from a message nothing else answered.
use super::*;
use crate::project::Projects;
use crate::speech::resident_stands;
use kernel::Unit;
use lingua::speech_plan::LanguageContext;
use overmind::{Persona, Society};
use sim::Sim;
use world::things::Stand;
use world::{Params, Pos, Sheet, Skill, Temperament};

fn said(text: &str, again: Option<&SpeechPlan>) -> Option<(String, Vec<String>)> {
    let sim = Sim::new(genesis::generate(&Params { seed: 1, ..Params::default() }));
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let soc = Society::from_world(sim.world(), persona, sim.now());
    let visitor = PersonId(sim.world().people.len() as u32);
    let mut stands = resident_stands(&sim);
    stands.push(Stand::outdoors(visitor, Pos::new(0, 0)));
    let projects = Projects::new();
    let g = Ground { sim: &sim, soc: &soc, needs: None, living: None, projects: &projects, stands, quote: None, requests: &[] };
    let tr = Trade { ..Trade::OLD };
    let a = Ask { me: PersonId(0), asker: visitor, now: GameTime(40_000), reg: Register::Plain, g: &g, tr: &tr, again };
    let m = Message::parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    let words = |p: &SpeechPlan| crate::test_tongue::tongue().realize(p, &LanguageContext::everything()).text;
    answer(&a, &m).map(|r| (words(&r.plan), r.more.iter().map(words).collect()))
}

#[test]
fn a_thing_asked_to_be_made_is_refused_with_whose_work_it_is() {
    let line = "mcl1 Request sp:speaker ad:addressee c:Sure s:None | n0 Ev Make agent:n1 theme:n2 | n1 En addressee | n2 En D Knife";
    let (plan, _) = said(line, None).expect("an answer");
    assert_eq!(plan, "I can't make knives.");
}

#[test]
fn what_the_speaker_can_do_is_heard() {
    let line = "mcl1 Offer sp:speaker ad:addressee c:Sure s:None | n0 Ev Cut agent:n1 theme:n2 t:now m:can | n1 En speaker | n2 En D Wood";
    assert_eq!(said(line, None).map(|x| x.0).as_deref(), Some("I see."));
}

#[test]
fn a_wish_asked_of_the_listener_is_answered_and_a_repeat_with_nothing_said_says_so() {
    let want = "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Want agent:n1 theme:n2 t:now a:state | n1 En addressee | n2 En D Thing";
    assert!(said(want, None).is_some());
    let again = "mcl1 Request sp:speaker ad:addressee c:Sure s:None | n0 Ev Tell agent:n1 recipient:n2 topic:n3 | n1 En addressee | n2 En speaker | n3 En D Thing given";
    let (plan, _) = said(again, None).expect("an answer");
    assert!(plan.contains("say") || plan.contains("said"), "{plan}");
    let last = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(Concept::Bread)).plan();
    assert!(said(again, Some(&last)).is_some_and(|x| x.0.contains("bread")));
}

#[test]
fn a_line_about_neither_is_left_alone() {
    let line = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Eat agent:n1 theme:n2 t:now | n1 En addressee | n2 En D Bread";
    assert!(said(line, None).is_none());
}

#[test]
fn paying_is_in_coins_and_two_wares_are_each_told_of() {
    let goods = "mcl1 Request sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Pay agent:n1 recipient:n2 amount:n3 | n1 En speaker | n2 En addressee | n3 En D Egg";
    assert!(said(goods, None).is_some_and(|x| x.0.contains("coin")));
    let both = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Op And n1 n4 | n1 Ev Need agent:n2 theme:n3 | n2 En speaker | n3 En D Bread | n4 Ev Need agent:n2 theme:n5 | n5 En D Lamp";
    assert!(said(both, None).is_some_and(|x| x.1.len() == 1));
}

#[test]
fn what_is_told_of_belief_and_learning_is_taken_in_and_love_is_not_told() {
    let learnt = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Learn agent:n1 topic:n2 t:past | n1 En speaker | n2 En D Bread";
    assert_eq!(said(learnt, None).map(|x| x.0).as_deref(), Some("I see."));
    let love = "mcl1 AskIf sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Like agent:n1 theme:n2 t:past a:done | n1 En addressee | n2 En D Person";
    assert!(said(love, None).is_some_and(|x| x.0.contains("say")));
}

#[test]
fn a_request_with_nothing_to_fetch_is_agreed_to() {
    for line in [
        "mcl1 Request sp:speaker ad:addressee c:Sure s:None | n0 Ev Run agent:n1 | n1 En addressee",
        "mcl1 Request sp:speaker ad:addressee c:Sure s:None | n0 Ev Start agent:n1 | n1 En addressee",
        "mcl1 Request sp:speaker ad:addressee c:Sure s:None | n0 Ev Stop agent:n1 | n1 En addressee",
    ] {
        let (plan, _) = said(line, None).expect(line);
        assert!(plan != "I see." && !plan.ends_with('?'), "{line}: {plan}");
    }
}

#[test]
fn a_remark_about_the_listener_is_taken_in() {
    let (plan, _) = said("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Labour agent:n1 | n1 En addressee", None).expect("a reaction");
    assert!(!plan.ends_with('?'), "{plan}");
}

#[test]
fn forgiveness_and_a_promise_to_refrain_are_met() {
    let line = "mcl1 Refuse sp:speaker ad:addressee c:Sure s:None | n0 Ev Do agent:n1 | n1 En speaker";
    assert_eq!(said(line, None).expect(line).0, "No harm done.", "{line}");
    // to ask for forgiveness is an apology (`slight::classify`), which is met before this mechanism (reply/respond/manner.rs)
    let pardon = "mcl1 Request sp:speaker ad:addressee c:Sure s:None | n0 Ev Forgive agent:n1 patient:n2 | n1 En addressee | n2 En speaker";
    let m = Message::parse(pardon).expect("a message");
    assert_eq!(crate::slight::classify(&m, PersonId(1), PersonId(0)), Some(crate::slight::Kind::Apology));
}
