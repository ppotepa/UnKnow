//! Tests of `statement` (docs/lingua.md 22.23): the reaction to a told line, rule by rule. The world is seed 1; the
//! visitor is the id after the last resident, as in `visitor_tests.rs`.
use super::*;
use crate::lore_seed;
use crate::project::Projects;
use crate::reply::Trade;
use crate::speech::resident_stands;
use crate::test_tongue::tongue;
use kernel::Unit;
use lingua::speech_plan::LanguageContext;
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
    let _ = crate::answer::old_composer();
    let sim = Sim::new(genesis::generate(&Params { seed: 1, ..Params::default() }));
    let h = Unit::HALF;
    let persona = Persona { sheet: Sheet::new([5; 7], [Skill::Speak, Skill::Read, Skill::Charm]), temperament: Temperament { openness: h, discipline: h, sociability: h, warmth: h, neuroticism: h } };
    let soc = Society::from_world(sim.world(), persona, sim.now());
    let mut stands = resident_stands(&sim);
    stands.push(Stand::outdoors(PersonId(sim.world().people.len() as u32), Pos::new(0, 0)));
    Fx { sim, soc, projects: Projects::new(), stands }
}

fn now() -> GameTime {
    GameTime(GameTime::DAY + 12 * GameTime::HOUR)
}

impl Fx {
    fn ground(&self) -> Ground<'_> {
        Ground { sim: &self.sim, soc: &self.soc, needs: None, living: None, projects: &self.projects, stands: self.stands.clone(), quote: None, requests: &[] }
    }
    fn visitor(&self) -> PersonId {
        PersonId(self.sim.world().people.len() as u32)
    }
    fn reading(&self, text: &str) -> Reading {
        tongue().analyze(text, &LanguageContext::everything()).readings.into_iter().next().unwrap_or_else(|| panic!("{text:?} gives no reading"))
    }
    /// What `me` says to the told line, as text; `None` when no rule holds.
    fn says(&self, me: PersonId, text: &str, ctx: &mut Context, tr: &Trade) -> Option<Vec<String>> {
        let g = self.ground();
        let heard = tongue().analyze(text, &LanguageContext::everything());
        let r = heard.readings.first().cloned().unwrap_or_else(|| panic!("{text:?} gives no reading"));
        let t = Told { me, asker: self.visitor(), now: now(), reg: Register::Plain, g: &g, tr, heard: &heard, whole: true, bias: 0 };
        ctx.owner = Some(self.visitor());
        react(&t, &r, ctx).map(|r| r.plans.iter().map(|p| tongue().realize(p, &LanguageContext::everything()).text).collect())
    }
    /// The claim a told line makes for a listener.
    fn held_claim(&self, text: &str) -> know::claim::Claim {
        let people = &self.sim.world().people;
        let met = crate::hear::met(people, &self.soc.minds, PersonId(0));
        let h = crate::hear::Hearing { listener: PersonId(0), speaker: self.visitor(), trust: 0, now: now(), known: &met, places: &[], likely: None };
        crate::hear::normalise_with(&self.reading(text), &h, false, 100).expect("kept").held.claim
    }
    /// The visitor tells `me` the line, and `me` keeps it (a told belief, as the town keeps a line before it answers).
    fn tell(&mut self, me: PersonId, text: &str) {
        let r = self.reading(text);
        let heard = {
            let people = &self.sim.world().people;
            let met = crate::hear::met(people, &self.soc.minds, me);
            let h = crate::hear::Hearing { listener: me, speaker: self.visitor(), trust: 0, now: GameTime(GameTime::DAY + GameTime::HOUR), known: &met, places: &[], likely: None };
            crate::hear::normalise_with(&r, &h, false, 100).expect("kept")
        };
        self.soc.minds.hear_held(me, heard.held, GameTime(GameTime::DAY + GameTime::HOUR));
    }
}

