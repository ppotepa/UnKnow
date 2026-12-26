//! A threat, an insult, an accusation or praise, answered by the character of the one it is said to.

use lingua::acts::Act;
use lingua::marks::{Certainty, Register};
use lingua::mcl::Message;
use lingua::response::Response;
use lingua::say::Say;
use lingua::speech_plan::{Reading, SpeechPlan};

use super::{stance, weigh, Reaction, Told};
use crate::answers::Said as _;
use crate::basis::Basis;
use crate::slight::{Kind, BOLD_RISK, FEARFUL_NEUROTICISM, SHORT_PATIENCE};
use know::context::Context;

pub(super) fn react(t: &Told, r: &Reading, msg: &Message, ctx: &Context) -> Option<Reaction> {
    let kind = crate::slight::classify_with(msg, t.asker, t.me, t.tr.appraise)?;
    let person = t.g.sim.world().people.get(t.me.index());
    let character = person.map_or_else(world::Character::default, |p| p.character);
    let neuroticism = person.map_or(0, |p| (u32::from(p.temperament.neuroticism.0) * 100 / 65_535) as u8);
    let reply = match kind {
        Kind::Threat if character.risk >= BOLD_RISK => fixed(Response::GoAway, Register::Curt, Basis::Inferred("grudge")),
        Kind::Threat if neuroticism >= FEARFUL_NEUROTICISM => said(Say::bare(Act::Farewell).register(t.reg).said()),
        Kind::Threat => fixed(Response::Decline, Register::Curt, Basis::Inferred("grudge")),
        // never a bare "Yes." or "No.": the short of patience send the speaker off, the others say the line back denied
        Kind::Insult | Kind::Accusation if character.patience <= SHORT_PATIENCE => fixed(Response::GoAway, Register::Curt, Basis::Inferred("grudge")),
        Kind::Insult => said(stance::denial(t, msg).unwrap_or_else(|| stance::rude(t))),
        // a hiding is granted by one who has just refused to say, and denied by the others
        Kind::Accusation => super::concealing(t, msg).or_else(|| own_past(t, r, ctx)).unwrap_or_else(|| said(stance::denial(t, msg).unwrap_or_else(|| stance::rude(t)))),
        Kind::Praise => fixed(Response::Appreciate, t.reg, Basis::Formula),
        Kind::Thanks | Kind::Apology | Kind::LieFound => return None,
    };
    Some(reply)
}

/// A sentence said against the one who affronted.
fn said(plan: SpeechPlan) -> Reaction {
    Reaction { plans: vec![plan], basis: Basis::Inferred("grudge"), words: None }
}

fn fixed(words: Response, reg: Register, basis: Basis) -> Reaction {
    Reaction { plans: vec![words.plan(reg)], basis, words: Some(words) }
}

/// An accusation is answered as its question is: from what the resident holds of its own past, when it can tell.
fn own_past(t: &Told, r: &Reading, ctx: &Context) -> Option<Reaction> {
    if r.utt.act != Act::Assert {
        return None;
    }
    let (plan, basis) = weigh::put_as_question(t, r, ctx)?;
    (matches!(plan.utt.act, Act::Assert | Act::Refuse | Act::Accept) && plan.certainty != Certainty::DontKnow)
        .then(|| Reaction { plans: vec![plan], basis, words: None })
}
