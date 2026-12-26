//! One test for each habit of wording, each with the neighbour it must leave alone.

use super::constructions::{say_in, say_set, Who};
use super::*;
use crate::english::compose::Style;
use crate::mcl::{Ent, Message};

fn message(act: &str, sure: &str, body: &str) -> Message {
    let text = format!("mcl1 {act} sp:speaker ad:addressee c:{sure} s:None | {body}");
    Message::parse(&text).unwrap_or_else(|e| panic!("{text}: {e:?}"))
}

fn said(act: &str, sure: &str, body: &str) -> String {
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &|_| None, name: &|_| None };
    let m = message(act, sure, body);
    say_in(&m, &who, Style { contract: false }, Register::Plain).unwrap_or_else(|g| panic!("{body}: {g:?}"))
}

fn composed(plan: &SpeechPlan) -> String {
    realize::composed(plan, &LanguageContext::everything(), Default::default()).unwrap_or_else(|g| panic!("{g:?}"))
}

#[test]
fn a_habit_of_hedging_leaves_a_dont_know_plain() {
    let mut set = crate::voice::Setting::default();
    set.idiom.hedge = 1;
    let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &|_| None, name: &|_| None };
    let body = "n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Town given | n2 En D Safe";
    let line = |sure| say_set(&message("Assert", sure, body), &who, Style { contract: false }, Register::Plain, &set).unwrap_or_else(|g| panic!("{g:?}"));
    assert!(line("DontKnow").starts_with("I do not know if"), "{}", line("DontKnow"));
    assert!(line("Think").starts_with("I believe"), "{}", line("Think"));
}

#[test]
fn a_spouse_is_a_state_and_a_proper_name_stays_bare() {
    assert_eq!(said("Assert", "Sure", "n0 Ev Have agent:n1 theme:n2 t:now a:state | n1 En speaker | n2 En D Spouse"), "I am married.");
    for place in ["Sarner Goods", "The Ember Plow"] {
        let body = format!("n0 Ev Live agent:n1 place:n2 t:now a:state | n1 En speaker | n2 En name:0 | names {place}");
        let who = Who { speaker: &Ent::Speaker, addressee: &Ent::Addressee, sex: &|_| None, name: &|_| None };
        let line = say_in(&message("Assert", "Sure", &body), &who, Style { contract: false }, Register::Plain).unwrap_or_else(|g| panic!("{g:?}"));
        assert!(line.contains(&format!(" {place}.")) && !line.contains(&format!("the {place}")), "{line}");
    }
}

#[test]
fn the_reporter_is_a_pronoun_inside_the_report_and_another_is_not() {
    let report = |other: u8| said("Assert", "Sure", &format!("n0 Op Says n1 n2 | n1 En name:0 | n2 Ev Aid agent:n3 recipient:n4 t:past | n3 En name:1 | n4 En name:{other} | names Fana,Vad,Mira"));
    assert!(report(0).ends_with("Vad helped them."), "{}", report(0));
    assert!(report(2).ends_with("Vad helped Mira."), "{}", report(2));
}

#[test]
fn which_one_is_asked_of_a_thing_and_a_kind_of_its_own_word() {
    assert_eq!(composed(&say::which_item(Register::Plain)), "Which one do you mean?");
    assert_eq!(composed(&say::which_of(Concept::Job, Register::Plain)), "Which job do you mean?");
    assert_eq!(composed(&say::which_of(Concept::Place, Register::Plain)), "Which place do you mean?");
}

#[test]
fn yes_of_course_has_its_comma() {
    let line = composed(&say::Say::bare(Act::Accept).register(Register::Polite).plan());
    assert_eq!(line, "Yes, of course.");
}

#[test]
fn a_refusal_with_a_reason_cannot_and_one_without_will_not() {
    let why = said("Refuse", "Sure", "n0 Op Because n1 n3 | n1 Ev Come agent:n2 t:fut | n2 En speaker | n3 Ev Labour agent:n2 t:now");
    assert!(why.contains("cannot come because") || why.contains("can't come because"), "{why}");
    let bare = said("Refuse", "Sure", "n0 Ev Lend agent:n1 theme:n2 t:fut | n1 En speaker | n2 En D Coin");
    assert!(bare.contains("will not") || bare.contains("won't"), "{bare}");
}

#[test]
fn a_span_of_two_words_is_not_said_back_and_one_word_is() {
    let line = "My leg hurts.";
    let span = crate::plan::Clarification::Word { start: 3, end: 12, class_only: false };
    let words = super::clarify::wording(line, span, crate::plan::ClarificationStyle::Standard).map(|w| w.text);
    assert_eq!(words.as_deref(), Some("What do you mean?"));
    assert_eq!(super::clarify::word_question("Can you make it cheaper?", (16, 23), "cheaper"), "What do you mean, cheaper?");
}