#[test]
fn a_deed_told_is_asked_about_once_and_never_twice_in_a_talk() {
    let f = fx();
    let me = PersonId(0);
    let mut ctx = Context::new(1);
    let said = f.says(me, "I killed a wolf yesterday.", &mut ctx, &Trade::OLD).expect("a question");
    assert_eq!(said.len(), 1);
    // A direct question in every register, naming the doer, the verb and the thing, not the time the visitor gave.
    assert_eq!(said[0], "Where did you kill the wolf?");
    // Asked once in the talk: the next deed of the kind is not asked about again.
    assert_eq!(f.says(me, "I killed a boar yesterday.", &mut ctx, &Trade::OLD), None);
}

#[test]
fn a_state_a_kin_or_a_time_told_asks_nothing_about_a_deed() {
    let f = fx();
    let mut ctx = Context::new(1);
    for line in ["I have time.", "I am tired."] {
        assert_eq!(f.says(PersonId(0), line, &mut ctx, &Trade::OLD), None, "{line}");
    }
}

#[test]
fn what_is_held_is_known_with_or_without_the_teller() {
    let mut f = fx();
    let (me, other) = (PersonId(0), PersonId(1));
    let mut ctx = Context::new(1);
    f.tell(me, "I killed a wolf yesterday.");
    let said = f.says(me, "I killed a wolf yesterday.", &mut ctx, &Trade::OLD).expect("known");
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(said[0].contains("know") && said[1].contains("told me"), "{said:?}");
    // one who holds it from no one in particular says no teller
    let mut held = know::Held { claim: f.held_claim("I killed a wolf yesterday."), confidence: Unit::from_percent(70), evidence: world::Evidence::Hearsay, teller: None, via: None, hops: 1, acquired: GameTime(GameTime::DAY), worn: 0 };
    held.teller = None;
    f.soc.minds.learn_held(other, held);
    let said = f.says(other, "I killed a wolf yesterday.", &mut ctx, &Trade::OLD).expect("known");
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("know"), "{said:?}");
    // one who holds nothing asks
    assert!(f.says(PersonId(2), "I killed a wolf yesterday.", &mut ctx, &Trade::OLD).is_some_and(|s| s[0].starts_with("Where")));
}

#[test]
fn a_belief_taken_in_with_this_very_line_is_not_yet_known() {
    let mut f = fx();
    let me = PersonId(0);
    // the line is kept at the hour it is said: the answer to it does not take that for earlier knowledge
    f.tell(me, "I killed a wolf yesterday.");
    let g = f.ground();
    let tr = Trade { heard: Some(GameTime(GameTime::DAY + GameTime::HOUR)), ..Trade::OLD };
    let t = Told { me, asker: f.visitor(), now: GameTime(GameTime::DAY + GameTime::HOUR), reg: Register::Plain, g: &g, tr: &tr, heard: &Analysis::default(), whole: true, bias: 0 };
    let r = react(&t, &f.reading("I killed a wolf yesterday."), &mut Context::new(1)).expect("asked");
    assert!(tongue().realize(&r.plans[0], &LanguageContext::everything()).text.starts_with("Where"));
}

/// A belief of the canon that a resident holds, said as a present statement: the source that answers a yes-or-no question today.
fn canon_statement(f: &Fx) -> Option<(PersonId, Message)> {
    f.sim.world().people.iter().find_map(|p| {
        f.soc.minds.held_of(p.id).iter().find_map(|h| {
            let m = h.claim.message();
            let Some(Node::Ev { attrs, .. }) = m.nodes.first() else { return None };
            (h.claim.beyond() && attrs.tense.is_none() && !attrs.negative && m.act == MAct::Assert).then(|| (p.id, m.clone()))
        })
    })
}

