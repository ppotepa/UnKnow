//! Answers about stock and price: what a seller asks, counters, sells and says it has. Split out of `reply.rs` (card D09); the rules are unchanged.

use super::*;

pub(super) fn price_after_stock(
    me: PersonId, reading: Option<&Reading>, have: &SpeechPlan, ctx: &mut Context, g: &Ground, tr: &Trade,
) -> Option<SpeechPlan> {
    // Decision 62: a seller answering a stock question also names a price.
    let asker = ctx.owner.filter(|&a| tr.organic && tr.intent && a.index() >= g.sim.bodies().len())?;
    let r = reading.filter(|r| r.utt.act == Act::AskIf)?;
    let c = r.utt.content.as_ref().filter(|c| c.pred == Concept::Have && c.agent == Arg::Addressee && !c.neg)?;
    let Arg::Thing { concept, det, .. } = c.thing else { return None };
    if have.utt.act != Act::Assert || !have.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Have && !c.neg) {
        return None;
    }
    let kind = kind_for(concept, me, g, true)?;
    if !would_sell(kind, me, asker, g, tr) {
        return None;
    }
    let reg = cooler(register_for(me, asker, g), tr.suspicion);
    let mut offer = Content::new(Concept::Cost);
    offer.thing = Arg::Thing { concept, det, referent: None };
    if c.qty.is_some_and(|count| count > 99 || count > own_things(g, me, kind).iter().map(|&(_, n)| u32::from(n)).sum()) {
        return None;
    }
    offer.qty = c.qty;
    let (cost, _, _) = price(me, asker, &offer, ctx, g, reg, slowness(me, g), QuoteView { focus_on: false, ..tr.quote() })?;
    (cost.utt.act == Act::Assert && cost.utt.content.as_ref().is_some_and(|c| c.pred == Concept::Cost)).then_some(cost)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn have(me: PersonId, asker: PersonId, now: GameTime, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: &Trade) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else { return Some((answers::nonanswer::not_followed(None, reg), None, 2 + slow)) };
    let Some(kind) = ware_meant(concept, me, g) else {
        if tr.orders && makes(g, me, concept, tr.worldgraph) {
            return Some((none_but_makes(concept, reg, tr.beside, ctx), None, 3 + slow));
        }
        // A deed or an idea is no ware to be out of ("healing").
        let said = if !answers::fallback::no_ware(concept) { no_have(concept, reg) } else { answers::nonanswer::not_known(None, reg) };
        return Some((said, None, 3 + slow));
    };
    if g.living.is_none() {
        return Some((answers::nonanswer::not_known(None, reg), None, 3 + slow));
    }
    // "Do you have food?" is answered by the good itself ("I have six loaves.")
    let concept = if kind_of(concept).is_some() { concept } else { concept_of(kind).unwrap_or(concept) };
    let mine = own_things(g, me, kind);
    if let Some(p) = crate::deceit::lie(me, asker, now, g, &tr.og, kind, concept, &mine, reg) {
        return Some((p, None, 3 + slow));
    }
    let stock: u32 = mine.iter().map(|m| u32::from(m.1)).sum();
    let mut say = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(concept));
    if let Some(&(id, _)) = mine.first() {
        ctx.mention(RefKind::Thing(id.0));
        say = say.thing(Np::Det(concept, Det::Bare, Some(id.0))).qty(stock);
    } else {
        if tr.orders && makes(g, me, concept, tr.worldgraph) {
            return Some((none_but_makes(concept, reg, tr.beside, ctx), None, 3 + slow));
        }
        say = say.no();
    }
    Some((say.register(direct(reg)).plan(), None, 3 + slow))
}

/// Whether the thing asked for is a ware of the seller's own trade, made though none is in stock (NT8).
fn makes(g: &Ground, me: PersonId, concept: Concept, worldgraph: bool) -> bool {
    answers::selfmodel::wares(g, me, worldgraph).contains(&concept.mcl())
}

