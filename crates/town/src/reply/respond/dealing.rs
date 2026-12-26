//! Prices, stock, takings, loans, promises and works: the dealing arms.

use super::*;

mod jobs;
mod sums;
mod wish;

use wish::{wish_met, wished};

/// The lines about work and counts that no other group may take first: they are the meeting of the resident's offers and
/// open price with a line that the readings give a shape the older groups would answer by hearsay or by asking back.
pub(super) fn work_group(a: &mut Arm) -> Option<Out> {
    let Arm { me, asker, g, tr, c, utt, player, message, reg, slow, .. } = *a;
    match utt.act {
        // "Can I work for you?", "I can work for you.": one who offers their labour seeks work of this resident.
        Act::Offer | Act::AskIf | Act::Request | Act::Promise if player && tr.intent && c.is_some_and(offers_labour) => Some(labour_offered(a)),
        // "What does it pay?", "Where do I begin?", "How do I get this job?": the facts of the opening told, else whom to ask.
        // "What do I do?" from one who told of their work asks for that back, whatever work was offered since.
        Act::AskWh(_) | Act::AskIf if player && tr.intent && !own_work_asked(utt.act, c, tr)
            // "Will you pay me?" of one who backs a request is answered from the request (`takeup::pay_me`)
            && !c.is_some_and(|c| answers::takeup_done::asks_pay(&answers::takeup::Ask { me, asker, now: a.now, reg: direct(a.reg), g, again: tr.again }, utt.act, c))
            && message.as_ref().is_some_and(|m| answers::offers::work_ask(m).is_some()
            && offer_in_talk(me, asker, &*a.ctx, g, tr, a.reg).is_some_and(|op| answers::offers::asked_of(m, &op).is_some())) => Some(job_asked(a)),
        // The same with no job told in this talk: what work there is, or none. "Which job?" is no question to one who spoke of no job.
        Act::AskWh(_) if player && tr.intent && !own_work_asked(utt.act, c, tr) && message.as_ref().is_some_and(|m| answers::offers::presumes_job(m) && !at_a_place(m))
            && offer_in_talk(me, asker, &*a.ctx, g, tr, a.reg).is_none() => Some(jobs::no_job_told(a)),
        // "What do you pay?" with no job told and none backed: whether there is work at all.
        Act::AskWh(Wh::HowMuch) if player && tr.intent && c.is_some_and(|c| c.pred == Concept::Pay && c.agent == Arg::Addressee && c.thing != Arg::Speaker && !c.neg && !crate::reply::reaction::in_the_past(c))
            && open_quote(g, me, asker).is_none() && !g.requests.iter().any(|r| r.backs(me))
            && offer_in_talk(me, asker, &*a.ctx, g, tr, a.reg).is_none() => Some(jobs::no_job_told(a)),
        // "Do you speak my language?": the one who understands the question does
        Act::AskIf if player && tr.organic && c.is_some_and(|c| c.pred == Concept::Have && c.agent == Arg::Addressee && !c.neg && matches!(c.thing, Arg::Thing { concept: Concept::SpeakSkill, .. })) =>
            Some(Some((Say::bare(Act::Accept).register(direct(reg)).plan(), None, 2 + slow))),
        // "I would like to buy something.": what there is to buy
        Act::Request if player && tr.organic && c.is_some_and(|c| c.pred == Concept::Buy && c.agent == Arg::Speaker && c.qty.is_none() && c.coins.is_none()
            && matches!(c.thing, Arg::Unknown | Arg::Thing { concept: Concept::Thing, .. })) => Some(what_sold_asked(a)),
        // "Three, please." after a price: the price of that count (`speech/repair.rs` lets the line through).
        Act::Request if player && tr.organic && last_quote(g, tr, me, asker).is_some() && names_a_count(utt.act, c) => Some(count_asked(a)),
        Act::Request if player && tr.organic && names_a_count(utt.act, c) && ware_in_talk(a).is_some() => Some(sums::another_asked(a)),

        // "I will give you one coin." with a ware the talk of: an offer for that ware, answered as the line taking it is.
        Act::Promise if player && tr.organic && open_quote(g, me, asker).is_none() && c.is_some_and(coins_given) && ware_in_talk(a).is_some() => Some(ware_offered(a)),

        // "I want that job.", "I will take the job.": the work this resident has just told is taken (`take_offer`).
        Act::Assert | Act::Promise | Act::Offer if player && tr.intent && open_quote(g, me, asker).is_none() && c.is_some_and(takes_offer)
            && offer_in_talk(me, asker, &*a.ctx, g, tr, a.reg).is_some() => Some(offer_taken(a)),
        // "I'll do it." after an offer of goods, "it" read as the ware it asks for: the offer told is taken.
        Act::Assert | Act::Promise | Act::Offer if player && tr.intent && open_quote(g, me, asker).is_none() && c.is_some_and(|c| does_wanted(a, c)) => Some(offer_taken(a)),
        // With one request backed, "the job" is that one, told in talk or not.
        Act::Assert | Act::Promise if player && tr.intent && open_quote(g, me, asker).is_none()
            && c.is_some_and(|c| c.pred == Concept::Take && takes_offer(c) && matches!(c.thing, Arg::Thing { concept: Concept::Job, .. }))
            && answers::takeup::sole_backed(me, g).is_some() => Some(jobs::sole_taken(a)),
        // "I will take the job." with no offer told: which job is asked.
        Act::Assert | Act::Promise if player && tr.intent && open_quote(g, me, asker).is_none()
            && c.is_some_and(|c| c.pred == Concept::Take && takes_offer(c) && matches!(c.thing, Arg::Thing { concept: Concept::Job, .. })) => Some(which_job(a)),
        _ => None,
    }
}

