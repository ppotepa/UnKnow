//! Tests of reference to the context (packet 5L5): a two- or three-turn exchange for each kind of
//! reference, with a context built by hand, and the follow-up set of the corpus.
use super::b2c1::{act_matches, Line, DEV};
use super::reference::{note, Kind};
use super::*;

fn say(act: Act, c: Content) -> Utterance {
    Utterance { act, content: Some(c), cue: None }
}

fn thing(c: Concept, id: u32) -> Arg {
    Arg::Thing { concept: c, det: Det::The, referent: Some(id) }
}

/// "The <thing> costs <coins> coins."
fn price(c: Concept, id: u32, coins: u32) -> Utterance {
    let mut k = Content::new(Concept::Cost);
    k.thing = thing(c, id);
    k.coins = Some(coins);
    say(Act::Assert, k)
}

/// The context after the turns, each noted as it is said; the last turn is the line before.
fn after(turns: &[Utterance]) -> LanguageContext {
    let mut cx = LanguageContext::everything();
    for t in turns {
        note(&mut cx.mentions, t);
        cx.last = Some(t.clone());
    }
    cx
}

fn refusal(c: Concept) -> Utterance {
    let mut k = Content::new(Concept::Sell);
    k.agent = Arg::Speaker;
    k.thing = Arg::Thing { concept: c, det: Det::The, referent: None };
    say(Act::Refuse, k)
}

fn first(line: &str, cx: &LanguageContext) -> (Utterance, Analysis) {
    let a = Engine.analyze(line, cx);
    (a.readings.first().unwrap_or_else(|| panic!("{line}: no reading")).utt.clone(), a)
}

fn content(u: &Utterance) -> &Content {
    u.content.as_ref().expect("a content")
}

#[test]
fn mentions_are_recorded_newest_first_with_their_price() {
    let cx = after(&[price(Concept::Bread, 1, 3), price(Concept::Axe, 2, 12)]);
    let seen: Vec<_> = cx.mentions.iter().map(|m| (m.kind, m.concept, m.coins)).collect();
    assert_eq!(seen, vec![(Kind::Thing, Concept::Axe, Some(12)), (Kind::Thing, Concept::Bread, Some(3))]);
    // spoken of again, a thing moves to the front and keeps its price
    let mut cx = cx;
    let mut again = Content::new(Concept::Have);
    again.thing = thing(Concept::Bread, 1);
    note(&mut cx.mentions, &say(Act::AskIf, again));
    assert_eq!((cx.mentions[0].concept, cx.mentions[0].coins), (Concept::Bread, Some(3)));
    assert_eq!(cx.mentions.len(), 2);
    // a name is a person, a refusal is kept whole
    let mut k = Content::new(Concept::Know);
    k.agent = Arg::Name("Bram".into());
    note(&mut cx.mentions, &say(Act::Assert, k));
    note(&mut cx.mentions, &refusal(Concept::Axe));
    assert!(cx.mentions.iter().any(|m| m.kind == Kind::Person && m.name.as_deref() == Some("Bram")));
    assert!(cx.mentions.iter().any(|m| m.kind == Kind::Refusal && m.said.is_some()));
}

#[test]
fn and_you_turns_the_last_question_to_the_listener() {
    // "Do you like bread?" ... "Yes." ... "And you?"
    let mut like = Content::new(Concept::Like);
    like.agent = Arg::Addressee;
    like.thing = Arg::Thing { concept: Concept::Bread, det: Det::Bare, referent: None };
    let cx = after(&[say(Act::AskIf, like.clone())]);
    let (u, _) = first("And you?", &cx);
    assert_eq!((u.act, content(&u).clone()), (Act::AskIf, like));
    // a wh question stays a wh question
    let mut do_ = Content::new(Concept::Do);
    do_.agent = Arg::Addressee;
    do_.thing = Arg::Asked;
    let cx = after(&[say(Act::AskWh(Wh::What), do_.clone())]);
    let (u, _) = first("What about you?", &cx);
    assert_eq!((u.act, content(&u).clone()), (Act::AskWh(Wh::What), do_));
    // with no question before it, it asks how the listener is
    let (u, _) = first("And you?", &LanguageContext::everything());
    assert_eq!(u.act, Act::AskWh(Wh::What));
    assert_eq!(content(&u).agent, Arg::Addressee);
}

#[test]
fn why_not_asks_the_reason_of_the_last_refusal() {
    let cx = after(&[refusal(Concept::Bread)]);
    let (u, _) = first("Why not?", &cx);
    assert_eq!(u.act, Act::AskWh(Wh::Why));
    assert_eq!(content(&u).pred, Concept::Sell);
    // a refusal two turns back is still the last one
    let cx = after(&[refusal(Concept::Bread), price(Concept::Axe, 2, 12)]);
    let (u, _) = first("Why not?", &cx);
    assert_eq!((u.act, content(&u).pred), (Act::AskWh(Wh::Why), Concept::Sell));
    // a bare "Why not?" is not an acceptance
    let (u, _) = first("Why not?", &LanguageContext::everything());
    assert_eq!(u.act, Act::AskWh(Wh::Why));
}

