//! Whether the one asked likes the one who asks, or a person it has met.
use super::*;

/// "Do you like me?": from the bond; one hardly met is not known.
pub(super) fn likes_asker(a: &Ask) -> SpeechPlan {
    let r = a.g.soc.minds.relation(a.me, a.asker);
    if r.familiarity < 10 {
        return Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::Addressee).negated(true).register(a.reg).said();
    }
    let like = Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Addressee);
    let say = if r.liking >= LIKED_AT {
        like
    } else if r.liking <= -LIKED_AT {
        like.negated(true)
    } else {
        like.certainty(Certainty::DontKnow)
    };
    say.register(a.reg).said()
}

/// "Do you like Fana?": a liking is told as far as the trust in the asker allows.
pub(crate) fn likes(a: &Ask, name: &str) -> SpeechPlan {
    let Some(who) = met(a, name) else { return strange(a, name) };
    let subject = a.g.sim.world().people[who.index()].name.clone();
    let open = tells(a.g.soc.minds.relation(a.me, a.asker).trust);
    let refusal = || Say::new(Act::Refuse, Concept::Say).agent(Np::Speaker).register(Register::Polite).said();
    if open == Tells::Not {
        return refusal();
    }
    let liking = a.g.soc.minds.relation(a.me, who).liking;
    let like = Say::new(Act::Assert, Concept::Like).agent(Np::Speaker).patient(Np::Name(subject.clone()));
    if liking >= LIKED_AT {
        like.register(a.reg).said()
    } else if liking <= -LIKED_AT {
        if open == Tells::Openly { like.negated(true).register(a.reg).said() } else { refusal() }
    } else {
        Say::new(Act::Assert, Concept::Be).agent(Np::Name(subject)).quality(Quality::Fine).register(a.reg).said()
    }
}
