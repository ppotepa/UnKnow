//! What a seller says when the player is the buyer or the seller: bringing goods, weighing and asking prices, wishes and bids.

use super::*;

/// "Can you bring me some wheat?" (organic mode): the one asked answers by what they hold.
/// Nothing held: they say so (the reason). Held, and the asker is liked and known well
/// (`GIFT_LIKING`, `GIFT_FAMILIAR`): they give it. Otherwise they offer a lot at the trade rule's
/// price (`ask_for`), and the sale happens only when the asker accepts it.
#[allow(clippy::too_many_arguments)]
pub(in crate::reply) fn bring(me: PersonId, asker: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else { return Some((answers::nonanswer::not_followed(None, reg), None, 2 + slow)) };
    let Some(kind) = kind_for(concept, me, g, tr.organic) else { return Some((no_have(concept, reg), None, 3 + slow)) };
    let l = g.living?;
    let mine = own_things(g, me, kind);
    let Some(&(id, lot)) = mine.iter().max_by_key(|m| (m.1, std::cmp::Reverse(m.0 .0))) else {
        return Some((no_have(concept, reg), None, 3 + slow));
    };
    // Packet OG: a dishonest resident may put off or deny one it dislikes who asks for a scarce thing.
    if let Some(p) = crate::deceit::lie(me, asker, g.sim.now(), g, &tr.og, kind, concept, &mine, reg) {
        return Some((p, None, 3 + slow));
    }
    let stock: u32 = mine.iter().map(|m| u32::from(m.1)).sum();
    let count = c.qty.unwrap_or(LOT).clamp(1, u32::from(lot)) as u16;
    ctx.mention(RefKind::Thing(id.0));
    let rel = g.soc.minds.relation(me, asker);
    if rel.liking >= GIFT_LIKING && rel.familiarity >= GIFT_FAMILIAR && l.things.get(id).is_some_and(|t| t.qty >= count && t.owner == Owner::Person(me)) {
        return Some((plan(Act::Accept, None, Certainty::Sure, reg), Some(Deed::Gift { thing: id, qty: count }), 3 + slow));
    }
    match ask_for(kind, count, stock, me, asker, g, tr.stock()) {
        Some(coins) => Some((cost_plan(concept, id, count, coins, reg), None, 4 + slow)),
        None => Some((no_have(concept, reg), None, 3 + slow)),
    }
}

/// A price said to the one who is short of the thing (organic mode): taken when it is within
/// `CEILING` a unit and the coins are there, called too much when it is not, refused when the
/// coins are not. A price for a thing one has no use for is not answered.
#[allow(clippy::too_many_arguments)]
pub(in crate::reply) fn weigh_price(me: PersonId, c: &Content, g: &Ground, now: GameTime, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else { return None };
    let kind = match crate::motive::needed_kind(me, concept, g, now) {
        Some((kind, _)) => kind,
        None => crate::motive::hungry_for(me, concept, g)?,
    };
    let (coins, qty) = (c.coins?, c.qty.unwrap_or(1));
    let funds = g.living?.ledger.coins(crate::ledger::Account::Person(me));
    if coins > CEILING * qty {
        let said = Say::new(Act::Refuse, Concept::Buy).agent(Np::Speaker).thing(Np::The(concept_of(kind)?)).register(reg).plan();
        return Some((said, None, 3 + slow));
    }
    if funds < coins {
        return Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow));
    }
    Some((plan(Act::Accept, None, Certainty::Sure, reg), None, 2 + slow))
}

/// Told what another holds (organic mode): one who is short of it asks the price of the amount
/// they lack; anyone else takes it in and says nothing.
pub(in crate::reply) fn ask_price(me: PersonId, c: &Content, g: &Ground, now: GameTime, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else { return None };
    let (_, lacking) = crate::motive::needed_kind(me, concept, g, now)?;
    let n = lacking.min(c.qty.unwrap_or(lacking)).max(1);
    Some((Say::new(Act::AskWh(Wh::HowMuch), Concept::Cost).thing(Np::Bare(concept)).qty_if((n > 1).then_some(n)).register(reg).plan(), None, 3 + slow))
}

/// "What do you need?": the open question to one whose want or need cannot be met from here.
pub(crate) fn ask_need(reg: Register) -> SpeechPlan {
    Say::new(Act::AskWh(Wh::What), Concept::Need).agent(Np::Addressee).thing(Np::Asked).register(reg).plan()
}

pub(in crate::reply) fn is_thing(a: &Arg, concept: Concept) -> bool {
    matches!(a, Arg::Thing { concept: c, .. } if *c == concept)
}

/// A need of rest or sleep, alone ("I need to rest") or joined to a feeling ("I am tired and I need to rest").
pub(in crate::reply) fn needs_rest(c: &Content) -> bool {
    let own = |k: &Content| k.agent == Arg::Speaker && !k.neg && k.pred == Concept::Need && (is_thing(&k.place, Concept::Rest) || is_thing(&k.thing, Concept::Rest) || is_thing(&k.thing, Concept::Sleep));
    own(c) || c.link.as_ref().is_some_and(|l| l.others.iter().any(own)) || c.frame.as_ref().and_then(|f| f.message.as_deref()).is_some_and(crate::infer::needs_rest)
}