#[test]
fn the_cheaper_one_is_picked_from_the_things_mentioned() {
    // "The bread costs 3 coins." "The axe costs 12 coins." "I'll take the cheaper one."
    let cx = after(&[price(Concept::Bread, 1, 3), price(Concept::Axe, 2, 12)]);
    let (u, a) = first("I'll take the cheaper one.", &cx);
    assert_eq!(content(&u).pred, Concept::Take);
    assert_eq!(content(&u).thing, thing(Concept::Bread, 1));
    assert!(!a.ambiguous_ref && repair(&a, &[]).is_none());
    let (u, _) = first("I'll take the more expensive one.", &cx);
    assert_eq!(content(&u).thing, thing(Concept::Axe, 2));
    let (u, _) = first("How much is the cheaper one?", &cx);
    assert_eq!((u.act, content(&u).thing.clone()), (Act::AskWh(Wh::HowMuch), thing(Concept::Bread, 1)));
    let (u, _) = first("I want the cheapest.", &cx);
    assert_eq!(content(&u).thing, thing(Concept::Bread, 1));
    // "the other one" of two is the one not in hand, "the first one" the one first mentioned
    let (u, _) = first("I'll take the other one.", &cx);
    assert_eq!(content(&u).thing, thing(Concept::Bread, 1));
    let (u, _) = first("Can I have the second one?", &cx);
    assert_eq!(content(&u).thing, thing(Concept::Axe, 2));
}

/// "I sell bread and grain." lists two things, though the clause of its plan keeps the first: they are counted in the order said.
#[test]
fn the_second_of_a_list_is_the_second_said() {
    use crate::mcl::{Ent, Node, NodeId, Op};
    let mut k = Content::new(Concept::Sell);
    k.agent = Arg::Speaker;
    k.thing = Arg::Thing { concept: Concept::Bread, det: Det::Bare, referent: None };
    let mut u = say(Act::Assert, k);
    let mut m = crate::english::adapt::reading_to_mcl(&Reading { utt: u.clone(), confidence: 90, certainty: Certainty::Sure }).0;
    let theme = m.nodes.iter().position(|n| matches!(n, Node::En(Ent::Desc { .. }))).expect("the bread");
    let desc = |c: Concept| Node::En(Ent::Desc { concept: c.mcl(), count: None, qualities: Vec::new(), of: None, given: false });
    let (n_first, n_second) = (m.nodes.len() as u8, m.nodes.len() as u8 + 1);
    m.nodes.extend([desc(Concept::Bread), desc(Concept::Grain)]);
    m.nodes[theme] = Node::Op { op: Op::And, args: vec![NodeId(n_first), NodeId(n_second)] };
    u.content.as_mut().unwrap().frame = Some(crate::speech_plan::Frame { tense: None, aspect: None, modality: crate::mcl::Modality::None, act: None, message: Some(Box::new(m)) });
    let cx = after(&[u]);
    let (u, a) = first("How much is the second one?", &cx);
    assert!(!a.ambiguous_ref);
    assert!(matches!(content(&u).thing, Arg::Thing { concept: Concept::Grain, .. }), "{u:?}");
}

#[test]
fn a_comparison_that_picks_nothing_keeps_the_repair_question() {
    // nothing mentioned
    let a = Engine.analyze("I'll take the cheaper one.", &LanguageContext::everything());
    assert_eq!(repair(&a, &[]), Some(Repair::UnresolvedReferent));
    assert_eq!(repair_question(&Repair::UnresolvedReferent, ""), "Which one do you mean?");
    // two of the same price
    let cx = after(&[price(Concept::Bread, 1, 3), price(Concept::Milk, 2, 3)]);
    let a = Engine.analyze("I'll take the cheaper one.", &cx);
    assert_eq!(repair(&a, &[]), Some(Repair::AmbiguousReferent));
    // three things and "the other one"
    let cx = after(&[price(Concept::Bread, 1, 3), price(Concept::Milk, 2, 2), price(Concept::Axe, 3, 9)]);
    assert_eq!(repair(&Engine.analyze("I'll take the other one.", &cx), &[]), Some(Repair::AmbiguousReferent));
}

#[test]
fn pronouns_take_the_records() {
    // "he" is the person named, with nothing in the old referents
    let mut k = Content::new(Concept::Know);
    k.agent = Arg::Speaker;
    k.patient = Arg::Name("Bram".into());
    let cx = after(&[say(Act::AskIf, k)]);
    let (u, a) = first("Where is he?", &cx);
    assert_eq!(content(&u).agent, Arg::Name("Bram".into()));
    assert!(!a.ambiguous_ref);
    // "they" is the things said in the plural
    let mut k = Content::new(Concept::Sell);
    k.agent = Arg::Speaker;
    k.thing = thing(Concept::Bread, 4);
    k.qty = Some(2);
    let cx = after(&[say(Act::Assert, k)]);
    let (u, _) = first("Are they fresh?", &cx);
    assert_eq!(content(&u).agent, thing(Concept::Bread, 4));
    // "they" with nothing plural spoken of stays "they"
    let (u, _) = first("Do they have bread?", &LanguageContext::everything());
    assert_eq!(content(&u).agent, Arg::Third(3));
    // "we" is the one who speaks (with the listener, by the act of the line), never a record
    let cx = after(&[price(Concept::Bread, 1, 3)]);
    let (u, a) = first("Can we go there?", &cx);
    assert_eq!(content(&u).agent, Arg::Speaker);
    assert!(!a.ambiguous_ref);
}

