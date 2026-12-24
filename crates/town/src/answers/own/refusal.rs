//! Refusing to answer: the refusal plan, its reason and who is asked to keep a thing private.

use super::*;

/// "I won't say." (kin beyond the household, a likes and years are not in the world, so they are not told).
pub(crate) fn refuse_kin(a: &Ask) -> SpeechPlan {
    if a.intent { refusal(a) } else { plain_refusal() }
}

pub(super) fn plain_refusal() -> SpeechPlan {
    Say::new(Act::Refuse, Concept::Say).agent(Np::Speaker).register(Register::Polite).said()
}

/// A refusal that says its true reason (packet O4a), for a question the resident will not answer: to one it has hardly
/// met, "I don't know you." (two wordings by a draw of the pair and the day); otherwise, as the realizer has no verb for
/// distrust and none for "that is my business", "I won't say.". Used where the intent switch is on.
pub(crate) fn refusal(a: &Ask) -> SpeechPlan {
    let rel = a.g.soc.minds.relation(a.me, a.asker);
    if rel.familiarity < 10 {
        let seed = a.g.sim.world().params.seed;
        let pick = kernel::draw_below(seed, kernel::rng::stream::TALK, u64::from(a.me.0), REFUSAL_SALT ^ u64::from(a.asker.0), a.now.day(), 2);
        let reg = if pick == 0 { Register::Plain } else { Register::Polite };
        return Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).patient(Np::Addressee).no().register(reg).said();
    }
    plain_refusal()
}

/// The salt of the draw of `refusal`.
pub(super) const REFUSAL_SALT: u64 = 0x4f34_a001;

/// Whether a plan is a refusal to tell: a `Refuse`, or the "I don't know you." that `refusal` says.
pub(crate) fn refused(plan: &SpeechPlan) -> bool {
    plan.utt.act == Act::Refuse
        || (plan.utt.act == Act::Assert && plan.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Know && c.neg))
}

/// The reason a refusal of the one asked rests on, as a message (docs/lingua.md 22.16), by what decides it: one who does
/// not know the asker says so; a reserved one (`secretive`) does not want to talk of it; else one who does not like them
/// says that; else they do not want to talk. `None` when no valid message comes of it.
pub(crate) fn refusal_reason(me: PersonId, asker: PersonId, g: &Ground, secretive: bool) -> Option<lingua::mcl::Message> {
    let rel = g.soc.minds.relation(me, asker);
    let say = if rel.familiarity < 10 {
        Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::Addressee).no()
    } else if !secretive && rel.liking < 0 {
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