/// What ten coins buy of what the seller keeps for sale: the most that the coins reach (one, with its price, when
/// they reach none). The kind is the open quote's, else loaves.
pub(in crate::reply) fn budget(me: PersonId, asker: PersonId, coins: u32, g: &Ground, reg: Register, tr: &Trade) -> Option<SpeechPlan> {
    let kind = open_quote(g, me, asker).and_then(|q| g.living?.things.get(q.thing).map(|t| t.kind)).unwrap_or(Kind::Loaf);
    let concept = concept_of(kind)?;
    let mine = sale_lots(g, me, kind);
    let max = mine.iter().map(|&(_, qty)| qty).max()?;
    let stock: u32 = mine.iter().map(|m| u32::from(m.1)).sum();
    let n = (1..=max.min(99)).rev().find(|&n| ask_for(kind, n, stock, me, asker, g, tr.stock()).is_some_and(|p| p <= coins)).unwrap_or(1);
    let (id, _) = mine.into_iter().find(|&(_, qty)| qty >= n)?;
    let total = ask_for(kind, n, stock, me, asker, g, tr.stock())?;
    Some(cost_plan(concept, id, n, total, reg))
}

/// A wish, a need or a claim the listener can meet is met: "I'd like two loaves" is a purchase (the price, as a
/// request for it is), "I have ten coins" is answered with what they buy, a need of rest is pointed to the inn,
/// "someone said you could help me" and news of a place are asked after. What cannot be met here is not
/// invented: None, and the plain acknowledgement stands.
#[allow(clippy::too_many_arguments)]
pub(in crate::reply) fn meet_wish(me: PersonId, asker: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, latency: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let slow = latency.saturating_sub(2);
    // "I need your help.": a need of no ware in particular; what it is to be is asked. Work has its own step.
    if c.pred == Concept::Need && c.agent == Arg::Speaker && !c.neg && c.link.is_none() && matches!(c.inner_agent, Arg::None)
        && matches!(c.thing, Arg::Thing { concept, .. } if answers::fallback::GENERIC.contains(&concept) && !lingua::mcl::dict::is_a(concept.mcl(), Concept::Work.mcl())) {
        return Some((ask_need(direct(reg)), None, latency));
    }
    // "I'm scared.": what frightens them is asked.
    if c.pred == Concept::Be && c.agent == Arg::Speaker && !c.neg && c.link.is_none() && !crate::reply::reaction::in_the_past(c)
        && c.quality == Some(lingua::marks::Quality::Afraid)
    {
        let asked = Say::new(Act::AskWh(Wh::What), Concept::Frighten).agent(Np::Asked).patient(Np::Addressee).register(direct(reg)).plan();
        return Some((asked, None, latency));
    }
    // "I can't find the inn.": a need of the way, answered as "Where is the inn?".
    if c.pred == Concept::Find && c.agent == Arg::Speaker && c.neg && c.link.is_none() && !crate::reply::reaction::in_the_past(c)
        && matches!(c.thing, Arg::Thing { .. })
    {
        let mut k = Content::new(Concept::Be);
        k.agent = c.thing.clone();
        k.place = Arg::Asked;
        let ask = answers::place::Ask { me, asker, now: g.sim.now(), reg, g };
        if let Some(mut said) = answers::place::reply(&ask, Act::AskWh(Wh::Where), &k).filter(|p| p.certainty != Certainty::DontKnow) {
            resting_on(tr, crate::basis::Basis::Inferred("place"));
            said.register = direct(reg);
            return Some((said, None, latency + 1));
        }
    }
    // "I'd like to buy two loaves": the thing wanted is the patient, and the thing is the act of buying.
    // "I want you to buy bread" is another's purchase, and no order of the speaker's.
    if c.pred == Concept::Want && c.agent == Arg::Speaker && !c.neg && is_thing(&c.thing, Concept::Buy) && matches!(c.patient, Arg::Thing { .. })
        && matches!(c.inner_agent, Arg::None | Arg::Speaker) {
        let mut k = Content::new(Concept::Buy);
        k.thing = c.patient.clone();
        k.qty = c.qty;
        resting_on(tr, crate::basis::Basis::World("stock"));
        return unquoted(me, asker, &k, ctx, g, reg, slow, tr.quote());
    }
    // "I only have ten coins on me."
    if c.pred == Concept::Have && c.agent == Arg::Speaker && !c.neg && c.thing == Arg::None {
        let coins = c.coins?;
        resting_on(tr, crate::basis::Basis::World("stock"));
        return budget(me, asker, coins, g, reg, tr).map(|p| (p, None, latency + 2));
    }
    // "I'm tired and I need to rest.": where one can sleep, as the answer to "Where can I sleep?" gives it.
    if needs_rest(c) {
        let mut k = Content::new(Concept::Sleep);
        k.agent = Arg::Speaker;
        k.place = Arg::Asked;
        let ask = answers::place::Ask { me, asker, now: g.sim.now(), reg, g };
        let said = answers::place::reply(&ask, Act::AskWh(Wh::Where), &k).filter(|p| p.certainty != Certainty::DontKnow);
        resting_on(tr, if said.is_some() { crate::basis::Basis::Inferred("place") } else { crate::basis::Basis::Formula });
        let mut said = said.unwrap_or_else(|| ask_need(reg));
        said.register = direct(reg);
        return Some((said, None, latency + 1));
    }
    // "Today I am exhausted.": the state is a need, and what the resident knows of is offered (`infer.rs`).
    if tr.infer {
        if let Some(mut said) = crate::infer::meet(me, asker, c, g, reg, tr) {
            resting_on(tr, crate::basis::Basis::Inferred("need"));
            said.register = direct(reg);
            return Some((said, None, latency + 1));
        }
    }
    // "I need a rope.": a need of a ware told to a seller is a request for it; what none here keeps is denied, as to "Do you have a
    // rope?" (a ware kept is the offer of `infer::meet`, above; work, a kind of Work, and food, a kind of Food, have their own steps in `react`).
    // "I need a cup because I am hungry." is met as "I need a cup." is: the reason changes no price.
    if matches!(c.pred, Concept::Need | Concept::Want) && c.agent == Arg::Speaker && !c.neg && c.link.as_ref().is_none_or(|l| l.op == lingua::mcl::Op::Because) && matches!(c.inner_agent, Arg::None) {
        if let Arg::Thing { concept, .. } = c.thing {
            if !lingua::mcl::dict::is_a(concept.mcl(), Concept::Work.mcl()) && !lingua::mcl::dict::is_a(concept.mcl(), Concept::Food.mcl()) && answers::fallback::can_be_had(concept) && kind_for(concept, me, g, true).is_none_or(|kind| own_things(g, me, kind).is_empty()) {
                resting_on(tr, crate::basis::Basis::World("stock"));
                return Some((no_have(concept, reg), None, latency + 1));
            }
        }
    }
    // "The man who sold me this bread said you could help me.": what is needed is asked.
    if c.pred == Concept::HelpV && c.agent == Arg::Addressee && c.patient == Arg::Speaker && !c.neg {
        return Some((ask_need(direct(reg)), None, latency));
    }
    // "I heard there was some trouble at the farm.": told from what is held about that place, else "I don't know."
    if c.pred == Concept::Be && is_thing(&c.agent, Concept::Trouble) && matches!(c.place, Arg::Thing { .. }) {
        let seen = mentioned_kinds(ctx, tr);
        let ask = answers::news::Ask { me, asker, now: g.sim.now(), reg, g, mentioned: &seen };
        let held = answers::news::tell(&ask, answers::news::Want::News);
        let about = held.utt.content.as_ref().is_some_and(|k| k.place == c.place);
        resting_on(tr, if about { crate::basis::Basis::Inferred("news") } else { crate::basis::Basis::Formula });
        let mut said = if about { held } else { answers::nonanswer::not_known(None, reg) };
        said.register = direct(reg);
        return Some((said, None, latency + 1));
    }
    None
}

