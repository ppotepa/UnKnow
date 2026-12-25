//! A told line is weighed against what is held before anything is called news: a belief that covers it, a record of the
//! memory, and for a beast said to be about, what is held of one or posted on the board.
use know::claim::Claim;
use lingua::mcl::{legend, Ent, Message, Node, Role, Tense};
use lingua::speech_plan::{Reading, SpeechPlan};

use super::{event, know, told_me, Reaction, Told};
use crate::answers::news;
use crate::basis::Basis;

/// Whether what was taken in of the line has words that were not.
fn unread(t: &Told) -> bool {
    !t.heard.unknown.is_empty() || !t.heard.class_only.is_empty() || t.heard.unsupported.is_some()
}

/// Whether the belief was there before this very line (the town keeps a told line before it is answered).
fn before(t: &Told, held: &know::Held) -> bool {
    !(held.teller == Some(t.asker) && held.acquired >= t.tr.heard.unwrap_or(t.now))
}

fn ask<'a>(t: &Told<'a>) -> news::Ask<'a> {
    news::Ask { me: t.me, asker: t.asker, now: t.now, reg: t.reg, g: t.g, mentioned: &[] }
}

/// "I know.", then who told it, or the belief itself when it says more than the line did.
fn reaction(t: &Told, held: &know::Held, line: Option<&Claim>) -> Reaction {
    let teller = held.teller.filter(|&p| p != t.me);
    let mut plans = vec![know(t.reg)];
    let by = teller.and_then(|p| {
        if p == t.asker { Some(lingua::say::Np::Addressee) } else { t.g.sim.world().people.get(p.index()).map(|x| lingua::say::Np::Name(x.name.clone())) }
    });
    match by {
        Some(by) => plans.push(told_me(t.reg, by)),
        None if line.is_none_or(|line| !line.covers(&held.claim)) => plans.extend(news::belief_line(&ask(t), held)),
        None => {}
    }
    Reaction { plans, basis: teller.map_or(Basis::Inferred("known"), Basis::Told), words: None }
}

/// The reaction to a claim that a belief held before this line covers.
pub(super) fn of_claim(t: &Told, claim: &Claim) -> Option<Reaction> {
    let minds = &t.g.soc.minds;
    let held = crate::answers::hush::held(minds, t.me, claim).filter(|h| before(t, h)).or_else(|| {
        crate::answers::hush::held_of(minds, t.me).filter(|h| before(t, h) && h.claim.covers(claim)).max_by_key(|h| (h.confidence.0, h.claim.specificity()))
    })?;
    Some(reaction(t, held, Some(claim)))
}

/// "There is a boar around here.": a beast said to be about, with nothing else said of it.
fn about_a_beast(msg: &Message) -> bool {
    let Some((roles, attrs)) = event(msg) else { return false };
    if attrs.negative || !matches!(attrs.tense, None | Some((Tense::Now, _)))
        || !matches!(msg.nodes.first(), Some(Node::Ev { concept, .. }) if legend::name_of(*concept) == "Be") {
        return false;
    }
    let mut boar = false;
    for (role, id) in roles {
        match (role, msg.nodes.get(usize::from(id.0))) {
            (Role::Theme, Some(Node::En(Ent::Desc { concept, .. }))) => boar = legend::name_of(*concept) == "Boar",
            (_, Some(Node::En(Ent::Unknown))) => {}
            _ => return false,
        }
    }
    boar
}

/// What is held of the beast said to be about, else the notice that asks for its death.
fn of_beast(t: &Told, msg: &Message) -> Option<Reaction> {
    if !about_a_beast(msg) {
        return None;
    }
    let a = ask(t);
    if let Some(held) = news::beast_belief(&a, &|h| before(t, h)) {
        return Some(reaction(t, held, None));
    }
    let posted: SpeechPlan = news::posted_boar(&a)?;
    Some(Reaction { plans: vec![know(t.reg), posted], basis: Basis::World("requests"), words: None })
}

/// Rule 3: the line is held already, open parts left out; a word that was not taken in ends the search.
pub(super) fn known(t: &Told, r: &Reading, msg: &Message) -> Option<Reaction> {
    if super::mentions(msg, |e| *e == Ent::Unknown) && unread(t) {
        return None;
    }
    if let Some(known) = of_beast(t, msg) {
        return Some(known);
    }
    let met = crate::hear::met(&t.g.sim.world().people, &t.g.soc.minds, t.me);
    let hearing = crate::hear::Hearing { listener: t.me, speaker: t.asker, trust: 0, now: t.now, known: &met, places: &t.g.sim.world().places, likely: None };
    let claim = crate::hear::normalise_with(r, &hearing, t.tr.wide_memory, 100).ok()?.held.claim;
    if let Some(known) = of_claim(t, &claim) {
        return Some(known);
    }
    let bound = crate::memory::bound(msg, t.asker, t.me)?;
    let record = t.tr.memory?.of(t.me).into_iter().find(|m| m.msg.covers(&bound))?;
    let mut plans = vec![know(t.reg)];
    let by = record.from.filter(|&p| p != t.me).and_then(|p| {
        if p == t.asker { Some(lingua::say::Np::Addressee) } else { t.g.sim.world().people.get(p.index()).map(|x| lingua::say::Np::Name(x.name.clone())) }
    });
    plans.extend(by.map(|by| told_me(t.reg, by)));
    Some(Reaction { plans, basis: Basis::Mem(record.fp), words: None })
}
