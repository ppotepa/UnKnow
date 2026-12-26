use super::*;
use crate::english::say::{Np, Say};
use crate::english::{Act, Concept, Engine, LanguageContext, LanguageEngine};

/// The acts and events the reader's readings carry, best first.
fn read(text: &str) -> Vec<(Act, Option<Concept>)> {
    let cx = LanguageContext::everything();
    Engine.analyze(text, &cx).readings.iter().map(|r| (r.utt.act, r.utt.content.as_ref().map(|c| c.pred))).collect()
}

#[test]
fn the_leads_are_worded_as_the_town_says_them() {
    assert_eq!(asked_before(Asked::AsSaid, "I don't know.", 0), "As I said, I don't know.");
    assert_eq!(asked_before(Asked::AsSaid, "The bread costs 2 coins.", 0), "As I said, the bread costs 2 coins.");
    assert_eq!(asked_before(Asked::Yesterday, "I don't know.", 0), "You asked me that yesterday. I don't know.");
    assert_eq!(asked_before(Asked::Before, "I don't know.", 0), "You asked me that the other day. I don't know.");
    assert_eq!(asked_before(Asked::AsSaid, "The bread costs 2 coins.", 1), "As I told you, the bread costs 2 coins.");
    assert_eq!(asked_before(Asked::AsSaid, "The bread costs 2 coins.", 2), "I told you already: the bread costs 2 coins.");
    assert_eq!(asked_before(Asked::LikeSaid, "The bread costs 2 coins.", 1), "As you heard, the bread costs 2 coins.");
    assert_eq!(greeting_known(Known::Again, None, 0), "You again.");
    assert_eq!(greeting_known(Known::Soon, Some("Ada"), 0), "Back so soon?");
    assert_eq!(greeting_known(Known::Warm, Some("Ada"), 0), "Good to see you again, Ada.");
    assert_eq!(greeting_known(Known::Warm, None, 0), "Good to see you again.");
    assert_eq!(greeting_known(Known::Warm, Some("Ada"), 1), "Welcome back, Ada.");
    assert_eq!(greeting_known(Known::Soon, None, 2), "So we meet again.");
    // Every wording of every state is worded, and the wordings of one state differ.
    for how in [Known::Again, Known::Soon, Known::Warm] {
        let words: Vec<String> = (0..12).map(|v| greeting_known(how, Some("Ada"), v)).collect();
        assert!(words.iter().all(|w| !w.is_empty()));
        assert!(words.iter().any(|w| *w != words[0]), "{how:?} has one wording only");
        assert!((0..12).all(|v| greeting_known(how, None, v) == greeting_known(how, None, v % 3)));
    }
}

/// What the reader (not touched by this packet) makes of the lead-ins: never another event than the line's own.
/// It reads a line with "Yes," or "Well," before it and the sentence form, but not yet "As I said," (no reading at
/// all, not a wrong one): the gap is the reader's.
#[test]
fn a_line_with_a_lead_in_is_never_read_as_another_event() {
    let plain = read("The bread costs 2 coins.");
    assert_eq!(plain.first().copied(), Some((Act::Assert, Some(Concept::Cost))));
    for how in [Asked::AsSaid, Asked::LikeSaid, Asked::Yesterday, Asked::Before] {
        for v in 0..12 {
            let said = asked_before(how, "The bread costs 2 coins.", v);
            let got = read(&said);
            assert!(got.is_empty() || got.contains(&(Act::Assert, Some(Concept::Cost))), "{said:?} is read as {got:?}");
        }
    }
    // The greeting of one who has met the other before is read as a greeting, or not at all.
    for v in 0..12 {
        for t in [greeting_known(Known::Warm, None, v), greeting_known(Known::Warm, Some("Ada"), v)] {
            assert_eq!(read(&t).first().map(|r| r.0), Some(Act::Greet), "{t:?}");
        }
        for how in [Known::Again, Known::Soon] {
            let t = greeting_known(how, None, v);
            assert!(read(&t).iter().all(|r| r.0 == Act::Greet), "{t:?} is read as {:?}", read(&t));
        }
    }
}

#[test]
fn a_promise_is_recalled_from_the_line_the_composer_words_for_it_and_read_back() {
    let cx = LanguageContext::everything();
    let plan = Say::new(Act::Promise, Concept::Bring).agent(Np::Speaker).thing(Np::Bare(Concept::Bread)).plan();
    let said = Engine.realize(&plan, &cx).text;
    assert_eq!(said, "I will bring bread.");
    let you = promise_recalled(true, &said).unwrap();
    assert_eq!(you, "You said you would bring bread.");
    assert_eq!(read(&you).first().copied(), Some((Act::Assert, Some(Concept::Bring))));
    assert_eq!(promise_recalled(false, &said).unwrap(), "I said I would bring bread.");
    // the contracted promise is the same promise
    assert_eq!(promise_recalled(true, "I'll bring bread.").unwrap(), "You said you would bring bread.");
    assert_eq!(promise_recalled(true, "Thanks."), None);
}