/// Whether the event asked about names where: "What can I do at the inn?".
fn at_a_place(m: &lingua::mcl::Message) -> bool {
    matches!(m.nodes.first(), Some(lingua::mcl::Node::Ev { roles, .. }) if roles.iter().any(|(r, _)| *r == lingua::mcl::Role::Place))
}

/// Whether a line asks the visitor's own work ("What do I do?") of one they told it to.
fn own_work_asked(act: Act, c: Option<&Content>, tr: &Trade) -> bool {
    act == Act::AskWh(Wh::What) && c.is_some_and(|c| c.pred == Concept::Do && c.agent == Arg::Speaker && c.thing == Arg::Asked)
        && held(tr.facts, crate::player_facts::Kind::Trade).is_some()
}

pub(super) fn dealing_group(a: &mut Arm) -> Option<Out> {
    let Arm { me, asker, g, tr, c, utt, player, .. } = *a;
    // A threat is no dealing: no promise to take, no duty, no price.
    let threat = a.message.as_ref().is_some_and(|m| crate::slight::classify(m, asker, me) == Some(crate::slight::Kind::Threat));
    if threat {
        return None;
    }
    // A room asked of one who keeps the inn is answered from its own house.
    if player && c.is_some_and(|c| !c.neg && matches!(c.thing, Arg::Thing { concept: Concept::Room, .. }) && !crate::reply::reaction::in_the_past(c)
        && matches!((c.pred, &c.agent), (Concept::Have, Arg::Addressee | Arg::None) | (Concept::Take, Arg::Speaker))) {
        if let Some(said) = crate::infer::lodging(me, g, direct(a.reg)) {
            return Some(Some((said, None, 2 + a.slow)));
        }
    }
    // "I would buy it if it was cheaper." after a price is haggling.
    if player && a.message.as_ref().is_some_and(sums::wants_cheaper) && (open_quote(g, me, asker).is_some() || price_said(tr)) {
        return Some(if price_said(tr) && open_quote(g, me, asker).is_none() { price_held(a) } else { too_much(a) });
    }
    match utt.act {
        // "I'll buy the bread.", "Some flour.": the ware the visitor means to buy is priced, so that a yes can close it.
        // "I want to sell my knife.": what the resident would pay for it, or no.
        Act::Assert if player && tr.organic && open_quote(g, me, asker).is_none() && c.is_some_and(|c| !c.neg && c.link.as_ref().is_none_or(|l| l.op == lingua::mcl::Op::Because)) && wished(a).is_some() => Some(wish_met(a)),
        // "Can I work here?", "I need work." to one short of a thing: the need and what it pays, as the plain question gets.
        Act::Assert if player && tr.intent && open_quote(g, me, asker).is_none() && c.is_some_and(|c| c.pred == Concept::Need && c.agent == Arg::Speaker && !c.neg && c.link.is_none()
            && matches!(c.thing, Arg::Thing { concept: Concept::Work | Concept::Job, .. }))
            && answers::news::own_need(&answers::news::Ask { me, asker, now: a.now, reg: direct(a.reg), g, mentioned: &[] }).is_some() => Some(work_asked(a)),
        // "Who has work?", "Is anyone hiring?": the same answer as to "I need work."
        Act::AskWh(Wh::Who) if player && tr.intent && c.is_some_and(|c| c.pred == Concept::Have && !c.neg && c.agent == Arg::Asked
            && matches!(c.thing, Arg::Thing { concept: Concept::Work | Concept::Job, .. })) => Some(work_asked(a)),
        // "Do you buy grain?", "I'll sell you my grain.": what the resident would pay for it, or no (`bid_for`).
        Act::AskIf | Act::Promise if player && tr.organic && c.is_some_and(|c| !c.neg && matches!(c.thing, Arg::Thing { .. })
            && ((c.pred == Concept::Buy && c.agent == Arg::Addressee && matches!(c.patient, Arg::None | Arg::Speaker))
                || (c.pred == Concept::Sell && c.agent == Arg::Speaker && matches!(c.patient, Arg::None | Arg::Addressee)))) => Some(bid_asked_of(a)),
        Act::AskWh(Wh::Whose) => Some(whose_asked(a)),
        // "Do you have anything cheaper?"
        Act::AskIf if player && a.message.as_ref().is_some_and(sums::asks_cheaper) => Some(sums::cheaper_asked(a)),
        // Whether the one asked has goods: a question about another person ("Does she have family?") is not this arm's.
        Act::AskIf if c.is_some_and(|c| c.pred == Concept::Have && matches!(c.agent, Arg::Addressee | Arg::None)) => Some(have_asked(a)),
        Act::AskWh(Wh::HowMuch) | Act::Request
            if c.is_some_and(|c| matches!(c.pred, Concept::Cost | Concept::Buy | Concept::Give | Concept::Take) || (c.pred == Concept::Sell && !c.neg && c.agent == Arg::Addressee && matches!(c.thing, Arg::Thing { concept, .. } if kind_for(concept, me, g, tr.organic).is_some()))) => Some(price_asked(a)),
        Act::AskIf if player && c.is_some_and(|c| c.pred == Concept::Sell && c.agent == Arg::Addressee
            && matches!(c.thing, Arg::Thing { .. }) && (!c.neg || matches!(c.time, Time::None | Time::Now))) => Some(sells_asked(a)),
        Act::AskWh(Wh::What) if player && c.is_some_and(|c| c.pred == Concept::Sell && !c.neg && c.agent == Arg::Addressee && (c.thing == Arg::Asked || c.patient == Arg::Asked)) => Some(what_sold_asked(a)),
        Act::Promise if c.is_some_and(|c| c.pred == Concept::Take) => Some(take_promised(a)),
        // "Here you are." or "Yes" with no price open (the deal is done, or none was asked): a word to the
        // player, never silence; the villagers do not thank one another.
        // Coins held out with no price open and nothing owed: they are not wanted.
        Act::AskIf if player && tr.organic && open_quote(g, me, asker).is_none() && coins_shown(a)
            && !tr.debts.iter().any(|d| d.by == asker && d.to == me && d.state != answers::families::DebtState::Kept) =>
            Some(nothing_owed(a)),
        // Packet OF: "Yes." or "No." to the question back of the ladder is its answer, never "I see.".
        Act::Accept | Act::Refuse if tr.ladder && c.is_none() && answers::fallback::asked_question_back(tr.again) && open_quote(g, me, asker).is_none() => Some(answer_back_given(a)),
        Act::Accept => Some(yes_said(a)),
        // A bare "No." declines what was asked or offered and is taken kindly, a price standing or not.
        Act::Refuse if tr.organic && c.is_none() => Some(no_said(a)),
        // "Too much": the seller comes down by a bounded step, or holds. Nothing changes hands.
        Act::Refuse if c.is_some_and(|c| c.pred == Concept::Buy) && open_quote(g, me, asker).is_some() => Some(too_much(a)),
        // "Too much" with no price said yet: the ware of the talk is priced; else the ware named is let go, or asked for.
        Act::Refuse if player && tr.organic && c.is_some_and(|c| c.pred == Concept::Buy) => Some(dear_unquoted(a)),
        // "I do not want to eat.": what the visitor declines to do themselves is taken as a bare no is; no part of it is asked about.
        Act::Refuse if player && tr.organic && c.is_some_and(|c| c.agent == Arg::Speaker) => Some(no_said(a)),
        // "How about four": taken at or above the floor, else met halfway or held.
        Act::Propose if c.is_some_and(|c| c.pred == Concept::Pay && c.coins.is_some()) && open_quote(g, me, asker).is_some() => Some(counter_proposed(a)),
        // "How much wheat do you have?": the believed quantity, never the world's.
        Act::AskWh(w @ (Wh::HowMuch | Wh::HowMany)) if tr.organic && (player || w == Wh::HowMuch) && c.is_some_and(|c| c.pred == Concept::Have && c.agent == Arg::Addressee) => Some(how_much_held(a)),
        Act::Request if player && tr.organic && c.is_some_and(sums::sum_for_it) && !sums::just_declined(tr) => Some(sums::sum_asked(a)),
        // "Lend me ten coins.": a refusal that says why (what is held is the ledger's, not invented).
        Act::Request if c.is_some_and(|c| c.pred == Concept::Lend && c.coins.is_some()) => Some(lend_coins_asked(a)),
        Act::Request if c.is_some_and(|c| c.pred == Concept::Borrow || (c.pred == Concept::Lend && c.coins.is_none() && matches!(c.thing, Arg::Thing { .. }))) => Some(borrow_asked(a)),
        Act::Propose if c.is_some_and(|c| c.pred == Concept::Build) => Some(build_proposed(a)),
        Act::Promise if player && open_quote(g, me, asker).is_some() && c.is_some_and(|c| c.agent == Arg::Speaker && c.pred == Concept::Give && !c.neg && c.coins.is_some() && matches!(c.time, Time::None | Time::Now) && matches!(c.patient, Arg::None | Arg::Addressee)) => Some(pay_promised(a)),
        // With norms a promise of any verb the speaker does themselves is taken (it makes a duty, `norms.rs`); an offer to do
        // a posted request is `answers::takeup`'s, above.
        Act::Promise if c.is_some_and(|c| (c.agent == Arg::Speaker || a.message.as_ref().is_some_and(wish::own_timed_deed)) && (matches!(c.pred, Concept::Bring | Concept::Give) || (tr.norms && player && !c.neg && c.link.is_none()))) => Some(promise_taken(a)),
        Act::AskWh(Wh::What) if c.is_some_and(|c| c.pred == Concept::Build && c.patient == Arg::Asked) => Some(build_status(a)),
        // What nothing above takes and would end in "what do you mean?" is answered from its message.
        _ if player && tr.organic => unanswered(a).map(Some),
        _ => None,
    }
}

