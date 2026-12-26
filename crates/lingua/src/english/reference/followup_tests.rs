//! Follow-ups (#220): "And you?", a bare "Why?" and "it" after news go back to what the talk holds.

use super::*;

fn said(line: &str) -> Utterance {
    let a = Engine.analyze(line, &LanguageContext::everything());
    a.readings.first().unwrap_or_else(|| panic!("{line}: no reading")).utt.clone()
}

#[test]
fn and_you_goes_back_to_the_kept_question_of_the_one_who_speaks() {
    let mut cx = LanguageContext::everything();
    note(&mut cx.mentions, &said("Where do you live?"));
    cx.last = Some(said("I live at the inn."));
    let a = Engine.analyze("And you?", &cx);
    let r = a.readings.first().expect("read");
    assert_eq!(r.utt.act, Act::AskWh(Wh::Where), "{a:?}");
}

#[test]
fn a_bare_why_asks_the_reason_of_the_claim_and_of_a_refusal_why_not() {
    let mut cx = LanguageContext::everything();
    cx.last = Some(said("I work at the inn."));
    let a = Engine.analyze("Why?", &cx);
    let r = a.readings.first().expect("read");
    assert_eq!(r.utt.act, Act::AskWh(Wh::Why));
    let c = r.utt.content.as_ref().expect("the claim");
    assert_eq!((c.pred, &c.agent), (Concept::WorkV, &Arg::Addressee), "why that is so, not why one refuses");
}

#[test]
fn it_after_news_is_what_was_told_and_no_thing_of_the_list() {
    let mut cx = LanguageContext::everything();
    note(&mut cx.mentions, &said("I have bread."));
    note(&mut cx.mentions, &said("I have a lantern."));
    let news = said("A boar attacked the smith.");
    note(&mut cx.mentions, &news);
    cx.last = Some(news);
    let a = Engine.analyze("Did you see it?", &cx);
    assert!(!a.ambiguous_ref, "{a:?}");
    let c = a.readings[0].utt.content.as_ref().expect("a content");
    assert_eq!(c.thing, Arg::Third(2), "no thing of the list is put for it: {a:?}");
}
