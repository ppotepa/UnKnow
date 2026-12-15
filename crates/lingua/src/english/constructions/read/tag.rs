//! A tag question (packet 5L4): "The bread is good, isn't it?" and "You don't have bread, do you?"
//! ask whether the clause is so: `AskIf` of the clause as the tag's main clause says it.

use super::super::super::segment::{ClauseForm, Link, Segmentation};
use super::super::super::Act;
use super::*;

pub(super) fn read(ctx: &Ctx, s: &Segmentation) -> Option<Built> {
    let r = root(s)?;
    let tag = children(s, r).into_iter().find(|k| s.segments[*k].link == Link::Tag)?;
    if s.segments.len() != 2 || s.segments[r].form != ClauseForm::Statement {
        return None;
    }
    let _ = tag;
    let main = ctx.clause(s, r, '.')?;
    if !matches!(main.reading.utt.act, Act::Assert | Act::Promise | Act::Offer) {
        return None;
    }
    let content = main.content()?.clone();
    Some(built("tag", Utterance { act: Act::AskIf, content: Some(content), cue: None }, super::super::super::Certainty::Sure, &[&main]))
}