#[test]
fn a_fact_of_the_canon_is_known_and_its_contrary_corrected() {
    let mut f = fx();
    lore_seed::seed_canon(&mut f.soc.minds, f.sim.world(), now());
    let (me, said) = canon_statement(&f).expect("a resident holds a present belief of the canon");
    let g = f.ground();
    let tr = Trade { canon: true, ..Trade::OLD };
    let t = Told { me, asker: f.visitor(), now: now(), reg: Register::Plain, g: &g, tr: &tr, heard: &Analysis::default(), whole: true, bias: 0 };
    let agreed = check(&t, &said).expect("the held record agrees");
    assert_eq!(agreed.plans.len(), 1);
    let corrected = check(&t, &flipped(&said)).expect("the same record contradicts");
    assert_eq!(corrected.plans.len(), 1);
    let text = |r: &Reaction| tongue().realize(&r.plans[0], &LanguageContext::everything()).text;
    assert!(text(&agreed).contains("know"), "{}", text(&agreed));
    assert_ne!(text(&corrected), text(&agreed));
}

#[test]
fn a_statement_about_another_person_gets_no_thanks_and_no_curtness() {
    let f = fx();
    let mut ctx = Context::new(1);
    for line in ["Fana is good.", "Fana is bad."] {
        let said = f.says(PersonId(0), line, &mut ctx, &Trade::OLD);
        assert!(said.as_ref().is_none_or(|s| s != &["Thank you.".to_string()]), "{line}: {said:?}");
    }
}

#[test]
fn what_is_good_of_the_listener_is_thanked_and_what_is_bad_is_met_curtly() {
    let f = fx();
    let mut ctx = Context::new(1);
    assert_eq!(f.says(PersonId(0), "You are good.", &mut ctx, &Trade::OLD), Some(vec!["Thank you.".to_string()]));
    let bad = f.says(PersonId(0), "You are bad.", &mut ctx, &Trade::OLD).expect("met");
    assert_ne!(bad, vec!["Thank you.".to_string()]);
    // a denial turns the side about
    assert_eq!(f.says(PersonId(0), "You are not bad.", &mut ctx, &Trade::OLD), Some(vec!["Thank you.".to_string()]));
}

#[test]
fn appraise_target_and_sign() {
    use lingua::marks::Quality;
    let f = fx();
    let g = f.ground();
    let heard = tongue().analyze("", &LanguageContext::everything());
    let told = Told { me: PersonId(0), asker: f.visitor(), now: now(), reg: Register::Plain, g: &g, tr: &Trade::OLD, heard: &heard, whole: true, bias: 0 };
    let check = |body: &str, quality: Option<Quality>| {
        let line = format!("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | {body}");
        let message = Message::parse(&line).unwrap_or_else(|err| panic!("{body}: {err:?}"));
        let reaction = confided::feeling(&told, &message);
        let actual = reaction.as_ref().and_then(|r| r.plans.first()).map(|p| &p.utt);
        let expected = quality.map(|quality| crate::reply::reaction::acknowledge(quality, Register::Plain));
        assert_eq!(actual, expected.as_ref().map(|p| &p.utt), "{body}");
    };
    check("n0 Ev Feel agent:n1 quality:n2 | n1 En speaker | n2 En D Happy", Some(Quality::Good));
    check("n0 Ev Feel agent:n1 quality:n2 | n1 En speaker | n2 En D Sad", Some(Quality::Bad));
    check("n0 Ev Feel agent:n1 quality:n2 | n1 En speaker | n2 En D Near", None);
    check("n0 Ev Feel agent:n1 quality:n2 | n1 En addressee | n2 En D Sad", None);
    check("n0 Ev Feel agent:n1 quality:n2 neg | n1 En speaker | n2 En D Happy", None);
    check("n0 Op And n1 n4 | n1 Ev Feel agent:n2 quality:n3 | n2 En speaker | n3 En D Happy | n4 Ev Feel agent:n2 quality:n5 | n5 En D Sad", None);
    check("n0 Op Says n1 n2 | n1 En addressee | n2 Ev Feel agent:n3 quality:n4 | n3 En speaker | n4 En D Sad", None);
    check("n0 Op Because n1 n4 | n1 Ev Feel agent:n2 quality:n3 | n2 En speaker | n3 En D Happy | n4 Ev Kill agent:n2 patient:n5 | n5 En D Person", None);
    check("n0 Op Because n1 n4 | n1 Ev Feel agent:n2 quality:n3 | n2 En speaker | n3 En D Sad | n4 Ev Kill agent:n2 patient:n5 | n5 En D Person", Some(Quality::Bad));
}