fn unanswered(a: &mut Arm) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    // A question about the town's own matters is the files' to answer.
    if answers::canon::asks(a.utt.act, a.c) { return None; }
    let Arm { me, asker, g, now, reg, slow, tr, message, .. } = *a;
    let ask = answers::unanswered::Ask { me, asker, now, reg: direct(reg), g, tr, again: tr.again };
    Some(unanswered_out(tr, answers::unanswered::answer(&ask, message.as_ref()?)?, slow))
}

/// The answer as the reply of the turn, with the sentences after it beside the plan.
pub(super) fn unanswered_out(tr: &Trade, said: answers::unanswered::Answer, slow: u32) -> (SpeechPlan, Option<Deed>, u32) {
    resting_on(tr, crate::basis::Basis::Formula);
    if let (Some(out), Some(words)) = (tr.beside, said.words) {
        out.borrow_mut().get_or_insert_with(Default::default).words = Some(words);
    }
    if let (Some(out), false) = (tr.beside, said.more.is_empty()) {
        out.borrow_mut().get_or_insert_with(Default::default).more = said.more.into_iter().map(|p| (p, crate::basis::Basis::World("trade"))).collect();
    }
    (said.plan, None, 2 + slow)
}

fn nothing_owed(a: &mut Arm) -> Out {
    Some((lingua::say::coins_unwanted(a.reg), None, 2 + a.slow))
}

