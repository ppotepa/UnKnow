//! The goods binding of a turn: what a short line about goods may take from the open offers. Split out of the reader (card D08).

use super::*;

/// Bind only what the construction left open. A mention can support a question,
/// but taking goods requires a unique, delivered price between these people.
#[derive(Clone, Copy)]
pub(super) struct ExchangeView<'a> {
    pub(super) current: Option<&'a Conv>,
    pub(super) cx: &'a LanguageContext,
    pub(super) listener: PersonId,
    pub(super) speaker: PersonId,
    pub(super) g: &'a Ground<'a>,
    pub(super) tongue: &'a dyn lingua::bridge::Tongue,
}

/// Whether the quote still stands between these two people: it is open, and the focus is on that very price or on the words
/// of a clarification. `Anchor::Words` is set only by a clarifying question (`Anchor::of`, `Act::Clarify`), so the quote waits
/// through it (O09.05) until something else takes the focus.
pub(super) fn quote_stands(anchor: &Anchor, open: &[Quote], q: Quote, listener: PersonId, speaker: PersonId) -> bool {
    if q.me != listener || q.asker != speaker || !open.contains(&q) { return false; }
    match *anchor {
        Anchor::Price { stack, qty, coins } => q.thing.0 == stack && u32::from(q.qty) == qty && q.coins == coins,
        Anchor::Words => true,
        _ => false,
    }
}

/// A short question may refer only to this one live offer, both when heard and when answered.
pub(in crate::speech) fn current_quote(c: &Conv, q: Quote, listener: PersonId, speaker: PersonId, now: GameTime) -> bool {
    !c.closed && now.since(c.last_at) <= STALE && q.qty > 0 && c.quote == Some(q) && c.open == [q]
        && quote_stands(&c.anchor, &c.open, q, listener, speaker)
}

