//! Joined clauses to their operator (packet 5L4, 4L8): "I am tired and I need a bed." and "or" and
//! a list ("I have bread, I have flour, and I have an axe.") give `And` and `Or` over the clauses
//! in order; "but" gives `And` (what it adds, the contrast, MCL does not keep); "so" gives
//! `Because` the other way round; "because", "so that", "before", "after" and "while" give their
//! operators over the main clause and the one they introduce.

use super::super::super::segment::{ClauseForm, Link, Segmentation};
use super::super::super::{Arg, Content, Link as CLink};
use super::*;
use crate::mcl::Op;

pub(super) fn read(ctx: &Ctx, s: &Segmentation) -> Option<Built> {
    let r = root(s)?;
    let kids = children(s, r);
    if kids.is_empty() || kids.len() + 1 != s.segments.len() {
        return None;
    }
    if s.segments.iter().any(|g| g.form != ClauseForm::Statement || g.elided_subject || g.inversion.is_some()) {
        return None;
    }
    let mut op: Option<Op> = None;
    for k in &kids {
        let o = match s.segments[*k].link {
            Link::Coordinate("and" | "but") => Op::And,
            Link::Coordinate("or") => Op::Or,
            Link::Coordinate("so") => Op::Because,
            // A comma-joined clause about the speaker ("My name is Anna, I am a baker.") is joined by "and".
            Link::Juxtaposed if super::super::joined::speaker_clause(s, *k) => Op::And,
            Link::Juxtaposed => continue,
            Link::Subordinate("because") => Op::Because,
            Link::Subordinate("so that") => Op::SoThat,
            Link::Subordinate("before") => Op::Before,
            Link::Subordinate("after") => Op::After,
            Link::Subordinate("while") => Op::While,
            _ => return None,
        };
        match op {
            None => op = Some(o),
            Some(p) if p == o && matches!(o, Op::And | Op::Or) => {}
            _ => return None,
        }
    }
    let op = op?;
    let reads: Vec<Sub> = std::iter::once(r)
        .chain(kids.iter().copied())
        .map(|i| ctx.clause(s, i, '.'))
        .collect::<Option<_>>()?;
    if reads.iter().any(|x| !is_statement(&x.reading) || x.content().is_none()) {
        return None;
    }
    let contents: Vec<Content> = reads.iter().filter_map(|x| x.content().cloned()).collect();
    let mut main = contents[0].clone();
    match op {
        Op::Because if matches!(s.segments[kids[0]].link, Link::Coordinate("so")) => {
            // "I am tired so I will sleep": the clause that follows is what is explained.
            let mut effect = contents[1].clone();
            effect.reason = Some(Box::new(main));
            main = effect;
        }
        Op::Because => main.reason = Some(Box::new(contents[1].clone())),
        _ => {
            main.link = Some(Box::new(CLink { op, others: contents[1..].to_vec(), holder: Arg::None }));
        }
    }
    let parts: Vec<&Sub> = reads.iter().collect();
    let certainty = reads[0].reading.certainty;
    Some(built("joined", Utterance { act: reads[0].reading.utt.act, content: Some(main), cue: None }, certainty, &parts))
}

/// The gap of a compound subject said as a pair ("Mira and Tom sell bread together"): decision 310 reads
/// "X and Y V" as two clauses with one subject each, which a collective predicate cannot be said of, so the
/// line is refused over the collective word instead of read as two clauses.
pub(super) fn collective_gap(s: &Segmentation) -> Option<crate::plan::Gap> {
    s.collective_predicate().map(|w| crate::plan::Gap::Unsupported(w..w + 1))
}