#[test]
fn quote_detail_words_distinguish_the_lot_from_each_item() {
    use crate::{acts::Act, asked::QuoteAsk, response::Response};
    for (scope, qty, coins, words) in [
        (QuoteAsk::Total, 2, 4, "That's 4 coins for 2."),
        (QuoteAsk::Unit, 2, 2, "That's 2 coins each for these 2."),
        (QuoteAsk::Unit, 1, 1, "That's 1 coin for one."),
        (QuoteAsk::Unit, 2, 1, "That's 1 coin each for these 2."),
        (QuoteAsk::Quantity, 2, 4, "That's for 2, at 4 coins in all."),
        (QuoteAsk::Total, 2, 5, "That's 5 coins for 2."),
    ] {
        let detail = Response::QuoteDetail { scope, qty, coins };
        assert_eq!(detail.act(), Act::Assert);
        assert_eq!(detail.words(), words);
    }
}

#[test]
fn a_ware_bid_on_is_plural_when_it_can_be_counted() {
    let no_bid = |item| crate::response::Response::NoBid { item, question: Act::Offer, lot: false }.words();
    assert_eq!(no_bid(Concept::Bread), "Thanks, but I'm not looking to buy bread.");
    assert_eq!(no_bid(Concept::Axe), "Thanks, but I'm not looking to buy axes.");
}

#[test]
fn what_frightens_and_who_attacked() {
    let asks = |verb, tense| said("AskWh", "DontKnow", &format!("n0 Ev {verb} agent:n1 patient:n2 t:{tense} | n1 En asked | n2 En addressee"));
    assert_eq!(asks("Frighten", "now"), "What do you fear?");
    assert_eq!(asks("Attack", "past"), "Who attacked you?");
}

#[test]
fn one_does_not_think_that_one_knows() {
    let known = said("Assert", "Think", "n0 Ev Know agent:n1 topic:n2 t:now a:state | n1 En speaker | n2 En name:0 | names Alta Garr");
    assert_eq!(known, "I know Alta Garr.");
    let believed = said("Assert", "Think", "n0 Ev Be theme:n1 quality:n2 t:now a:state | n1 En D Town given | n2 En D Safe");
    assert!(believed.starts_with("I think"), "{believed}");
}

#[test]
fn one_is_told_about_a_thing_and_the_hearer_comes_first() {
    let told = |thing: &str| said("Assert", "Sure", &format!("n0 Ev Tell agent:n1 recipient:n2 topic:n3 t:past | n1 En name:0 | n2 En speaker | n3 En D {thing} | names Fana"));
    assert_eq!(told("Thing given"), "Fana told me about the thing.");
    assert_eq!(told("Thing"), "Fana told me about something.");
    let unsaid = said("Assert", "Sure", "n0 Ev Say agent:n1 topic:n2 t:past | n1 En speaker | n2 En D Thing");
    assert!(!unsaid.contains("about"), "{unsaid}");
}

#[test]
fn a_refusal_of_will_and_of_a_request_keep_their_words() {
    let refusal = |deed: &str, why: &str| said("Refuse", "Sure", &format!("n0 Op Because n1 n3 | n1 Ev {deed} agent:n2 t:fut | n2 En speaker | {why}"));
    let will = refusal("Come", "n3 Op Not n4 | n4 Ev Be theme:n2 quality:n5 t:now a:state | n5 En D Hungry");
    assert!(will.contains("will not come") || will.contains("won't come"), "{will}");
    let asked = refusal("Aid", "n3 Ev Labour agent:n2 t:now");
    assert!(asked.contains("help because") && !asked.contains("anyone"), "{asked}");
    let general = said("Assert", "Sure", "n0 Op Not n1 | n1 Ev Aid agent:n2 t:now | n2 En speaker");
    assert_eq!(general, "I do not help anyone.");
}

#[test]
fn an_asked_subject_keeps_the_order_of_a_question() {
    let unknown = |body: &str| said("Assert", "DontKnow", &format!("n0 Op Not n1 | n1 Op Knows n2 n3 | n2 En speaker | n3 Op AsksFor.theme n2 n4 | {body}"));
    let at = unknown("n4 Ev Be theme:n5 place:n6 t:now a:state | n5 En unknown | n6 En D Inn given");
    assert!(at.ends_with("what is at the inn."), "{at}");
    let who = unknown("n4 Ev Be theme:n5 quality:n6 t:now a:state | n5 En unknown | n6 En D Miller given");
    assert!(who.ends_with("the miller is."), "{who}");
}

#[test]
fn what_is_next_to_a_thing_is_asked_and_whether_it_is_near_is_another_question() {
    let cx = LanguageContext::everything();
    let read = |line: &str| Engine.analyze(line, &cx).readings.first().map(|r| r.utt.clone()).unwrap_or_else(|| panic!("{line}"));
    for line in ["What is next to the well?", "What's next to the well?"] {
        assert!(matches!(read(line).act, Act::AskWh(_)), "{line}: {:?}", read(line).act);
        // the town replaces the message by the form's own for "near", which asks whether the thing named is near
        let forms: Vec<_> = super::dialogue::candidates(line).into_iter().map(|c| c.form).collect();
        assert!(forms.iter().all(|f| *f == super::dialogue::Form::Where), "{line}: {forms:?}");
    }
    assert_eq!(read("Is the well near?").act, Act::AskIf);
}