/// "Here is the money.", "Here are the coins.": read as a question of where the coins are with one part not
/// taken in (the lead's reader), which "Is the money here?" has not.
fn coins_shown(a: &Arm) -> bool {
    use lingua::mcl::{legend, Ent, Node, Role};
    let Some(m) = a.message.as_ref() else { return false };
    let Some(Node::Ev { roles, .. }) = m.nodes.first() else { return false };
    let role = |r: Role| roles.iter().find(|(x, _)| *x == r).and_then(|(_, id)| m.nodes.get(usize::from(id.0)));
    matches!(role(Role::Theme), Some(Node::En(Ent::Desc { concept, .. })) if legend::name_of(*concept) == "Coin")
        && matches!(role(Role::Quality), Some(Node::En(Ent::Unknown)))
}

pub(super) fn whose_asked(a: &mut Arm) -> Out {
    let Arm { me, g, reg, slow, tr, c, .. } = *a;
    let ctx = &mut *a.ctx;
    resting_on(tr, crate::basis::Basis::World("ownership"));
    whose(me, c?, ctx, g, reg, slow)
}

pub(super) fn have_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, c, .. } = *a;
    let ctx = &mut *a.ctx;
    resting_on(tr, crate::basis::Basis::World("stock"));
    have(me, asker, now, c?, ctx, g, reg, slow, tr)
}

pub(super) fn price_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, c, utt, .. } = *a;
    let ctx = &mut *a.ctx;
    resting_on(tr, crate::basis::Basis::World("prices"));
    // "How much would you give me for a hide?": the asker offers to sell (packets OG): what the resident would pay.
    if (tr.guard_sales || tr.og.on()) && utt.act == Act::AskWh(Wh::HowMuch) {
        if let Some(said) = sell_offer(me, c?, g, now, reg, slow) {
            return Some(said);
        }
    }
    // "What does it cost?" with no ware to hold "it": the ware of the talk, else the prices of the counter.
    let c = &crate::reply::thing_asked(a.message.as_ref(), c?, ctx);
    let unnamed = !matches!(c.thing, Arg::Thing { concept, .. } if concept != Concept::Thing);
    if a.player && c.pred == Concept::Cost && unnamed && c.quality.is_none() && open_quote(g, me, asker).is_none()
        && priced(me, c, ctx, g, tr.focus_on).is_none() && !price_list(me, asker, g, reg, tr).is_empty() {
        return unheld_price(a, None);
    }
    let said = price(me, asker, c, ctx, g, reg, slow, tr.quote());
    // Asked the price of more than there is, the price of one follows "I only have one."
    if let (Arg::Thing { concept, .. }, Some(count), Some(out)) = (&c.thing, c.qty, tr.beside) {
        let held = kind_for(*concept, me, g, tr.organic).map_or(0, |k| sale_stock(g, me, k));
        if a.player && c.pred == Concept::Cost && held > 0 && count > held {
            let mut one = c.clone();
            one.qty = None;
            if let Some((plan, _, _)) = price(me, asker, &one, ctx, g, reg, slow, tr.quote()) {
                out.borrow_mut().get_or_insert_with(Default::default).more = vec![(plan, crate::basis::Basis::World("trade"))];
            }
        }
    }
    said
}