#[test]
fn the_lines_of_a_turn_are_read_back_as_no_other_event() {
    assert_eq!(afterthought("I have 5 loaves."), "Oh, and I have 5 loaves.");
    assert_eq!(returned("Do you want bread?", Some(Concept::Bread)), "Anyway, about the bread, do you want bread?");
    assert_eq!(returned("What do you need?", None), "Anyway, what do you need?");
    assert_eq!(leaving(Leaving::Work), "I should get back to work.");
    assert_eq!(leaving(Leaving::Bored), "Excuse me, I have other things to do.");
    assert_eq!(leaving(Leaving::Busy), "I am busy right now.");
    for t in [prompt().to_string(), closing().to_string(), woken().to_string(), afterthought("I have 5 loaves."), returned("Do you want bread?", Some(Concept::Bread))] {
        let got = read(&t);
        assert!(got.iter().all(|r| !matches!(r.0, Act::Greet | Act::Promise)), "{t:?} is read as {got:?}");
    }
    for w in [Leaving::Work, Leaving::Hunger, Leaving::Late, Leaving::Grudge, Leaving::Bored, Leaving::Busy] {
        let got = read(leaving(w));
        assert!(got.iter().all(|r| !matches!(r.0, Act::Greet | Act::Promise)), "{w:?} is read as {got:?}");
    }
    assert_eq!(read("I have 5 loaves.").first().map(|r| r.1), Some(Some(Concept::Have)));
    assert_eq!(read(&afterthought("I have 5 loaves.")).first().map(|r| r.1), Some(Some(Concept::Have)));
}

#[test]
fn a_recall_is_worded_by_how_sure_and_how_long_ago() {
    assert_eq!(when_said(5, 600, 5, 590, 90), "a moment ago");
    assert_eq!(when_said(5, 900, 5, 540, 90), "this morning");
    assert_eq!(when_said(5, 900, 5, 540, 30), "earlier today");
    assert_eq!(when_said(5, 900, 4, 1140, 90), "yesterday evening");
    assert_eq!(when_said(5, 900, 4, 1140, 30), "yesterday");
    assert_eq!(when_said(5, 900, 3, 600, 90), "two days ago");
    assert_eq!(when_said(5, 900, 3, 600, 30), "the other day");
    assert_eq!(when_said(12, 900, 3, 600, 90), "last week");
    assert_eq!(when_said(40, 900, 3, 600, 90), "a while ago");
    assert_eq!(recalled(Recall::Sure, "this morning", None), "Yes, this morning.");
    assert_eq!(recalled(Recall::Sure, "this morning", Some("two loaves for 4 coins.")), "Yes, this morning. Two loaves for 4 coins.");
    assert_eq!(recalled(Recall::Think, "yesterday", None), "I think so, yesterday.");
    assert_eq!(recalled(Recall::Unsure, "yesterday", None), "Maybe. I'm not sure.");
    assert_eq!(recalled(Recall::No, "", None), "No, I don't think so.");
    assert_eq!(recalled(Recall::Nothing, "", None), "I don't remember that.");
    assert_eq!(recalled_when(Recall::Sure, "this morning"), "This morning.");
    assert_eq!(recalled_when(Recall::Think, "yesterday"), "I think it was yesterday.");
    assert_eq!(recalled_when(Recall::Nothing, ""), "I don't remember.");
}

#[test]
fn where_who_confirm_and_how_often_are_worded() {
    assert_eq!(recalled_where(Recall::Sure, "the well", "this morning"), "At the well, this morning.");
    assert_eq!(recalled_where(Recall::Think, "Market Square", "yesterday"), "I think it was at Market Square, yesterday.");
    let n = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert_eq!(recalled_who(Recall::Sure, &n(&["Alta Garr"]), "this morning"), "Alta Garr, this morning.");
    assert_eq!(recalled_who(Recall::Sure, &n(&["Alta", "Kana"]), "this morning"), "Alta and Kana, this morning.");
    assert_eq!(recalled_who(Recall::Sure, &n(&["Alta", "Kana", "Wis"]), ""), "Alta, Kana and Wis.");
    assert_eq!(recalled_who(Recall::Think, &n(&["Alta", "Kana", "Wis", "Gad", "Fas"]), "today"), "I think Alta, Kana, Wis and two others, today.");
    assert_eq!(recalled_who(Recall::Sure, &[], "today"), "Nobody that I remember.");
    assert_eq!(confirmed(Recall::Sure), "Yes, I remember.");
    assert_eq!(confirmed(Recall::Nothing), "Did I? I don't remember that.");
    assert_eq!(frequency(7, 7), "every day");
    assert_eq!(frequency(5, 7), "most days");
    assert_eq!(frequency(2, 7), "now and then");
    assert_eq!(often_said(false, 7, 7), "You come here every day.");
    assert_eq!(often_said(true, 5, 7), "Yes, most days.");
    assert_eq!(often_said(true, 2, 7), "Now and then.");
    assert_eq!(often_said(true, 0, 7), "This is the first time I've seen you here.");
    assert_eq!(often_said(false, 1, 7), "Once before, I think.");
}

#[test]
fn an_opener_keeps_i_and_a_name() {
    for line in ["I see.", "I'm well.", "I'll come.", "I'd rather not.", "Kana Brantham needs help."] {
        assert_eq!(lower_first(line), line);
        assert_eq!(afterthought(line), format!("Oh, and {line}"));
    }
    assert_eq!(lower_first("The bread is ready."), "the bread is ready.");
}

