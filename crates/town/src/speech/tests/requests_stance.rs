//! How a line that sounds like a request for goods is meant, and what a refusal may tell (card B05A). The cases are
//! built as typed readings: the stance is read from the act, the roles, the reported source, the link and the modality
//! of the frame, so no wording is involved.

use super::*;
use crate::answers::me::Me;
use crate::answers::requests::{self, Cause, Stance};
use lingua::speech_plan::{Frame, Link};
use lingua::mcl::{Modality, Op};

fn bring(patient: Arg) -> Content {
    let mut c = Content::new(Concept::Bring);
    c.agent = Arg::Addressee;
    c.patient = patient;
    c
}

fn able(mut c: Content, modality: Modality) -> Content {
    c.frame = Some(Frame { tense: None, aspect: None, modality, act: None, message: None });
    c
}

#[test]
fn a_polite_request_asks_what_a_plain_one_asks() {
    for modality in [Modality::None, Modality::Can, Modality::May] {
        let c = able(bring(Arg::Speaker), modality);
        assert_eq!(requests::stance(Act::Request, &c), Some(Stance::Ask), "{modality:?}");
    }
    assert_eq!(requests::stance(Act::Request, &bring(Arg::Speaker)), Some(Stance::Ask), "no frame at all");
}

#[test]
fn a_request_with_no_one_said_to_have_it_is_open_and_never_a_plain_ask() {
    let c = able(bring(Arg::None), Modality::Can);
    assert_eq!(requests::stance(Act::Request, &c), Some(Stance::Open));
    assert_ne!(requests::stance(Act::Request, &c), requests::stance(Act::Request, &bring(Arg::Speaker)));
}

#[test]
fn a_question_of_ability_is_one_only_when_the_frame_says_can_or_may() {
    for modality in [Modality::Can, Modality::May] {
        let c = able(bring(Arg::Speaker), modality);
        assert_eq!(requests::stance(Act::AskIf, &c), Some(Stance::Ability), "{modality:?}");
    }
    assert_eq!(requests::stance(Act::AskIf, &bring(Arg::Speaker)), None, "no frame: not an ability question");
    assert_eq!(requests::stance(Act::AskIf, &able(bring(Arg::Speaker), Modality::None)), None);
    // The same frame under a request is the polite ask, not the question.
    assert_eq!(requests::stance(Act::Request, &able(bring(Arg::Speaker), Modality::Can)), Some(Stance::Ask));
}

#[test]
fn what_another_asked_is_a_report_and_asks_nothing_of_the_listener() {
    let mut said = bring(Arg::Speaker);
    said.source = Arg::Third(0);
    let mut linked = bring(Arg::Speaker);
    linked.link = Some(Box::new(Link { op: Op::AsksWhether, others: Vec::new(), holder: Arg::Third(0) }));
    for (name, c) in [("reported source", said), ("asks-whether link", linked)] {
        for act in [Act::Request, Act::Assert, Act::AskIf] {
            assert_eq!(requests::stance(act, &c), Some(Stance::Report), "{name} under {act:?}");
        }
    }
    // A request of the kind the listener decides is decided; the same one told as another's is not a request at all.
    let mut give = Content::new(Concept::Give);
    give.agent = Arg::Addressee;
    assert!(requests::want(Act::Request, &give).is_some(), "asked directly, it is a request");
    give.source = Arg::Third(0);
    assert!(requests::want(Act::Request, &give).is_none(), "told as another's, it asks nothing");
}

#[test]
fn a_line_about_something_else_has_no_stance() {
    let mut help = Content::new(Concept::HelpV);
    help.agent = Arg::Addressee;
    help.patient = Arg::Speaker;
    assert_eq!(requests::stance(Act::Request, &help), None);
    let mut negated = bring(Arg::Speaker);
    negated.neg = true;
    assert_eq!(requests::stance(Act::Request, &negated), None, "do not bring it is no ask to bring");
    let mut mine = bring(Arg::Speaker);
    mine.agent = Arg::Speaker;
    assert_eq!(requests::stance(Act::Request, &mine), None, "the speaker's own deed is not asked of the listener");
}

fn resident(hunger: u8, familiarity: i32) -> Me {
    Me {
        hour: 12,
        food: crate::answers::wellbeing::hunger_level(hunger),
        rest: crate::answers::wellbeing::Level::Rested,
        anxiety: 0,
        anger: 0,
        sadness: 0,
        fear: 0,
        health: 100,
        working: false,
        at_work: false,
        next_in: 120,
        next: world::Activity::Home,
        familiarity,
        character: world::character::Character::MID,
        age: 40,
    }
}

#[test]
fn a_reason_of_the_body_or_the_purse_is_told_to_one_who_is_known_and_not_to_a_stranger() {
    let (stranger, known) = (resident(80, 3), resident(80, 60));
    assert!(stranger.hungry() && known.hungry(), "the cause holds for both");
    for cause in [Cause::Hungry, Cause::NeedsCoins] {
        assert!(!requests::disclosable(cause, &stranger), "{cause:?} to a stranger");
        assert!(requests::disclosable(cause, &known), "{cause:?} to one who is known");
    }
    for cause in [Cause::Working, Cause::Late, Cause::Leaving, Cause::Stranger, Cause::Duty] {
        assert!(requests::disclosable(cause, &stranger), "{cause:?} is of the hour, the work or the acquaintance");
    }
}

/// Trust only widens what is told: raising how well the resident knows the asker never takes a reason back, and the two
/// ends of the scale differ (F241), so the check is not one that every value passes.
#[test]
fn a_reason_of_the_body_once_told_is_never_taken_back_as_the_asker_becomes_better_known() {
    for cause in [Cause::Hungry, Cause::NeedsCoins] {
        let told: Vec<bool> = (0..=100).map(|familiarity| requests::disclosable(cause, &resident(80, familiarity))).collect();
        assert!(!told[0] && told[100], "{cause:?}: refused to a stranger, told to a friend");
        assert!(told.windows(2).all(|w| !w[0] || w[1]), "{cause:?}: once told, always told: {told:?}");
    }
}
