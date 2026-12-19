//! Reported speech and attitude (packet 5L4, 4L8): "She says that the shop is ready.", "Mara says
//! Bran stole the bread.", "She told me that you were looking for a helper." and the passive "I was
//! told that the inn serves hot meals." give the reported clause with its source (`Says`, held as
//! heard); "She believes that ..." and "She knows that ..." give `Believes` and `Knows` with the
//! holder. The speaker's own "I think ..." is a certainty, read by [`super::hedge`], not an
//! operator.

use super::super::super::segment::{Comp, ClauseForm, Link, Segmentation};
use super::super::super::{Arg, Certainty, Concept, Link as CLink};
use super::*;
use crate::mcl::Op;

pub(super) fn read(ctx: &Ctx, s: &Segmentation) -> Option<Built> {
    let r = root(s)?;
    let seg = &s.segments[r];
    if seg.form != ClauseForm::Statement {
        return None;
    }
    let kids = children(s, r);
    let kid = kids.iter().copied().find(|k| matches!(s.segments[*k].link, Link::Complement(Comp::That | Comp::Zero)))?;
    // other clauses may only be relatives, which describe the one who said it
    if s.segments.len() != 2 + kids.iter().filter(|k| matches!(s.segments[**k].link, Link::Relative(_))).count() {
        return None;
    }
    if s.segments[kid].form != ClauseForm::Statement {
        return None;
    }
    let passive = seg.readings.iter().any(|g| g.group.passive);
    let denied = !seg.readings.is_empty() && seg.readings.iter().all(|g| g.group.negative);
    let mut opinion = false;
    let (op, holder) = if has_lemma(seg, &["say", "tell", "report"]) {
        let holder = match (&seg.subject, passive) {
            (_, true) => Arg::Unknown,
            (Some(sub), false) => arg_of_words(&s.words[sub.clone()], ctx.cx).or_else(|| (kids.len() > 1).then_some(Arg::Unknown))?,
            (None, false) => return None,
        };
        (Op::Says, holder)
    } else if has_lemma(seg, &["believe", "think", "suppose", "know"]) && !passive {
        let sub = seg.subject.as_ref()?;
        let holder = arg_of_words(&s.words[sub.clone()], ctx.cx)?;
        if holder == Arg::Speaker || denied {
            return None;
        }
        if has_lemma(seg, &["think", "suppose"]) {
            // An opinion of a third person: said as "she says", with the certainty of a guess. A nested opinion ("Alta thinks
            // Tom thinks ...") is no reading: what a person thinks another thinks is not carried.
            opinion = true;
            (Op::Says, holder)
        } else {
            (if has_lemma(seg, &["know"]) { Op::Knows } else { Op::Believes }, holder)
        }
    } else {
        return None;
    };
    if opinion && has_lemma(&s.segments[kid], &["think", "suppose", "believe"]) {
        return None;
    }
    let inner = ctx.clause(s, kid, '.')?;
    if !is_statement(&inner.reading) {
        return None;
    }
    let mut content = inner.content()?.clone();
    let certainty = if op == Op::Says && denied {
        content.link = Some(Box::new(CLink { op, others: Vec::new(), holder }));
        let mut denial = Content::new(Concept::Say);
        denial.link = Some(Box::new(CLink { op: Op::Not, others: vec![content], holder: Arg::None }));
        content = denial;
        Certainty::Sure
    } else if op == Op::Says {
        content.source = holder;
        if opinion { Certainty::Guess } else { Certainty::Heard }
    } else {
        content.link = Some(Box::new(CLink { op, others: Vec::new(), holder }));
        inner.reading.certainty
    };
    Some(built("reported", Utterance { act: inner.reading.utt.act, content: Some(content), cue: None }, certainty, &[&inner]))
}
