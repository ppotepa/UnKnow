//! A clause the frame holds in a simpler form (packet 5L4): "It's been a long day.", "I've finished
//! the job.", "I only have ten coins on me." The frame keeps no perfect or progressive aspect and
//! no "only": the verb group is made simple and the filler words are left out ([`Ctx::clause`]),
//! and the clause is read as a line of its own. What the line adds (that it was finished, that it
//! was only ten) is manner and aspect the frame does not hold.

use super::super::super::segment::Segmentation;
use super::*;

pub(super) fn read(ctx: &Ctx, s: &Segmentation) -> Option<Built> {
    let r = root(s)?;
    if s.segments.len() != 1 {
        return None;
    }
    let sub = ctx.clause(s, r, s.mark.unwrap_or('.'))?;
    sub.content()?;
    Some(built("tense", sub.reading.utt.clone(), sub.reading.certainty, &[&sub]))
}
