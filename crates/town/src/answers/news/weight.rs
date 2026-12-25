//! What makes a piece of news worth telling (switch `memory`, packet NT9): how grave it is, how much the one asked cares
//! for what it is of, whether it touches the one who asks, and what the teller thinks of those in it.
use kernel::PersonId;
use know::context::{Context, RefKind};
use lingua::mcl::{Ent, Node};
use lingua::speech_plan::SpeechPlan;
use world::Who;

use super::Ask;

/// A deed counts this much for each step of its gravity.
const GRAVE: i32 = 20;
/// What a thing that touches the one who asks, or a kind of thing spoken of in the talk, adds.
const CLOSE: i32 = 20;
/// What a plain helping or giving between two others loses.
const PLAIN: i32 = 30;
/// Under this liking of the doer of a wrong, or over [`WARM`] for the one wronged, the teller says what it thinks.
const COLD: i8 = -20;
const WARM: i8 = 40;
/// The mark of this file's draw.
const STANCE_DRAW: u64 = 9;

/// The third persons spoken of in the talk by either side.
pub(crate) fn spoken_of(ctx: &Context, me: PersonId, asker: PersonId) -> Vec<PersonId> {
    ctx.referents().iter().filter_map(|r| match r.kind {
        RefKind::Person(p) if p != me && p != asker => Some(p),
        _ => None,
    }).collect()
}

/// The weight of a held claim: news is told the heaviest first, then as before (day, confidence, evidence). A helping
/// or a giving between two others carries no gravity of its own, so a quarrel is told before it.
pub(super) fn weight(a: &Ask, h: &know::Held, persons: &[PersonId]) -> i32 {
    let claim = &h.claim;
    let mut weight = i32::from(crate::interest::interest_in_message(a.me, claim.message(), a.g)) / 2;
    let plain = matches!(claim.gist().verb, "Aid" | "Give") && !claim.involves(a.me) && !claim.involves(a.asker);
    if plain {
        weight -= PLAIN;
    } else {
        weight += i32::from(claim.gravity()) * GRAVE;
    }
    let spoken_of = claim.message().nodes.iter().any(|n| matches!(n, Node::En(Ent::Desc { concept, .. }) if a.mentioned.contains(concept)));
    if claim.involves(a.asker) || spoken_of || persons.iter().any(|&p| claim.involves(p)) {
        weight += CLOSE;
    }
    weight
}

/// What the teller adds of its own to a wrong it has just told: that it does not like the one who did it, or that it
/// likes the one it was done to. Only one who says it openly to this asker says the first, and only as often as it adds
/// things unasked (`Bearing::adds`).
pub(crate) fn stance(a: &Ask, said: &SpeechPlan) -> Option<SpeechPlan> {
    let id = super::report_id(said);
    let claim = super::claim_reported(a, id)?;
    if !claim.wrong() {
        return None;
    }
    let other = |who: Who| match who {
        Who::Person(p) if p != a.me && p != a.asker => Some(p),
        _ => None,
    };
    let liking = |p| a.g.soc.minds.relation(a.me, p).liking;
    let trust = a.g.soc.minds.relation(a.me, a.asker).trust;
    let open = crate::answers::people::tells(trust);
    let gist = claim.gist();
    let whom = other(gist.agent).filter(|&p| open == crate::answers::people::Tells::Openly && liking(p) < COLD)
        .or_else(|| other(gist.patient).filter(|&p| open != crate::answers::people::Tells::Not && liking(p) > WARM))?;
    let adds = u32::from(crate::idiolect::bearing_toward(a.me, a.asker, a.g).adds);
    if kernel::draw_below(a.g.sim.world().params.seed, kernel::stream::TALK, u64::from(a.me.0), id, STANCE_DRAW, 100) >= adds {
        return None;
    }
    let name = &a.g.sim.world().people.get(whom.index())?.name;
    let ask = crate::answers::people::Ask { me: a.me, asker: a.asker, now: a.now, reg: a.reg, g: a.g };
    Some(crate::answers::people::likes(&ask, name))
}
