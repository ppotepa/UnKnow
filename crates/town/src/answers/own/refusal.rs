//! Refusing to answer: the refusal plan, its reason and who is asked to keep a thing private.

use super::*;

/// "I won't say.": what is not in the world, or what a reserved resident keeps to itself.
pub(crate) fn refuse_kin(a: &Ask) -> SpeechPlan {
    refusal(a)
}

/// The refusal to tell; its true reason is said beside it (`refusal_reason`).
pub(crate) fn refusal(a: &Ask) -> SpeechPlan {
    Say::new(Act::Refuse, Concept::Say).agent(Np::Speaker).because(why_not(a.me, a.asker, a.g)).register(Register::Polite).said()
}

/// The reason said with a refusal: a dislike of the asker, else not knowing them, else no wish to talk of it.
pub(crate) fn why_not(me: PersonId, asker: PersonId, g: &Ground) -> Say {
    let rel = g.soc.minds.relation(me, asker);
    if rel.liking < 0 {
        Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Addressee).no()
    } else if rel.familiarity < 10 {
        Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::Addressee).no()
    } else {
        Say::new(Act::Assert, Concept::Want).agent(Np::Speaker).thing(Np::Bare(Concept::Talk)).no()
    }
}

/// Whether a plan is a refusal to tell.
pub(crate) fn refused(plan: &SpeechPlan) -> bool {
    plan.utt.act == Act::Refuse
}

/// The reason a refusal of the one asked rests on, as a message (docs/lingua.md 22.16), by what decides it: a reserved one
/// (`secretive`) does not want to talk of it; else one who does not like the asker says that; else they do not want to talk. `None` when no valid message comes of it.
pub(crate) fn refusal_reason(me: PersonId, asker: PersonId, g: &Ground, secretive: bool) -> Option<lingua::mcl::Message> {
    let rel = g.soc.minds.relation(me, asker);
    let say = if !secretive && rel.liking < 0 {
        Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Addressee).no()
    } else {
        Say::new(Act::Assert, Concept::Want).agent(Np::Speaker).thing(Np::Bare(Concept::Talk)).no()
    };
    usable(say.message(), say.lossless())
}

/// "I don't lend coins.": why a loan of coins is refused when the purse could cover it.
pub(crate) fn coin_policy_reason() -> Option<lingua::mcl::Message> {
    let say = Say::new(Act::Assert, Concept::Lend).agent(Np::Speaker).thing(Np::Bare(Concept::Coin)).no();
    usable(say.message(), say.lossless())
}

/// The clause a plan gives as a cause, as a message; `None` for one the message cannot say whole ("It is late." has no
/// "it" in MCL) or that is not valid. A "know" of a person is said as its topic, as `refusal_reason` does.
pub(crate) fn reason_message(cause: &Content) -> Option<lingua::mcl::Message> {
    let mut c = cause.clone();
    if c.pred == Concept::Know && c.thing == Arg::None {
        c.thing = std::mem::replace(&mut c.patient, Arg::None);
    }
    // "it" (`Third(2)`) in "It is late." or "Tom does it." has no referent a message could hold.
    if [&c.agent, &c.thing, &c.patient, &c.place, &c.owner].into_iter().any(|x| *x == Arg::Third(2)) {
        return None;
    }
    let say = Say::of_content(Act::Assert, &c);
    usable(say.message(), say.lossless())
}

pub(super) fn usable(m: lingua::mcl::Message, whole: bool) -> Option<lingua::mcl::Message> {
    let unread = m.nodes.iter().any(|n| matches!(n, lingua::mcl::Node::Nx { .. }));
    (whole && !unread && m.validate().is_ok()).then_some(m)
}
