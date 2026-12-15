//! The lines of a trade for grain, read for their meaning (packet F2).

use super::*;

fn best(line: &str, cx: &LanguageContext) -> (Analysis, Utterance) {
    let a = Engine.analyze(line, cx);
    let u = a.readings.first().unwrap_or_else(|| panic!("no reading for {line:?}")).utt.clone();
    (a, u)
}

fn thing(c: Concept) -> Arg {
    Arg::Thing { concept: c, det: Det::Bare, referent: None }
}

fn topic(c: Concept) -> LanguageContext {
    let mut cx = LanguageContext::everything();
    cx.referents.push(Referent { id: 7, concept: c, person: false, name: None });
    cx
}

fn item_of(c: &Content) -> Option<(Concept, Option<u32>)> {
    match &c.thing {
        Arg::Thing { concept, referent, .. } => Some((*concept, *referent)),
        _ => None,
    }
}

fn plan(act: Act, c: Content) -> SpeechPlan {
    SpeechPlan {
        utt: Utterance { act, content: Some(c), cue: None },
        certainty: Certainty::Sure,
        register: Register::Plain,
        emoji: false,
    }
}

#[test]
fn t22_flour_then_how_much_resolves_item_and_price() {
    let cx = LanguageContext::everything();
    let (_, first) = best("Do you have flour?", &cx);
    assert_eq!(first.act, Act::AskIf);
    let c = first.content.clone().unwrap();
    assert_eq!((c.pred, c.agent.clone(), c.neg), (Concept::Have, Arg::Addressee, false));
    assert_eq!(item_of(&c).map(|x| x.0), Some(Concept::Wheat));
    // by the topic list
    let cx = topic(Concept::Wheat);
    let (a, u) = best("How much is it?", &cx);
    assert_eq!(u.act, Act::AskWh(Wh::HowMuch));
    let k = u.content.unwrap();
    assert_eq!(k.pred, Concept::Cost);
    assert_eq!(item_of(&k), Some((Concept::Wheat, Some(7))));
    assert_eq!(repair(&a, &[]), None);
    // by the last line alone
    let mut cx = LanguageContext::everything();
    cx.last = Some(first);
    let (_, u) = best("How much is it?", &cx);
    assert_eq!(item_of(&u.content.unwrap()).map(|x| x.0), Some(Concept::Wheat));
    // a stock quantity question
    let (_, u) = best("How much flour do you have?", &LanguageContext::everything());
    assert_eq!(u.act, Act::AskWh(Wh::HowMuch));
    let k = u.content.unwrap();
    assert_eq!((k.pred, k.agent.clone()), (Concept::Have, Arg::Addressee));
    assert_eq!(item_of(&k).map(|x| x.0), Some(Concept::Wheat));
}

#[test]
fn t23_follow_up_after_bread_means_bread() {
    let cx = topic(Concept::Bread);
    for line in ["How much is it?", "How much is that?"] {
        let (_, u) = best(line, &cx);
        assert_eq!(u.act, Act::AskWh(Wh::HowMuch), "{line}");
        assert_eq!(item_of(&u.content.unwrap()), Some((Concept::Bread, Some(7))), "{line}");
    }
    let (_, u) = best("I'll take it", &cx);
    let k = u.content.unwrap();
    assert_eq!(k.pred, Concept::Take);
    assert_eq!(item_of(&k), Some((Concept::Bread, Some(7))));
}

#[test]
fn t24_unknown_word_asks_for_repair() {
    let cx = LanguageContext::everything();
    let line = "Do you have zorbleberries?";
    let (a, u) = best(line, &cx);
    assert_eq!(u.act, Act::AskIf);
    let k = u.content.unwrap();
    assert_eq!(k.thing, Arg::Unknown, "no item is invented");
    assert_eq!(a.unknown, vec![(12, 25)]);
    let r = repair(&a, &[]).expect("repair");
    assert_eq!(r, Repair::UnknownWord((12, 25)));
    assert_eq!(repair_question(&r, line), "What is a zorbleberry?");
    // no topic: the pronoun stays unresolved
    let (a, u) = best("Give me that", &cx);
    assert_eq!(u.act, Act::Request);
    assert_eq!(u.content.as_ref().unwrap().thing, Arg::Third(2));
    assert_eq!(repair(&a, &[]), Some(Repair::UnresolvedReferent));
    // with a topic it is resolved and nothing is asked
    let (a, _) = best("Give me that", &topic(Concept::Bread));
    assert_eq!(repair(&a, &[]), None);
}