/// "I don't have barrels. I make barrels.": the no, and beside it that the ware is one the seller makes. That is said
/// with the first no to the ware in a talk; a follow-up is answered by the no alone, worded to what it asks.
pub(super) fn none_but_makes(concept: Concept, reg: Register, beside: Option<&std::cell::RefCell<Option<answers::families::Beside>>>, ctx: &mut Context) -> SpeechPlan {
    // the talk's list of matters taken up holds the ware: nouns never meet the verbs asked about
    let first = !ctx.deed_asked(concept.mcl());
    ctx.note_deed_asked(concept.mcl());
    if let Some(out) = beside.filter(|_| first) {
        let make = Say::new(Act::Assert, Concept::Make).agent(Np::Speaker).thing(Np::Bare(concept)).register(direct(reg)).plan();
        out.borrow_mut().get_or_insert_with(Default::default).more.push((make, crate::basis::Basis::SelfModel));
    }
    no_have(concept, reg)
}

/// The thing a price is asked of: named, or the last thing spoken of.
pub(super) fn priced(me: PersonId, c: &Content, ctx: &Context, g: &Ground, focus_on: bool) -> Option<(ThingId, Kind, Concept)> {
    let l = g.living?;
    let count = c.qty.unwrap_or(1).clamp(1, 99) as u16;
    let by_id = |id: u32| l.things.get(ThingId(id)).filter(|t| sale_stands(g, me, t.id, count)).map(|t| (t.id, t.kind));
    let lot = |kind| {
        // The lots for sale first; a kind with none on offer still has the lots held, which the price then refuses.
        let mut lots = shelf_lots(g, me, kind);
        if lots.is_empty() {
            lots = sale_lots(g, me, kind);
        }
        // One lot that holds the count; else the first lot, when the lots together meet it (`sale_plan` takes them in order).
        let together: u32 = lots.iter().enumerate().filter(|&(i, &(id, _))| i == 0 || laid_out(g, me, id)).map(|(_, &(_, qty))| u32::from(qty)).sum();
        let first = lots.iter().find(|&&(_, qty)| qty >= count).or_else(|| lots.first().filter(|_| together >= u32::from(count)));
        first.map(|&(id, _)| (id, kind))
    };
    let (id, kind) = match &c.thing {
        Arg::Thing { referent: Some(id), .. } => by_id(*id)?,
        Arg::Thing { concept, .. } => {
            let kind = ware_meant(*concept, me, g)?;
            lot(kind)?
        }
        _ if focus_on => match ctx.resolve_scored(know::context::RefFilter::ThingOrKind) {
            know::context::Resolve::One(RefKind::Thing(id)) => by_id(id)?,
            know::context::Resolve::One(RefKind::Kind(kc)) => {
                let kind = *crate::concepts::things_of_mcl(kc)
                    .iter()
                    .find(|&&k| !own_things(g, me, k).is_empty())?;
                lot(kind)?
            }
            know::context::Resolve::Ambiguous(_) => return None,
            _ => match ctx.resolve(Some(false)) {
                know::context::Resolve::One(RefKind::Thing(id)) => by_id(id)?,
                _ => return None,
            },
        },
        _ => match ctx.resolve(Some(false)) {
            know::context::Resolve::One(RefKind::Thing(id)) => by_id(id)?,
            _ => return None,
        },
    };
    Some((id, kind, concept_of(kind)?))
}

pub(super) fn is_thing_in_focus(c: &Content, id: ThingId, concept: Concept, ctx: &Context) -> bool {
    use know::context::Givenness;
    if matches!(c.thing, Arg::Third(2) | Arg::None | Arg::Thing { referent: Some(_), .. }) {
        return true;
    }
    if ctx.turn < 2 {
        return false;
    }
    let mcl_c = concept.mcl();
    if ctx.givenness(RefKind::Thing(id.0)) == Givenness::InFocus
        || ctx.givenness(RefKind::Kind(mcl_c)) == Givenness::InFocus
    {
        return true;
    }
    let has_self = ctx
        .referents()
        .iter()
        .any(|r| r.kind == RefKind::Thing(id.0) && ctx.turn.saturating_sub(r.turn) <= 1);
    let has_other_recent = ctx.referents().iter().any(|r| {
        ctx.turn.saturating_sub(r.turn) <= 2
            && match r.kind {
                RefKind::Thing(other) => other != id.0,
                RefKind::Kind(kc) => {
                    kc != mcl_c
                        && matches!(
                            lingua::mcl::legend::get(kc).map(|e| e.class),
                            Some(
                                lingua::mcl::legend::Class::Thing
                                    | lingua::mcl::legend::Class::Material
                                    | lingua::mcl::legend::Class::Animal
                            )
                        )
                }
                RefKind::Person(_) | RefKind::Place(_) => false,
            }
    });
    has_self && !has_other_recent
}

