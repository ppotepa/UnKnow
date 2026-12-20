//! The trade, work and service sentences of the gameplay review (packet L1, 2026-12-21): the same acts a player
//! does by menu, typed in English. Each test feeds one sentence to the reader and asserts the intended analysis:
//! the act and the roles (item, count, price, taker). A test marked `#[ignore]` is a sentence the reader did not
//! read as intended when the list was drawn up by reading the code (the tests were written, not run, under the owner's
//! hold on builds); the reason names what is missing. "Unsure" sentences are not ignored: the first run decides.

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
    assert!(matches!(u.act, Act::AskIf | Act::Request), "{:?}", u.act);
    let k = content(u);
    assert_eq!((k.pred, k.agent.clone()), (Concept::See, Arg::Speaker));
    assert!(matches!(k.thing, Arg::Third(_)) || concept_of(&k.thing) == Some(Concept::Spear), "{:?}", k.thing);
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
    assert!(matches!(u.act, Act::Promise | Act::Offer | Act::Propose), "{:?}", u.act);
    let k = content(u);
    assert_eq!((k.pred, k.agent.clone(), k.patient.clone()), (Concept::Give, Arg::Speaker, Arg::Addressee));
    assert_eq!((k.coins, k.qty), (Some(18), None));
}

/// The keeper's line, said by `phrase::say_counter`; a customer does not type it, so the reader is not asked to take
/// a bare sum followed by "and we have a deal".
#[test]
#[ignore = "keeper line: said by phrase::say_counter (L2), not a line the player types"]
fn trade_twenty_and_we_have_a_deal() {
    let (_, u, _) = read("Twenty, and we have a deal.", &topic(Concept::Spear));
    assert_eq!(content(u).coins, Some(20));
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
    assert!(matches!(u.act, Act::Promise | Act::Accept | Act::Request | Act::Offer), "{:?}", u.act);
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

/// "Trade" as a swap of goods for goods has no concept in the legend (`Sell` and `Buy` are one-way); the word is unknown.
#[test]
#[ignore = "L2: needs a legend concept for a swap (touches the MCL legend); not added"]
fn trade_would_you_trade_a_knife_for_the_coat() {
    let (a, u, _) = read("Would you trade a knife for the coat?", &cx());
    assert!(a.unknown.is_empty(), "{:?}", a.unknown);
    assert!(matches!(u.act, Act::AskIf | Act::Request), "{:?}", u.act);
    let k = content(u);
    assert_eq!(concept_of(&k.thing), Some(Concept::Knife));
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
    assert!(matches!(u.act, Act::Exclaim | Act::Refuse), "{:?}", u.act);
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
    assert_eq!(u.act, Act::AskIf);
    assert!(matches!(content(u).pred, Concept::Look | Concept::Need | Concept::Want | Concept::Find));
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
    assert!(matches!(u.act, Act::Promise | Act::Offer | Act::Propose), "{:?}", u.act);
    let k = content(u);
    assert_eq!((k.pred, k.agent.clone(), k.patient.clone(), k.coins), (Concept::Pay, Arg::Speaker, Arg::Addressee, Some(12)));
}

/// The first sentence of the keeper's offer ("Three sacks from the mill.") is a bare fragment: the reader does not
/// turn a thing with a place into a job. Said by `phrase::say_work`, not typed by the player.
#[test]
#[ignore = "keeper line: said by phrase::say_work (L2); a bare 'three sacks from the mill' is no sentence the player types"]
fn work_three_sacks_from_the_mill() {
    let (a, u, _) = read("Three sacks from the mill. I'll pay you twelve coins.", &cx());
    assert!(a.unknown.is_empty(), "{:?}", a.unknown);
    assert_eq!(content(u).qty, Some(3));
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
    assert_eq!((k.pred, k.agent.clone(), k.thing.clone()), (Concept::Find, Arg::Speaker, Arg::Third(0)));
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

#[test]
#[ignore = "audit: no duration question in the reader (service orders, next round)"]
fn service_how_long_will_it_take() {
    let (_, u, _) = read("How long will it take?", &topic(Concept::Spear));
    assert!(matches!(u.act, Act::AskWh(_)), "{:?}", u.act);
}

#[test]
fn service_come_back_tomorrow_afternoon() {
    let (a, u, _) = read("Come back tomorrow afternoon.", &cx());
    assert!(a.unknown.is_empty(), "{:?}", a.unknown);
    assert!(matches!(u.act, Act::Request | Act::Offer), "{:?}", u.act);
    let k = content(u);
    assert_eq!((k.pred, k.time), (Concept::Come, Time::Tomorrow));
}
