//! An unmet need of a good is the work a resident has to give: what is said after it, and in its place when the line asks
//! when to start.

use super::*;
use lingua::response::Response;

#[allow(clippy::too_many_arguments)]
pub(in crate::reply) fn respond_one(me: PersonId, heard: &Analysis, reading: Option<&Reading>, whole: bool, known_words: bool,
    ctx: &mut Context, g: &Ground, now: GameTime, bias: i8, tr: &Trade) -> Out {
    let asker = ctx.owner.filter(|&a| a != me)?;
    let (said, deed, latency) = super::answer_one(me, heard, reading, whole, known_words, ctx, g, now, bias, tr)?;
    let reg = direct(said.register);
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
