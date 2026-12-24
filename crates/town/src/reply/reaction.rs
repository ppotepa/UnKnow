//! What a statement that asks nothing is answered with: acknowledgement, thanks and the denial of a theft. Split out of `reply.rs` (card D09).

use super::*;

/// "I am sorry to hear that." (`Bad`) or "I am glad." (`Good`): the acknowledgement of a feeling.
pub(crate) fn acknowledge(quality: lingua::marks::Quality, reg: Register) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::Be).agent(Np::Dummy).quality(quality).register(reg).plan()
}

/// "I see.": the acknowledgement of a plain statement.
pub(super) fn understood(reg: Register) -> SpeechPlan {
    Say::new(Act::Exclaim, Concept::See).agent(Np::Speaker).thing(Np::Dummy).register(reg).plan()
}

/// "All right.": the closing of a request the speaker took back ("Never mind.").
pub(super) fn cancelled(reg: Register) -> SpeechPlan {
    lingua::response::Response::Agreed.plan(reg)
}

/// "You say that you didn't steal it earlier.": the speaker's own denial of a theft, restated in the listener's words (the
/// speaker's "I" is "you" here). It repeats the denial and adds no judgement of it.
pub(super) fn denied_theft(reg: Register) -> SpeechPlan {
    Say::new(Act::Assert, Concept::Steal)
        .agent(Np::Addressee)
        .thing(Np::Dummy)
        .time(Time::Earlier)
        .negated(true)
        .link(lingua::mcl::Op::Says, Vec::new(), Some(Np::Addressee))
        .register(reg)
        .plan()
}

/// Whether a statement is exactly what `denied_theft` restates: the speaker's own plain denial of a theft ("I did not
/// steal it.") with no named thing, no other time than the past, and no place, owner, source, reason, link or quality.
/// A denial that says more ("I will not steal it tomorrow.", "I did not steal it because I was hungry.") is not
/// restated as this one, and meets the plain acknowledgement.
fn is_plain_theft_denial(c: &Content) -> bool {
    c.pred == Concept::Steal
        && c.agent == Arg::Speaker
        && c.neg
        && matches!(c.time, Time::None | Time::Earlier)
        && matches!(c.thing, Arg::None | Arg::Third(2))
        && c.patient == Arg::None
        && c.owner == Arg::None
        && c.place == Arg::None
        && c.source == Arg::None
        && c.inner_agent == Arg::None
        && c.qty.is_none()
        && c.coins.is_none()
        && c.quality.is_none()
        && c.reason.is_none()
        && c.link.is_none()
        && !c.ongoing
        && plain_past_frame(c)
}

/// Whether the verb group of a clause says no more than the plain past: the frame (`Content::frame`) carries the tense,
/// aspect and modality the `time` field has no room for, so "I will not steal it." (future), "I cannot steal it."
/// (modal), "I do not steal it." (present, habit) and "I have been stealing" (progressive) are told from "I did not
/// steal it." even when `time` is `Time::None`. A clause with no frame (the older parser's reading) has nothing more to say.
fn plain_past_frame(c: &Content) -> bool {
    use lingua::mcl::{Aspect, Modality, Tense};
    let Some(frame) = &c.frame else { return true };
    // a clause read with its message says its tense there: none is the present of a habit ("I do not steal it.")
    (frame.tense == Some(Tense::Past) || frame.tense.is_none() && frame.message.is_none())
        && matches!(frame.aspect, None | Some(Aspect::Done | Aspect::State))
        && frame.modality == Modality::None
}

/// The acknowledgement of a statement: "I see.", or, for the speaker's own denial of a theft ("I did not steal it."),
/// the denial restated.
pub(super) fn acknowledgement(c: Option<&Content>, reg: Register) -> SpeechPlan {
    if c.is_some_and(is_plain_theft_denial) {
        denied_theft(reg)
    } else {
        understood(reg)
    }
}

/// Whether a line tells of the past: its hooks answer what goes on now.
pub(crate) fn in_the_past(c: &Content) -> bool {
    matches!(c.time, Time::Earlier | Time::Yesterday) || c.frame.as_ref().is_some_and(|f| f.tense == Some(lingua::mcl::Tense::Past))
}

