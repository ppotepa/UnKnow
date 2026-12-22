//! A line read whole that no other step answers still gets an answer, built from its own message (rule 6 of the
//! constructions brief): one mechanism, not a case per line. It reads the act, the event and the roles only, and it
//! knows nothing the town does not: a yes or a no from the trade or the body, a refusal with the one whose work it
//! is, or a statement taken in and joined to the work on offer.
//!
//! - A request to make or build a thing: what the asker is sent to is the trade the graph names for it. No town can
//!   craft to order, so none accepts: the stall says what it holds, else "I can't make a knife." and who does.
//! - A statement about the speaker's own doing ("I can cut wood."): taken in, and, for a doing that is work, followed
//!   by the work there is.
//! - A wish of the listener asked ("Do you want the meat?"): no, except food when hungry.
//! - "Repeat that" read as a telling of the thing said: the last line again, or that nothing was said.
//!
//! What is asked with a role nobody fills is the ladder's ("I don't know where the boar is.", `fallback`).
use kernel::{GameTime, PersonId};
use lingua::acts::Act;
use lingua::marks::Register;
use lingua::mcl::{legend, Act as MAct, Ent, Message, Modality, Node, NodeId, Role};
use lingua::say::{Np, Say};
use lingua::speech_plan::SpeechPlan;
use lingua::concepts::Concept;
use worldgraph::{graph, Named};

use super::habit;
use super::me::Me;
use super::Said;
use crate::reply::Trade;
use crate::speech::Ground;

pub(crate) struct Ask<'a> {
    pub me: PersonId,
    pub asker: PersonId,
    pub now: GameTime,
    pub reg: Register,
    pub g: &'a Ground<'a>,
    pub tr: &'a Trade<'a>,
    /// The last line this resident said in this talk.
    pub again: Option<&'a SpeechPlan>,
}

/// The answer and the sentences after it.
pub(crate) struct Answer {
    pub plan: SpeechPlan,
    pub more: Vec<SpeechPlan>,
}

fn one(plan: SpeechPlan) -> Option<Answer> {
    Some(Answer { plan, more: Vec::new() })
}

/// The doings of a speaker that are work, so that one who tells of them hears of the work there is.
const WORK: [&str; 11] = ["Cut", "Build", "Bring", "Make", "Repair", "Sew", "Dig", "Plant", "Labour", "Aid", "Hunt"];
/// The other doings of a speaker that are only heard.
const HEARD: [&str; 4] = ["Pay", "Read", "Sell", "Wash"];
/// The deeds of making a thing that a resident can be asked for.
const MAKING: [&str; 4] = ["Make", "Build", "Repair", "Sew"];
/// The kinds of thing that are eaten.
const FOOD: [&str; 6] = ["Bread", "Meal", "Food", "Fish", "Meat", "Apple"];

/// The answer to a line nothing else answered; none for a line this mechanism has no honest answer to.
pub(crate) fn answer(a: &Ask, m: &Message) -> Option<Answer> {
    let Some(Node::Ev { concept, roles, attrs }) = m.nodes.first() else { return None };
    let role = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id): &(Role, NodeId)| m.nodes.get(usize::from(id.0)));
    let name = legend::name_of(*concept);
    let asked_of_me = matches!(role(Role::Agent), Some(Node::En(Ent::Addressee)));
    let by_speaker = matches!(role(Role::Agent), Some(Node::En(Ent::Speaker)));
    match m.act {
        MAct::Request | MAct::Order if asked_of_me && name == "Tell" && matches!(role(Role::Topic), Some(Node::En(Ent::Desc { concept, given: true, .. })) if legend::name_of(*concept) == "Thing") => {
            one(a.again.cloned().unwrap_or_else(|| super::talk::nothing_said(a.reg)))
        }
        MAct::Request | MAct::Order if asked_of_me && MAKING.contains(&name) => made(a, *concept, thing_of(role(Role::Theme))?),
        MAct::AskIf if asked_of_me && name == "Want" && !attrs.negative => {
            let food = thing_of(role(Role::Theme)).is_some_and(|c| FOOD.contains(&legend::name_of(c)));
            let hungry = food && Me::of(a.me, a.asker, a.now, a.g).is_some_and(|m| m.hungry());
            one(Say::bare(if hungry { Act::Accept } else { Act::Refuse }).register(a.reg).said())
        }
        MAct::Offer | MAct::Assert | MAct::Promise | MAct::Refuse if by_speaker && (WORK.contains(&name) || HEARD.contains(&name)) => {
            // "I see.": the line is taken in, whether it is of what one can do, will do or cannot do.
            let seen = Say::new(Act::Exclaim, Concept::See).agent(Np::Speaker).thing(Np::Dummy).register(a.reg).plan();
            // One who says they cannot, or will not, is not offered work.
            let able = WORK.contains(&name) && !attrs.negative && m.act != MAct::Refuse && matches!(attrs.modality, Modality::None | Modality::Can);
            let work = able.then(|| crate::reply::work_step(a.me, a.asker, a.g, a.tr, a.reg)).flatten()
                .filter(|p| p.utt.content.as_ref().is_some_and(|c| !c.neg));
            Some(Answer { plan: seen, more: work.into_iter().collect() })
        }
        _ => None,
    }
}

/// The kind a role names.
fn thing_of(node: Option<&Node>) -> Option<lingua::mcl::Concept> {
    match node? {
        Node::En(Ent::Desc { concept, .. } | Ent::Kind(concept)) => Some(*concept),
        _ => None,
    }
}

/// "Can you make me a knife?": what the asked one holds, else that they cannot, and whose work it is.
fn made(a: &Ask, deed: lingua::mcl::Concept, thing: lingua::mcl::Concept) -> Option<Answer> {
    let kind = lingua::concepts::from_mcl(thing)?;
    if let Some(stock) = crate::reply::kind_for(kind, a.me, a.g, true) {
        if !crate::reply::own_things(a.g, a.me, stock).is_empty() {
            let have = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::A(kind)).register(a.reg).said();
            return one(have);
        }
    }
    let cannot = Say::new(Act::Assert, lingua::concepts::from_mcl(deed)?).agent(Np::Speaker).thing(Np::A(kind))
        .verb_group(None, None, lingua::mcl::Modality::Can).no().register(a.reg).said();
    Some(Answer { plan: cannot, more: maker(a, thing).into_iter().collect() })
}

/// "The smith makes knives.": who of the town, or what trade, makes a thing, when the graph names one other than the asked.
fn maker(a: &Ask, thing: lingua::mcl::Concept) -> Option<SpeechPlan> {
    let gr = graph();
    let Some(Named::Concept(node)) = gr.named("legend", legend::name_of(thing)) else { return None };
    let act = gr.makers(node).into_iter().find(|&x| gr.act_spec(x).is_some_and(|y| y.0 == "make") && gr.doer_of(&gr.resolve(x)).is_some())?;
    let kind = gr.doer_of(&gr.resolve(act))?;
    let mine = a.g.sim.world().people.get(a.me.index()).and_then(|p| crate::graph_view::trade_entry(&p.trade));
    if mine.is_some_and(|k| gr.under(k, &gr.node(kind).id)) {
        return None;
    }
    let ask = habit::Ask { me: a.me, asker: a.asker, reg: a.reg, g: a.g, tr: a.tr, tongue: crate::speech::default_tongue() };
    habit::who_makes(&ask, gr, kind, node)
}

#[cfg(test)]
#[path = "unanswered_tests.rs"]
mod tests;