#[allow(clippy::too_many_arguments)]
pub(super) fn price(me: PersonId, asker: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: QuoteView) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let dk = |reg| Some((answers::nonanswer::not_known(None, reg), None, 3 + slow));
    // A night at the inn has no price in the world: it is not known, and the price of no other thing is said for it.
    if c.pred == Concept::Cost && matches!(c.thing, Arg::Thing { concept: Concept::Room, .. }) {
        return dk(reg);
    }
    let Some((id, kind, concept)) = priced(me, c, ctx, g, tr.focus_on) else {
        // A thing the language names and a seller who holds none: "I don't have bread.", as `have` says it.
        if let Arg::Thing { concept, referent: None, .. } = c.thing {
            if let Some(kind) = ware_meant(concept, me, g) {
                // More asked for than is for sale: the stock is said, as a bare count after a price says it.
                let stock = sale_stock(g, me, kind);
                if g.living.is_some() && stock > 0 && c.qty.is_some_and(|n| n > stock) {
                    return Some((Say::new(Act::Refuse, Concept::Have).agent(Np::Speaker).qty(stock).register(reg).plan(), None, 3 + slow));
                }
                if g.living.is_some() && own_things(g, me, kind).is_empty() {
                    let made = tr.orders && makes(g, me, concept, tr.worldgraph);
                    return Some((if made { none_but_makes(concept, reg, tr.beside, ctx) } else { no_have(concept, reg) }, None, 3 + slow));
                }
            }
        }
        // A thing the town keeps no stock of ("water"): the seller says they have none, not that they do not know.
        if let Arg::Thing { concept, referent: None, .. } = c.thing {
            if tr.organic && g.living.is_some() && !answers::fallback::no_ware(concept) && ware_meant(concept, me, g).is_none() && concept != Concept::Thing && !(c.pred == Concept::Buy && c.agent == Arg::Addressee) {
                let made = tr.orders && makes(g, me, concept, tr.worldgraph);
                return Some((if made { none_but_makes(concept, reg, tr.beside, ctx) } else { no_have(concept, reg) }, None, 3 + slow));
            }
        }
        return dk(reg);
    };
    // "How much is a basket?" asks the price of a ware and points at no thing of the talk; so does the price looked up for
    // "Too much." with none said. A basket the one asked keeps for itself is not that ware, and nothing is presumed of it:
    // the answer is that of one who does not sell baskets. A request to be sold one ("Can you sell me a notebook?") is not this.
    let ware = (c.pred == Concept::Cost || c.agent == Arg::None) && matches!(c.thing, Arg::Thing { referent: None, .. });
    if ware && tr.organic && sale_stock(g, me, kind) == 0 && crate::presume::kept_for_oneself(g, me, id, kind) {
        return Some((Say::new(Act::Assert, Concept::Sell).agent(Np::Speaker).thing(Np::Bare(concept)).no().register(direct(reg)).plan(), None, 3 + slow));
    }
    // Packet OG: a request that rests on what the asker could not know is challenged; an asker may be lied to.
    if tr.og.on() && g.quote.is_none_or(|q| !(q.me == me && q.asker == asker)) {
        let now = g.sim.now();
        let named = !matches!(c.thing, Arg::Thing { referent: None, .. });
        if let Some(p) = crate::presume::challenge(me, asker, now, g, &tr.og, id, kind, concept, named, reg) {
            return Some((p, None, 3 + slow));
        }
        if let Some(p) = crate::deceit::lie(me, asker, now, g, &tr.og, kind, concept, &own_things(g, me, kind), reg) {
            return Some((p, None, 4 + slow));
        }
    }
    let stock: u32 = sale_stock(g, me, kind);
    let count = c.qty.unwrap_or(1).clamp(1, 99) as u16;
    let in_focus = tr.focus_on && count == 1 && is_thing_in_focus(c, id, concept, ctx);
    ctx.mention(RefKind::Thing(id.0));
    let quote = ask_for(kind, count, stock, me, asker, g, tr.stock());
    let Some(coins) = quote else {
        let said = Say::new(Act::Assert, Concept::Sell).agent(Np::Speaker).thing(the(concept, Some(id))).no().register(direct(reg)).plan();
        return Some((said, None, 4 + slow));
    };
    Some((cost_plan_with(concept, id, count, coins, reg, in_focus), None, 4 + slow))
}

