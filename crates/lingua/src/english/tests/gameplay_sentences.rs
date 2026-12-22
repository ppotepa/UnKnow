//! The trade, work and service sentences of the gameplay review (packet L1, 2026-12-21): the same acts a player
//! does by menu, typed in English. Each test feeds one sentence to the reader and asserts the intended analysis:
//! the act and the roles (item, count, price, taker). No test here is ignored: a sentence the reader does not read as
//! intended is not listed (the open reader gaps are in the R5.1 report), and the first run decides the rest.

use super::*;

fn cx() -> LanguageContext {
    LanguageContext::everything()
}

/// A context in which `c` was just spoken of (referent 7), for "it", "them" and a bare price.
fn topic(c: Concept) -> LanguageContext {
    let mut cx = cx();
    cx.referents.push(Referent { id: 7, concept: c, person: false, name: None });
    cx
}

/// The best reading of a line, the analysis it came from and how sure the speaker is.
fn read(line: &str, cx: &LanguageContext) -> (Analysis, Utterance, Certainty) {
    let a = Engine.analyze(line, cx);
    let r = a.readings.first().unwrap_or_else(|| panic!("no reading for {line:?}"));
    let (u, certainty) = (r.utt.clone(), r.certainty);
    (a, u, certainty)
}

fn concept_of(arg: &Arg) -> Option<Concept> {
    match arg {
        Arg::Thing { concept, .. } => Some(*concept),
        _ => None,
    }
}

fn content(u: Utterance) -> Content {
    u.content.expect("the reading has content")
}

// ---- trade ----

#[test]
fn trade_hi_do_you_have_any_spears() {
    let (_, u, _) = read("Hi, do you have any spears?", &cx());
    assert_eq!(u.act, Act::AskIf);
    let k = content(u);
    assert_eq!((k.pred, k.agent.clone()), (Concept::Have, Arg::Addressee));
    assert_eq!(concept_of(&k.thing), Some(Concept::Spear));
}

#[test]
fn trade_can_i_see_them() {
    let (_, u, _) = read("Can I see them?", &topic(Concept::Spear));
    // "Can I see the knife?" is a Request (b2c1 chart row)
    assert_eq!(u.act, Act::Request);
    let k = content(u);
    assert_eq!((k.pred, k.agent.clone()), (Concept::See, Arg::Speaker));
    // a pronoun for people ("them") fills the patient slot, the reader's place for a person object ("tell him", "see them")
    let object = if k.patient != Arg::None { &k.patient } else { &k.thing };
    assert!(matches!(object, Arg::Third(_)) || concept_of(object) == Some(Concept::Spear), "{:?} {:?}", k.patient, k.thing);
}

#[test]
fn trade_what_if_i_buy_two() {
    let (_, u, _) = read("What if I buy two?", &topic(Concept::Spear));
    assert_eq!(u.act, Act::AskWh(Wh::HowMuch));
    let k = content(u);
    assert_eq!((k.pred, k.qty), (Concept::Cost, Some(2)));
    assert_eq!(concept_of(&k.thing), Some(Concept::Spear));
}

#[test]
fn trade_ill_give_you_eighteen() {
    let (_, u, _) = read("I'll give you eighteen.", &topic(Concept::Spear));
    // "I'll X" is a promise to the reader (coverage follow_p3)
    assert_eq!(u.act, Act::Promise);
    let k = content(u);
    assert_eq!((k.pred, k.agent.clone(), k.patient.clone()), (Concept::Give, Arg::Speaker, Arg::Addressee));
    assert_eq!((k.coins, k.qty), (Some(18), None));
}

#[test]
fn trade_fine() {
    let (_, u, _) = read("Fine.", &cx());
    assert_eq!(u.act, Act::Accept);
}

#[test]
fn trade_how_much_for_the_bread() {
    let (_, u, _) = read("How much for the bread?", &cx());
    assert_eq!(u.act, Act::AskWh(Wh::HowMuch));
    let k = content(u);
    assert_eq!(k.pred, Concept::Cost);
    assert_eq!(concept_of(&k.thing), Some(Concept::Bread));
}

