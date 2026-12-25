//! The one exit of a reply: the answer is checked against the question (switch `basis`, `covering.rs`), then at most one move of the
//! resident's own is added (switch `initiative`, `own_move.rs`).
use kernel::{GameTime, PersonId};
use know::context::Context;
use lingua::acts::Act;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Modality, Node, Role as MRole};
use lingua::speech_plan::{Analysis, Reading, SpeechPlan};

use super::covering::{cover, Cover};
use super::{ReplyPart, Role, Trade, Turn};
use crate::answer::Said;
use crate::appraise::Appraisal;
use crate::basis::Basis;
use crate::speech::Ground;

/// The line the turn answers, as it was read, and what it means to the one who answers.
pub(crate) struct Heard<'a> {
    pub message: Option<&'a Message>,
    /// None with the switch `appraise` off.
    pub appraisal: Option<&'a Appraisal>,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn compose(turn: Turn, heard: &Heard, me: PersonId, asker: PersonId, _ctx: &mut Context, g: &Ground, now: GameTime, tr: &Trade) -> Turn {
    let mut turn = turn;
    if tr.basis {
        covered(&mut turn, heard, me, asker, g, now, tr);
    }
    turn
}

/// Whether a part is an answer that may be taken back: an answer to the first sentence, with no deed, no fixed words,
/// nothing told from memory and no lie.
fn replaceable(part: &ReplyPart) -> bool {
    part.id.sentence == 0 && !matches!(part.role, Role::Stock | Role::Price) && part.deed.is_none() && part.response.is_none()
        && part.source.is_none() && !matches!(part.basis, Basis::Lie(_) | Basis::Mem(_))
}

/// An answer that is off what was asked gives way to what the ladder says of the question, and the parts said beside it
/// go with it.
#[allow(clippy::too_many_arguments)]
fn covered(turn: &mut Turn, heard: &Heard, me: PersonId, asker: PersonId, g: &Ground, now: GameTime, tr: &Trade) {
    let Some(asked) = heard.message.filter(|m| matches!(m.act, MAct::AskIf | MAct::AskWh)) else { return };
    if turn.recalled.is_some() || !turn.lies.is_empty() {
        return;
    }
    let at = turn.main;
    let Some(main) = turn.parts.get(at).filter(|p| replaceable(p)) else { return };
    let tongue = crate::speech::default_tongue();
    if !matches!(cover(asked, &tongue.said(&main.said.plan).0), Cover::OffEvent | Cover::DropsRole(_)) {
        return;
    }
    let reg = main.said.plan.register;
    let to = match &main.said.op {
        lingua::mcl::Operation::Say { to, .. } => *to,
        _ => None,
    };
    let old = crate::answers::nonanswer::not_known(None, reg);
    let new = match tongue.plan_of(asked, reg) {
        Some(q) => super::respond::ladder_or(me, asker, now, reg, g, tr, &q.utt, q.utt.content.as_ref(), old),
        None => old,
    };
    let part = &mut turn.parts[at];
    part.said = Said::of(new, to);
    part.basis = Basis::Inferred("uncovered");
    part.why = None;
    let keep: Vec<bool> = turn.parts.iter().enumerate()
        .map(|(i, p)| i == at || !(replaceable(p) && p.said.plan.utt.act == Act::Assert))
        .collect();
    retain(turn, &keep);
}

/// Takes the parts not kept out of the turn; the main part is kept by the caller.
fn retain(turn: &mut Turn, keep: &[bool]) {
    turn.main = keep.iter().take(turn.main).filter(|k| **k).count();
    let mut at = 0;
    turn.parts.retain(|_| {
        at += 1;
        keep[at - 1]
    });
}

/// "What should I do?" from one who told of a wrong today: what is to be done about that wrong, never what the board asks.
#[allow(clippy::too_many_arguments)]
pub(in crate::reply) fn on_the_wrong_told(me: PersonId, asker: PersonId, heard: &Analysis, reading: &Reading, whole: bool,
    g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Option<SpeechPlan> {
    if !tr.basis || !matches!(reading.utt.act, Act::AskWh(_)) {
        return None;
    }
    let m = crate::speech::default_tongue().heard(reading).0;
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let by_me = roles.iter().any(|(r, id)| *r == MRole::Agent && m.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Speaker)));
    if m.act != MAct::AskWh || legend::name_of(*concept) != "Do" || attrs.modality != Modality::Should || !by_me {
        return None;
    }
    crate::answers::hush::held_of(&g.soc.minds, me)
        .find(|h| h.teller == Some(asker) && h.acquired.day() == now.day() && h.claim.wrong() && h.claim.doer() != Some(asker))?;
    let told = crate::answers::statement::Told { me, asker, now, reg: super::register_for(me, asker, g), g, tr, heard, whole, bias };
    crate::answers::statement::heeds::taken_up(&told)
}

/// Whether parts are dropped as said already (`Organic.idiolect`). [`Trade`] does not carry the switch yet, so it is off:
/// the line to change once it does.
fn says_once(_tr: &Trade) -> bool {
    false
}

/// The turn as it leaves the decision (switch `idiolect`), with nothing said twice: see [`say_once`]. A line that asks to
/// hear it again is left as it is.
pub(in crate::reply) fn settle_manner(turn: &mut Turn, heard: &Analysis, tr: &Trade) {
    if !says_once(tr) || turn.recalled.is_some() {
        return;
    }
    let asked = heard.readings.first().is_some_and(|r| crate::answers::talk::want(r.utt.act, r.utt.content.as_ref()).is_some());
    say_once(turn, tr.again.filter(|_| !asked));
}

/// Drops a part that says what an earlier part says, and a part that is the resident's last reply (`again`) over again
/// while another part remains. A part with a deed, a stock or a price is never dropped.
fn say_once(turn: &mut Turn, again: Option<&SpeechPlan>) {
    let fixed = |p: &ReplyPart| p.deed.is_some() || matches!(p.role, Role::Stock | Role::Price);
    let same = |a: &ReplyPart, b: &ReplyPart| a.said.plan == b.said.plan
        && a.response.as_ref().map(|r| &r.text) == b.response.as_ref().map(|r| &r.text);
    let mut keep: Vec<bool> = turn.parts.iter().enumerate()
        .map(|(i, p)| fixed(p) || !turn.parts[..i].iter().any(|q| same(q, p)))
        .collect();
    if let Some(last) = again {
        let new = turn.parts.iter().zip(&keep).any(|(p, k)| *k && p.said.plan != *last);
        if new {
            for (p, k) in turn.parts.iter().zip(&mut keep) {
                *k &= fixed(p) || p.said.plan != *last;
            }
        }
    }
    if keep.iter().all(|k| *k) {
        return;
    }
    // the main part gone, the first part left that is no greeting carries the reply
    if !keep[turn.main] {
        let left = |greeting: bool| turn.parts.iter().zip(&keep).position(|(p, k)| *k && (greeting || p.said.plan.utt.act != Act::Greet));
        turn.main = left(false).or_else(|| left(true)).unwrap_or(0);
    }
    retain(turn, &keep);
}

#[cfg(test)]
#[path = "compose_tests.rs"]
mod tests;