#[test]
fn t31_negation_question_desire_are_kept_apart() {
    let cx = LanguageContext::everything();
    let (_, no) = best("I don't want bread", &cx);
    let (_, ask) = best("Do you have bread?", &cx);
    let (_, want) = best("I want bread", &cx);
    let n = no.content.clone().unwrap();
    let a = ask.content.clone().unwrap();
    let w = want.content.clone().unwrap();
    assert_eq!((no.act, n.pred, n.neg, n.agent.clone()), (Act::Assert, Concept::Want, true, Arg::Speaker));
    assert_eq!((ask.act, a.pred, a.neg, a.agent.clone()), (Act::AskIf, Concept::Have, false, Arg::Addressee));
    assert_eq!((want.act, w.pred, w.neg, w.agent.clone()), (Act::Assert, Concept::Want, false, Arg::Speaker));
    for c in [&n, &a, &w] {
        assert_eq!(item_of(c).map(|x| x.0), Some(Concept::Bread));
        assert!(!matches!(c.pred, Concept::Buy | Concept::Take | Concept::Give | Concept::Pay | Concept::Sell));
    }
    for u in [&no, &ask, &want] {
        assert!(!matches!(u.act, Act::Promise | Act::Offer | Act::Accept | Act::Request));
    }
    assert_ne!(no, want);
    assert_ne!(ask, want);
}

#[test]
fn t32_two_offers_and_ambiguous_yes_asks_which() {
    let cx = LanguageContext::everything();
    let offers = [
        OpenOffer { id: 1, item: Concept::Wheat, qty: 2, coins: 6 },
        OpenOffer { id: 2, item: Concept::Bread, qty: 1, coins: 3 },
    ];
    for line in ["Yes", "OK, deal", "Yes."] {
        let (a, u) = best(line, &cx);
        assert_eq!(u.act, Act::Accept, "{line}");
        assert_eq!(repair(&a, &offers), Some(Repair::WhichOffer(vec![1, 2])), "{line}");
        assert_eq!(accepted_offer(&a, &offers), None, "{line}");
        assert_eq!(repair_question(&repair(&a, &offers).unwrap(), line), "Which one do you mean?");
    }
    // with one open offer the yes takes it; with none, nothing
    let (a, _) = best("OK, deal", &cx);
    assert_eq!(accepted_offer(&a, &offers[..1]), Some(1));
    assert_eq!(repair(&a, &offers[..1]), None);
    assert_eq!(accepted_offer(&a, &[]), None);
}

#[test]
fn quantities_prices_and_counter_offers_carry_numbers() {
    let cx = LanguageContext::everything();
    let (_, u) = best("I'll give you 3 coins for 2", &cx);
    let k = u.content.unwrap();
    assert_eq!((k.pred, k.agent, k.patient, k.coins, k.qty), (Concept::Give, Arg::Speaker, Arg::Addressee, Some(3), Some(2)));

    let (_, u) = best("Two loaves for five coins?", &cx);
    assert_eq!(u.act, Act::Offer);
    let k = u.content.unwrap();
    assert_eq!((k.qty, k.coins, item_of(&k).map(|x| x.0)), (Some(2), Some(5), Some(Concept::Bread)));

    // "too much" refuses the price of what was spoken of
    let (_, u) = best("too much", &topic(Concept::Bread));
    assert_eq!(u.act, Act::Refuse);
    let k = u.content.unwrap();
    assert_eq!((k.pred, k.neg, k.coins), (Concept::Buy, false, None));
    assert_eq!(item_of(&k), Some((Concept::Bread, Some(7))));
    let (_, v) = best("That is too expensive", &topic(Concept::Bread));
    assert_eq!(v.act, Act::Refuse);

    // "how about four" is a counter-offer in coins
    for (line, n) in [("how about four", 4), ("How about 4 coins?", 4), ("what about five coins for it", 5)] {
        let (_, u) = best(line, &topic(Concept::Bread));
        assert_eq!(u.act, Act::Propose, "{line}");
        let k = u.content.unwrap();
        assert_eq!((k.pred, k.agent.clone(), k.coins), (Concept::Pay, Arg::Speaker, Some(n)), "{line}");
        assert_eq!(item_of(&k), Some((Concept::Bread, Some(7))), "{line}");
    }
    // a time question after "how about" is not a price
    let (_, u) = best("What about tomorrow?", &cx);
    assert_eq!(u.content.unwrap().coins, None);
}

