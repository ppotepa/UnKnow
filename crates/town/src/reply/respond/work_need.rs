//! An unmet need of a good is the work a resident has to give: what is said after it, and in its place when the line asks
//! when to start.

use crate::answers::Said as _;
use super::*;
use lingua::response::Response;

#[allow(clippy::too_many_arguments)]
pub(in crate::reply) fn respond_one(me: PersonId, heard: &Analysis, reading: Option<&Reading>, whole: bool, known_words: bool,
    ctx: &mut Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Out {
    let asker = ctx.owner.filter(|&a| a != me)?;
    let (said, deed, latency) = super::answer_one(me, heard, reading, whole, known_words, ctx, g, now, bias, tr)?;
    let reg = direct(said.register);
    // "Do you sell candles?" quoted a price: the yes comes before it
    if let Some(out) = reading.filter(|r| r.utt.act == Act::AskIf && said.certainty != lingua::marks::Certainty::DontKnow
        && r.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Sell && c.agent == lingua::say::Arg::Addressee && !c.neg)
        && said.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Cost)).and(tr.beside)
    {
        out.borrow_mut().get_or_insert_with(Default::default).more.push((said, crate::basis::Basis::World("prices")));
        return Some((lingua::say::Say::bare(Act::Accept).certainty(lingua::marks::Certainty::Sure).register(Register::Plain).said(), deed, latency));
    }
    // "Is there a boar?" answered by a line about it: the yes comes first
    if let Some(out) = reading.filter(|r| r.utt.act == Act::AskIf && said.utt.act == Act::Assert && said.certainty != lingua::marks::Certainty::DontKnow
        && said.utt.content.as_ref().is_some_and(|c| !c.neg) && asks_of_the_beast(r)).and(tr.beside)
    {
        out.borrow_mut().get_or_insert_with(Default::default).more.insert(0, (said, crate::basis::Basis::World("requests")));
        return Some((lingua::say::Say::bare(Act::Accept).certainty(lingua::marks::Certainty::Sure).register(Register::Plain).said(), deed, latency));
    }
    // "What do you sell?" with an empty shelf: a maker says what it makes
    if reading.is_some_and(|r| matches!(r.utt.act, Act::AskWh(_)) && r.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Sell && c.agent == lingua::say::Arg::Addressee))
        && said.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Sell && c.neg)
    {
        if let (Some(out), Some(ware)) = (tr.beside, answers::selfmodel::wares(g, me, tr.worldgraph).first().and_then(|&w| lingua::concepts::from_mcl(w))) {
            let make = lingua::say::Say::new(Act::Assert, Concept::Make).agent(lingua::say::Np::Speaker).thing(lingua::say::Np::Bare(ware)).register(reg).plan();
            out.borrow_mut().get_or_insert_with(Default::default).more.push((make, crate::basis::Basis::SelfModel));
        }
    }
    let ask = answers::news::Ask { me, asker, now, reg, g, mentioned: &[] };
    let Some(need) = answers::news::own_need(&ask).filter(|n| n.utt.content == said.utt.content) else {
        return Some((said, deed, latency));
    };
    let Some(r) = reading else { return Some((need, deed, latency)) };
    let beside = |words: Option<Response>, more: Option<SpeechPlan>| {
        if let Some(out) = tr.beside {
            let mut slot = out.borrow_mut();
            let slot = slot.get_or_insert_with(Default::default);
            slot.words = words.or(slot.words.take());
            slot.more.extend(more.map(|plan| (plan, crate::basis::Basis::World("prices"))));
        }
    };
    // "When can I start?": the need is a delivery
    if r.utt.act == Act::AskWh(Wh::When) && tr.beside.is_some() {
        let words = Response::AwaitDelivery;
        let plan = words.plan(reg);
        beside(Some(words), None);
        return Some((plan, deed, latency));
    }
    // "What do you pay?": the price alone answers it
    if matches!(r.utt.act, Act::AskWh(_)) && r.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Pay) {
        return Some((answers::news::need_price(&ask).unwrap_or(need), deed, latency));
    }
    if let Some(pay) = answers::news::need_price(&ask) {
        beside(None, Some(pay));
    }
    Some((need, deed, latency))
}

/// "Is there a boar?": whether there is one at all, with nothing said of where or how.
fn asks_of_the_beast(r: &Reading) -> bool {
    use lingua::mcl::{legend, Ent, Node, Role};
    let message = crate::speech::default_tongue().heard(r).0;
    let Some(Node::Ev { concept, roles, attrs }) = message.nodes.first() else { return false };
    let at = |role: Role| roles.iter().find(|(x, _)| *x == role).and_then(|(_, id)| message.nodes.get(usize::from(id.0)));
    legend::name_of(*concept) == "Be" && !attrs.negative && matches!(attrs.tense, None | Some((lingua::mcl::Tense::Now, _)))
        && roles.iter().all(|(role, id)| *role == Role::Theme || *role == Role::Quality && message.nodes.get(usize::from(id.0)) == Some(&Node::En(Ent::Unknown)))
        && matches!(at(Role::Theme), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Boar")
}