/// The thing a message speaks of as the theme of its first event, whether or not the older content can hold it: a noun
/// that only an entry of the world's files has ("jug", "oak") comes as `Ent::Entry`.
pub(crate) fn theme_named(m: &lingua::mcl::Message) -> Option<&lingua::mcl::Ent> {
    let Some(lingua::mcl::Node::Ev { roles, .. }) = m.nodes.first() else { return None };
    let id = roles.iter().find(|r| r.0 == lingua::mcl::Role::Theme)?.1;
    match m.nodes.get(usize::from(id.0))? {
        lingua::mcl::Node::En(ent @ (lingua::mcl::Ent::Desc { .. } | lingua::mcl::Ent::Kind(_) | lingua::mcl::Ent::Entry(_))) => Some(ent),
        _ => None,
    }
}

/// The line's content with the thing whose price is asked. A noun the content did not keep ("How much is the big jug?")
/// is taken from the message; a "one" with a quality ("a small one") is the thing last spoken of. A price is then told
/// of that thing or of none.
pub(crate) fn thing_asked(m: Option<&lingua::mcl::Message>, c: &Content, ctx: &Context) -> Content {
    let mut out = c.clone();
    let theme = match m.and_then(theme_named) {
        Some(lingua::mcl::Ent::Desc { concept, .. }) => lingua::concepts::from_mcl(*concept),
        _ => None,
    };
    let found = match (&c.thing, theme) {
        (Arg::Unknown, Some(x)) if x != Concept::Thing => Some(x),
        (Arg::Thing { concept: Concept::Thing, .. }, _) if c.quality.is_some() => {
            ctx.focus_concepts().into_iter().filter_map(lingua::concepts::from_mcl).find(|k| *k != Concept::Thing)
        }
        _ => None,
    };
    if c.pred == Concept::Cost {
        if let Some(concept) = found {
            out.thing = Arg::Thing { concept, det: Det::Bare, referent: None };
            out.quality = None;
        }
    }
    out
}

/// The price of one of each ware of the counter, in the order they are listed, as statements that open no offer.
pub(super) fn price_list(me: PersonId, asker: PersonId, g: &Ground, reg: Register, tr: &Trade) -> Vec<SpeechPlan> {
    let answers::exchange::Wares::Goods(goods) = answers::exchange::wares(me, asker, None, g, tr) else { return Vec::new() };
    goods.into_iter().filter_map(|concept| {
        let kind = kind_for(concept, me, g, tr.organic)?;
        let coins = ask_for(kind, 1, sale_stock(g, me, kind), me, asker, g, tr.stock())?;
        Some(Say::new(Act::Assert, Concept::Cost).thing(Np::A(concept)).coins(coins).register(direct(reg)).plan())
    }).collect()
}

/// The total a seller asks for `count` of a kind: the trade rule for what has an item, a flat
/// unit price for grain and flour in organic mode, the world's worth for any other good when a visitor asks
/// (the residents' own trade keeps the rules it had), and nothing for what is not for sale.
pub(super) fn ask_for(kind: Kind, count: u16, stock: u32, me: PersonId, asker: PersonId, g: &Ground, tr: StockView) -> Option<u32> {
    let have = u16::try_from(stock).unwrap_or(u16::MAX);
    match item_of(kind) {
        Some(item) => ask(item, count, have, g.soc.minds.relation(me, asker), g.sim.tension(me)),
        None if tr.organic && kind == Kind::Grain && count > 0 && have >= count => Some(GRAIN_UNIT * u32::from(count)),
        None if tr.organic && kind == Kind::Flour && count > 0 && have >= count => {
            let unit = if g.soc.minds.relation(me, asker).liking >= 10 { FLOUR_NEIGHBOUR } else { FLOUR_OTHER };
            Some(unit * u32::from(count))
        }
        None if tr.organic && count > 0 && have >= count && asker.index() >= g.sim.bodies().len() => world_unit(kind, stock, g).map(|unit| unit * u32::from(count)),
        None => None,
    }
}