#[test]
fn the_realizer_says_the_trade_lines_and_they_read_back_the_same() {
    let cx = LanguageContext::everything();
    let back = |p: &SpeechPlan| {
        let r = Engine.realize(p, &cx);
        assert!(r.lost.is_empty(), "{:?}", r);
        let (_, u) = best(&r.text, &cx);
        (r.text, u)
    };
    let mut have = Content::new(Concept::Have);
    have.agent = Arg::Speaker;
    have.thing = thing(Concept::Wheat);
    have.neg = true;
    let p = plan(Act::Assert, have);
    let (_, u) = back(&p);
    assert_eq!(u.content, p.utt.content);
    // the shorter wording reads as the same thing
    let (_, u) = best("I have no wheat.", &cx);
    assert_eq!(u.content, p.utt.content);
    assert_eq!(u.act, Act::Assert);

    let mut need = Content::new(Concept::Need);
    need.agent = Arg::Speaker;
    need.thing = thing(Concept::Wheat);
    let p = plan(Act::Assert, need);
    assert_eq!(back(&p).1, p.utt);

    let mut sell = Content::new(Concept::Sell);
    sell.agent = Arg::Speaker;
    sell.patient = Arg::Addressee;
    sell.qty = Some(2);
    sell.coins = Some(6);
    let p = plan(Act::Offer, sell);
    let (text, u) = back(&p);
    assert_eq!(u, p.utt, "{text}");
    let (_, v) = best("I can sell you two for six coins.", &cx);
    assert_eq!(v, p.utt);

    let mut which = Content::new(Concept::Be);
    which.thing = Arg::Asked;
    let p = plan(Act::Clarify, which);
    let (text, u) = back(&p);
    assert_eq!(text, "Which one do you mean?");
    assert_eq!(u, p.utt);

    // an unknown word comes back as a question about it
    let line = "Do you have zorbleberries?";
    let a = Engine.analyze(line, &cx);
    let q = repair_question(&repair(&a, &[]).unwrap(), line);
    let (qa, u) = best(&q, &cx);
    assert_eq!(u.act, Act::AskWh(Wh::What));
    assert_eq!(u.content.unwrap().agent, Arg::Unknown);
    assert_eq!(qa.unknown.len(), 1);
}

fn say_plan(act: Act, c: Option<Content>, reg: Register, cx: &LanguageContext) -> String {
    let mut p = plan(act, c.clone().unwrap_or_else(|| Content::new(Concept::Be)));
    p.utt.content = c;
    p.register = reg;
    Engine.realize(&p, cx).text
}

#[test]
fn f6_grain_is_counted_in_measures_and_round_trips() {
    let cx = LanguageContext::everything();
    let mut k = Content::new(Concept::Cost);
    k.thing = Arg::Thing { concept: Concept::Wheat, det: Det::The, referent: None };
    k.qty = Some(2);
    k.coins = Some(6);
    let text = say_plan(Act::Assert, Some(k), Register::Plain, &cx);
    assert_eq!(text, "The two measures of wheat cost 6 coins.");
    let (_, u) = best(&text, &cx);
    let c = u.content.unwrap();
    assert_eq!((c.pred, c.qty, c.coins), (Concept::Cost, Some(2), Some(6)));
    assert_eq!(item_of(&c).map(|x| x.0), Some(Concept::Wheat));
    // wood keeps its pieces
    let mut w = Content::new(Concept::Have);
    w.agent = Arg::Speaker;
    w.thing = thing(Concept::Wood);
    w.qty = Some(2);
    assert!(say_plan(Act::Assert, Some(w), Register::Plain, &cx).contains("pieces of wood"));
}

#[test]
fn f6_seller_closes_the_deal_and_buyer_says_yes_with_a_comma() {
    let cx = LanguageContext::everything();
    assert_eq!(say_plan(Act::Accept, None, Register::Warm, &cx), "Yes, gladly.");
    let (_, u) = best("Yes, gladly.", &cx);
    assert_eq!(u.act, Act::Accept);
    let mut k = Content::new(Concept::Sell);
    k.agent = Arg::Speaker;
    k.thing = thing(Concept::Wheat);
    for (reg, want) in [(Register::Warm, "Here you are."), (Register::Plain, "Done.")] {
        let t = say_plan(Act::Accept, Some(k.clone()), reg, &cx);
        assert_eq!(t, want);
        assert_eq!(best(&t, &cx).1.act, Act::Accept);
    }
}

#[test]
fn f6_refusing_a_price_reads_too_much() {
    let cx = topic(Concept::Wheat);
    let mut k = Content::new(Concept::Buy);
    k.agent = Arg::Speaker;
    k.thing = thing(Concept::Wheat);
    let t = say_plan(Act::Refuse, Some(k), Register::Plain, &cx);
    assert_eq!(t, "That is too much.");
    let (_, u) = best(&t, &cx);
    assert_eq!(u.act, Act::Refuse);
    assert_eq!(u.content.unwrap().pred, Concept::Buy);
}