#[test]
fn trade_ill_take_three_loaves() {
    let (_, u, _) = read("I'll take three loaves.", &cx());
    assert_eq!(u.act, Act::Promise, "\"I'll take it\" reads as a promise (coverage follow_p3)");
    let k = content(u);
    assert_eq!((k.pred, k.agent.clone(), k.qty), (Concept::Take, Arg::Speaker, Some(3)));
    assert_eq!(concept_of(&k.thing), Some(Concept::Bread));
}

#[test]
fn trade_can_you_do_fifteen() {
    let (_, u, _) = read("Can you do fifteen?", &topic(Concept::Spear));
    assert_eq!(u.act, Act::Propose);
    let k = content(u);
    assert_eq!((k.pred, k.agent.clone(), k.patient.clone(), k.coins), (Concept::Pay, Arg::Speaker, Arg::Addressee, Some(15)));
    assert_eq!(concept_of(&k.thing), Some(Concept::Spear));
}

#[test]
fn trade_i_would_like_to_sell_this_hide() {
    let (a, u, _) = read("I would like to sell this hide.", &cx());
    assert!(a.unknown.is_empty(), "{:?}", a.unknown);
    assert!(matches!(u.act, Act::Assert | Act::Request | Act::Offer), "{:?}", u.act);
    let k = content(u);
    assert!(
        matches!(k.pred, Concept::Want | Concept::Sell) && (concept_of(&k.thing) == Some(Concept::Hide) || concept_of(&k.patient) == Some(Concept::Hide)),
        "{:?} {:?} {:?}",
        k.pred,
        k.thing,
        k.patient
    );
}

#[test]
fn trade_a_wish_to_sell_puts_the_deed_in_thing_and_the_goods_in_patient() {
    for line in ["I would like to sell this hide.", "I want to sell this hide."] {
        let (_, u, _) = read(line, &cx());
        assert_eq!(u.act, Act::Assert, "{line}");
        let k = content(u);
        assert_eq!((k.pred, k.agent.clone(), k.inner_agent.clone()), (Concept::Want, Arg::Speaker, Arg::None), "{line}");
        assert_eq!(concept_of(&k.thing), Some(Concept::Sell), "{line}");
        assert_eq!(concept_of(&k.patient), Some(Concept::Hide), "{line}");
    }
}

#[test]
fn trade_too_dear() {
    let (_, u, _) = read("Too dear.", &topic(Concept::Spear));
    assert_eq!(u.act, Act::Refuse);
    assert_eq!(content(u).pred, Concept::Buy);
}

#[test]
fn trade_never_mind() {
    let (_, u, _) = read("Never mind.", &cx());
    // the older reader's act for a withdrawal is `Exclaim` (b2c1 chart row); the message layer says Cancel
    assert_eq!(u.act, Act::Exclaim);
}

// ---- work ----

#[test]
fn work_do_you_have_any_jobs_for_me() {
    let (a, u, _) = read("Do you have any jobs for me?", &cx());
    assert!(a.unknown.is_empty(), "{:?}", a.unknown);
    assert_eq!(u.act, Act::AskIf);
    let k = content(u);
    let work = |x: &Arg| matches!(concept_of(x), Some(Concept::Job | Concept::Work));
    assert!(work(&k.thing) || work(&k.agent) || work(&k.place), "{:?} {:?}", k.thing, k.agent);
}

#[test]
fn work_is_anyone_looking_for_help() {
    let (a, u, _) = read("Is anyone looking for help?", &cx());
    assert!(a.unknown.is_empty(), "{:?}", a.unknown);
    // the intent catalogue (languages/en/paraphrase/intents-2.ron, intent "work") reads "Is anyone looking for help?" as the speaker's
    // own need of work: "I need work." (Assert Need), the way the player means it when he asks who is hiring
    assert_eq!(u.act, Act::Assert);
    let k = content(u);
    assert_eq!((k.pred, k.agent.clone()), (Concept::Need, Arg::Speaker));
}