impl ExchangeView<'_> {
    fn offer(&self) -> Option<(Quote, Concept)> {
        let c = self.current?;
        let q = c.quote?;
        if !quote_stands(&c.anchor, &c.open, q, self.listener, self.speaker) { return None; }
        let kind = self.g.living?.things.get(q.thing)?.kind;
        Some((q, reply::concept_of(kind)?))
    }

    /// The one rule of the ware a word that names none points at: the price that stands, else the ware named last, else the
    /// last open price, else the only ware of the counter.
    pub(super) fn salient(&self) -> Option<Concept> {
        let anchor = self.current.map_or(Anchor::None, |c| c.anchor);
        if matches!(anchor, Anchor::Place { .. } | Anchor::Work(..) | Anchor::Address(_) | Anchor::Family(_) | Anchor::AbsentKin(_)
            | Anchor::Referral(_) | Anchor::Correction(_) | Anchor::News | Anchor::NoWares | Anchor::Offering) { return None; }
        if let Some((_, item)) = self.offer() { return Some(item); }
        if let Anchor::NoStock { item, .. } | Anchor::Buyer { item, .. } = anchor { return Some(item); }
        self.last_named().or_else(|| self.last_priced()).or_else(|| self.only_ware())
    }

    /// The ware spoken of last by either of the two; a line that listed several names none.
    fn last_named(&self) -> Option<Concept> {
        let wares = || self.cx.mentions.iter().filter(|m| m.kind == lingua::mentions::Kind::Thing && reply::kind_of(m.concept).is_some());
        let first = wares().next()?;
        (!wares().any(|m| m.ago == first.ago && m.concept != first.concept)).then_some(first.concept)
    }

    /// The newest price still open between the two.
    fn newest_open(&self) -> Option<Quote> {
        self.current?.open.iter().rev().copied().find(|q| q.me == self.listener && q.asker == self.speaker)
    }

    fn last_priced(&self) -> Option<Concept> {
        let q = self.newest_open().filter(|q| reply::sale_stands(self.g, q.me, q.thing, q.qty))?;
        reply::concept_of(self.g.living?.things.get(q.thing)?.kind)
    }

    fn only_ware(&self) -> Option<Concept> {
        let trade = reply::Trade { organic: true, ..reply::Trade::OLD };
        match crate::answers::exchange::wares(self.listener, self.speaker, None, self.g, &trade) {
            crate::answers::exchange::Wares::Goods(goods) => match goods.as_slice() {
                [one] => Some(*one),
                _ => None,
            },
            _ => None,
        }
    }

    /// The thing spoken of last, whether the town trades it or not.
    pub(super) fn spoken_of(&self) -> Option<Concept> {
        self.cx.mentions.iter().find(|m| m.kind == lingua::mentions::Kind::Thing && m.concept != Concept::Thing).map(|m| m.concept)
    }

    /// The price a bare "I'll take it" closes on: the one that stands, and of several open ones only the last said.
    pub(super) fn focused(&self) -> Option<(Quote, Concept)> {
        let pair = self.offer()?;
        (self.newest_open() == Some(pair.0)).then_some(pair)
    }

    /// The newest open price of the count a line names, while the talk is still on that ware.
    pub(super) fn agreed(&self, form: &Form) -> Option<(Quote, Concept)> {
        let Form::TakeCount(count) = *form else { return None };
        let q = self.newest_open().filter(|q| u32::from(q.qty) == count && reply::sale_stands(self.g, q.me, q.thing, q.qty))?;
        let item = reply::concept_of(self.g.living?.things.get(q.thing)?.kind)?;
        (self.salient() == Some(item)).then_some((q, item))
    }

    pub(super) fn named(&self, item: Concept, count: Option<u32>) -> (Analysis, Dialogue) {
        let kind = reply::kind_of(item);
        let stack = |q: &Quote| q.me == self.listener && q.asker == self.speaker && kind.is_some()
            && self.g.living.and_then(|l| l.things.get(q.thing)).map(|t| t.kind) == kind;
        let mut matching = self.current.into_iter().flat_map(|c| &c.open).copied().filter(stack);
        let offer = matching.next();
        if matching.next().is_some() { return (lingua::voice::fragment(), Dialogue::WhichItem); }
        let action = Goods::Take { pair: false };
        let a = self.tongue.move_goods(action, item, count, offer.map(|q| q.thing.0));
        (a, offer.map_or(Dialogue::Unquoted, Dialogue::Select))
    }

    pub(super) fn bind(&self, action: Goods, item: Option<Concept>, count: Option<u32>) -> Option<(Analysis, Dialogue)> {
        let anchor = self.current.map_or(Anchor::None, |c| c.anchor);
        let ordinary = |item| Some((self.tongue.move_goods(action, item, count, None), Dialogue::Ordinary));
        match action {
            Goods::Take { pair } => {
                let (q, item) = self.focused()?;
                if q.qty < 2 || (pair && q.qty != 2) { return None; }
                let a = self.tongue.move_goods(action, item, Some(u32::from(q.qty)), Some(q.thing.0));
                Some((a, Dialogue::Take(q)))
            }
            Goods::CheckQuantity => {
                let (offer, offered) = self.offer()?;
                if Some(offered) != item { return None; }
                let requested = count?;
                Some((self.tongue.move_check_lot(offered, requested, offer.coins), Dialogue::QuoteSize { offer, requested }))
            }
            Goods::ReviseSum if matches!(anchor, Anchor::Loan { item: Concept::Coin, .. }) => ordinary(Concept::Coin),
            Goods::ReviseSum if matches!(anchor, Anchor::Price { .. }) =>
                Some((self.tongue.move_counter(count?), Dialogue::Take(self.focused()?.0))),
            Goods::ReviseSum => None,
            Goods::ShortLoan => {
                let Anchor::Loan { item, .. } = anchor else { return None };
                (item != Concept::Coin).then(|| ordinary(item)).flatten()
            }
            Goods::BidAmount => {
                let Anchor::Buyer { item: wanted, .. } = anchor else { return None };
                // another ware named is asked about by itself, not as the one in talk
                if item.is_some_and(|named| named != wanted) { return None; }
                ordinary(wanted)
            }
            _ => ordinary(item.or_else(|| self.salient())?),
        }
    }
}
