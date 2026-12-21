//! A line that points back to a question of the resident's own that has lapsed (card O10.06 follow-up of B04C): the question is
//! dropped and never revived, and the resident says, from a typed plan, that it asked some time ago. The plan states no price,
//! names no thing and does no deed, so nothing the question rested on (an offer, a quote) comes back with it.

use crate::reply::{lapsed_plan, Dialogue};
use crate::speech::expect::{bind, resume, Open, Resumed};
use kernel::{GameTime, PersonId};
use lingua::english::reference::back_reference;
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Register, Time};
use lingua::say::Arg;
use lingua::speech_plan::LanguageContext;
use lingua::english::{Engine, LanguageEngine};
use lingua::mcl::Message;

const ME: PersonId = PersonId(3);
const VISITOR: PersonId = PersonId(40);

/// "Who sold you the bread?", asked by `ME` of `VISITOR` at `at`.
fn who_sold_the_bread(at: GameTime) -> Open {
    let m = Message::parse("mcl1 AskWh sp:speaker ad:addressee c:DontKnow s:None | n0 Ev Sell agent:n1 theme:n2 recipient:n3 t:past | n1 En asked | n2 En D Bread given | n3 En addressee").expect("a question");
    Open::of(&m, at, ME, VISITOR).expect("one asked agent")
}

fn a_person() -> Message {
    Message::parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 En P3").expect("a fragment")
}

#[test]
fn a_lapsed_question_that_is_named_is_dropped_and_a_later_answer_binds_nothing() {
    let open = who_sold_the_bread(GameTime(0));
    let late = GameTime(0).plus(10 * GameTime::MINUTE);
    assert!(open.live(GameTime(1)) && !open.live(late), "the fixture lapses between the two times");
    let back = back_reference("Back to the bread.", &LanguageContext::everything()).expect("a pointer back");
    let mut opens = vec![open];
    assert_eq!(resume(&mut opens, &back, Some(&a_person()), late, ME, VISITOR), Resumed::Expired);
    assert!(opens.is_empty(), "the lapsed question is dropped, not answered");
    // Nothing is revived: a bare answer that would have fitted it finds no question, and the lapse is not reported twice.
    assert!(bind(&mut opens, &a_person(), late, ME, VISITOR).is_none());
    assert_eq!(resume(&mut opens, &back, Some(&a_person()), late, ME, VISITOR), Resumed::Unasked);
}

#[test]
fn the_resident_says_it_asked_some_time_ago_with_no_price_no_thing_and_no_deed() {
    for register in [Register::Plain, Register::Curt, Register::Warm] {
        let plan = lapsed_plan(register);
        assert_eq!(plan.utt.act, Act::Assert);
        assert_eq!(plan.register, register);
        let said = plan.utt.content.as_ref().expect("a content");
        assert_eq!((said.pred, said.neg), (Concept::Ask, false));
        assert_eq!((&said.agent, &said.patient), (&Arg::Speaker, &Arg::Addressee));
        assert_eq!(said.time, Time::Earlier);
        assert!(said.coins.is_none() && said.qty.is_none(), "no price and no amount");
        assert!(matches!(said.thing, Arg::None), "no thing: no good, no offer");
        let words = Engine.realize(&plan, &LanguageContext::everything());
        assert!(!words.text.trim().is_empty(), "the lapse is worded");
        assert!(words.lost.is_empty(), "the whole plan is worded: {:?}", words.lost);
        assert!(!words.text.chars().any(|c| c.is_ascii_digit()), "{}", words.text);
    }
}

#[test]
fn the_lapse_is_a_dialogue_of_its_own_and_not_the_ordinary_one() {
    assert_ne!(Dialogue::Lapsed, Dialogue::Ordinary, "bind_fragment hands the line on as a lapse, so no ordinary reader or quote restore runs");
    assert_ne!(Dialogue::Lapsed, Dialogue::WhichQuestion, "a lapsed question is not asked about as two that fit");
}

/// A pointed-back question is waited for until the last second of its wait and lapses one second after (F242): the
/// answer binds at the boundary and finds the question lapsed one second later, which is dropped and never revived.
#[test]
fn the_wait_for_a_pointed_back_question_ends_exactly_one_second_after_its_last() {
    let back = back_reference("Back to the bread.", &LanguageContext::everything()).expect("a pointer back");
    let last = GameTime(0).plus(5 * GameTime::MINUTE);
    let mut opens = vec![who_sold_the_bread(GameTime(0))];
    assert!(opens[0].live(last) && !opens[0].live(last.plus(1)), "the fixture's last second of waiting");
    assert!(matches!(resume(&mut opens.clone(), &back, Some(&a_person()), last, ME, VISITOR), Resumed::Answered(_)), "waited for at the last second");
    assert_eq!(resume(&mut opens, &back, Some(&a_person()), last.plus(1), ME, VISITOR), Resumed::Expired, "lapsed one second later");
    assert!(opens.is_empty(), "the lapsed question is dropped");
}