/// A price or a sum with no open offer to hold it: the ware named or talked of is priced, else the counter's prices are said.
fn unheld_price(a: &mut Arm, named: Option<Concept>) -> Out {
    let ware = named.or_else(|| ware_in_talk(a));
    let Arm { me, asker, g, reg, slow, tr, .. } = *a;
    resting_on(tr, crate::basis::Basis::World("prices"));
    if let Some(ware) = ware {
        let ctx = &mut *a.ctx;
        let mut k = Content::new(Concept::Cost);
        k.thing = Arg::Thing { concept: ware, det: Det::The, referent: None };
        return price(me, asker, &k, ctx, g, reg, slow, tr.quote());
    }
    let mut plans = price_list(me, asker, g, reg, tr).into_iter();
    let Some(first) = plans.next() else {
        return Some((lingua::response::Response::WhichItem.plan(reg), None, 2 + slow));
    };
    if let Some(out) = tr.beside {
        out.borrow_mut().get_or_insert_with(Default::default).more = plans.map(|p| (p, crate::basis::Basis::World("trade"))).collect();
    }
    Some((first, None, 2 + slow))
}

pub(super) fn sells_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, c, .. } = *a;
    let ctx = &mut *a.ctx;
    resting_on(tr, crate::basis::Basis::World("prices"));
    price(me, asker, c?, ctx, g, reg, slow, tr.quote())
}

pub(super) fn what_sold_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, c, .. } = *a;
    resting_on(tr, crate::basis::Basis::World("stock"));
    let asked_place = &c?.place;
    let place = answers::place::meant(&answers::place::Ask { me, asker, now, reg, g }, asked_place);
    if *asked_place != Arg::None && place.is_none() {
        return Some((answers::nonanswer::not_known(None, reg), None, 3 + slow));
    }
    Some((wares(me, asker, place, g, reg, tr), None, 3 + slow))
}

pub(super) fn take_promised(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, c, .. } = *a;
    let ctx = &mut *a.ctx;
    let wanted = c.and_then(|c| c.qty);
    resting_on(tr, crate::basis::Basis::World("stock"));
    if tr.organic && open_quote(g, me, asker).is_none() {
        return unquoted(me, asker, c?, ctx, g, reg, slow, tr.quote());
    }
    // "I'll take the cheaper one": the reader has named the thing, and its price is the one open
    let named = c.and_then(|c| match c.thing {
        Arg::Thing { referent: Some(r), .. } => tr.open.iter().find(|q| q.thing.0 == r && q.me == me && q.asker == asker).copied(),
        _ => None,
    });
    match named {
        Some(q) if g.quote != Some(q) => buy(me, asker, wanted, ctx, &g.with_quote(Some(q)), reg, slow, tr.stock()),
        _ => buy(me, asker, wanted, ctx, g, reg, slow, tr.stock()),
    }
}

pub(super) fn answer_back_given(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, utt, .. } = *a;
    let lad = answers::fallback::Lad { me, asker, now, reg, g, again: tr.again };
    Some((answers::fallback::answer_back(&lad, utt.act == Act::Accept)?, None, 2 + slow))
}

