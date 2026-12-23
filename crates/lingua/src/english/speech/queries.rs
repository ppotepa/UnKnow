//! The set questions about a person, the time and the goods, each as the reading its wordings share.

use super::Reading;

/// A present age query for an explicit speaker or addressee.
pub(in crate::english) fn age_query(subject: &str, copula: &str) -> Option<Reading> {
    use super::super::{say::{Np, Say}, Act, Concept, Wh};
    let subject = match (subject, copula) {
        ("i", "am") => Np::Speaker,
        ("you", "are") => Np::Addressee,
        _ => return None,
    };
    let plan = Say::new(Act::AskWh(Wh::HowMany), Concept::Have)
        .agent(subject)
        .thing(Np::Bare(Concept::Year))
        .plan();
    Some(Reading { utt: plan.utt, confidence: 90, certainty: plan.certainty })
}

/// A present occupation query for an explicit speaker or addressee.
pub(in crate::english) fn occupation_query(subject: &str) -> Option<Reading> {
    use super::super::{say::{Np, Say}, Act, Concept, Wh};
    let subject = match subject {
        "i" => Np::Speaker,
        "you" => Np::Addressee,
        _ => return None,
    };
    let plan = Say::new(Act::AskWh(Wh::What), Concept::Do).agent(subject).thing(Np::Asked).plan();
    Some(Reading { utt: plan.utt, confidence: 90, certainty: plan.certainty })
}

/// A present question about a person's family or child.
pub(in crate::english) fn kinship_query(subject: &str, relation: &str) -> Option<Reading> {
    use super::super::{say::{Np, Say}, Act, Concept};
    let subject = match subject {
        "i" => Np::Speaker,
        "you" => Np::Addressee,
        _ => return None,
    };
    let relation = match relation {
        "family" => Concept::Family,
        "child" => Concept::Child,
        _ => return None,
    };
    let plan = Say::new(Act::AskIf, Concept::Have).agent(subject).thing(Np::A(relation)).plan();
    Some(Reading { utt: plan.utt, confidence: 90, certainty: plan.certainty })
}

fn fixed_question(act: super::super::Act, content: super::super::Content, confidence: u8) -> Reading {
    let mut reading = super::super::read::question_reading((act, content));
    reading.confidence = confidence;
    reading
}

/// A present question about whether the addressee sells a named thing.
pub(in crate::english) fn sell_query(item: super::super::Concept) -> Reading {
    use super::super::{Act, Arg, Concept, Content, Det};
    let mut content = Content::new(Concept::Sell);
    content.agent = Arg::Addressee;
    content.thing = Arg::Thing { concept: item, det: Det::Bare, referent: None };
    fixed_question(Act::AskIf, content, 92)
}

/// A question about the current time of day with a dummy subject.
pub(in crate::english) fn late_query() -> Reading {
    use super::super::{Act, Arg, Concept, Content, Quality};
    let mut content = Content::new(Concept::Be);
    content.agent = Arg::Third(2);
    content.quality = Some(Quality::Late);
    fixed_question(Act::AskIf, content, 92)
}

/// A question asking for the addressee's name.
pub(in crate::english) fn who_are_you_query() -> Reading {
    use super::super::{Act, Arg, Concept, Content, Wh};
    let mut content = Content::new(Concept::Name);
    content.owner = Arg::Addressee;
    content.thing = Arg::Asked;
    content.frame = super::super::frame::name_frame(true);
    fixed_question(Act::AskWh(Wh::Who), content, 92)
}

/// A question about a place where the speaker can or may sleep.
pub(in crate::english) fn sleep_place_query(auxiliary: &str) -> Option<Reading> {
    use crate::mcl::{Modality, Tense};
    use super::super::{say::{Np, Say}, Act, Concept, Wh};
    let modal = match auxiliary {
        "can" | "could" => Modality::Can,
        "may" => Modality::May,
        _ => return None,
    };
    let plan = Say::new(Act::AskWh(Wh::Where), Concept::Sleep)
        .agent(Np::Speaker)
        .place(Np::Asked)
        .verb_group(Some(Tense::Now), None, modal)
        .plan();
    Some(Reading { utt: plan.utt, confidence: 92, certainty: plan.certainty })
}

/// A question about a place in the addressee's routine.
pub(in crate::english) fn personal_place_query(verb: &str) -> Option<Reading> {
    use super::super::{say::{Np, Say}, Act, Concept, Wh};
    let predicate = match verb {
        "work" => Concept::WorkV,
        "sleep" => Concept::Sleep,
        "live" => return super::super::moves::residence(None).readings.into_iter().next(),
        _ => return None,
    };
    let plan = Say::new(Act::AskWh(Wh::Where), predicate)
        .agent(Np::Addressee).place(Np::Asked).plan();
    Some(Reading { utt: plan.utt, confidence: 90, certainty: plan.certainty })
}