/// Lots on a shelf this large are the usual supply of a good (`worldgraph::USUAL` of 100): each lot short of it
/// makes the good dearer, each one over it cheaper.
const USUAL_LOT: u32 = 3;

/// The unit price of a kind the trade rules and flat prices leave out, from the worth the world's files give it
/// (`coins:` of its entry, found through the `thing` list of `game.txt`), the seller's stock as the supply and the
/// season. A kind whose entry gives no worth has no price.
fn world_unit(kind: Kind, stock: u32, g: &Ground) -> Option<u32> {
    let graph = worldgraph::graph();
    let Some(worldgraph::Named::Concept(entry)) = graph.named("thing", kind.graph_name()) else { return None };
    graph.number(entry, "coins")?;
    let supply = i32::try_from((stock.min(USUAL_LOT * 2) * worldgraph::price::USUAL as u32) / USUAL_LOT).unwrap_or(100);
    let winter = g.sim.now().season() == kernel::Season::Winter;
    u32::try_from(graph.price(entry, supply, winter).price).ok()
}

/// Whether `me` would name a price to `asker` for one of a kind: they hold some and it is a thing they sell.
pub(crate) fn would_sell(kind: Kind, me: PersonId, asker: PersonId, g: &Ground, tr: &Trade) -> bool {
    would_sell_at(kind, me, asker, None, g, tr)
}

/// A localized stock question counts only authorized lots in that workplace.
pub(crate) fn would_sell_at(kind: Kind, me: PersonId, asker: PersonId, at: Option<PlaceId>, g: &Ground, tr: &Trade) -> bool {
    let stock = match at {
        None => sale_stock(g, me, kind),
        Some(place) => {
            let Some(l) = g.living else { return false };
            if workplace(g.sim.world(), &g.stands, me) != Some(place) { return false; }
            shelf_lots(g, me, kind).into_iter()
                .filter(|(id, _)| l.things.get(*id).is_some_and(|t| place_stock(l, g.sim.world(), place, t)))
                .map(|(_, qty)| u32::from(qty)).sum()
        }
    };
    stock > 0 && ask_for(kind, 1, stock, me, asker, g, tr.stock()).is_some()
}

/// The price now open between the two, when it is the seller's own.
pub(super) fn open_quote(g: &Ground, me: PersonId, asker: PersonId) -> Option<Quote> {
    g.quote.filter(|q| q.me == me && q.asker == asker && sale_stands(g, me, q.thing, q.qty))
}

pub(super) fn cost_plan(concept: Concept, thing: ThingId, qty: u16, coins: u32, reg: Register) -> SpeechPlan {
    cost_plan_with(concept, thing, qty, coins, reg, false)
}

pub(super) fn cost_plan_with(concept: Concept, thing: ThingId, qty: u16, coins: u32, reg: Register, as_it: bool) -> SpeechPlan {
    let item_np = if as_it && qty == 1 {
        Np::It(concept, thing.0)
    } else {
        the(concept, Some(thing))
    };
    Say::new(Act::Assert, Concept::Cost).thing(item_np).coins(coins).qty_if((qty > 1).then_some(u32::from(qty))).register(direct(reg)).plan()
}

/// What the seller asks now for the open offer, with the thing's kind and word.
pub(super) fn standing(me: PersonId, asker: PersonId, q: &Quote, g: &Ground, tr: StockView) -> Option<(Kind, Concept, Option<u32>)> {
    let t = g.living?.things.get(q.thing)?;
    let stock: u32 = sale_stock(g, me, t.kind);
    Some((t.kind, concept_of(t.kind)?, ask_for(t.kind, q.qty, stock, me, asker, g, tr)))
}

