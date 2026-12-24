//! People, talk and leaving (rows 35, 39, 40, 41 and 42 of the contract `family-questions.md`; packet P32c, second part).
//!
//! What it thinks of somebody is its own view, told only as `opinion::tells` allows: a resident that does not tell gives
//! no hint of why. Row 34 ("What do you think of Yora?"), 37 ("Who told you that?") and 38 ("Are you busy?") stay with
//! the older path. Where a row rests on the intention of the resident's own state (`presence::leaving`), it is said
//! with `Certainty::Think`: it is not a record of a talk.

use kernel::{GameTime, PersonId};
use lingua::response::{Leaving, Response};
use lingua::say::{Np, Say};
use lingua::acts::Act;
use lingua::concepts::Concept as C;
use lingua::marks::{Certainty, Register};
use lingua::speech_plan::SpeechPlan;
use lingua::mcl::{legend, Aspect, Ent, Modality, Node, Role, Tense};

use super::families::{cannot_say, np_person, np_place, refuse, resting, Ask, Event, Reply, Who};
use super::opinion::{self, Tells};
use super::people;
use super::presence::{self, Waiting};
use crate::basis::Basis;
use crate::episodes::Ending;
use crate::speech::Ground;
use super::Said as _;

/// How long after it went the cause of its going is still that of its state.
const GOING: u64 = 30 * GameTime::MINUTE;

pub(super) fn answer(a: &Ask, e: &Event) -> Option<Reply> {
    if e.negated {
        return None;
    }
    let agent = e.who(a, Role::Agent);
    // "Can we be friends?": about the two of them, from the bond.
    if friends_asked(e) && e.who(a, Role::Theme) == Who::Asker {
        return befriend(a);
    }
    // Row 35. Look-alike: "Does Yora trust you?" has a person as agent and is not told.
    if e.is("Have") && agent == Who::Me && trust_of(a, e).is_some() {
        return match trust_of(a, e)? {
            Who::Asker => trusts_asker(a),
            Who::Person(p) => trusts_person(a, p),
            _ => Reply::of(Say::bare(Act::Assert).certainty(Certainty::DontKnow).register(a.reg)),
        };
    }
    // Row 39. Look-alike: "Do I have to go?" has the asker as agent.
    if e.is("Go") && agent == Who::Me && e.attrs.modality == Modality::Must && e.who(a, Role::Goal) == Who::Other {
        return has_to_go(a);
    }
    // Row 41. Look-alike: "Who is Yora talking to?" has a person as agent.
    if e.is("Talk") && agent == Who::Me && e.past() && e.attrs.aspect == Some(Aspect::Ongoing) && e.who(a, Role::Recipient) == Who::Asked {
        return talked_to(a);
    }
    None
}

/// The person a "Trust of ..." description names, when the theme is that.
fn trust_of(a: &Ask, e: &Event) -> Option<Who> {
    let Some(Node::En(Ent::Desc { concept, of: Some(of), .. })) = e.node(Role::Theme) else { return None };
    if legend::name_of(*concept) != "Trust" {
        return None;
    }
    match e.m.nodes.get(usize::from(of.0))? {
    // "the mayor" is the one who holds the office
    Node::En(Ent::Desc { concept, .. }) if legend::name_of(*concept) == "Mayor" => {
        let q = super::query::Query { me: a.me, asker: a.asker, now: a.now, g: a.g, tr: a.tr };
        // with no mayor known it is not known whom it trusts
            Some(super::townmodel::leader(&q).filter(|&p| p != a.me && p != a.asker).map_or(Who::Me, Who::Person))
    }
        Node::En(ent) => match super::families::who_ent(a, e.m, ent) {
            w @ (Who::Person(_) | Who::Asker) => Some(w),
            _ => None,
        },
        _ => None,
    }
}

/// Row 35: the resident's own trust in somebody, told openly or not at all, so that a refusal gives no hint.
fn trusts_person(a: &Ask, whom: PersonId) -> Option<Reply> {
    let r = a.g.soc.minds.relation(a.me, whom);
    if r.familiarity == 0 {
        let unknown = Say::new(Act::Assert, C::Know).agent(Np::Speaker).thing(np_person(a, whom)?).negated(true).register(a.reg);
        return resting(Reply::of(unknown), Basis::Inferred("known"));
    }
    if opinion::of(a.me, whom, a.asker, a.g).tells != Tells::Openly {
        return refuse(a);
    }
    // Between the two limits it has no view of its own to tell.
    if r.trust.abs() < people::LIKED_AT {
        return Reply::of(Say::bare(Act::Assert).certainty(Certainty::DontKnow).register(a.reg));
    }
    let name = a.g.sim.world().people.get(whom.index())?.name.clone();
    resting(Reply::fixed(a, Response::Trusts { name, yes: r.trust > 0 }), Basis::Inferred("people"))
}

/// The resident's trust in the one it talks with, from the bond: one hardly met is not known, between the limits it has no view.
pub(crate) fn trusts(me: PersonId, asker: PersonId, g: &Ground, reg: Register) -> Reply {
    let r = g.soc.minds.relation(me, asker);
    let reply = |plan: SpeechPlan, words: Option<Response>, basis: Basis| Reply { plan, source: None, words, basis, why: None };
    if r.familiarity < 10 {
        let plan = Say::new(Act::Assert, C::Know).agent(Np::Speaker).thing(Np::Addressee).negated(true).register(reg).said();
        return reply(plan, None, Basis::Inferred("known"));
    }
    if r.trust.abs() < people::LIKED_AT {
        return reply(Say::bare(Act::Assert).certainty(Certainty::DontKnow).register(reg).said(), None, Basis::Inferred("nothing-held"));
    }
    let words = Response::TrustsYou { yes: r.trust > 0 };
    reply(words.plan(reg), Some(words), Basis::Inferred("people"))
}