/// "How much would you give me for a hide?": the asker offers a thing for sale. The resident says what it
/// would pay (up to `CEILING` a unit, from the coins it has, for a thing it is short of), or that it does not
/// buy such things; never that it has none (packet OG, switches on only).
pub(in crate::reply) fn sell_offer(me: PersonId, c: &Content, g: &Ground, now: GameTime, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    if !(c.pred == Concept::Give && c.agent == Arg::Addressee && c.patient == Arg::Speaker && c.coins.is_none()) {
        return None;
    }
    bid_for(me, c, g, now, reg, slow)
}

pub(in crate::reply) fn bid_for(me: PersonId, c: &Content, g: &Ground, now: GameTime, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else { return None };
    let funds = g.living.map_or(0, |l| l.ledger.coins(crate::ledger::Account::Person(me)));
    let wanted = crate::motive::needed_kind(me, concept, g, now).is_some();
    let reg = direct(reg);
    if wanted && funds > 0 {
        let limit = funds.min(CEILING.saturating_mul(c.qty.unwrap_or(1)));
        let pay = c.coins.map_or(limit, |n| n.min(limit));
        let said = Say::new(Act::Offer, Concept::Buy).agent(Np::Speaker).patient(Np::Addressee)
            .thing(Np::Bare(concept)).qty_if(c.qty).coins(pay).register(reg).plan();
        return Some((said, None, 4 + slow));
    }
    let said = Say::new(Act::Assert, Concept::Buy).agent(Np::Speaker).thing(Np::Bare(concept)).qty_if(c.qty).no().register(reg).plan();
    Some((said, None, 3 + slow))
}
