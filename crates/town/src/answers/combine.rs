//! Multi-hop concept recall and joined answers from `know::Minds` and `lingua::mcl::dict` (stage 9, 9S2).
use super::Said;
use crate::concepts;
use crate::reply::{direct, own_things};
use crate::speech::Ground;
use kernel::{GameTime, PersonId, PlaceId, Unit};
use know::context::{Context, RefKind};
use know::recall::EpistemicStatus;
use know::Held;
use lingua::english::say::{Np, Say};
use lingua::english::speech::{heard as reading_to_mcl, plan_of_message};
use lingua::acts::{Act, Wh};
use lingua::concepts::Concept as EngConcept;
use lingua::english::{Arg, Certainty, Det, Reading, Register, SpeechPlan};
use lingua::mcl::dict::{self, Rel};
use lingua::mcl::legend::{self, Class};
use lingua::mcl::{self, Attrs, Ent, Message, Node, NodeId, Op, Role, Source};
use std::cmp::Reverse;
use world::{PlaceKind, Site};

fn eng_of_mcl(c: mcl::Concept) -> Option<EngConcept> {
    lingua::concepts::from_mcl(c)
}

fn is_mass_concept(c: EngConcept) -> bool {
    matches!(
        c,
        EngConcept::Bread
            | EngConcept::Food
            | EngConcept::Wood
            | EngConcept::Work
            | EngConcept::Help
            | EngConcept::Water
            | EngConcept::Salt
            | EngConcept::Milk
            | EngConcept::Wheat
            | EngConcept::Meat
            | EngConcept::Iron
            | EngConcept::Clay
            | EngConcept::Cloth
            | EngConcept::Paper
            | EngConcept::Grain
            | EngConcept::Flour
            | EngConcept::Fish
    )
}

fn np_for_good(c: EngConcept, given: bool) -> Np {
    if given {
        Np::The(c)
    } else if is_mass_concept(c) {
        Np::Bare(c)
    } else {
        Np::A(c)
    }
}

fn mcl_certainty(c: Certainty) -> mcl::Certainty {
    match c {
        Certainty::Sure => mcl::Certainty::Sure,
        Certainty::Think => mcl::Certainty::Think,
        Certainty::Guess => mcl::Certainty::Guess,
        Certainty::Heard => mcl::Certainty::Heard,
        Certainty::DontKnow => mcl::Certainty::DontKnow,
    }
}

fn certainty_of_recalled(status: EpistemicStatus, conf: Unit) -> Certainty {
    match status {
        EpistemicStatus::Contested => Certainty::Guess,
        EpistemicStatus::Supported if conf >= Unit::from_percent(75) => Certainty::Sure,
        _ if conf >= Unit::from_percent(50) => Certainty::Think,
        _ => Certainty::Guess,
    }
}

fn certainty_of_self_told(asker: PersonId, h: &Held) -> Certainty {
    if h.teller == Some(asker) {
        if h.confidence >= Unit::from_percent(55) {
            Certainty::Sure
        } else if h.confidence >= Unit::from_percent(35) {
            Certainty::Think
        } else {
            Certainty::Guess
        }
    } else if h.confidence >= Unit::from_percent(75) {
        Certainty::Sure
    } else if h.confidence >= Unit::from_percent(50) {
        Certainty::Think
    } else {
        Certainty::Guess
    }
}

fn role_node<'a>(m: &'a Message, roles: &[(Role, NodeId)], want: Role) -> Option<&'a Node> {
    let id = roles.iter().find(|(r, _)| *r == want)?.1;
    m.nodes.get(usize::from(id.0))
}

fn unwrap_question_event(m: &Message) -> Option<(mcl::Concept, &[(Role, NodeId)], &Attrs)> {
    let mut cur = NodeId(0);
    for _ in 0..4 {
        match m.nodes.get(usize::from(cur.0))? {
            Node::Op { op: Op::Knows | Op::Believes | Op::Says, args } if args.len() == 2 => {
                cur = args[1];
            }
            Node::Ev { concept, roles, attrs } => {
                let name = legend::name_of(*concept);
                if matches!(name, "Remember" | "Know")
                    && matches!(role_node(m, roles, Role::Agent), Some(Node::En(Ent::Addressee)))
                {
                    if let Some((_, inner)) = roles
                        .iter()
                        .find(|(r, id)| {
                            matches!(r, Role::Topic | Role::Theme)
                                && matches!(m.nodes.get(usize::from(id.0)), Some(Node::Ev { .. }))
                        })
                    {
                        cur = *inner;
                        continue;
                    }
                }
                return Some((*concept, roles.as_slice(), attrs));
            }
            _ => return None,
        }
    }
    None
}