pub(super) fn yes_said(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, .. } = *a;
    let ctx = &mut *a.ctx;
    let sure = |act, content| plan(act, content, Certainty::Sure, reg);
    // A bare "yes" to the listener's own question about the talk ("Pardon?", "Which item?", the repair of a line) answers
    // that question, however a price stands open: only a "yes" to the price itself, or to nothing asked, may close a sale.
    let answering_repair = tr.organic && tr.again.is_some_and(|p| p.utt.act == Act::Clarify);
    // A bare "yes" binds to exactly one live thing (`confirm.rs`): the offer the last line quoted, or the one live offer;
    // the question it follows, a greeting or nothing live closes no sale; two live offers ask which.
    // The binding is a switch (off: the older route buys what the talk quotes, as before).
    let sale = if !confirm::binding() {
        if answering_repair { None } else { buy(me, asker, None, ctx, g, reg, slow, tr.stock()) }
    } else {
        let bound = if answering_repair { confirm::Yes::Question } else { confirm::bind_yes(tr.open, g.quote, me, asker, tr.again) };
        if bound == confirm::Yes::Which && g.quote.is_none() {
            // Two offers stand and neither was said last: which is meant is asked.
            return Some((lingua::response::Response::WhichItem.plan(reg), None, 2 + slow));
        }
        match bound {
            confirm::Yes::Offer(q) => buy(me, asker, None, ctx, &g.with_quote(Some(q)), reg, slow, tr.stock()),
            // Of several offers the last one said is meant.
            confirm::Yes::Which => buy(me, asker, None, ctx, g, reg, slow, tr.stock()),
            _ => None,
        }
    };
    sale.inspect(|_| resting_on(tr, crate::basis::Basis::World("stock"))).or_else(|| {
    // A bare "yes" to "Which item do you mean?" names nothing: it is asked again.
    if let Some(asked) = tr.again.filter(|p| p.utt == lingua::say::which_item(p.register).utt) {
        return Some((asked.clone(), None, 2 + slow));
    }
    // "Here you are." closes a deal, and is thanked; an "Ok." with nothing open is a short acknowledgement, or no word.
    let dealt = tr.again.is_some_and(|p| {
        matches!(p.utt.act, Act::Accept | Act::Offer | Act::Thank)
            // what is only heard or not known of a sale ("I believe Fana sells books.") is no deal of the two
            || (p.certainty == Certainty::Sure && crate::line::has_pred(p, &[Concept::Sell, Concept::Cost, Concept::Give, Concept::Bring, Concept::Lend, Concept::Pay]))
    });
    if tr.organic && !dealt {
        let ask = answers::talk::Ask { me, asker, now, reg, g, again: tr.again };
        return answers::talk::acknowledge(&ask, false).map(|p| (p, None, 1 + slow));
    }
    (asker.index() >= g.sim.bodies().len()).then(|| (sure(Act::Thank, None), None, 2 + slow))
})
}

pub(super) fn no_said(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, .. } = *a;
    let ask = answers::talk::Ask { me, asker, now, reg, g, again: tr.again };
    answers::talk::acknowledge(&ask, true).map(|p| (p, None, 1 + slow))
}

/// Whether the last line said was a price.
fn price_said(tr: &Trade) -> bool {
    tr.again.is_some_and(|p| p.utt.act == Act::Assert && p.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Cost && !c.neg))
}

/// Too dear after prices that opened no offer: the lowest price said is the lowest there is.
fn price_held(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, .. } = *a;
    resting_on(tr, crate::basis::Basis::World("prices"));
    let lowest = price_list(me, asker, g, reg, tr).iter().filter_map(|p| p.utt.content.as_ref()?.coins).min();
    let Some(coins) = lowest else { return Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 2 + slow)) };
    let words = lingua::response::Response::LastPrice { coins, counter: false };
    let said = words.plan(reg);
    if let Some(out) = tr.beside {
        out.borrow_mut().get_or_insert_with(Default::default).words = Some(words);
    }
    Some((said, None, 2 + slow))
}

fn dear_unquoted(a: &mut Arm) -> Out {
    if price_said(a.tr) {
        return price_held(a);
    }
    let ware = ware_in_talk(a);
    let Arm { me, asker, g, reg, slow, tr, c, .. } = *a;
    if let Some(ware) = ware {
        let ctx = &mut *a.ctx;
        resting_on(tr, crate::basis::Basis::World("prices"));
        let mut k = Content::new(Concept::Buy);
        k.thing = Arg::Thing { concept: ware, det: Det::Bare, referent: None };
        return price(me, asker, &k, ctx, g, reg, slow, tr.quote());
    }
    if c.is_some_and(|c| matches!(c.thing, Arg::Thing { .. })) {
        return no_said(a);
    }
    unheld_price(a, None)
}

pub(super) fn too_much(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, .. } = *a;
    let ctx = &mut *a.ctx;
    resting_on(tr, crate::basis::Basis::World("prices"));
    come_down(me, asker, ctx, g, reg, slow, tr.stock())
}

pub(super) fn counter_proposed(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, c, .. } = *a;
    let ctx = &mut *a.ctx;
    resting_on(tr, crate::basis::Basis::World("prices"));
    counter(me, asker, c?.coins?, ctx, g, reg, slow, tr.stock())
}

pub(super) fn how_much_held(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, c, player, .. } = *a;
    let ctx = &mut *a.ctx;
    let count = stock_answer(me, c?, ctx, g, now, reg, slow)?;
    resting_on(tr, crate::basis::Basis::World("stock"));
    if player && count.0.certainty == Certainty::DontKnow {
        have(me, asker, now, c?, ctx, g, reg, slow, tr)
    } else {
        Some(count)
    }
}

