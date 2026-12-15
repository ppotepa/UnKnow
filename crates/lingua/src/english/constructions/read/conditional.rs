//! A conditional to its operator (packet 5L4, 4L8's three kinds of if): "If you come, I will stay."
//! (open), "If you came, I would stay." (unlikely), "If you had come, I would have stayed."
//! (counterfactual), "unless" (the condition negated) and the inverted "Had I known the prices, I
//! would have brought more coins." The kind is read from the tense of the if clause: present is
//! open, past is unlikely, past perfect is counterfactual. The if clause is the condition and the
//! other the consequence, whichever comes first.

use super::super::super::segment::{Inversion, Link, Segmentation};
use super::super::super::chunk::Form;
use super::super::super::plan::{Modal, Tense};
use super::super::super::{Act, Arg, Concept, Content, Link as CLink};
use super::*;
use crate::mcl::{IfKind, Op};

/// The kind of if, from the two verb groups. The consequence tells it first ("would have" is
/// counterfactual, "would" unlikely), for "you'd come" is "you had come" or "you would come";
/// else the if clause's own tense: past perfect, past or present.
fn kind_of(cond: &Segment, main: &Segment) -> IfKind {
    let modal_of = |s: &Segment| s.readings.iter().find(|r| r.form == Form::Statement).map(|r| (r.group.modal.clone(), r.group.perfect));
    match modal_of(main) {
        Some((Some(Modal::Would), true)) => return IfKind::Counter,
        Some((Some(Modal::Would), false)) => return IfKind::Unlikely,
        _ => {}
    }
    let g = cond.readings.iter().find(|r| r.form == Form::Statement).or(cond.readings.first());
    match g {
        Some(r) if r.group.tense == Tense::Past && r.group.perfect => IfKind::Counter,
        Some(r) if r.group.tense == Tense::Past => IfKind::Unlikely,
        _ => IfKind::Open,
    }
}

/// The weather: "it rains", "it is raining", "it will rain". The verb is not in the lexicon, so
/// the clause is the weather's `Be` of the empty "it", as "Will it rain?" is read.
fn weather(words: &[String]) -> Option<Content> {
    let lc: Vec<String> = words.iter().map(|w| w.to_lowercase()).collect();
    let l: Vec<&str> = lc.iter().map(String::as_str).collect();
    let (rain, rest) = match l.as_slice() {
        ["it", "rains" | "rained", rest @ ..] | ["it", "will", "rain", rest @ ..] | ["it", "is", "raining", rest @ ..] => (true, rest),
        _ => return None,
    };
    let _ = rain;
    let mut c = Content::new(Concept::Be);
    c.agent = Arg::Third(2);
    c.thing = Arg::Thing { concept: Concept::Rain, det: super::super::super::Det::Bare, referent: None };
    match rest {
        [] => {}
        ["tomorrow"] => c.time = super::super::super::Time::Tomorrow,
        ["today"] => c.time = super::super::super::Time::Today,
        _ => return None,
    }
    Some(c)
}

/// The condition clause as a sentence: its words, and for the inverted condition its subject put
/// before the operator.
fn condition_words(s: &Segmentation, i: usize) -> Vec<String> {
    let mut words = own_words(s, i);
    if s.segments[i].inversion == Some(Inversion::Conditional) && words.len() > 1 {
        words.swap(0, 1);
    }
    words
}

pub(super) fn read(ctx: &Ctx, s: &Segmentation) -> Option<Built> {
    let r = root(s)?;
    for i in children(s, r) {
        let seg = &s.segments[i];
        let (unless, inverted) = match seg.link {
            _ if seg.inversion == Some(Inversion::Conditional) => (false, true),
            Link::Subordinate("if") => (false, false),
            Link::Subordinate("unless") => (true, false),
            _ => continue,
        };
        if s.segments.len() != 2 || s.segments[r].form != super::super::super::segment::ClauseForm::Statement {
            return None;
        }
        let kind = if inverted { IfKind::Counter } else { kind_of(seg, &s.segments[r]) };
        let cond_words = condition_words(s, i);
        let main = ctx.clause(s, r, '.')?;
        if !is_statement(&main.reading) {
            return None;
        }
        let (mut cond_content, cond_sub) = match weather(&cond_words) {
            Some(w) => (w, None),
            None => {
                let c = if inverted { ctx.sub(&sentence(&cond_words, '.')) } else { ctx.clause(s, i, '.') }?;
                (c.content()?.clone(), Some(c))
            }
        };
        if unless {
            cond_content.neg = !cond_content.neg;
        }
        let mut content = main.content()?.clone();
        content.link = Some(Box::new(CLink { op: Op::If(kind), others: vec![cond_content], holder: Arg::None }));
        let mut parts = vec![&main];
        parts.extend(cond_sub.as_ref());
        return Some(built("conditional", Utterance { act: main.reading.utt.act, content: Some(content), cue: None }, main.reading.certainty, &parts));
    }
    None
}