fn known_places_of(me: PersonId, g: &Ground) -> Vec<PlaceId> {
    let world = g.sim.world();
    let mut known: Vec<PlaceId> = Vec::new();
    if let Some(p) = g.stands.iter().find(|s| s.who == me).and_then(|s| s.place) {
        known.push(p);
    }
    if me.index() < g.sim.bodies().len() {
        known.extend(world.places.iter().filter(|p| super::place::public(p.kind)).map(|p| p.id));
        if let Some(p) = world.people.get(me.index()) {
            known.push(p.home);
            known.push(p.work);
        }
        for p in &world.people {
            if p.id != me && g.soc.minds.relation(me, p.id).familiarity > 0 {
                known.push(p.home);
                known.push(p.work);
            }
        }
    }
    for h in g.soc.minds.held_of(me) {
        match h.claim.gist().place {
            Site::At(pid) | Site::Near(pid) => known.push(pid),
            _ => {}
        }
        for n in &h.claim.message().nodes {
            if let Node::En(Ent::Place(pid)) = n {
                known.push(PlaceId(*pid));
            }
        }
    }
    known.sort();
    known.dedup();
    known
}

fn held_workplace_of(me: PersonId, who: PersonId, g: &Ground) -> Option<PlaceId> {
    let mut best: Option<(u16, PlaceId)> = None;
    for h in g.soc.minds.held_of(me) {
        let m = h.claim.message();
        let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { continue };
        if attrs.negative {
            continue;
        }
        let name = legend::name_of(*concept);
        if !matches!(name, "Labour" | "Be" | "Sell") {
            continue;
        }
        let subject_role = if name == "Be" { Role::Theme } else { Role::Agent };
        if !matches!(role_node(m, roles, subject_role), Some(Node::En(Ent::Person(id))) if *id == who.0) {
            continue;
        }
        let Some(Node::En(Ent::Place(pid))) = role_node(m, roles, Role::Place) else { continue };
        let cand = (h.confidence.0, PlaceId(*pid));
        if best.is_none_or(|b| cand.0 > b.0 || (cand.0 == b.0 && cand.1 < b.1)) {
            best = Some(cand);
        }
    }
    best.map(|(_, pid)| pid)
}

/// What a `Like` is of: its theme, or its patient (the legend allows both, and the reader takes either: "I like apples").
fn liked<'m>(m: &'m Message, roles: &[(Role, NodeId)]) -> Option<&'m Node> {
    role_node(m, roles, Role::Theme).or_else(|| role_node(m, roles, Role::Patient))
}

fn best_held_for_asker<'a>(
    me: PersonId,
    asker: PersonId,
    g: &'a Ground,
    mut ok: impl FnMut(&Message, mcl::Concept, &[(Role, NodeId)], &Attrs) -> bool,
) -> Option<&'a Held> {
    g.soc
        .minds
        .held_of(me)
        .iter()
        .filter(|h| {
            let m = h.claim.message();
            let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return false };
            ok(m, *concept, roles, attrs)
        })
        .max_by_key(|h| (h.teller == Some(asker), h.acquired.0, h.confidence.0))
}

mod told;
#[allow(unused_imports)]
use told::*;

mod supply;
#[allow(unused_imports)]
use supply::*;

/// Answers multi-hop concept join questions and wide told-fact recall purely from `me`'s `know::Minds`
/// and `lingua::mcl::dict` (never inventing ground truth `me` could not know).
pub fn reply(
    me: PersonId,
    asker: PersonId,
    reading: &Reading,
    ctx: &Context,
    g: &Ground,
    now: GameTime,
    reg: Register,
) -> Option<SpeechPlan> {
    let (q_msg, _) = reading_to_mcl(reading);
    let (ev_concept, ev_roles, ev_attrs) = unwrap_question_event(&q_msg)?;
    if ev_attrs.negative {
        return None;
    }

    if let Some(plan) = reply_told_about_asker(me, asker, reading, &q_msg, ev_concept, ev_roles, g, reg) {
        return Some(plan);
    }
    if let Some(plan) = reply_who_works_at(me, asker, reading, &q_msg, ev_concept, ev_roles, ctx, g, reg) {
        return Some(plan);
    }
    if let Some(plan) = reply_where_to_rest(me, reading, &q_msg, ev_concept, ev_roles, g, reg) {
        return Some(plan);
    }
    if let Some(sq) = parse_supply_query(reading, &q_msg, ev_concept, ev_roles) {
        return reply_supply_join(me, asker, &sq, ctx, g, now, reg);
    }
    None
}

#[cfg(test)]
mod tests;
