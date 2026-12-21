//! Whether the town is safe, by what the one who answers holds: a belief of an attack or a theft in the town within the
//! days the news is about, or of a dangerous beast near, denies it; else it is thought so.
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::{Certainty, Quality};
use lingua::say::{Np, Say};
use world::{Moment, Site};

use super::fears::{harm_by, DANGEROUS_AT};
use super::{keep, Cx};
use crate::answers::news::THINK_AT;

/// The days back a held event still counts as news (`Moment::About`: within three days).
const NEWS_DAYS: u32 = 3;
/// The gravity from which a deed is an attack or a theft (`About::gravity`: a theft is 3, a blow 4).
const HARM_GRAVITY: u8 = 3;

/// Whether a held belief is of something in the town (a named place or the town as a whole) in the days of the news.
fn lately_in_town(gist: &world::Gist, today: u32) -> bool {
    let near = matches!(gist.place, Site::InTown | Site::At(_) | Site::Near(_));
    let recent = match gist.time {
        Moment::Day(d) | Moment::About(d) => today.saturating_sub(d) <= NEWS_DAYS,
        Moment::Lately => true,
        Moment::Unknown | Moment::LongAgo | Moment::ClockHour(_) => false,
    };
    near && recent
}

pub(super) fn add(out: &mut Vec<lingua::mcl::Message>, cx: &Cx) {
    let today = cx.now.day() as u32;
    let unsafe_here = cx.g.soc.minds.held_of(cx.me).iter().any(|h| {
        let gist = h.claim.gist();
        let sure_enough = u32::from(h.confidence.0) * 100 / 65_535 >= THINK_AT;
        let harm = gist.mode == world::Stance::Fact && h.claim.gravity() >= HARM_GRAVITY && h.claim.wrong();
        let beast = harm_by(h).and_then(|code| super::fears::danger_of_code(code)).is_some_and(|d| d >= DANGEROUS_AT);
        sure_enough && (harm || beast) && lately_in_town(gist, today)
    });
    let safe = Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::Town)).quality(Quality::Safe).certainty(Certainty::Think);
    keep(out, safe.negated(unsafe_here), cx.me, cx.asker);
}