/// "Too much": the rule is one fifth of the standing price off (at least a coin), never below
/// two thirds of what the seller asks for it now. At the floor the seller holds and says so.
pub(super) fn come_down(me: PersonId, asker: PersonId, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: StockView) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let q = open_quote(g, me, asker)?;
    let (_, concept, ask_now) = standing(me, asker, &q, g, tr)?;
    ctx.mention(RefKind::Thing(q.thing.0));
    let Some(ask_now) = ask_now else { return Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow)) };
    let coins = lowered(q.coins, ask_now);
    Some((cost_plan(concept, q.thing, q.qty, coins, reg), None, 4 + slow))
}

/// "Three, please." after a price: the price of that count, at the seller's own rule; the sale waits for "yes".
#[allow(clippy::too_many_arguments)]
pub(super) fn requote(me: PersonId, asker: PersonId, count: u32, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: StockView) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let q = open_quote(g, me, asker)?;
    let (plan, delay) = priced_count(q, count, g, reg, slow, tr)?;
    ctx.mention(RefKind::Thing(q.thing.0));
    Some((plan, None, delay))
}

/// Price only. Both callers have checked the same live offer against the speaker and listener.
pub(super) fn priced_count(q: Quote, count: u32, g: &Ground, reg: Register, slow: u32, tr: StockView) -> Option<(SpeechPlan, u32)> {
    let (me, asker) = (q.me, q.asker);
    let (kind, concept, _) = standing(me, asker, &q, g, tr)?;
    // A repeat keeps the exact agreed total, even if a unit price would round down.
    if (1..=99).contains(&count) && count == u32::from(q.qty) {
        return Some((cost_plan(concept, q.thing, q.qty, q.coins, reg), 4 + slow));
    }
    if count == 0 || count > 99 {
        return Some((answers::nonanswer::not_followed(None, reg), 2 + slow));
    }
    let stock = sale_stock(g, me, kind);
    if stock < count {
        return Some((Say::new(Act::Refuse, Concept::Have).agent(Np::Speaker).qty(stock).register(reg).plan(), 3 + slow));
    }
    // A price the seller came down to stands: the count is priced at that unit price (the sale waits for "yes": a bare count
    // carries no binding for the deed, `speech/interpret.rs::Binding`).
    if ask_for(kind, q.qty, stock, me, asker, g, tr).is_some_and(|ask| q.coins < ask) {
        let unit = q.coins / u32::from(q.qty.max(1));
        return Some((cost_plan(concept, q.thing, count as u16, unit * count, reg), 4 + slow));
    }
    let coins = ask_for(kind, count as u16, stock, me, asker, g, tr)?;
    Some((cost_plan(concept, q.thing, count as u16, coins, reg), 4 + slow))
}

/// A line that names a count and no thing, asking to have it: "Three, please." The one rule of a bare count; with a price open
/// it is the count for that price (`speech/repair.rs` lets it through, `respond.rs` takes no gap in it, `dealing.rs` answers it).
pub(crate) fn names_a_count(act: Act, c: Option<&Content>) -> bool {
    act == Act::Request && c.is_some_and(|c| c.pred == Concept::Have && c.agent == Arg::Speaker && !c.neg && c.qty.is_some() && !matches!(c.thing, Arg::Thing { .. }))
}

/// The same calculation for a proposed purchase and a non-binding price check.
pub(super) fn counter_price(offered: u32, standing: u32, ask_now: u32) -> (u32, bool) {
    let floor = floor_of(ask_now);
    if offered >= floor { (offered.min(standing).max(floor), true) }
    else {
        let half = (u64::from(offered) + u64::from(standing)).div_ceil(2) as u32;
        (half.max(floor).min(standing), false)
    }
}

/// "How about four": at or above the floor the seller says yes at that price (the sale is the
/// deed of this reply, stock and coins checked together); below it they meet halfway, never
/// under the floor, or hold at their own price.
#[allow(clippy::too_many_arguments)]
pub(super) fn counter(me: PersonId, asker: PersonId, offered: u32, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: StockView) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let q = open_quote(g, me, asker)?;
    let l = g.living?;
    let (_, concept, ask_now) = standing(me, asker, &q, g, tr)?;
    ctx.mention(RefKind::Thing(q.thing.0));
    let Some(ask_now) = ask_now else { return Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow)) };
    let (price, acceptable) = counter_price(offered, q.coins, ask_now);
    if acceptable {
        let funds = l.ledger.coins(crate::ledger::Account::Person(asker)) >= price;
        return if funds {
            let said = if tr.organic {
                Say::new(Act::Accept, Concept::Sell).agent(Np::Speaker).thing(the(concept, Some(q.thing))).register(reg).plan()
            } else {
                plan(Act::Accept, None, Certainty::Sure, reg)
            };
            Some((said, Some(Deed::Sell { thing: q.thing, qty: q.qty, coins: price }), 2 + slow))
        } else {
            Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow))
        };
    }
    Some((cost_plan(concept, q.thing, q.qty, price, reg), None, 4 + slow))
}

