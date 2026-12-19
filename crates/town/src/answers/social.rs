//! People, talk and leaving (rows 35, 39, 40, 41 and 42 of the contract `family-questions.md`; packet P32c, second part).
//!
//! What it thinks of somebody is its own view, told only as `opinion::tells` allows: a resident that does not tell gives
//! no hint of why. Row 34 ("What do you think of Yora?"), 37 ("Who told you that?") and 38 ("Are you busy?") stay with
//! the older path. Where a row rests on the intention of the resident's own state (`presence::leaving`), it is said
//! with `Certainty::Think`: it is not a record of a talk.

use kernel::PersonId;
use lingua::english::lead::Leaving;
use lingua::english::say::{Np, Say};
use lingua::english::{Act, Certainty, Concept as C};
use lingua::mcl::{legend, Aspect, Ent, Modality, Node, Role, Tense};

use super::families::{cannot_say, np_person, np_place, Ask, Event, Reply, Who};
use super::opinion::{self, Tells};
use super::presence::{self, Waiting};
use crate::episodes::Ending;

pub(super) fn answer(a: &Ask, e: &Event) -> Option<Reply> {
    if e.negated {
        return None;
    }
    let agent = e.who(a, Role::Agent);
    // Row 35. Look-alike: "Does Yora trust you?" has a person as agent and is not told.
    if e.is("Have") && agent == Who::Me && trust_of(a, e).is_some() {
        return trusts(a, trust_of(a, e)?);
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
fn trust_of(a: &Ask, e: &Event) -> Option<PersonId> {
    let Some(Node::En(Ent::Desc { concept, of: Some(of), .. })) = e.node(Role::Theme) else { return None };
    if legend::name_of(*concept) != "Trust" {
        return None;
    }
    match e.m.nodes.get(usize::from(of.0))? {
        Node::En(ent) => match super::families::who_ent(a, e.m, ent) {
            Who::Person(p) => Some(p),
            _ => None,
        },
        _ => None,
    }
}

/// Row 35: the resident's own trust, in its own words, and only as far as it tells the asker.
fn trusts(a: &Ask, whom: PersonId) -> Option<Reply> {
    let tie = opinion::of(a.me, whom, a.asker, a.g);
    if tie.tells == Tells::Not {
        return cannot_say(a);
    }
    let r = a.g.soc.minds.relation(a.me, whom);
    let trust = Say::new(Act::Assert, C::Have).agent(Np::Speaker).thing(Np::Bare(C::Trust)).owner(np_person(a, whom)?).register(a.reg);
    if r.familiarity == 0 {
        return Reply::of(Say::new(Act::Assert, C::Know).agent(Np::Speaker).thing(np_person(a, whom)?).negated(true).register(a.reg));
    }
    // A guarded resident tells no more than that it holds no strong view.
    if tie.tells == Tells::Guarded {
        return Reply::of(trust.certainty(Certainty::Think));
    }
    // Distrust is not told: it gives no hint.
    if r.trust <= -20 {
        return cannot_say(a);
    }
    Reply::of(if r.trust >= 20 { trust } else { trust.certainty(Certainty::Think) })
}

/// Row 39: due to go now, by the line the engine acts on; else not yet.
fn has_to_go(a: &Ask) -> Option<Reply> {
    let going = presence::leaving(a.me, a.g, a.now);
    let must = |s: Say| s.verb_group(None, None, Modality::Must).certainty(Certainty::Think).register(a.reg);
    let mut s = Say::new(Act::Assert, C::Go).agent(Np::Speaker);
    if let Some(p) = going.to.filter(|&p| !super::going::home(a, p)) {
        s = s.place(np_place(a, p)?);
    }
    // Not yet due: it stays. A negated "must" would read as "must not".
    Reply::of(if going.when <= a.now { must(s) } else { Say::new(Act::Assert, C::Stay).agent(Np::Speaker).certainty(Certainty::Think).register(a.reg) })
}

/// Row 41: the last talk of the resident with somebody else, from its episodes.
fn talked_to(a: &Ask) -> Option<Reply> {
    let Some(eps) = a.episodes else { return cannot_say(a) };
    let people = a.g.sim.world().people.len() as u32;
    let last = (0..people).map(PersonId).filter(|&p| p != a.me && p != a.asker)
        .filter_map(|p| eps.of(a.me, p).last().map(|e| (e.end, p))).max();
    let Some((_, whom)) = last else { return cannot_say(a) };
    Reply::of(Say::new(Act::Assert, C::Talk).agent(Np::Speaker).patient(np_person(a, whom)?).ongoing()
        .verb_group(Some(Tense::Past), Some(Aspect::Ongoing), Modality::None).register(a.reg))
}

/// Row 40, "Are you waiting for someone?": from its last talk with the asker only. What it holds of that talk is said
/// as a plain fact ("I asked you."), never as a state of waiting the language has no word for.
pub(super) fn waiting(a: &Ask) -> Option<Reply> {
    let Some(eps) = a.episodes else { return cannot_say(a) };
    match presence::waits_for(a.me, a.asker, eps) {
        Waiting::Answer => Reply::of(Say::new(Act::Assert, C::Ask).agent(Np::Speaker).patient(Np::Addressee).register(a.reg)
            .verb_group(Some(Tense::Past), None, Modality::None)),
        Waiting::Delivery => Reply::of(Say::new(Act::Assert, C::Promise).agent(Np::Addressee).patient(Np::Speaker).register(a.reg)
            .verb_group(Some(Tense::Past), None, Modality::None)),
        Waiting::Nothing => cannot_say(a),
    }
}

/// Row 42, "Why did you walk away?": only when its last talk with the asker ended by its own going, and then what its
/// own state gives as the cause (hunger, the hour, work), as an intention with `Think`.
pub(super) fn why_left(a: &Ask) -> Option<Reply> {
    let Some(eps) = a.episodes else { return cannot_say(a) };
    if !matches!(presence::left(a.me, a.asker, eps), Some(Ending::Left | Ending::WalkedAway)) {
        return cannot_say(a);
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
        _ => return cannot_say(a),
    };
    Reply::of(say.certainty(Certainty::Think).register(a.reg))
}