#[test]
fn how_much_after_goods_asks_their_price() {
    // "Do you have bread?" "Yes." "How much?"
    let mut k = Content::new(Concept::Have);
    k.agent = Arg::Addressee;
    k.thing = Arg::Thing { concept: Concept::Bread, det: Det::Bare, referent: None };
    let mut cx = after(&[say(Act::AskIf, k)]);
    cx.last = Some(Utterance { act: Act::Accept, content: None, cue: None });
    let (u, a) = first("How much?", &cx);
    assert_eq!(u.act, Act::AskWh(Wh::HowMuch));
    assert!(matches!(content(&u).thing, Arg::Thing { concept: Concept::Bread, .. }));
    assert!(!a.ambiguous_ref);
}

/// The context a follow-up line of the corpus is said in.
fn setting(line: &str) -> LanguageContext {
    match line {
        "And you?" => {
            let mut k = Content::new(Concept::Be);
            k.agent = Arg::Addressee;
            k.quality = Some(Quality::Fine);
            after(&[say(Act::AskWh(Wh::What), k)])
        }
        "Why?" | "How come?" | "Never mind." => after(&[refusal(Concept::Bread)]),
        _ => after(&[price(Concept::Bread, 1, 3), price(Concept::Egg, 2, 1)]),
    }
}

fn read_in(l: &Line, cx: &LanguageContext) -> bool {
    let a = Engine.analyze(l.text, cx);
    let Some(r) = a.readings.first() else { return false };
    repair(&a, &[]).is_none() && act_matches(l.act, r.utt.act) && (l.pred == "-" || (!l.pred.starts_with('?') && r.utt.content.as_ref().is_some_and(|c| format!("{:?}", c.pred) == l.pred)))
}

#[test]
fn the_follow_up_set_of_the_corpus() {
    let set: Vec<&Line> = DEV.iter().filter(|l| l.set == "followup").collect();
    let bare = set.iter().filter(|l| read_in(l, &LanguageContext::everything())).count();
    let with: Vec<&&Line> = set.iter().filter(|l| read_in(l, &setting(l.text))).collect();
    let missed: Vec<&str> = set.iter().filter(|l| !read_in(l, &setting(l.text))).map(|l| l.text).collect();
    println!("follow-up set: {} of {} with a context, {} with none; not read: {:?}", with.len(), set.len(), bare, missed);
    assert!(with.len() >= bare, "a context never loses a reading");
    assert_eq!(set.len(), 27);
}

#[test]
fn is_there_a_cheaper_one_asks_for_another_of_the_thing_in_hand() {
    // one thing mentioned, with or without a price
    let cx = after(&[price(Concept::Bread, 1, 3)]);
    let (u, a) = first("Is there a cheaper one?", &cx);
    assert_eq!(u.act, Act::AskIf);
    assert_eq!(content(&u).pred, Concept::Have);
    assert_eq!(content(&u).thing, thing(Concept::Bread, 1));
    assert!(repair(&a, &[]).is_none());
    // with no id (what the lab has: `mentions=[Bread]`)
    let mut k = Content::new(Concept::Cost);
    k.thing = Arg::Thing { concept: Concept::Bread, det: Det::The, referent: None };
    let cx = after(&[say(Act::AskWh(Wh::HowMuch), k)]);
    let (u, _) = first("Is there a cheaper one?", &cx);
    assert!(matches!(content(&u).thing, Arg::Thing { concept: Concept::Bread, .. }));
    // two priced things: the cheapest, as for "the cheaper one"
    let cx = after(&[price(Concept::Bread, 1, 3), price(Concept::Axe, 2, 12)]);
    let (u, _) = first("Do you have a cheaper one?", &cx);
    assert_eq!(content(&u).thing, thing(Concept::Bread, 1));
    // nothing mentioned: still no reading of the thing (the repair question stays)
    let a = Engine.analyze("Is there a cheaper one?", &LanguageContext::everything());
    assert!(repair(&a, &[]).is_some());
}

#[test]
fn it_with_a_quality_of_a_place_said_is_not_the_thing_named_last() {
    let cx = after(&[price(Concept::Bread, 1, 3)]);
    let (u, _) = first("Is it dangerous here at night?", &cx);
    assert_ne!(content(&u).agent, thing(Concept::Bread, 1), "{u:?}");
    assert_ne!(content(&u).thing, thing(Concept::Bread, 1), "{u:?}");
}