/// What `me` sells, at the place asked about when one was named: the goods at hand, or where they lie, or
/// that there are none.
pub(super) fn wares(me: PersonId, asker: PersonId, place: Option<PlaceId>, g: &Ground, reg: Register, tr: &Trade) -> SpeechPlan {
    use answers::exchange::Wares;
    use lingua::response::Response as R;
    let sells = |thing| Say::new(Act::Assert, Concept::Sell).agent(Np::Speaker).thing(thing).register(direct(reg));
    let none = || R::NoWares { explain: false }.plan(direct(reg));
    let site = |id: PlaceId, mine: bool| g.sim.world().places.get(id.index())
        .map(|p| R::GoodsAt { site: p.name.clone(), id: id.0, mine }.plan(direct(reg)));
    match answers::exchange::wares(me, asker, place, g, tr) {
        // Up to three wares are one clause of the writer's ("I sell cups, candles and baskets."): the first three of the town's order.
        Wares::Goods(goods) if goods.len() > 1 && joined_wares(&goods, reg).is_some() => joined_wares(&goods, reg).unwrap_or_else(none),
        Wares::Goods(goods) => match goods.split_first() {
            Some((&first, [])) => sells(Np::Bare(first)).plan(),
            Some((&first, others)) => sells(Np::Bare(first))
                .link(lingua::mcl::Op::And, others.iter().map(|&c| sells(Np::Bare(c))).collect(), None)
                .plan(),
            None => none(),
        },
        Wares::Elsewhere(id) => site(id, true).unwrap_or_else(none),
        Wares::NotASeller => place.and_then(|id| site(id, false)).unwrap_or_else(none),
        Wares::Empty => none(),
    }
}

/// The wares as one statement of the writer's, the first three; none when the writer cannot join them.
fn joined_wares(goods: &[Concept], reg: Register) -> Option<SpeechPlan> {
    let tongue = crate::speech::default_tongue();
    let messages: Vec<lingua::mcl::Message> = goods.iter().take(3)
        .map(|&c| Say::new(Act::Assert, Concept::Sell).agent(Np::Speaker).thing(Np::Bare(c)).message())
        .collect();
    let joined = tongue.joined_values(&messages)?;
    tongue.plan_of(&joined, direct(reg)).filter(|p| tongue.preserves_plan(&joined, p))
}

/// "How much wheat do you have?": what the resident believes it holds, said even when the belief
/// is old; nothing believed, "I don't know". The line goes through admission first.
pub(super) fn stock_answer(me: PersonId, c: &Content, ctx: &mut Context, g: &Ground, now: GameTime, reg: Register, slow: u32) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    use crate::admit::{admit, stock_key, Admission, Claim, Intent, SpeakerView};
    let dk = || Some((answers::nonanswer::not_known(None, reg), None, 3 + slow));
    let Arg::Thing { concept, .. } = c.thing else { return dk() };
    let Some(kind) = kind_for(concept, me, g, true) else { return Some((no_have(concept, reg), None, 3 + slow)) };
    let key = stock_key(kind, me.0);
    let Some(n) = g.soc.minds.state(me, key, now).and_then(|v| v.value) else { return dk() };
    let held = |certainty| {
        let s = Say::new(Act::Assert, Concept::Have).agent(Np::Speaker).thing(Np::Bare(concept)).certainty(certainty).register(direct(reg));
        if n > 0 { s.qty(n as u32) } else { s.no() }.plan()
    };
    let mut said = held(Certainty::Sure);
    let view = SpeakerView { minds: &g.soc.minds, who: me, now };
    match admit(&said, Some(Claim { key, value: Some(n) }), &view, &Intent::Sincere) {
        Admission::Refused(_) => dk(),
        adm => {
            // A figure told by a source not to be trusted is held as heard, not asserted.
            said = held(crate::admit::held_certainty(&said, &adm, &g.soc.minds, me));
            ctx.mention(RefKind::Person(me));
            Some((said, None, 3 + slow))
        }
    }
}