pub(super) fn lend_coins_asked(a: &mut Arm) -> Out {
    let Arm { me, g, reg, slow, tr, c, .. } = *a;
    resting_on(tr, crate::basis::Basis::World("ledger"));
    let said = lend_refusal(me, c?, g, reg);
    // Why the loan was refused is kept with the decision, so "Why not?" is answered after other lines too.
    let why = match said.utt.content.as_ref().and_then(|c| c.reason.as_deref()) {
        Some(reason) => answers::own::reason_message(reason),
        None => answers::own::coin_policy_reason(),
    };
    decided_because(tr, why);
    Some((said, None, 3 + slow))
}

pub(super) fn borrow_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, now, reg, slow, tr, c, player, .. } = *a;
    let ctx = &mut *a.ctx;
    let today = now.day() as u32;
    resting_on(tr, crate::basis::Basis::World("ledger"));
    borrow(me, asker, c?, ctx, g, reg, slow, today, player)
}

pub(super) fn build_proposed(a: &mut Arm) -> Out {
    let Arm { me, g, reg, slow, tr, c, player, .. } = *a;
    resting_on(tr, crate::basis::Basis::World("works"));
    road(me, c?, g, reg, slow, player)
}

pub(super) fn pay_promised(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, c, .. } = *a;
    let ctx = &mut *a.ctx;
    resting_on(tr, crate::basis::Basis::World("prices"));
    counter(me, asker, c?.coins?, ctx, g, reg, slow, tr.stock())
}

pub(super) fn promise_taken(a: &mut Arm) -> Out {
    let Arm { now, reg, slow, c, .. } = *a;
    let today = now.day() as u32;
    let sure = |act, content| plan(act, content, Certainty::Sure, reg);
    let k = c?.clone();
    let due = day_of(&k.time, today);
    // Thanks for goods to be brought, a payment is agreed to; any other promise is only taken in ("I see.").
    let said = match k.pred {
        Concept::Bring | Concept::Give => sure(Act::Thank, None),
        // A payment promised is agreed to.
        Concept::Pay => {
            if let Some(out) = a.tr.beside {
                out.borrow_mut().get_or_insert_with(Default::default).words = Some(lingua::response::Response::Agreed);
            }
            lingua::response::Response::Agreed.plan(reg)
        }
        _ => understood(reg),
    };
    Some((said, Some(Deed::Promise { what: k, due_day: due }), 3 + slow))
}

pub(super) fn build_status(a: &mut Arm) -> Out {
    let Arm { me, g, reg, slow, tr, c, .. } = *a;
    resting_on(tr, crate::basis::Basis::World("works"));
    Some((status(me, c?, g, reg), None, 3 + slow))
}

/// A statement of taking up the work named: "I want that job.", "I will take the job."; what is taken is the offer told.
fn takes_offer(c: &Content) -> bool {
    let work = matches!(c.thing, Arg::Thing { concept: Concept::Job | Concept::Work, .. });
    // "I'll do it.", "I will take it.": the work just told is what "it" is, or the help it was told as.
    let it = matches!(c.thing, Arg::Unknown | Arg::None | Arg::Thing { concept: Concept::Help, .. });
    c.agent == Arg::Speaker && !c.neg && c.link.is_none() && !crate::reply::reaction::in_the_past(c) && match c.pred {
        Concept::Do | Concept::Take => work || it,
        Concept::Want => work,
        _ => false,
    }
}

/// Whether a line says the speaker will do a thing that the offer in talk asks to be brought.
fn does_wanted(a: &Arm, c: &Content) -> bool {
    let Arg::Thing { concept, .. } = c.thing else { return false };
    let Some(item) = crate::reply::goods::kind_of(concept).and_then(crate::reply::goods::item_of) else { return false };
    c.pred == Concept::Do && c.agent == Arg::Speaker && !c.neg && c.link.is_none()
        && offer_in_talk(a.me, a.asker, a.ctx, a.g, a.tr, a.reg).is_some_and(|op| op.wants.iter().any(|(w, _)| *w == item))
}

pub(super) fn offer_taken(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, .. } = *a;
    resting_on(tr, crate::basis::Basis::World("offers"));
    let op = offer_in_talk(me, asker, &*a.ctx, g, tr, reg)?;
    take_offer(me, asker, &op, g, tr, reg, slow)
}

pub(super) fn which_job(a: &mut Arm) -> Out {
    let Arm { reg, slow, tr, .. } = *a;
    resting_on(tr, crate::basis::Basis::Formula);
    let words = lingua::response::Response::WhichJob;
    let plan = words.plan(reg);
    if let Some(out) = tr.beside {
        out.borrow_mut().get_or_insert_with(Default::default).words = Some(words);
    }
    Some((plan, None, 2 + slow))
}

pub(super) fn work_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, .. } = *a;
    resting_on(tr, crate::basis::Basis::World("offers"));
    Some((work_step(me, asker, g, tr, reg)?, None, 3 + slow))
}

