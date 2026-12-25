//! Challenging a request that rests on what the asker could not know (docs/dialogs/organic.md, packet OG;
//! switch `Organic.presume`): "Can you sell me this pen?" to one whose pen is out of sight is met with
//! "How do you know I have a pen?", or "Who told you?" when the resident has told someone else of it.
//!
//! What the asker could know: the thing is in sight now (things on the stand, in hand within two tiles);
//! the thing is in the open of the resident's own trade (a smith's hammer, a baker's bread); the asker
//! named a thing the talk had already mentioned (a referent); the asker holds a belief about the
//! resident's stock of the kind (told by the resident, or heard from another: `Evidence::Hearsay`, which is
//! how what the asker overheard arrives); the asker holds a chain of belief about it (`--nested`,
//! `know::nested`); or the asker overheard the resident's speech (OA's log). Anything else is a thing the
//! asker had no way to know.

use kernel::{GameTime, PersonId};
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Register;
use lingua::speech_plan::SpeechPlan;
use world::things::{At, Kind, Owner, ThingId};

use crate::deceit::{in_sight, Og};
use crate::handle;
use crate::speech::Ground;

/// The kinds anyone knows a trade deals in: no one asks how it is known that a smith has a hammer.
fn of_trade(trade: &str, kind: Kind) -> bool {
    use Kind::*;
    match trade {
        "smith" => matches!(kind, Hammer | Axe | Saw),
        "carpenter" => matches!(kind, Saw | Hammer | Plank | Wood | Table),
        "farmer" => matches!(kind, Spade | Grain | Seed | Basket),
        "cook" | "host" => matches!(kind, Loaf | Stew | Bowl | Cup | Flour | Table),
        "keeper" | "clerk" | "stallkeeper" | "trader" => matches!(kind, Loaf | Basket | Cup | Lamp | Bowl | Flour | Grain | Wood | Plank),
        _ => false,
    }
}

/// Whether the thing is the resident's own, kept on the person or in a private place, and not stock of a place.
fn personal(g: &Ground, me: PersonId, id: ThingId) -> bool {
    let Some(l) = g.living else { return false };
    let Some(t) = l.things.get(id) else { return false };
    if t.at == At::Held(me) {
        return true;
    }
    if t.owner != Owner::Person(me) {
        return false;
    }
    let work = crate::reply::workplace(g.sim.world(), &g.stands, me);
    work.is_none() || handle::lies_at(g.sim.world(), &l.things, id) != work
}

/// Whether the thing is one the resident keeps for itself, of a kind its trade is not known to deal in. A ware asked about
/// in general ("How much is a basket?") does not mean such a thing, and presumes nothing of it.
pub(crate) fn kept_for_oneself(g: &Ground, me: PersonId, id: ThingId, kind: Kind) -> bool {
    personal(g, me, id) && !g.sim.world().people.get(me.index()).is_some_and(|p| of_trade(p.trade.as_str(), kind))
}

/// What the asker could not have known, as the plan of the challenge, or `None` when it could have.
/// `named` is true when the asker pointed at the thing (a referent the talk had).
#[allow(clippy::too_many_arguments)]
pub fn challenge(me: PersonId, asker: PersonId, now: GameTime, g: &Ground, og: &Og, id: ThingId, kind: Kind, concept: Concept, named: bool, reg: Register) -> Option<SpeechPlan> {
    if !og.presume || named || !personal(g, me, id) || in_sight(g, asker, &[id]) {
        return None;
    }
    let trade = g.sim.world().people.get(me.index())?.trade.as_str();
    if of_trade(trade, kind) {
        return None;
    }
    let key = crate::admit::stock_key(kind, me.0);
    let folk = g.sim.bodies().len();
    if asker.index() < folk {
        let minds = &g.soc.minds;
        if minds.state(asker, key, now).is_some() || !minds.believed_referrals(asker, me, key, 2).is_empty() {
            return None;
        }
    }
    if og.heard.iter().any(|e| e.listener == asker && e.speaker == me) {
        return None;
    }
    // Someone else was told: the asker had it from them, and the resident asks who.
    let told_other = (0..folk as u32).map(PersonId).any(|p| p != me && p != asker && g.soc.minds.state(p, key, now).is_some_and(|v| v.teller == Some(me)));
    let reg = crate::reply::direct(reg);
    let say = if told_other {
        Say::new(Act::Clarify, Concept::Tell).agent(Np::Asked).patient(Np::Addressee)
    } else {
        let known = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::A(concept));
        Say::new(Act::Clarify, Concept::Know).agent(Np::Addressee).because(known)
    };
    Some(say.register(reg).plan())
}
