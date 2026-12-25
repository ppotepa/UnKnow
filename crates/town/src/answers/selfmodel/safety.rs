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

/// The deed or beast held that makes the town unsafe now: the surest of the days of the news.
fn threat<'a>(me: kernel::PersonId, now: kernel::GameTime, g: &'a crate::speech::Ground) -> Option<&'a know::Held> {
    let today = now.day() as u32;
    crate::answers::hush::held_of(&g.soc.minds, me).filter(|h| {
        let gist = h.claim.gist();
        let sure_enough = u32::from(h.confidence.0) * 100 / 65_535 >= THINK_AT;
        let harm = gist.mode == world::Stance::Fact && h.claim.gravity() >= HARM_GRAVITY && h.claim.wrong();
        let beast = harm_by(h).and_then(|code| super::fears::danger_of_code(code)).is_some_and(|d| d >= DANGEROUS_AT);
        sure_enough && (harm || beast) && lately_in_town(gist, today)
    }).max_by_key(|h| h.confidence.0)
}

/// "Is the town safe at night?", "Is it dangerous here?": the same thought at any hour, followed by nothing it does not hold.
pub(super) fn answer(a: &crate::answers::own::Ask, m: &lingua::mcl::Message) -> Option<lingua::speech_plan::SpeechPlan> {
    use lingua::mcl::{legend, Act as MAct, Ent, Node, Role};
    use crate::answers::Said as _;
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let at = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    let named = |r: Role| match at(r) {
        Some(Node::En(Ent::Desc { concept, .. })) => Some(legend::name_of(*concept)),
        _ => None,
    };
    if m.act != MAct::AskIf || attrs.negative || legend::name_of(*concept) != "Be" || named(Role::Theme) != Some("Town") {
        return None;
    }
    let (quality, when_safe) = match named(Role::Quality)? {
        "Safe" => (Quality::Safe, true),
        "Dangerous" => (Quality::Dangerous, false),
        _ => return None,
    };
    let safe = threat(a.me, a.now, a.g).is_none();
    Some(Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::Town)).quality(quality)
        .negated(safe != when_safe).certainty(Certainty::Think).register(a.reg).said())
}

pub(super) fn add(out: &mut Vec<lingua::mcl::Message>, cx: &Cx) {
    let safe = Say::new(Act::Assert, Concept::Be).agent(Np::The(Concept::Town)).quality(Quality::Safe).certainty(Certainty::Think);
    keep(out, safe.negated(threat(cx.me, cx.now, cx.g).is_some()), cx.me, cx.asker);
}
