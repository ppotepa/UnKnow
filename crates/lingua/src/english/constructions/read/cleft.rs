//! A cleft to its plain clause (packet 5L4): "It was Bran who took the bread." and "What I need is
//! a warm bed." say that Bran took the bread and that I need a warm bed. MCL has no focus, so the
//! reading is the clause and what the cleft put forward is not kept; the bench counts this as the
//! meaning, the emphasis is manner.

use super::super::super::segment::{Comp, ClauseForm, Link, Segmentation};
use super::*;

/// "it was X who ..." or "it is X that ...": X and the relative clause's words.
fn it_cleft(ctx: &Ctx, s: &Segmentation, r: usize) -> Option<String> {
    let own = own_words(s, r);
    let lc: Vec<String> = own.iter().map(|w| w.to_lowercase()).collect();
    if lc.len() < 3 || lc[0] != "it" || !matches!(lc[1].as_str(), "was" | "is") {
        return None;
    }
    let kid = children(s, r).into_iter().find(|k| matches!(s.segments[*k].link, Link::Relative("who" | "that")))?;
    let mut words: Vec<String> = own[2..].to_vec();
    words.extend(own_words(s, kid));
    let _ = ctx;
    Some(sentence(&words, '.'))
}

/// "What I need is X": the clause of "what" with X for what it asks.
fn wh_cleft(s: &Segmentation, r: usize) -> Option<String> {
    let seg = &s.segments[r];
    let kid = children(s, r).into_iter().find(|k| s.segments[*k].as_subject && s.segments[*k].link == Link::Complement(Comp::Wh("what")))?;
    let mut clause = own_words(s, kid);
    // the clause of "what" lacks its object, which is what comes after "is"
    if clause.first().map(|w| w.to_lowercase()).as_deref() == Some("what") {
        clause.remove(0);
    }
    let own = own_words(s, r);
    let verb = seg.verb.end.checked_sub(seg.span.start)?;
    let _ = verb;
    let at = own.iter().position(|w| matches!(w.to_lowercase().as_str(), "is" | "was"))?;
    let mut words = clause;
    words.extend(own[at + 1..].iter().cloned());
    Some(sentence(&words, '.'))
}

pub(super) fn read(ctx: &Ctx, s: &Segmentation) -> Option<Built> {
    let r = root(s)?;
    if s.segments[r].form != ClauseForm::Statement {
        return None;
    }
    let text = it_cleft(ctx, s, r).or_else(|| wh_cleft(s, r))?;
    let sub = ctx.sub(&text)?;
    Some(built("cleft", sub.reading.utt.clone(), sub.reading.certainty, &[&sub]))
}
