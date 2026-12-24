//! What is told of a third person: an unknown name, a defence, a doubt, a question of the source, or belief.

use kernel::PersonId;
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Node, Role};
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

/// The one a line only speaks ill of ("Alta is a thief."), by the name it gives.
fn spoken_ill_of(m: &Message) -> Option<&str> {
    let Some(Node::Ev { concept, roles, .. }) = m.nodes.first() else { return None };
    if legend::name_of(*concept) != "Be" {
        return None;
    }
    let (_, id) = roles.iter().find(|(r, _)| *r == Role::Theme)?;
    let Some(Node::En(Ent::Name(k))) = m.nodes.get(usize::from(id.0)) else { return None };
    let sides = super::sides_of(m, &Ent::Name(*k));
    if sides.is_empty() || sides.iter().any(|&good| good) {
        return None;
    }
    m.names.get(usize::from(*k)).map(String::as_str)
}

pub(super) fn react(t: &Told, r: &Reading, msg: &Message) -> Option<Reaction> {
    if msg.act != MAct::Assert {
        return None;
    }
    let world = t.g.sim.world();
    let known = crate::hear::met(&world.people, &t.g.soc.minds, t.me);
    if let Some(name) = spoken_ill_of(msg) {
        // A place or the town called bad is no person spoken of.
        if name == world.name || world.places.iter().any(|p| p.name == name) {
            return None;
        }
        return match known(name) {
            Some(who) if who != t.me && who != t.asker => judged(t, who, 100, false, None),
            Some(_) => None,
            None => Some(unknown(t, name.to_string())),
        };
    }
    let teller = t.g.soc.minds.relation(t.me, t.asker);
    let h = Hearing { listener: t.me, speaker: t.asker, trust: teller.trust, now: t.now, known: &known, places: &world.places, likely: None };
    let line = match crate::hear::normalise_with(r, &h, t.tr.wide_memory, 100) {
        Ok(line) => line,
        Err(e) if e.why == Why::Name && doer_named(msg) => {
            let strange = msg.names.iter().find(|n| known(n).is_none() && crate::hear::spots::called(&world.places, n).is_none())?;
            return Some(unknown(t, strange.clone()));
        }
        Err(_) => return None,
    };
    let claim = &line.held.claim;
    // A wrong need not name whom it was done to: a theft of bread names no victim.
    if !claim.wrong() || super::negative(msg) {
        return None;
    }
    let accused = claim.doer().filter(|&p| p != t.me && p != t.asker)?;
    let (percent, _) = crate::plausible::plausible_with(claim, t.me, t.asker, t.g, t.tr.worldgraph);
    judged(t, accused, percent, line.held.evidence >= world::Evidence::Witnessed, Some(claim))
}

/// "I don't know Bedre.", or "Do you mean Bedre Harlley or Bedre Brantham?" of a name two of the known bear.
fn unknown(t: &Told, name: String) -> Reaction {
    if let Some(which) = crate::answers::which::ask(t.g, t.me, &name, t.reg) {
        return Reaction { plans: vec![which], basis: Basis::Inferred("people"), words: None };
    }
    let plan = Say::new(Act::Assert, Concept::Know).agent(Np::Speaker).thing(Np::Name(name)).negated(true).register(t.reg).said();
    Reaction { plans: vec![plan], basis: Basis::Inferred("people"), words: None }
}

/// What is said when ill is told of `accused`: a defence, a doubt, a question of the source, or belief.
fn judged(t: &Told, accused: PersonId, percent: u8, witnessed: bool, claim: Option<&know::claim::Claim>) -> Option<Reaction> {
    let teller = t.g.soc.minds.relation(t.me, t.asker);
    let theirs = t.g.soc.minds.relation(t.me, accused);
    let fixed = |words: Response, basis: Basis| Reaction { plans: vec![words.plan(t.reg)], basis, words: Some(words) };
    if theirs.liking >= DEFENDS_LIKING && theirs.trust >= teller.trust {
        let name = t.g.sim.world().people.get(accused.index())?.name.split_whitespace().next()?.to_string();
        return Some(fixed(Response::Trusts { name, yes: true }, Basis::Inferred("bond")));
    }
    if teller.trust <= DOUBTS_TRUST || percent < DOUBTS_BELOW {
        return Some(fixed(Response::Doubtful, Basis::Inferred("doubt")));
    }
    // One who was there itself is not asked who told it: "Kana attacked me."
    let party = claim.is_some_and(|c| c.involves(t.asker));
    if !witnessed && !party && teller.trust < TRUSTS_TELLER {
        return Some(Reaction { plans: vec![who_told(t)], basis: Basis::Inferred("source"), words: None });
    }
    claim.and_then(|c| super::held::of_claim(t, c)).or_else(|| Some(fixed(Response::Learnt, Basis::Told(t.asker))))
}

/// "Who told you that?"
fn who_told(t: &Told) -> SpeechPlan {
    let plan = Say::new(Act::Clarify, Concept::Tell).agent(Np::Asked).patient(Np::Addressee).register(t.reg).plan();
    SpeechPlan { utt: Utterance { act: Act::Clarify, ..plan.utt }, ..plan }
}
