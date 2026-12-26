//! Forms about goods and the exchange: confirmations, nominals, taking, prices, payments, bids, topics of trade. Split out of `interpret_one` by whole match arms (card D08); the arms keep their order.

use super::*;

impl OneTurn<'_> {
    pub(super) fn goods_form(&self, form: Form, analysis: Analysis, source: &mut Source, reading: &mut Reading) -> (Analysis, Dialogue) {
        let OneTurn { current, preceding, trading, exchange, .. } = *self;
        let attention = |a: &Analysis| self.attention(a);
        match form {
            Form::Confirmation(yes) => match preceding {
                Anchor::Correction(d) if yes && attention(&analysis) >= TRACK_REFERENCE => {
                    reading.completed = Some(d.question().into());
                    (self.chat.tongue().move_detail(d), Dialogue::Ordinary)
                }
                Anchor::Correction(_) => (lingua::voice::fragment(), Dialogue::DropWord),
                Anchor::Price { .. } | Anchor::Words if yes && (preceding != Anchor::Words || exchange.focused().is_some()) => match exchange.focused() {
                    Some((q, item)) if attention(&analysis) >= TRACK_REFERENCE =>
                        (self.chat.tongue().move_goods(Goods::Take { pair: false }, item, Some(q.qty.into()), Some(q.thing.0)), Dialogue::Take(q)),
                    _ => self.price_of_salient(Dialogue::WhichItem),
                },
                _ => {
                    *source = Source::Direct;
                    (analysis, Dialogue::Ordinary)
                }
            },
            // "Some flour." to "What are you offering?": the goods are the speaker's to sell.
            Form::Nominal(item) if (preceding == Anchor::Offering && goods_word(item))
                || (trading == Anchor::Offering && reply::kind_of(item).is_some()) => {
                let candidate = self.chat.tongue().move_goods(Goods::OfferSale, item, None, None);
                if attention(&candidate) >= TRACK_REFERENCE { (candidate, Dialogue::Ordinary) }
                else { (lingua::voice::fragment(), Dialogue::WhichItem) }
            }
            Form::Nominal(_) => {
                *source = Source::Direct;
                (analysis, Dialogue::Ordinary)
            }
            Form::TakeNamed { item, count } => exchange.named(item, count),
            Form::TakeSelected => {
                // A comparison must identify a particular object. It cannot
                // fall through to the most recently priced one.
                let id = analysis.readings.first().and_then(|r| r.utt.content.as_ref()).and_then(|c| match c.thing {
                    Arg::Thing { referent: Some(id), .. } if c.pred == Concept::Take && !c.neg => Some(id),
                    _ => None,
                });
                match current.and_then(|c| c.open.iter().find(|q| Some(q.thing.0) == id)) {
                    Some(q) if !analysis.ambiguous_ref && attention(&analysis) >= TRACK_REFERENCE =>
                        (analysis, Dialogue::Select(*q)),
                    _ => (lingua::voice::fragment(), Dialogue::WhichItem),
                }
            }
            // The reader has picked the thing among those spoken of; a pick that finds none is asked about.
            Form::PriceSelected => {
                let picked = analysis.readings.first().and_then(|r| r.utt.content.as_ref()).is_some_and(|c| c.pred == Concept::Cost
                    && matches!(c.thing, Arg::Thing { concept, .. } if concept != Concept::Thing));
                if picked && !analysis.ambiguous_ref {
                    *source = Source::Direct;
                    (analysis, Dialogue::Ordinary)
                } else { self.price_of_salient(Dialogue::Prices) }
            }
            Form::GiveCoins(_) if current.is_none_or(|c| c.open.is_empty()) => {
                *source = Source::Direct;
                (analysis, Dialogue::Ordinary)
            }
            Form::QuoteAsk(scope) => {
                use lingua::acts::Wh;
                use lingua::asked::QuoteAsk;
                reading.before.information_only = true;
                let Some((offer, item)) = exchange.focused().filter(|(offer, _)| {
                    current.is_some_and(|c| current_quote(c, *offer, self.listener, self.u.speaker, self.now))
                        && reply::sale_stands(self.g, self.listener, offer.thing, offer.qty)
                }) else { return (lingua::voice::fragment(), Dialogue::WhichItem) };
                let mut c = Content::new(Concept::Cost);
                c.thing = Arg::Thing { concept: item, det: lingua::marks::Det::The, referent: Some(offer.thing.0) };
                c.qty = match scope {
                    QuoteAsk::Total => Some(u32::from(offer.qty)),
                    QuoteAsk::Unit => Some(1),
                    QuoteAsk::Quantity => None,
                };
                let wh = if scope == QuoteAsk::Quantity { Wh::HowMany } else { Wh::HowMuch };
                let ask = Analysis::from_reading(lingua::speech_plan::Reading {
                    utt: Utterance { act: Act::AskWh(wh), content: Some(c), cue: None },
                    certainty: lingua::marks::Certainty::Sure,
                    confidence: 90,
                });
                if attention(&ask) >= TRACK_REFERENCE { (ask, Dialogue::QuoteDetail { offer, scope }) }
                else { (lingua::voice::fragment(), Dialogue::WhichItem) }
            }
            Form::CheckPrice(proposed) => match exchange.focused() {
                Some((offer, item)) if attention(&analysis) >= TRACK_REFERENCE =>
                    (self.chat.tongue().move_check_lot(item, u32::from(offer.qty), proposed), Dialogue::CheckPrice { offer, proposed }),
                _ => self.price_of_salient(Dialogue::WhichItem),
            },
            // The speaker supplied a quantity. Only a separate act can accept the price.
            Form::QuantityOnly(n) => {
                reading.before.information_only = true;
                let count = order::bare_count(n);
                let focused = exchange.focused().filter(|(offer, _)| {
                    current.is_some_and(|c| c.open == [*offer]) && attention(&analysis) >= TRACK_REFERENCE
                        && reply::sale_stands(self.g, self.listener, offer.thing, offer.qty)
                });
                match focused {
                    Some((offer, _)) => (count, Dialogue::Requote { offer, requested: n }),
                    None if matches!(trading, Anchor::Buyer { interested: true, .. }) =>
                        self.counted(n).unwrap_or((count, Dialogue::WhichItem)),
                    None => (count, Dialogue::WhichItem),
                }
            }
            Form::HighPrice | Form::TakeSingle | Form::GiveCoins(_) | Form::Counter(_) | Form::TakeCount(_) => {
                match exchange.focused() {
                    Some((offer, item)) if attention(&analysis) >= TRACK_REFERENCE => match form {
                        Form::HighPrice => (self.chat.tongue().move_high_price(item), Dialogue::Ordinary),
                        Form::Counter(sum) | Form::GiveCoins(sum) => (self.chat.tongue().move_counter(sum), Dialogue::Take(offer)),
                        Form::TakeCount(n) => (self.chat.tongue().move_goods(Goods::Take { pair: false }, item, Some(n),
                            Some(offer.thing.0)), Dialogue::Take(offer)),
                        _ => (self.chat.tongue().move_goods(Goods::Take { pair: false }, item, Some(u32::from(offer.qty)),
                            Some(offer.thing.0)), Dialogue::Take(offer)),
                    },
                    // With no price to take, the word is about the salient ware.
                    _ => match form {
                        // "Okay, I'll take one." after a word between: the newest open price of that count is still meant.
                        Form::TakeCount(_) if exchange.agreed(&form).is_some() && attention(&analysis) >= TRACK_REFERENCE =>
                            exchange.agreed(&form).and_then(|(q, item)| Some((self.chat.tongue().move_goods(Goods::Take { pair: false }, item,
                                Some(u32::from(q.qty)), Some(q.thing.0)), Dialogue::Take(q)))),
                        Form::TakeCount(n) => self.counted(n),
                        // "I'll take one." of a ware not yet priced is an order: the price is said and held open.
                        Form::TakeSingle => exchange.salient().map(|item|
                            (self.chat.tongue().move_goods(Goods::Take { pair: false }, item, Some(1), None), Dialogue::Unquoted)),
                        Form::HighPrice => exchange.salient().map(|item|
                            (self.chat.tongue().move_high_price(item), Dialogue::Ordinary)),
                        _ => Some(self.price_of_salient(Dialogue::WhichItem)),
                    }.unwrap_or_else(|| (lingua::voice::fragment(), Dialogue::WhichItem)),
                }
            }
            Form::Goods { action, item, count } => {
                // "What do you pay?" asks of pay and names no ware.
                let pay = analysis.readings.first().and_then(|r| r.utt.content.as_ref()).is_some_and(|c| c.pred == Concept::Pay);
                let bound = exchange.bind(action, item, count).filter(|(a, _)|
                    (item.is_some() && action != Goods::CheckQuantity) || attention(a) >= TRACK_REFERENCE);
                match bound {
                    Some(pair) => pair,
                    // "How much would you give me for a hide?" names its ware: it is asked as it stands, with no trade begun
                    None if action == Goods::ReviseSum || action == Goods::ShortLoan || (action == Goods::BidAmount && (item.is_some() || pay)) => {
                        *source = Source::Direct;
                        (analysis, Dialogue::Ordinary)
                    }
                    // "How much will you pay for it?" with no trade begun: "it" is the thing spoken of last.
                    None if action == Goods::BidAmount => match exchange.spoken_of() {
                        Some(concept) => (self.chat.tongue().move_goods(action, concept, None, None), Dialogue::Ordinary),
                        None => (lingua::voice::fragment(), Dialogue::WhichItem),
                    },
                    None if action == Goods::Price && item.is_none() => self.price_of_salient(Dialogue::Prices),
                    None => (lingua::voice::fragment(), Dialogue::WhichItem),
                }
            }
            Form::Payment(Payment::Repay) if !matches!(preceding, Anchor::Loan { item: Concept::Coin, .. }) =>
                (analysis, Dialogue::Ordinary),
            Form::Payment(action) => (self.chat.tongue().move_payment(action), Dialogue::Payment(action)),
            Form::LotBid { qty, coins } => match trading {
                Anchor::Buyer { item, .. } if matches!(item, Concept::Grain | Concept::Wheat | Concept::Flour) => {
                    let candidate = self.chat.tongue().move_lot_bid(item, qty, coins);
                    if attention(&candidate) >= TRACK_REFERENCE { (candidate, Dialogue::Ordinary) }
                    else { (lingua::voice::fragment(), Dialogue::WhichItem) }
                }
                _ => (lingua::voice::fragment(), Dialogue::WhichItem),
            },
            Form::BringLot => match trading {
                Anchor::Buyer { item, qty: Some(n), interested } if n > 1 => {
                    let candidate = self.chat.tongue().move_can_deliver(Some((item, n)), None);
                    if attention(&candidate) >= TRACK_REFERENCE { (candidate, Dialogue::DeliveryOffer { item, interested }) }
                    else { (lingua::voice::fragment(), Dialogue::WhichItem) }
                }
                _ => (lingua::voice::fragment(), Dialogue::WhichItem),
            },
            Form::CanPayLater(coins) => (self.chat.tongue().move_can_deliver(None, Some(coins)), Dialogue::Payment(Payment::Credit)),
            Form::Decline { item, today } => (self.chat.tongue().move_decline(item, today), Dialogue::DeclineItem(item)),
            Form::Topic(item) if matches!(preceding, Anchor::Buyer { .. } | Anchor::Offering) => {
                let candidate = self.chat.tongue().move_goods(Goods::Bid, item, None, None);
                if attention(&candidate) >= TRACK_REFERENCE {
                    (candidate, Dialogue::Ordinary)
                } else { (lingua::voice::fragment(), Dialogue::WhichItem) }
            }
            Form::Topic(_) => {
                *source = Source::Direct;
                (analysis, Dialogue::Ordinary)
            }
            _ => unreachable!("routed to its own family of forms"),
        }
    }

    /// The price of the salient ware; with none, the answer `unsaid` gives.
    fn price_of_salient(&self, unsaid: Dialogue) -> (Analysis, Dialogue) {
        match self.exchange.salient() {
            Some(item) => (self.chat.tongue().move_goods(Goods::Price, item, None, None), Dialogue::Ordinary),
            None => (lingua::voice::fragment(), unsaid),
        }
    }

    /// A number alone ("Two.", "Five bags.") with no price open: so many of the goods in talk. To one who buys them it is what
    /// the speaker has to sell; else it is what the speaker asks for. With no goods in talk there is nothing to count.
    fn counted(&self, n: u32) -> Option<(Analysis, Dialogue)> {
        let (action, item) = match self.trading {
            Anchor::Buyer { item, interested: true, .. } => (Goods::OfferSale, item),
            _ => (Goods::Request, self.exchange.salient()?),
        };
        let candidate = self.chat.tongue().move_goods(action, item, Some(n), None);
        (self.attention(&candidate) >= TRACK_REFERENCE).then_some((candidate, Dialogue::Ordinary))
    }
}