/// "Do you trust me?"
fn trusts_asker(a: &Ask) -> Option<Reply> {
    Some(trusts(a.me, a.asker, a.g, a.reg))
}

/// Row 39: due to go now, by the line the engine acts on; else not yet.
fn has_to_go(a: &Ask) -> Option<Reply> {
    let going = presence::leaving(a.me, a.g, a.now);
    if going.when > a.now {
        return Reply::fixed(a, Response::StaysYet);
    }
    let mut s = Say::new(Act::Assert, C::Go).agent(Np::Speaker);
    if let Some(p) = going.to.filter(|&p| !super::going::home(a, p)) {
        s = s.place(np_place(a, p)?);
    }
    Reply::of(s.verb_group(None, None, Modality::Must).register(a.reg))
}

/// Row 41: the last talk of the resident with somebody else, from its episodes.
fn talked_to(a: &Ask) -> Option<Reply> {
    let Some(eps) = a.episodes else { return resting(cannot_say(a), Basis::Inferred("nothing-held")) };
    let people = a.g.sim.world().people.len() as u32;
    let last = (0..people).map(PersonId).filter(|&p| p != a.me && p != a.asker)
        .filter_map(|p| eps.of(a.me, p).last().map(|e| (e.end, p))).max();
    let Some((_, whom)) = last else { return resting(cannot_say(a), Basis::Inferred("nothing-held")) };
    Reply::of(Say::new(Act::Assert, C::Talk).agent(Np::Speaker).patient(np_person(a, whom)?).ongoing()
        .verb_group(Some(Tense::Past), Some(Aspect::Ongoing), Modality::None).register(a.reg))
}

/// Row 40, "Are you waiting for someone?": from its last talk with the asker only. That it waits for somebody else is
/// not the asker's to know, so about another it says only that it does not wait, or nothing.
pub(super) fn waiting(a: &Ask, whom: Option<PersonId>) -> Option<Reply> {
    let eps = a.episodes?;
    if let Some(other) = whom.filter(|&p| p != a.asker) {
        return match presence::waits_for(a.me, other, eps) {
            Waiting::Nothing => Reply::fixed(a, Response::AwaitsNobody),
            _ => resting(cannot_say(a), Basis::Inferred("nothing-held")),
        };
    }
    match presence::waits_for(a.me, a.asker, eps) {
        Waiting::Answer => Reply::fixed(a, Response::AwaitsAnswer),
        Waiting::Delivery => Reply::fixed(a, Response::AwaitsPromise),
        Waiting::Nothing => Reply::fixed(a, Response::AwaitsNobody),
    }
}

/// Row 42, "Why did you walk away?": only when its last talk with the asker ended by its own going, a short while ago.
/// No record keeps the cause, so it is read from its state now, which is the same state only for that while.
pub(super) fn why_left(a: &Ask) -> Option<Reply> {
    let Some(eps) = a.episodes else { return resting(cannot_say(a), Basis::Inferred("nothing-held")) };
    let last = eps.of(a.me, a.asker).last();
    if !last.is_some_and(|e| e.ending == Ending::Left && a.now.since(e.end) <= GOING) {
        return resting(cannot_say(a), Basis::Inferred("nothing-held"));
    }
    let going = presence::leaving(a.me, a.g, a.now);
    let say = match going.why {
        Leaving::Hunger => Say::new(Act::Assert, C::Want).agent(Np::Speaker).thing(Np::Bare(C::Eat)).verb_group(Some(Tense::Past), None, Modality::None),
        Leaving::Work | Leaving::Late => {
            let mut s = Say::new(Act::Assert, C::Go).agent(Np::Speaker).verb_group(Some(Tense::Past), None, Modality::Must);
            if let Some(p) = going.to.filter(|&p| !super::going::home(a, p)) {
                s = s.place(np_place(a, p)?);
            }
            s
        }
        _ => return resting(cannot_say(a), Basis::Inferred("nothing-held")),
    };
    Reply::of(say.certainty(Certainty::Think).register(a.reg))
}

fn friends_asked(e: &Event) -> bool {
    e.m.act == lingua::mcl::Act::AskIf && e.is("Be") && e.attrs.modality == Modality::Can
        && matches!(e.node(Role::Quality), Some(Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept))) if legend::name_of(*concept) == "Friend")
}

/// The liking of the one asked for the one asking, by the same numbers as "Do you like me?".
fn befriend(a: &Ask) -> Option<Reply> {
    let r = a.g.soc.minds.relation(a.me, a.asker);
    let say = if r.familiarity < 10 {
        Say::new(Act::Assert, C::Know).agent(Np::Speaker).thing(Np::Addressee).negated(true)
    } else {
        let like = Say::new(Act::Assert, C::Like).agent(Np::Speaker).patient(Np::Addressee);
        if r.liking >= people::LIKED_AT {
            like
        } else if r.liking <= -people::LIKED_AT {
            like.negated(true)
        } else {
            like.certainty(Certainty::DontKnow)
        }
    };
    resting(Reply::of(say.register(a.reg)), Basis::SelfModel)
}

/// Whether the event is of this family's rows (35, 39, 41), by concept and roles only.
pub(super) fn mine(e: &Event) -> bool {
    !e.negated
        && (friends_asked(e)
            || (e.is("Have") && e.is_me(Role::Agent) && matches!(e.node(Role::Theme), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Trust"))
            || (e.is("Go") && e.is_me(Role::Agent) && e.attrs.modality == Modality::Must)
            || (e.is("Talk") && e.is_me(Role::Agent) && e.past()))
}
