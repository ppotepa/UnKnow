//! What is told of a third person: an unknown name, a defence, a doubt, a question of the source, or belief.

use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::mcl::{Act as MAct, Ent, Message, Node, Role};
use lingua::response::Response;
use lingua::say::{Np, Say};
use lingua::speech_plan::{Reading, SpeechPlan, Utterance};

use super::{Reaction, Told};
use crate::answers::Said as _;
use crate::basis::Basis;
use crate::hear::{Hearing, Why};
use crate::slight::{DEFENDS_LIKING, DOUBTS_BELOW, DOUBTS_TRUST, TRUSTS_TELLER};

/// Whether the doer of the line told is someone named.
fn doer_named(m: &Message) -> bool {
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return false };
    roles.iter().any(|(r, id)| *r == Role::Agent && matches!(m.nodes.get(usize::from(id.0)), Some(Node::En(Ent::Name(_)))))
}

pub(super) fn react(t: &Told, r: &Reading, msg: &Message) -> Option<Reaction> {
    if msg.act != MAct::Assert {
        return None;
    }
    let people = &t.g.sim.world().people;
    let known = crate::hear::met(people, &t.g.soc.minds, t.me);
    let teller = t.g.soc.minds.relation(t.me, t.asker);
    let h = Hearing { listener: t.me, speaker: t.asker, trust: teller.trust, now: t.now, known: &known, likely: None };
    let line = match crate::hear::normalise_with(r, &h, t.tr.wide_memory, 100) {
        Ok(line) => line,
        Err(e) if e.why == Why::Name && doer_named(msg) => {
            let name = msg.names.first()?.clone();
            let unknown = Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::Name(name)).negated(true).register(t.reg).said();
            return Some(Reaction { plans: vec![unknown], basis: Basis::Inferred("people"), words: None });
        }
        Err(_) => return None,
    };
    let claim = &line.held.claim;
    if !(claim.is_deed() && claim.wrong()) {
        return None;
    }
    let accused = claim.doer().filter(|&p| p != t.me && p != t.asker)?;
    let (percent, _) = crate::plausible::plausible_with(claim, t.me, t.asker, t.g, t.tr.worldgraph);
    let theirs = t.g.soc.minds.relation(t.me, accused);
    let fixed = |words: Response, basis: Basis| Reaction { plans: vec![words.plan(t.reg)], basis, words: Some(words) };
    if theirs.liking >= DEFENDS_LIKING && theirs.trust >= teller.trust {
        let name = people.get(accused.index())?.name.split_whitespace().next()?.to_string();
        return Some(fixed(Response::Trusts { name, yes: true }, Basis::Inferred("bond")));
    }
    if teller.trust <= DOUBTS_TRUST || percent < DOUBTS_BELOW {
        return Some(fixed(Response::Doubtful, Basis::Inferred("doubt")));
    }
    if line.held.evidence < world::Evidence::Witnessed && teller.trust < TRUSTS_TELLER {
        return Some(Reaction { plans: vec![who_told(t)], basis: Basis::Inferred("source"), words: None });
    }
    Some(fixed(Response::Learnt, Basis::Told(t.asker)))
}

/// "Who told you that?"
fn who_told(t: &Told) -> SpeechPlan {
    let plan = Say::new(Act::Clarify, Concept::Tell).agent(Np::Asked).patient(Np::Addressee).register(t.reg).plan();
    SpeechPlan { utt: Utterance { act: Act::Clarify, ..plan.utt }, ..plan }
}