pub(super) fn bid_asked_of(a: &mut Arm) -> Out {
    let Arm { me, g, now, reg, slow, tr, c, .. } = *a;
    resting_on(tr, crate::basis::Basis::World("stock"));
    bid_for(me, c?, g, now, reg, slow)
}

/// The event of labouring done by the speaker for the one addressed (or where they are): the one class of lines that
/// seek work of this resident, whatever its act (an offer, a question whether one can, a request to be let).
fn offers_labour(c: &Content) -> bool {
    c.pred == Concept::WorkV && c.agent == Arg::Speaker && !c.neg && c.link.is_none()
        && matches!(c.place, Arg::None | Arg::Unknown | Arg::Addressee | Arg::Asked)
}

pub(super) fn labour_offered(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, .. } = *a;
    resting_on(tr, crate::basis::Basis::World("offers"));
    // What "Do you have work for me?" gets: the offer of their own, else what the board of work answers.
    Some((work_step(me, asker, g, tr, reg)?, None, 3 + slow))
}

pub(super) fn count_asked(a: &mut Arm) -> Out {
    let Arm { me, asker, g, reg, slow, tr, c, .. } = *a;
    let ctx = &mut *a.ctx;
    resting_on(tr, crate::basis::Basis::World("prices"));
    let q = last_quote(g, tr, me, asker)?;
    requote(me, asker, c?.qty?, ctx, &g.with_quote(Some(q)), reg, slow, tr.stock())
}

/// The price this pair last had open: the one of the talk now, else the last of those still standing.
pub(super) fn last_quote(g: &Ground, tr: &Trade, me: PersonId, asker: PersonId) -> Option<Quote> {
    g.quote.into_iter().chain(tr.open.iter().rev().copied()).find(|q| q.me == me && q.asker == asker && sale_stands(g, me, q.thing, q.qty))
}

pub(super) fn job_asked(a: &mut Arm) -> Out {
    use answers::offers::WorkAsk;
    let Arm { me, asker, g, reg, slow, tr, message, utt, c, .. } = *a;
    resting_on(tr, crate::basis::Basis::World("offers"));
    let what = answers::offers::work_ask(message.as_ref()?)?;
    let op = offer_in_talk(me, asker, &*a.ctx, g, tr, reg)?;
    // The opening stays the newest matter of the talk while it is asked about.
    a.ctx.mention(RefKind::Person(op.issuer));
    let q = answers::query::Query { me, asker, now: g.sim.now(), g, tr };
    let reg = direct(reg);
    // Each question is answered by what the resident holds for it, so that two different questions are never one line.
    let said = match what {
        WorkAsk::Where | WorkAsk::Pay | WorkAsk::Needs => answers::offers::held_line(&q, &op, what, reg),
        WorkAsk::What => answers::offers::tell_line(&q, &op, reg),
        WorkAsk::Whom => answers::offers::employer_line(&q, &op, reg),
        WorkAsk::How => return ask_whom(me, asker, &op, g, reg, slow),
        // When to come is the issuer's to say.
        WorkAsk::When => answers::offers::issuer_line(&q, &op, reg),
    };
    // What the resident does not hold, it says it does not know.
    let said = said.or_else(|| crate::answers::nonanswer::question_not_known(utt.act, c?).map(|p| SpeechPlan { register: reg, ..p }));
    Some((said.unwrap_or_else(|| answers::nonanswer::not_known(None, reg)), None, 3 + slow))
}

/// A promise of coins to the addressee, with nothing named that they are for.
fn coins_given(c: &Content) -> bool {
    c.agent == Arg::Speaker && c.pred == Concept::Give && !c.neg && c.coins.is_some() && c.link.is_none()
        && matches!(c.time, Time::None | Time::Now) && matches!(c.patient, Arg::None | Arg::Addressee)
}

/// The ware that was last the topic of this talk: a kind in focus that this resident's trade knows.
fn ware_in_talk(a: &Arm) -> Option<Concept> {
    ware_focused(a.ctx, a.me, a.g)
}

/// The ware the talk is on, if it is one the town has.
pub(super) fn ware_focused(ctx: &Context, me: PersonId, g: &Ground) -> Option<Concept> {
    ctx.focus_concepts().into_iter().filter_map(lingua::concepts::from_mcl)
        .find(|k| crate::reply::goods::kind_for(*k, me, g, true).is_some())
}

pub(super) fn ware_offered(a: &mut Arm) -> Out {
    let ware = ware_in_talk(a)?;
    let Arm { me, asker, g, reg, slow, tr, c, .. } = *a;
    let ctx = &mut *a.ctx;
    resting_on(tr, crate::basis::Basis::World("stock"));
    let mut k = Content::new(Concept::Buy);
    k.thing = Arg::Thing { concept: ware, det: Det::Bare, referent: None };
    k.coins = c?.coins;
    unquoted(me, asker, &k, ctx, g, reg, slow, tr.quote())
}
