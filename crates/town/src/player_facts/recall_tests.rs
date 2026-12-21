//! What a villager keeps of a visitor and says back (card F193-F195, S2 investigation 2): identity facts replace, durable
//! facts stay, a former trade is no trade now, and a fact that cannot be said as it was held is not said. Typed values only;
//! the clauses are built, not parsed, so that no reading of the parser stands between the test and the rule.

use super::*;
use lingua::marks::Det;
use lingua::speech_plan::{Content, Frame, Utterance};
use lingua::mcl::{Modality, Tense};

fn reading(act: Act, content: Content) -> Reading {
    Reading { utt: Utterance { act, content: Some(content), cue: None }, confidence: 90, certainty: lingua::marks::Certainty::Sure }
}

/// "I am a smith", as the clause the reader gives, said at `time` and framed in `tense`.
fn smith(time: Time, tense: Option<Tense>) -> Reading {
    let mut c = Content::new(Concept::Be);
    c.agent = Arg::Speaker;
    c.thing = Arg::Thing { concept: Concept::Smith, det: Det::A, referent: None };
    c.time = time;
    c.frame = tense.map(|tense| Frame { tense: Some(tense), aspect: None, modality: Modality::None, act: None, message: None });
    reading(Act::Assert, c)
}

fn trades(r: &Reading) -> Vec<Concept> {
    read(r, None).into_iter().filter(|s| s.kind == Kind::Trade).filter_map(|s| s.concept).collect()
}

fn said(kind: Kind, concept: Option<Concept>, text: &str) -> Said {
    Said { kind, pred: None, concept, text: text.to_string(), time: Time::None }
}

#[test]
fn a_trade_said_as_now_is_a_trade_and_a_trade_said_as_past_is_not() {
    for (name, r) in [("no time", smith(Time::None, None)), ("now", smith(Time::Now, None)), ("present frame", smith(Time::None, Some(Tense::Now)))] {
        assert_eq!(trades(&r), [Concept::Smith], "{name}");
    }
    for (name, r) in [
        ("earlier", smith(Time::Earlier, None)),
        ("yesterday", smith(Time::Yesterday, None)),
        ("past frame", smith(Time::None, Some(Tense::Past))),
        ("future frame", smith(Time::None, Some(Tense::Future))),
    ] {
        assert!(trades(&r).is_empty(), "{name}: a former or a coming trade is no trade held now");
    }
}

#[test]
fn a_former_trade_leaves_the_trade_held_in_place() {
    let (l, s) = (PersonId(1), PersonId(2));
    let mut f = PlayerFacts::default();
    let t0 = GameTime(GameTime::DAY * 3);
    for said in read(&smith(Time::None, None), None) {
        f.keep(l, s, said, 0, t0);
    }
    // "I used to be a baker": the reader says the past, so nothing is read and nothing replaces the smith.
    let mut baker = smith(Time::Earlier, None);
    if let Some(Arg::Thing { concept, .. }) = baker.utt.content.as_mut().map(|c| &mut c.thing) {
        *concept = Concept::Baker;
    }
    let former = read(&baker, None);
    assert!(former.is_empty(), "{former:?}");
    // Nothing was read, so nothing is kept: the held smith is the whole state.
    let held: Vec<Option<Concept>> = f.of(l, s).iter().filter(|x| x.said.kind == Kind::Trade).map(|x| x.said.concept).collect();
    assert_eq!(held, [Some(Concept::Smith)]);
}

#[test]
fn a_new_name_replaces_the_old_and_the_durable_facts_stay_ten_minutes_later() {
    let (l, s) = (PersonId(1), PersonId(2));
    let mut f = PlayerFacts::default();
    let t0 = GameTime(GameTime::DAY * 3);
    let later = t0.plus(600);
    f.keep(l, s, said(Kind::Name, None, "Ada"), 0, t0);
    f.keep(l, s, said(Kind::Kin, Some(Concept::Brother), ""), 0, t0);
    f.keep(l, s, said(Kind::Like, Some(Concept::Fish), "not"), 0, t0);
    f.keep(l, s, said(Kind::Age, None, "30"), 0, t0);
    f.keep(l, s, said(Kind::Name, None, "Bea"), 0, later);
    f.keep(l, s, said(Kind::Age, None, "31"), 0, later);
    let of_kind = |kind: Kind| f.of(l, s).iter().filter(|x| x.said.kind == kind).map(|x| x.said.text.clone()).collect::<Vec<_>>();
    assert_eq!(of_kind(Kind::Name), ["Bea"], "the name is the one given last");
    assert_eq!(of_kind(Kind::Age), ["31"], "an age is one fact, the latest");
    // Ten minutes after the first line the older facts are still held, by what they say.
    let held = f.held_at(l, s, later);
    assert!(held.iter().any(|x| x.said.kind == Kind::Kin && x.said.concept == Some(Concept::Brother)), "the kin is durable");
    assert!(held.iter().any(|x| x.said.kind == Kind::Like && x.said.text == "not"), "a dislike keeps its denial");
    // The old name is remarked on at the line that replaced it, and at no other time.
    assert_eq!(f.superseded_name(l, s, later), Some("Ada"));
    assert_eq!(f.superseded_name(l, s, t0), None);
    assert_eq!(f.superseded_name(l, s, later.plus(600)), None);
    // Another listener holds nothing of this: facts are kept per listener.
    assert!(f.of(PersonId(3), s).is_empty());
}

#[test]
fn a_kin_fact_that_names_the_person_is_not_said_as_having_kin() {
    // "I am Mira's brother" is held with Mira in its text. "You have a brother" would turn it round, so it is not said.
    let named = said(Kind::Kin, Some(Concept::Brother), "Mira");
    assert!(heard_plan(&named, &Arg::Name("Pawel".to_string()), false).is_none());
    assert!(heard_plan(&named, &Arg::Addressee, true).is_none());
    // "I have a brother" is said as that.
    let plain = said(Kind::Kin, Some(Concept::Brother), "");
    let plan = heard_plan(&plain, &Arg::Addressee, true).expect("a plain kin fact is said");
    let c = plan.utt.content.expect("a clause");
    assert_eq!((plan.utt.act, c.pred, c.agent), (Act::Assert, Concept::Have, Arg::Addressee));
}

#[test]
fn a_fact_is_said_of_no_one_when_no_one_is_named() {
    let trade = said(Kind::Trade, Some(Concept::Smith), "");
    for who in [Arg::None, Arg::Unknown, Arg::Asked, Arg::Third(0)] {
        assert!(heard_plan(&trade, &who, false).is_none(), "{who:?}");
    }
    for who in [Arg::Name("Pawel".to_string()), Arg::Addressee] {
        assert!(heard_plan(&trade, &who, false).is_some(), "{who:?}");
    }
}