/// "I'll take two loaves" with no price open: a keeper who has none says so, one who does not
/// sell it says that, and one who sells it names the price first.
#[allow(clippy::too_many_arguments)]
pub(super) fn unquoted(me: PersonId, asker: PersonId, c: &Content, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: QuoteView) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Arg::Thing { concept, .. } = c.thing else {
        return Some((answers::nonanswer::word_unknown(), None, 2 + slow));
    };
    let Some(kind) = kind_for(concept, me, g, true) else {
        return Some((no_have(concept, reg), None, 3 + slow));
    };
    if own_things(g, me, kind).is_empty() {
        return Some((no_have(concept, reg), None, 3 + slow));
    }
    price(me, asker, c, ctx, g, reg, slow, tr)
}

/// "I'll take it" or "yes" after a price: the sale, if the price still stands. `wanted` is the
/// count the buyer names ("two loaves"); the unit price of the quote is kept.
#[allow(clippy::too_many_arguments)]
pub(super) fn buy(me: PersonId, asker: PersonId, wanted: Option<u32>, ctx: &mut Context, g: &Ground, reg: Register, slow: u32, tr: StockView) -> Option<(SpeechPlan, Option<Deed>, u32)> {
    let Some(q) = open_quote(g, me, asker) else {
        // "Yes" to nothing asked of them: nothing to say.
        return None;
    };
    let l = g.living?;
    let t = l.things.get(q.thing)?;
    let stock: u32 = sale_stock(g, me, t.kind);
    let now_price = ask_for(t.kind, q.qty, stock, me, asker, g, tr);
    ctx.mention(RefKind::Thing(q.thing.0));
    let concept = concept_of(t.kind)?;
    let sell = |act| Say::new(act, Concept::Sell).agent(Np::Speaker).thing(the(concept, Some(q.thing))).register(reg);
    // The count the buyer names, at the unit price of the quote; coins move once, for the lot.
    if tr.organic && wanted.is_some_and(|w| w == 0 || w > 99) {
        return Some((answers::nonanswer::not_followed(None, reg), None, 2 + slow));
    }
    let n = if tr.organic { wanted.map_or(q.qty, |w| w as u16) } else { q.qty };
    if tr.organic && stock < u32::from(n) {
        return Some((Say::new(Act::Refuse, Concept::Have).agent(Np::Speaker).qty(stock).register(reg).plan(), None, 3 + slow));
    }
    if n != q.qty && !q.coins.is_multiple_of(u32::from(q.qty.max(1))) {
        let coins = ask_for(t.kind, n, stock, me, asker, g, tr)?;
        return Some((cost_plan(concept, q.thing, n, coins, reg), None, 3 + slow));
    }
    let total = if n == q.qty { q.coins } else { q.coins / u32::from(q.qty.max(1)) * u32::from(n) };
    match now_price {
        None => {
            Some((sell(Act::Refuse).no().plan(), None, 3 + slow))
        }
        // A price the seller came down to stands (organic mode), if it is within the floor and the ask.
        Some(p) if if tr.organic { q.coins > p || q.coins < floor_of(p) } else { p != q.coins } => {
            Some((cost_plan(concept, q.thing, q.qty, p, reg), None, 3 + slow))
        }
        Some(_) if l.ledger.coins(crate::ledger::Account::Person(asker)) < total => {
            Some((plan(Act::Refuse, None, Certainty::Sure, reg), None, 3 + slow))
        }
        // The seller closes the deal ("Here you are."), never repeating the buyer's acceptance.
        Some(_) if tr.organic => {
            Some((sell(Act::Accept).plan(), Some(Deed::Sell { thing: q.thing, qty: n, coins: total }), 2 + slow))
        }
        Some(_) => Some((plan(Act::Accept, None, Certainty::Sure, reg), Some(Deed::Sell { thing: q.thing, qty: q.qty, coins: q.coins }), 2 + slow)),
    }
}
