//! The order between a visitor and a seller, followed from line to line (switch `orders`; the types are in
//! `sale_order.rs`). The short lines of a sale say too little by themselves: "Deal.", "Here are the coins." and
//! "Make it two." mean something only against what is being bought. Nothing here sells or prices: a line is turned
//! into one the town already answers (taking a quote that stands, a count asked of the open price, a withdrawal).
use super::exchange::quote_stands;
use super::*;
use crate::sale_order::{Order, Stage};

/// What one move of a few words does to a sale.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Short {
    Yes,
    Coins,
    Courtesy,
}

fn short(m: &lingua::mcl::Message) -> Option<Short> {
    use lingua::mcl::{legend, Act as M, Ent, Node, Role};
    match m.act {
        M::Thank | M::Greet => Some(Short::Courtesy),
        // a yes that says a number is a bid or a count, not a bare yes
        M::Accept if !m.nodes.iter().any(|n| matches!(n, Node::Nu { .. })) => Some(Short::Yes),
        M::Offer => {
            let Node::Ev { concept, roles, attrs } = m.nodes.first()? else { return None };
            if attrs.negative || legend::name_of(*concept) != "Give" {
                return None;
            }
            let (_, theme) = roles.iter().find(|(role, _)| *role == Role::Theme)?;
            match m.nodes.get(usize::from(theme.0))? {
                Node::En(Ent::Desc { concept, .. }) if legend::name_of(*concept) == "Coin" => Some(Short::Coins),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Whether the whole line is a yes, coins handed over, or both, with nothing else but courtesies; the flag says
/// whether coins were handed over. A line that says anything more is left to the ordinary readers.
fn closing(graph: &lingua::plan::TurnReadings) -> Option<bool> {
    if graph.truncated {
        return None;
    }
    let (mut yes, mut coins) = (false, false);
    for mv in &graph.turns.first()?.moves {
        if mv.scope != lingua::plan::turn::Scope::Direct {
            return None;
        }
        match short(&mv.meaning)? {
            Short::Yes => yes = true,
            Short::Coins => coins = true,
            Short::Courtesy => {}
        }
    }
    (yes || coins).then_some(coins)
}

/// Brings the order up to what the conversation holds: a price said opens or changes it, and an agreed price that
/// is no longer open was paid.
fn follow(conv: &mut Conv, me: PersonId, asker: PersonId, g: &Ground) {
    if let Some(order) = conv.order.as_mut().filter(|o| o.me == me && o.asker == asker && o.stage == Stage::Agreed) {
        if order.quote.is_some_and(|q| !conv.open.contains(&q)) {
            order.stage = Stage::Paid;
        }
    }
    let Some(q) = conv.open.iter().rev().copied().find(|q| q.me == me && q.asker == asker) else { return };
    let paid = conv.order.is_some_and(|o| o.stage == Stage::Paid);
    // after a payment an older price still open is no new order, unless it is the one just said
    let said_now = matches!(conv.anchor, Anchor::Price { stack, .. } if stack == q.thing.0);
    if conv.order.and_then(|o| o.quote) == Some(q) || (paid && !said_now) {
        return;
    }
    let Some(good) = g.living.and_then(|l| l.things.get(q.thing)).and_then(|t| reply::concept_of(t.kind)) else { return };
    let unit = conv.order.filter(|o| o.good == good).and_then(|o| o.unit);
    conv.order = Some(Order { me, asker, good, unit, qty: u32::from(q.qty), quote: Some(q), stage: Stage::Quoted });
}

/// How many of the good the seller has.
fn in_stock(g: &Ground, me: PersonId, good: Concept) -> u32 {
    reply::kind_of(good).map_or(0, |kind| reply::own_things(g, me, kind).iter().map(|m| u32::from(m.1)).sum())
}

/// The count a line sets right on an open order, and the measure it names. `price` is the standing price of the
/// whole lot and `asked` whether the line is a question or names coins, which is a bid and no correction.
fn count_meant(utt: &Utterance, form: Option<Form>, asked: bool, price: u32, order: Order, g: &Ground) -> Option<(u32, Option<Concept>)> {
    let c = utt.content.as_ref()?;
    if c.neg {
        return None;
    }
    match (utt.act, c.pred, &c.thing) {
        // "Make it two." is read as a sum put against the price. A sum of no more than half of the price is no bid the
        // seller would meet, and the price itself or more is no bid at all, so these count goods; the rest are bids.
        (Act::Propose, Concept::Pay, thing) => {
            let n = c.coins?;
            let bare = !asked && !matches!(form, Some(Form::Counter(_) | Form::Goods { .. }))
                && !matches!(thing, Arg::Thing { concept: Concept::Coin, .. });
            (bare && n > 0 && n <= in_stock(g, order.me, order.good) && (n >= price || u64::from(n) * 2 <= u64::from(price) + 1)).then_some((n, order.unit))
        }
        // "Make it two bags.": a measure is no good of its own, unless the seller has it to sell
        (Act::Request, Concept::Have | Concept::Buy, &Arg::Thing { concept, .. })
            if lingua::concepts::is_unit(concept) && (concept == order.good || in_stock(g, order.me, concept) == 0) =>
        {
            Some((c.qty?, Some(concept)))
        }
        // "Make it one big one.": no thing is to be made
        (_, Concept::Make, Arg::Thing { concept: Concept::Thing, .. }) => Some((c.qty?, order.unit)),
        _ => None,
    }
}

/// A count asked with no thing, which prices that count of the open quote (`reply::names_a_count`).
pub(super) fn bare_count(n: u32) -> Analysis {
    let mut c = Content::new(Concept::Have);
    c.agent = Arg::Speaker;
    c.qty = Some(n);
    Analysis::from_reading(lingua::speech_plan::Reading {
        utt: Utterance { act: Act::Request, content: Some(c), cue: None },
        certainty: lingua::marks::Certainty::Sure,
        confidence: 90,
    })
}

/// The good a line asks to have or buy, when this seller has it or makes it.
fn asked_for(utt: &Utterance, me: PersonId, g: &Ground, worldgraph: bool) -> Option<(Concept, u32)> {
    let c = utt.content.as_ref()?;
    let Arg::Thing { concept, .. } = c.thing else { return None };
    if utt.act != Act::Request || !matches!(c.pred, Concept::Have | Concept::Buy) || c.neg || c.agent != Arg::Speaker {
        return None;
    }
    let sold = in_stock(g, me, concept) > 0 || crate::answers::selfmodel::wares(g, me, worldgraph).contains(&concept.mcl());
    sold.then_some((concept, c.qty.unwrap_or(1)))
}

/// Takes the line for something other than what the readers made of it: what they had left to ask about is dropped.
fn reread(choice: &mut Choice, analysis: Analysis, dialogue: Dialogue) {
    choice.analysis = analysis;
    choice.reading.dialogue = dialogue;
    choice.reading.reader = Some("order");
    choice.reading.gap = None;
    choice.reading.completed = None;
    choice.reading.before.question = None;
    choice.reading.before.extra_questions.clear();
}

impl Chat {
    /// Binds a visitor's line to the order held with this listener, and moves the order on.
    pub(super) fn order_turn(&mut self, me: PersonId, asker: PersonId, text: &str, graph: &lingua::plan::TurnReadings, choice: &mut Choice, g: &Ground) {
        let Some(i) = self.conv_of(me, asker) else { return };
        if self.convs[i].closed {
            return;
        }
        // A per-item question names one unit without resizing the order.
        if matches!(choice.reading.dialogue, Dialogue::QuoteDetail { .. }) { return; }
        follow(&mut self.convs[i], me, asker, g);
        let anchor = self.convs[i].anchor;
        let held = self.convs[i].order.filter(|o| o.me == me && o.asker == asker);
        let open = self.convs[i].open.clone();
        let standing = held.and_then(|o| o.quote).filter(|q| open.contains(q));
        if let Some(coins) = closing(graph) {
            let Some(mut order) = held else { return };
            // coins handed for a loan are no payment of this sale
            if coins && matches!(anchor, Anchor::Loan { .. }) {
                return;
            }
            if coins && order.stage == Stage::Paid {
                let a = self.tongue().move_withdrawal();
                reread(choice, a, Dialogue::Withdraw);
                return;
            }
            // a bare yes must answer the price itself; coins handed over say what they are for
            let Some(q) = standing.filter(|&q| reply::sale_stands(g, me, q.thing, q.qty) && (coins || quote_stands(&anchor, &open, q, me, asker))) else { return };
            let alone = open.iter().filter(|x| x.me == me && x.asker == asker).count() == 1;
            let a = self.tongue().move_goods(Goods::Take { pair: false }, order.good, Some(u32::from(q.qty)), Some(q.thing.0));
            reread(choice, a, if alone { Dialogue::Take(q) } else { Dialogue::Select(q) });
            choice.reading.before.binding = Some(Binding::Quote);
            choice.reading.before.information_only = false;
            order.stage = Stage::Agreed;
            self.convs[i].order = Some(order);
            return;
        }
        let Some(utt) = choice.analysis.readings.first().map(|r| r.utt.clone()) else { return };
        if let (Some(mut order), Some(q)) = (held, standing) {
            let form = self.tongue().form_of(text);
            // a question is a bid, and so is a sum of coins said as such
            let asked = text.trim_end().ends_with('?') || self.tongue().names_coins(text);
            if let Some((n, unit)) = count_meant(&utt, form, asked, q.coins, order, g) {
                reread(choice, bare_count(n), Dialogue::Ordinary);
                // the new price takes the place of the old one
                choice.reading.before.replaces = true;
                choice.reading.before.binding = None;
                choice.reading.before.information_only = true;
                order.qty = n;
                order.unit = unit;
                self.convs[i].order = Some(order);
                return;
            }
            // the count set right by a reader before this one: the price of that many is asked
            let priced = utt.content.as_ref().filter(|c| c.pred == Concept::Cost && matches!(utt.act, Act::AskWh(_)) && matches!(c.thing, Arg::Thing { concept, .. } if concept == order.good));
            if let Some(n) = priced.and_then(|c| c.qty).filter(|&n| n > 0 && n != order.qty) {
                order.qty = n;
                self.convs[i].order = Some(order);
                return;
            }
            let bid = utt.act == Act::Propose && utt.content.as_ref().is_some_and(|c| c.coins.is_some());
            if bid || utt.act == Act::Refuse {
                order.stage = Stage::Countered;
                self.convs[i].order = Some(order);
                return;
            }
        }
        // an order starts when a good is asked for, also one there is not enough of: it waits at `Asked`
        if standing.is_none() {
            if let Some((good, qty)) = asked_for(&utt, me, g, self.organic.worldgraph) {
                self.convs[i].order = Some(Order { me, asker, good, unit: None, qty, quote: None, stage: Stage::Asked });
            }
        }
    }
}