/// What is said to an understood statement of the player's: an acknowledgement, and where the world
/// offers a next step, one clause more. Never silence.
#[allow(clippy::too_many_arguments)]
pub(super) fn react(me: PersonId, asker: PersonId, c: Option<&Content>, ctx: &mut Context, g: &Ground, reg: Register, latency: u32, tr: &Trade) -> Turn {
    // A statement is acknowledged, never accepted (the acceptance answers a request): a loss or a harm
    // to the speaker is met with sympathy, a liking or a good thing with gladness, any other fact with "I see".
    use lingua::marks::Quality;
    if let Some(c) = c {
        if let Some((p, d, l)) = meet_wish(me, asker, c, ctx, g, reg, latency, tr) {
            return Turn::one(p, d, l);
        }
    }
    let own = c.filter(|c| c.agent == Arg::Speaker && !c.neg);
    // Agreement with the listener ("You are right.") is answered in kind.
    let agreed = c.is_some_and(|c| c.pred == Concept::Be && c.quality == Some(Quality::Right) && !c.neg);
    // The plain "I see." only stands alone: where a clause of the world follows, that clause is the reaction.
    let mut bare_ack = false;
    let lead = if agreed {
        plan(Act::Accept, None, Certainty::Sure, reg)
    } else if own.is_some_and(|c| c.pred == Concept::Lose || (c.pred == Concept::Be && c.quality == Some(Quality::Bad))) {
        acknowledge(Quality::Bad, reg)
    } else if own.is_some_and(|c| c.pred == Concept::Like || (c.pred == Concept::Be && c.quality == Some(Quality::Good))) {
        acknowledge(Quality::Good, reg)
    } else {
        bare_ack = !c.is_some_and(is_plain_theft_denial);
        acknowledgement(c, reg)
    };
    let mut plans = vec![lead];
    // Where the thing was lost is asked, when the speaker did not say.
    if let Some(lost) = own.filter(|c| c.pred == Concept::Lose && c.place == Arg::None) {
        if let Arg::Thing { concept, .. } = lost.thing {
            plans.push(Say::new(Act::AskWh(Wh::Where), Concept::Be).agent(Np::Det(concept, Det::Your, None)).owner(Np::Addressee).place(Np::Asked).register(reg).plan());
        }
    }
    if let Some(c) = c.filter(|c| c.agent == Arg::Speaker && !c.neg && matches!(c.pred, Concept::Need | Concept::Want | Concept::Look | Concept::Find)) {
        let thing = match &c.thing {
            Arg::Thing { concept, .. } => Some(*concept),
            _ => None,
        };
        match thing {
            Some(Concept::Work | Concept::Job) => {
                plans.extend(work_step(me, asker, g, tr, reg));
                // a request named from the board (not one this resident backs) is told with what the job pays
                let ask = answers::news::Ask { me, asker, now: g.sim.now(), reg: direct(reg), g, mentioned: &[] };
                let board = plans.last().filter(|_| answers::news::work_request(&ask).is_none()).cloned();
                if let Some(said) = board {
                    plans.extend(answers::notice::board_pay(&ask, &said));
                    // and where it is posted, when this resident knows the square
                    plans.extend(answers::notice::board_where(&ask, &said));
                }
            }
            Some(Concept::Bread | Concept::Food | Concept::Meal) => plans.extend(food_step(me, asker, ctx, g, reg, latency, tr)),
            _ => {}
        }
    }
    // One of the speaker's own kin sought: who that is is not held.
    if let Some(c) = own.filter(|c| matches!(c.pred, Concept::Look | Concept::Find) && !crate::reply::reaction::in_the_past(c)) {
        if let Some(kin) = [&c.thing, &c.patient].into_iter().find_map(|x| match x {
            Arg::Thing { concept, .. } if lingua::mcl::dict::is_a(concept.mcl(), Concept::Family.mcl()) || lingua::mcl::dict::is_a(concept.mcl(), Concept::Sibling.mcl())
                || matches!(concept.kin(), Concept::Spouse | Concept::Child | Concept::Parent) => Some(*concept),
            _ => None,
        }) {
            plans.push(Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::Det(kin, Det::Your, None)).no().register(reg).plan());
        }
    }
    // Of the speaker's own father or mother one thing is asked, by one who is willing to talk.
    if let Some(Arg::Thing { concept: kin, .. }) = c.filter(|c| c.pred == Concept::Be && !c.neg && in_the_past(c)).map(|c| &c.agent).filter(|a| matches!(a, Arg::Thing { concept, .. } if concept.kin() == Concept::Parent)) {
        if reg != Register::Curt && g.soc.minds.relation(me, asker).liking > -20 {
            plans.push(Say::new(Act::AskIf, Concept::Live).agent(Np::Det(*kin, Det::Your, None)).register(reg).plan());
        }
    }
    if bare_ack && plans.len() > 1 {
        plans.remove(0);
    }
    plans.truncate(PARTS);
    let mut turn = Turn::of(plans, 0, None, latency);
    // The clauses after the acknowledgement come from the work and the food steps: what is posted, needed, kept and priced.
    for part in turn.parts.iter_mut().filter(|part| part.said.plan.utt.act == Act::Assert) {
        part.basis = match part.said.plan.utt.content.as_ref().map(|k| (k.pred, k.agent == Arg::Speaker)) {
            Some((Concept::Need, _)) => crate::basis::Basis::World("needs"),
            Some((Concept::Know, true)) => crate::basis::Basis::Inferred("nothing-held"),
            Some((Concept::Have, true)) => crate::basis::Basis::World("routine"),
            Some((Concept::Have, false)) => crate::basis::Basis::World("stock"),
            Some((Concept::Cost, _)) => crate::basis::Basis::World("prices"),
            _ => crate::basis::Basis::World("requests"),
        };
    }
    turn
}