#[test]
fn only_the_ladder_to_good_and_bad_gives_a_side() {
    let c = |n: &str| lingua::mcl::legend::concept(n).expect(n);
    assert_eq!(side(c("Good")), Some(true));
    assert_eq!(side(c("Better")), Some(true));
    assert_eq!(side(c("Bad")), Some(false));
    // a mood has the side its row of the dictionary gives it (`KindOf Good` or `KindOf Bad`); a word with no row has none
    for good in ["Kind", "Brave", "Clever", "Wise", "Beautiful", "Pretty", "Gentle", "Polite", "Friendly"] {
        assert_eq!(side(c(good)), Some(true), "{good}");
    }
    for bad in ["Cruel", "Lazy", "Stupid", "Ugly", "Foolish"] {
        assert_eq!(side(c(bad)), Some(false), "{bad}");
    }
    // the events of feeling toward someone ("love" is a word of Like)
    assert_eq!(side(c("Like")), Some(true));
    assert_eq!(side(c("Hate")), Some(false));
    assert_eq!(side(c("Honest")), None);
}

/// The trade of the game: every organic switch the dispatch reads.
fn game_trade() -> Trade<'static> {
    Trade { organic: true, intent: true, ladder: true, repair: true, wide_memory: true, focus_on: true, basis: true, canon: true, peel: true, ..Trade::OLD }
}

#[test]
fn weighing_a_statement_leaves_no_trace_in_the_talk() {
    let f = fx();
    let tr = game_trade();
    for line in ["You will give me bread.", "You have bread for me.", "You sell bread.", "You are the smith."] {
        let mut ctx = Context::new(1);
        ctx.owner = Some(f.visitor());
        let before = ctx.clone();
        let _ = f.says(PersonId(0), line, &mut ctx, &tr);
        assert_eq!(ctx, before, "{line}: the talk's context changed");
    }
}

#[test]
fn a_statement_whose_question_would_do_something_is_met_as_before_and_leaves_the_talk_alone() {
    let f = fx();
    let tr = game_trade();
    for line in ["You will give me bread.", "You have bread for me."] {
        let mut ctx = Context::new(1);
        ctx.owner = Some(f.visitor());
        let before = ctx.clone();
        assert_eq!(f.says(PersonId(0), line, &mut ctx, &tr), None, "{line}");
        assert_eq!(ctx, before, "{line}");
    }
}

#[test]
fn a_denial_of_what_was_stated_is_the_reply_and_what_the_speaker_says_of_themself_is_not_weighed() {
    let f = fx();
    let tr = game_trade();
    let me = PersonId(0);
    let denied = f.says(me, "You're a baker.", &mut Context::new(1), &tr);
    assert_eq!(denied, Some(vec!["I'm a host.".to_string()]));
    // no verdict on it: only the one question of one who asks
    assert_eq!(f.says(me, "I'm a baker.", &mut Context::new(1), &tr), Some(vec!["Where do you work?".to_string()]));
}

#[test]
fn a_lie_told_while_the_question_is_answered_dry_is_kept_off_the_turn() {
    let f = fx();
    let g = f.ground();
    let lies = std::cell::RefCell::new(Vec::new());
    let tr = Trade { og: crate::deceit::Og { deceit: true, presume: true, out: Some(&lies), ..crate::deceit::Og::OFF }, ..game_trade() };
    for line in ["Do you sell bread?", "Do you have bread?", "Are you the smith?"] {
        let heard = tongue().analyze(line, &LanguageContext::everything());
        let r = heard.readings.first().cloned().expect("a reading");
        let mut ctx = Context::new(1);
        ctx.owner = Some(f.visitor());
        let _ = crate::reply::dry_answer(PersonId(0), &heard, &r, true, &ctx, &g, now(), 0, &tr);
    }
    assert!(lies.borrow().is_empty(), "a lie of the dry run reached the turn");
}