#[test]
fn work_what_do_you_need() {
    let (_, u, _) = read("What do you need?", &cx());
    assert_eq!(u.act, Act::AskWh(Wh::What));
    let k = content(u);
    assert_eq!((k.pred, k.agent.clone(), k.thing.clone()), (Concept::Need, Arg::Addressee, Arg::Asked));
}

/// The keeper's offer of work, said by `phrase::say_work`: the second sentence is the player's to hear.
#[test]
fn work_i_will_pay_you_twelve_coins() {
    let (_, u, _) = read("I'll pay you twelve coins.", &cx());
    assert_eq!(u.act, Act::Promise);
    let k = content(u);
    assert_eq!((k.pred, k.agent.clone(), k.patient.clone(), k.coins), (Concept::Pay, Arg::Speaker, Arg::Addressee, Some(12)));
}

#[test]
fn work_make_it_fifteen() {
    let (_, u, _) = read("Make it fifteen.", &topic(Concept::Flour));
    assert_eq!(u.act, Act::Propose);
    let k = content(u);
    assert_eq!((k.pred, k.agent.clone(), k.coins), (Concept::Pay, Arg::Speaker, Some(15)));
}

#[test]
fn work_deal() {
    let (_, u, _) = read("Deal.", &cx());
    assert_eq!(u.act, Act::Accept);
}

#[test]
fn work_where_can_i_find_him() {
    let (_, u, _) = read("Where can I find him?", &cx());
    assert_eq!(u.act, Act::AskWh(Wh::Where));
    let k = content(u);
    // a person object ("him") is the patient of the reader's content, as for "tell him"
    assert_eq!((k.pred, k.agent.clone(), k.patient.clone()), (Concept::Find, Arg::Speaker, Arg::Third(0)));
}

#[test]
fn work_how_much_does_he_pay() {
    let (_, u, _) = read("How much does he pay?", &cx());
    assert_eq!(u.act, Act::AskWh(Wh::HowMuch));
    let k = content(u);
    assert_eq!((k.pred, k.agent.clone()), (Concept::Pay, Arg::Third(0)));
}

#[test]
fn work_i_heard_edwin_needs_someone_at_the_mill() {
    let (a, u, certainty) = read("I heard Edwin needs someone at the mill.", &cx());
    assert!(a.unknown.is_empty(), "{:?}", a.unknown);
    assert_eq!(certainty, Certainty::Heard);
    let k = content(u);
    assert_eq!((k.pred, k.agent.clone()), (Concept::Need, Arg::Name("Edwin".into())));
    assert_eq!(concept_of(&k.place), Some(Concept::Mill));
}

#[test]
fn work_i_can_do_it() {
    let (_, u, _) = read("I can do it.", &topic(Concept::Flour));
    assert_eq!(u.act, Act::Offer);
    let k = content(u);
    assert_eq!((k.pred, k.agent.clone()), (Concept::Do, Arg::Speaker));
}

#[test]
fn work_i_will_bring_the_flour_before_sunset() {
    let (a, u, _) = read("I will bring the flour before sunset.", &cx());
    assert!(a.unknown.is_empty(), "{:?}", a.unknown);
    assert_eq!(u.act, Act::Promise);
    let k = content(u);
    assert_eq!((k.pred, k.agent.clone()), (Concept::Bring, Arg::Speaker));
    assert_eq!(concept_of(&k.thing), Some(Concept::Flour));
    assert_eq!(k.time, Time::Until(Box::new(Time::Today)));
}

// ---- service (read-only audit: classified, orders are the next round) ----

#[test]
fn service_can_you_make_me_a_spear() {
    let (_, u, _) = read("Can you make me a spear?", &cx());
    assert!(matches!(u.act, Act::Request | Act::AskIf), "{:?}", u.act);
    let k = content(u);
    assert_eq!((k.pred, k.patient.clone()), (Concept::Make, Arg::Speaker));
    assert_eq!(concept_of(&k.thing), Some(Concept::Spear));
}