#[test]
fn a_ware_said_to_be_lacking_is_met_with_what_is_held() {
    let f = fx();
    let mut ctx = Context::new(1);
    let said = f.says(PersonId(0), "There is no bread here.", &mut ctx, &Trade::OLD).expect("a reaction");
    assert_eq!(said, ["I don't have bread."]);
}

#[test]
fn a_trade_or_a_kin_told_is_asked_about_by_one_who_asks() {
    let f = fx();
    let everyone = 0..f.sim.world().people.len() as u32;
    let asks = |p: PersonId| crate::idiolect::bearing_toward(p, f.visitor(), &f.ground()).asks;
    let ask = everyone.clone().map(PersonId).find(|&p| asks(p)).expect("one who asks");
    for (line, asked) in [("I am a baker.", "Where do you work?"), ("I have a brother.", "Where is your brother?")] {
        assert_eq!(f.says(ask, line, &mut Context::new(1), &Trade::OLD), Some(vec![asked.to_string()]), "{line}");
    }
    let keeps_quiet = everyone.map(PersonId).find(|&p| !asks(p)).expect("one who does not ask");
    let quiet = f.says(keeps_quiet, "I have a brother.", &mut Context::new(1), &Trade::OLD);
    assert!(quiet.is_none_or(|s| !s[0].ends_with('?')));
}

#[test]
fn a_line_with_its_place_left_open_is_covered_by_what_is_held() {
    let mut f = fx();
    let me = PersonId(0);
    f.tell(me, "I killed a wolf yesterday.");
    let said = f.says(me, "I killed a wolf.", &mut Context::new(1), &Trade::OLD).expect("known");
    assert!(said[0].contains("know"), "{said:?}");
}

#[test]
fn one_accused_of_hiding_something_denies_it() {
    let f = fx();
    assert_eq!(f.says(PersonId(0), "You are hiding something.", &mut Context::new(1), &Trade::OLD), Some(vec!["No.".to_string()]));
}

/// What the first resident says to each line, in a talk of its own.
fn met(lines: &[&str]) -> Vec<String> {
    let f = fx();
    lines.iter().map(|l| f.says(PersonId(0), l, &mut Context::new(1), &Trade::OLD).map_or_else(String::new, |s| s.join(" "))).collect()
}

#[test]
fn an_insult_is_never_met_with_a_bare_yes_or_no() {
    for said in met(&["You are stupid.", "You are ugly.", "You are a liar.", "You are cruel."]) {
        assert!(!["", "No.", "Yes."].contains(&said.as_str()), "{said:?}");
    }
}

#[test]
fn what_the_speaker_lacks_is_met_with_sorrow() {
    for said in met(&["I have no home.", "I do not have a horse.", "I have no friends."]) {
        assert!(said.contains("sorry"), "{said:?}");
    }
}

#[test]
fn a_promise_is_thanked_or_held_to() {
    for said in met(&["I promise I will help you.", "I promise to come tonight.", "I promise I will pay you."]) {
        assert!(said.contains("Thank") || said.contains("promise"), "{said:?}");
    }
}

#[test]
fn a_way_the_speaker_came_is_asked_about() {
    for said in met(&["I came here from the river.", "I walked here from the mill.", "I came from the north."]) {
        assert!(said.starts_with("Why did you "), "{said:?}");
    }
}

#[test]
fn a_doubt_of_what_was_said_is_stood_by() {
    for said in met(&["That is not true.", "This is not right.", "It is not true."]) {
        assert!(said.contains("right") || said.contains("true"), "{said:?}");
    }
}

#[test]
fn a_place_judged_and_a_coming_get_a_stance() {
    for said in met(&["This town is dull.", "The inn is lovely.", "The mill is small.", "Winter is coming.", "A storm is coming.", "Spring is coming."]) {
        assert!(!said.is_empty() && said != "I see.", "{said:?}");
    }
}
